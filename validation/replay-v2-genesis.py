#!/usr/bin/env python3
"""Replay the retained Config V2 genesis in a local Agave Bank."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
CRATE = ROOT / "validation/genesis-bank-runtime"
INDEX = ROOT / "docs/evidence/piv1-rent-v2/public-capture-index.json"
INDEX_SHA = "0e00020930635606875ad94f48b4dafddd15b3b44e157b1cd6747ff5b4c6389d"
TEST = "fresh_rent_v2_genesis"
RPC = "https://api.testnet.solana.com"


def verified(data, record, name):
    if (len(data), hashlib.sha256(data).hexdigest()) != (record["bytes"], record["sha256"]):
        raise ValueError(f"Size or SHA-256 differs from the published index for {name}")
    return data


def rpc(method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
    request = urllib.request.Request(RPC, data=body.encode(), headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=30) as response:
        if response.geturl() != RPC:
            raise ValueError("Unexpected RPC redirect")
        payload = response.read(4_000_001)
    if len(payload) > 4_000_000:
        raise ValueError("Unexpectedly large RPC response")
    result = json.loads(payload)
    if result.get("id") != 1 or "result" not in result:
        raise ValueError(f"Testnet RPC did not return a result for {method}")
    return result["result"]


def collect(index, cache, offline, historical):
    accounts = index["accounts"]
    contents = {}
    for role in ("clock", "list", "manager", "mint", "pool", "rent", "reserve"):
        key = index["config"][role]
        path = CRATE / "fixtures/rent-v2" / (role + ".bin")
        contents[key] = verified(path.read_bytes(), accounts[key], role)

    missing = []
    for key in sorted(accounts.keys() - contents.keys()):
        path = cache / (key + ".bin")
        if path.exists():
            contents[key] = verified(path.read_bytes(), accounts[key], path.name)
        else:
            missing.append(key)
    if missing:
        if offline:
            raise ValueError(f"The offline cache is missing {len(missing)} program account(s)")
        if historical:
            from v2_genesis_history import recover
            recovered = recover(index, missing)
            for key in missing:
                contents[key] = verified(recovered[key], accounts[key], key)
        else:
            if rpc("getGenesisHash", []) != index["genesis"]:
                raise ValueError("Testnet genesis differs from the published index")
            rows = rpc("getMultipleAccounts", [missing, {"commitment": "finalized", "encoding": "base64"}])["value"]
            if len(rows) != len(missing):
                raise ValueError("Testnet RPC returned an incomplete account set")
            for key, row in zip(missing, rows):
                expected = accounts[key]
                if (row is None or row["owner"] != expected["owner"] or
                        row["executable"] != expected["executable"] or row["data"][1] != "base64"):
                    raise ValueError(f"Testnet account metadata differs for {key}")
                data = base64.b64decode(row["data"][0], validate=True)
                contents[key] = verified(data, expected, key)
        cache.mkdir(parents=True, exist_ok=True)
        for key in missing:
            with tempfile.NamedTemporaryFile(dir=cache, delete=False) as target:
                target.write(contents[key])
            os.replace(target.name, cache / (key + ".bin"))
    return contents


def run_bank(index, contents, elf, work):
    verified(elf.read_bytes(), index["piv1"], elf.name)
    (work / "capture").mkdir()
    for key, data in contents.items():
        (work / index["accounts"][key]["path"]).write_bytes(data)
    env = dict(os.environ, RAYON_NUM_THREADS="1", PIV_GENESIS_INPUTS=str(INDEX),
               PIV_GENESIS_INPUTS_SHA256=INDEX_SHA, PIV_GENESIS_ELF=str(elf),
               PIV_GENESIS_BANK_DIR=str(work / "bank"))
    command = ["cargo", "test", "--manifest-path", str(CRATE / "Cargo.toml"), "--locked", "--offline",
               "--jobs", "1", "--test", TEST, "--no-run", "--message-format=json-render-diagnostics"]
    messages = subprocess.check_output(command, cwd=ROOT, env=env, text=True)
    binaries = [item["executable"] for item in map(json.loads, messages.splitlines())
                if item.get("reason") == "compiler-artifact" and item["target"]["name"] == TEST
                and item.get("executable")]
    if len(binaries) != 1:
        raise ValueError("Cargo did not identify one V2 genesis test executable")
    binary = binaries[0]
    listing = subprocess.check_output([binary, "--list"], cwd=work, env=env, text=True)
    if "fresh_piv1_v2_genesis: test" not in listing.splitlines():
        raise ValueError("The expected V2 genesis test is missing")
    subprocess.run([binary, "--exact", "fresh_piv1_v2_genesis", "--nocapture"], cwd=work, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--prepare-only", action="store_true", help="verify all 15 captured accounts")
    mode.add_argument("--elf", type=Path, help="stripped PIV1 Config V2 ELF for the Bank replay")
    parser.add_argument("--cache", type=Path, default=ROOT / "target/v2-genesis-programs",
                        help="directory for the eight hash-checked program account files")
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--historical", action="store_true", help="recover missing program files from release assets and finalized blocks")
    source.add_argument("--offline", action="store_true", help="read every program file from the cache")
    args = parser.parse_args()
    raw = INDEX.read_bytes()
    if hashlib.sha256(raw).hexdigest() != INDEX_SHA:
        raise ValueError("The published capture index digest changed")
    index = json.loads(raw)
    contents = collect(index, args.cache, args.offline, args.historical)
    print(f"Verified {len(contents)} public Testnet account files ({sum(map(len, contents.values())):,} bytes).",
          flush=True)
    if args.elf:
        with tempfile.TemporaryDirectory(prefix="piv1-v2-genesis-") as directory:
            run_bank(index, contents, args.elf.resolve(), Path(directory))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
