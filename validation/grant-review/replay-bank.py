#!/usr/bin/env python3
"""Run named Agave 4.2.0 Bank tests with the published November 30 Testnet images."""
import argparse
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
TESTS = {
    "direct": ["direct_reserve::reserve_route_and_settlement",
               "direct_reserve::settles_preexisting_dex_receipts"],
    "delayed": ["direct_reserve::grant_delayed::exact_threshold_delayed_to_idle"],
    "recovery": ["grant_recovery::genuine_squads_resumes_both_incidents"],
}


def prepare_images(directory):
    if hashlib.sha256(ARCHIVE.read_bytes()).hexdigest() != ARCHIVE_SHA256:
        raise ValueError("The checked-in November 30 release archive differs")
    env = dict(os.environ, RAYON_NUM_THREADS="1", RUST_TEST_THREADS="1")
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
    return env


def run_test(command, name, env):
    summary = re.compile(r"^test result: ok\. 1 passed; 0 failed; 0 ignored;")
    confirmed = False
    with subprocess.Popen(command + [name, "--exact", "--nocapture", "--test-threads=1"],
                          cwd=REPO, env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            print(line, end="")
            if summary.match(line):
                confirmed = True
        if process.wait() != 0 or not confirmed:
            raise SystemExit(f"{name}: the identified Bank test did not pass")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("suite", choices=[*TESTS, "all"])
    parser.add_argument("--test-binary", type=Path, help="prebuilt production_lifecycle host test executable")
    args = parser.parse_args()
    command = [str(args.test_binary.resolve())] if args.test_binary else [
        "cargo", "+1.97.1", "test", "--jobs", "1", "--locked", "--manifest-path",
        "validation/genesis-bank-runtime/Cargo.toml", "--features", "strict-reserve-sbpfv3",
        "--test", "production_lifecycle", "--",
    ]
    suites = list(TESTS) if args.suite == "all" else [args.suite]
    with tempfile.TemporaryDirectory(prefix="piv1-grant-bank-") as temp:
        root = Path(temp).resolve()
        env = prepare_images(root)
        for suite in suites:
            for name in TESTS[suite]:
                env["PIV1_BANK_ACCOUNTS_DIR"] = str(root / ("accounts-" + name.split("::")[-1]))
                run_test(command, name, env)


if __name__ == "__main__":
    main()
