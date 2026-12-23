"""Verify the bundled database and cross-check Rust lookup at both ends of each block.

Uses a second decoder for the bundled snapshot. For the original IEEE CSV comparison
use tests/verify_ieee.py with the external CSV directory.
"""
import hashlib
import io
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import zlib

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
audit = (assets / "ieee.txt").read_text(encoding="utf-8")
data = (assets / "oui.bin").read_bytes()
if not audit.rstrip().endswith(hashlib.sha256(data).hexdigest()):
    raise ValueError("Database checksum differs from assets/ieee.txt")
stream = io.BytesIO(zlib.decompress(data))
magic, stamp, large, medium, small, iab, names = struct.unpack("<4s10s5I", stream.read(34))
if magic != b"LBR1" or "Snapshot " + stamp.decode() not in audit:
    raise ValueError("Unexpected database format or date")
prefixes = []
for registry, digits, size in [
    ("MA-L", 6, large), ("MA-M", 7, medium), ("MA-S", 9, small), ("IAB", 9, iab)
]:
    current = -1
    for _ in range(size):
        current += 1
        for bit in range(0, 42, 7):
            octet = stream.read(1)[0]
            current += (octet % 128) << bit
            if octet < 128:
                break
        else:
            raise ValueError("Invalid prefix coding")
        if current >= 16 ** digits:
            raise ValueError("Prefix overrun")
        prefixes.append((registry, f"{current:0{digits}X}"))
indices = struct.unpack(f"<{len(prefixes)}H", stream.read(2*len(prefixes)))
pool = stream.read().decode("utf-8").split("\n")
if len(pool) != names or len({key for _,key in prefixes}) != len(prefixes):
    raise ValueError("Unexpected name count or duplicate prefix")
with tempfile.TemporaryDirectory() as work:
    vectors = Path(work) / "snapshot.tsv"
    with vectors.open("w", encoding="utf-8", newline="\n") as out:
        for (reg, key), idx in zip(prefixes, indices):
            print(reg, key, pool[idx].split("\t")[0], sep="\t", file=out)
    print(f"Bundled data, {len(prefixes)} prefixes, {names} labels, {stamp.decode()}", flush=True)
    subprocess.run(
        ["cargo", "test", "--offline", "--locked", "--", "--include-ignored", "--nocapture"],
        cwd=root, check=True, env=dict(os.environ, RUSTYIPSCANNER_PREFIXES=str(vectors)),
    )
