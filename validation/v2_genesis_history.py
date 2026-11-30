"""Recover the four historical public program images for the Config V2 Bank fixture."""
import base64
import concurrent.futures
import gzip
import hashlib
import json
import struct
import time
import urllib.error
import urllib.request

AGAVE = "https://raw.githubusercontent.com/anza-xyz/agave/ac82b5d438b0c2303dc7169f52c748977713a111/program-binaries/src/programs/"
POOL = "https://github.com/solana-program/stake-pool/releases/download/program%40v2.2.0/spl_stake_pool.so"
POOL_SHA = "40ff077967f1616ea2e14088dbb13c918a93f185ea1a60f87b8025f198f844c7"
UPSTREAM = {"jito": POOL, "stake": AGAVE + "core_bpf_stake-5.1.0.so", "token": AGAVE + "spl_p_token-1.0.0.so"}
TESTNET = "https://api.testnet.solana.com"
LOADER = "BPFLoaderUpgradeab1e11111111111111111111111"
BUFFER = "2g5jmgGXshQy4mEj1LZCXS1S9iYTLZ5ZXfqqmnn4zCzk"
UPGRADE = "4Qusm9mdYeKTANEbekSoXVvvuuJ12iPZTAHNTojQ3uwrVZyYAiyH4KzeVryMrzAxZXjrQvNV7uxPfrx1b2t7kgru"
AUTHORITY = {"jito": "3URRPr96EV2wuNRgQKwQpuZitHHsVyDUen1eRSvEun9G",
             "squads": "sqdcVVoTcKZjXU8yPUwKFbGx1Hig1rhbWJQtMRXp2E1"}
BLOCKS = (358490276, 358490282, 358490283, 358490286, 358490287, 358490288, 358490289, 358490290,
          358490291, 358490296, 358490297, 358490298, 358490299, 358490300, 358490301, 358490302,
          358490303, 358490304, 358490324)


def key_bytes(key):
    """All public keys decoded here are 32 bytes in the sealed capture index."""
    value = 0
    for char in key:
        value = value * 58 + "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".index(char)
    return value.to_bytes(32, "big")


def archive_rpc(method, params):
    data = json.dumps({"id": 1, "jsonrpc": "2.0", "method": method, "params": params}).encode()
    request = urllib.request.Request(TESTNET, data=data, headers={"Content-Type": "application/json",
                                                                 "Accept-Encoding": "gzip"})
    for attempt in range(3):
        try:
            with urllib.request.urlopen(request, timeout=40) as response:
                if response.geturl() != TESTNET:
                    raise ValueError("Unexpected Testnet archive redirect")
                if response.getheader("Content-Encoding") == "gzip":
                    with gzip.GzipFile(fileobj=response) as stream:
                        raw = stream.read(32 * 1024 * 1024 + 1)
                else:
                    raw = response.read(32 * 1024 * 1024 + 1)
            if len(raw) > 32 * 1024 * 1024:
                raise ValueError("Historical Testnet block exceeds the expected size limit")
            result = json.loads(raw)
            if result.get("id") != 1 or result.get("result") is None:
                raise ValueError(f"Historical Testnet data unavailable for {method} {params[:1]}")
            return result["result"]
        except urllib.error.HTTPError as error:
            if error.code != 429 or attempt == 2:
                raise
            time.sleep(min(15, max(1, int(error.headers.get("Retry-After", "5")))))


def block_writes(slot, squads):
    rows = archive_rpc("getBlock", [slot, {"encoding": "jsonParsed", "transactionDetails": "full",
                                         "rewards": False, "maxSupportedTransactionVersion": 0,
                                         "commitment": "finalized"}])
    writes, upgrades = [], []
    for row in rows["transactions"]:
        tx = row["transaction"]
        if row["meta"]["err"] is not None or not any(k["pubkey"] == BUFFER for k in tx["message"]["accountKeys"]):
            continue
        for ix in tx["message"]["instructions"]:
            if ix["programId"] != LOADER or "parsed" not in ix:
                continue
            kind, info = ix["parsed"]["type"], ix["parsed"]["info"]
            if kind == "write" and info["account"] == BUFFER:
                if info["authority"] != AUTHORITY["squads"]:
                    raise ValueError("Unexpected authority on a historical Squads buffer write")
                writes.append((info["offset"], base64.b64decode(info["bytes"], validate=True)))
            if kind == "upgrade" and info["bufferAccount"] == BUFFER:
                if (info["programAccount"], info["programDataAccount"], info["authority"]) != (
                        squads["program"], squads["programdata"], AUTHORITY["squads"]):
                    raise ValueError("Unexpected accounts on the historical Squads upgrade")
                upgrades.append((slot, tx["signatures"][0]))
    return writes, upgrades


def squads_image(index):
    if archive_rpc("getGenesisHash", []) != index["genesis"]:
        raise ValueError("Historical RPC returned an unexpected genesis")
    squads = index["programs"]["squads"]
    writes, upgrades = [], []
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        for records, receipts in pool.map(lambda slot: block_writes(slot, squads), BLOCKS):
            writes.extend(records)
            upgrades.extend(receipts)
    if len(writes) != 969 or upgrades != [(squads["deploymentSlot"], UPGRADE)]:
        raise ValueError("The retained Squads upload or upgrade is incomplete")
    image = bytearray()
    for offset, data in sorted(writes):
        if offset != len(image):
            raise ValueError("Historical Squads writes overlap or leave a gap")
        if len(image) + len(data) > squads["elf_bytes"]:
            raise ValueError("Historical Squads writes exceed the sealed image size")
        image.extend(data)
    return bytes(image)


def recover(index, missing):
    recovered = {}
    for name, program in index["programs"].items():
        key, pd = program["program"], program["programdata"]
        if key in missing:
            recovered[key] = struct.pack("<I", 2) + key_bytes(pd)
        if pd not in missing:
            continue
        if name == "squads":
            image = squads_image(index)
        else:
            with urllib.request.urlopen(UPSTREAM[name], timeout=40) as source:
                image = source.read(program["elf_bytes"] + 1)
            if name == "jito":
                if len(image) != 328264 or hashlib.sha256(image).hexdigest() != POOL_SHA:
                    raise ValueError("Upstream SPL Stake Pool release differs from the historical ELF")
                image = image.ljust(program["elf_bytes"], b"\0")
        if len(image) != program["elf_bytes"] or hashlib.sha256(image).hexdigest() != program["elf_sha256"]:
            raise ValueError(f"Historical {name} ELF differs from the capture index")
        authority = b"\x01" + key_bytes(AUTHORITY[name]) if name in AUTHORITY else bytes(33)
        header = struct.pack("<IQ", 3, program["deploymentSlot"]) + authority
        recovered[pd] = header + image
    return recovered
