#!/usr/bin/env python3
"""Run named Agave 4.2.0 Bank tests with archived images or a pinned PIV1 replacement."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import zipfile

REPO = Path(__file__).resolve().parents[2]
ARCHIVE = REPO / "docs/evidence/piv1-direct-reserve/PIV1_DIRECT_RESERVE_TESTNET_FINAL.zip"
ARCHIVE_SHA256 = "f77f6a12dadb1734c35a9106af2199c5b459cd1da04604dd6c3b0c6c5e113033"
PREFIX = "PIV1_DIRECT_RESERVE_TESTNET/"
DECEMBER = "32fa3b5a0207a9e13f1c947d75044093607385958e6a09969cf3468e20c2e43d"
DECEMBER_BYTES = 916_744
# Only independently reproduced, byte-pinned candidates have defined expectations.
PROFILES = {
    "927668926b0fd11443d3b48f784eeb3d4910f04fec5cd2252e62e241a8b2f97b": "release",
    DECEMBER: "december",
    "2cd389fd4c911b31a107bfda801edd48e3fa3df8a0845c72b9e82ec539b7d225": "default",
}
TESTS = {
    "direct": ["direct_reserve::reserve_route_and_settlement",
               "direct_reserve::settles_preexisting_dex_receipts"],
    "delayed": ["direct_reserve::grant_delayed::exact_threshold_delayed_to_idle"],
    "recovery": ["grant_recovery::genuine_squads_resumes_both_incidents"],
}


STRICT = "direct_reserve::rounding::strict_deposit_regression"
CANDIDATE = {
    "payment": ["fresh_genesis::htfp_payment_boundary"],
    "periods": ["grant_recovery::retry_and_guardian_periods"],
    "routes": ["direct_reserve::readiness_routes"],
    "rounding": ["direct_reserve::rounding::legacy_deposits_and_rollback",
                 "direct_reserve::rounding::atomic_startup"],
    "genesis": ["fresh_genesis::authorized_direct_v3"],
    "upgrade": ["direct_reserve::testnet_copy::upgrade_initialized_copy"],
}


def prepare_images(directory, candidate=None, sha256=None):
    if hashlib.sha256(ARCHIVE.read_bytes()).hexdigest() != ARCHIVE_SHA256:
        raise ValueError("The checked-in November 30 release archive differs")
    env = dict(os.environ, RAYON_NUM_THREADS="1", RUST_TEST_THREADS="1")
    env.pop("PIV1_CANDIDATE_SHA256", None)
    env.pop("PIV1_TESTNET_SNAPSHOT", None)
    env["PIV1_BANK_PROFILE"] = "november"
    with zipfile.ZipFile(ARCHIVE) as archive:
        manifest = json.loads(archive.read(PREFIX + "local/v3/bank/proof.json"))["executables"]
        for role in ("PIV", "TOKEN", "STAKE", "POOL", "CALLER"):
            family = "v3" if role == "PIV" else "shared"
            filename = role.lower() + ".so"
            image = archive.read(PREFIX + f"images/{family}/{filename}")
            digest = hashlib.sha256(image).hexdigest()
            if digest != manifest[role]["sha256"] or len(image) != manifest[role]["bytes"]:
                raise ValueError(f"{role} differs from the release manifest")
            path = directory / filename
            path.write_bytes(image)
            key = f"PIV_LIFECYCLE_{role}"
            env.update({key + "_PATH": str(path), key + "_SHA256": digest, key + "_BYTES": str(len(image))})
    if candidate:
        image = candidate.read_bytes()
        digest = hashlib.sha256(image).hexdigest()
        if digest != sha256 or not image.startswith(b"\x7fELF") or digest == env["PIV_LIFECYCLE_PIV_SHA256"]:
            raise ValueError("Expected a distinct candidate ELF matching --sha256")
        if digest not in PROFILES:
            raise ValueError("No independently verified Bank profile for this ELF")
        env["PIV1_BANK_PROFILE"] = PROFILES[digest]
        for field in ("PATH", "BYTES", "SHA256"):
            env["PIV_LIFECYCLE_LEGACY_" + field] = env["PIV_LIFECYCLE_PIV_" + field]
        path = directory / "candidate.so"
        path.write_bytes(image)
        env.update(PIV_LIFECYCLE_PIV_PATH=str(path), PIV_LIFECYCLE_PIV_BYTES=str(len(image)),
                   PIV_LIFECYCLE_PIV_SHA256=digest, PIV1_CANDIDATE_SHA256=digest)
    return env


def upgrade_environment(directory, env, snapshot_path):
    # The genesis and SP02 migration tests always need the November archive.
    # Only the Loader rehearsal consumes this snapshot and its predecessor.
    capture = snapshot_path.read_bytes()
    snapshot = json.loads(capture)
    summary = snapshot["summary"]
    if summary["genesis"] != "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY":
        raise ValueError("Expected a Solana Testnet capture")
    prior = summary["images"]["PIV"]["digest"]
    if prior == DECEMBER:
        if env["PIV1_BANK_PROFILE"] != "release":
            raise ValueError("December snapshots require the release candidate")
        image = base64.b64decode(snapshot["legacyElfBase64"], validate=True)
        if len(image) != DECEMBER_BYTES or hashlib.sha256(image).hexdigest() != DECEMBER:
            raise ValueError("December predecessor ELF differs from the verified deployment")
        path = directory / "december.so"
        path.write_bytes(image)
        env.update(PIV_LIFECYCLE_LEGACY_PATH=str(path), PIV_LIFECYCLE_LEGACY_BYTES=str(len(image)),
                   PIV_LIFECYCLE_LEGACY_SHA256=DECEMBER)
    elif prior != env["PIV_LIFECYCLE_LEGACY_SHA256"] or env["PIV1_BANK_PROFILE"] != "december":
        raise ValueError("Expected a November-to-December or December-to-release upgrade")
    path = directory / "snapshot.json"
    path.write_bytes(capture)
    env["PIV1_TESTNET_SNAPSHOT"] = str(path)
    return env


def run_test(command, name, env):
    summary = re.compile(r"^test result: ok\. 1 passed; 0 failed; 0 ignored;")
    confirmed = False
    identified = False
    loaded = False
    with subprocess.Popen(command + [name, "--exact", "--nocapture", "--test-threads=1"],
                          cwd=REPO, env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            print(line, end="")
            identified |= line.startswith("test " + name + " ...")
            if '"kind":"artifact"' in line and '"role":"PIV"' in line and env["PIV_LIFECYCLE_PIV_SHA256"] in line:
                loaded = True
            if summary.match(line):
                confirmed = True
        if process.wait() != 0 or not (confirmed and identified and loaded):
            raise SystemExit(f"{name}: the identified Bank test did not pass")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suite", choices=[*TESTS, *CANDIDATE, "strict", "all"])
    parser.add_argument("--candidate", type=Path, help="replacement PIV1 sBPFv3 ELF")
    parser.add_argument("--sha256", help="expected candidate hash")
    parser.add_argument("--snapshot", type=Path, help="capture-december.cjs or historical capture-upgrade.cjs output")
    parser.add_argument("--test-binary", type=Path, help="prebuilt production_lifecycle host test executable")
    args = parser.parse_args()
    command = [str(args.test_binary.resolve())] if args.test_binary else [
        "cargo", "+1.97.1", "test", "--jobs", "1", "--locked", "--manifest-path",
        "validation/genesis-bank-runtime/Cargo.toml", "--features", "strict-reserve-sbpfv3",
        "--test", "production_lifecycle", "--",
    ]
    if bool(args.candidate) != bool(args.sha256):
        parser.error("--candidate and --sha256 must be supplied together")
    tests = dict(TESTS)
    if args.candidate or args.suite == "strict":
        tests["strict"] = [STRICT]
    if args.candidate:
        tests["direct"] = [*tests["direct"], "direct_reserve::settles_frozen_direct"]
        tests.update(CANDIDATE)
    if args.suite in CANDIDATE and not args.candidate:
        parser.error("this suite requires a candidate")
    suites = list(tests) if args.suite == "all" else [args.suite]
    if "upgrade" in suites and not args.snapshot:
        parser.error("the upgrade test requires --snapshot")
    with tempfile.TemporaryDirectory(prefix="piv1-grant-bank-") as temp:
        root = Path(temp).resolve()
        env = prepare_images(root, args.candidate, args.sha256)
        if env["PIV1_BANK_PROFILE"] == "default" and args.suite != "routes":
            parser.error("the historical default image only qualifies its dispatcher comparison")
        upgrade = upgrade_environment(root, env.copy(), args.snapshot) if "upgrade" in suites else None
        for suite in suites:
            for name in tests[suite]:
                inputs = upgrade if suite == "upgrade" else env
                inputs["PIV1_BANK_ACCOUNTS_DIR"] = str(root / ("accounts-" + name.split("::")[-1]))
                run_test(command, name, inputs)


if __name__ == "__main__":
    main()
