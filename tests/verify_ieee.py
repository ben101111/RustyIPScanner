"""Independent, local check of the Rust data using the four original CSVs.

Run from the RustyIPScanner folder: python tests/verify_ieee.py CSV_DIRECTORY
The generated fixtures exist only in a temporary directory.
"""
import csv
import hashlib
import os
import pathlib
import subprocess
import sys
import tempfile
from collections import defaultdict

root = pathlib.Path(__file__).resolve().parents[1]
src = pathlib.Path(sys.argv[1])
audit = (root / "assets/ieee.txt").read_text(encoding="utf-8")
entries = defaultdict(set)
for file in ("oui.csv", "mam.csv", "oui36.csv", "iab.csv"):
    path = src / file
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest not in audit:
        raise ValueError(f"{path} differs from the documented snapshot")
    with path.open(encoding="utf-8-sig", newline="") as stream:
        for record in csv.DictReader(stream):
            raw = record["Organization Name"]
            entries[(record["Registry"], record["Assignment"].strip().upper())].add(" ".join(raw.split()))

with tempfile.TemporaryDirectory() as work:
    vectors = pathlib.Path(work) / "prefixes.tsv"
    with vectors.open("w", encoding="utf-8", newline="\n") as out:
        for (reg, key), owners in sorted(entries.items()):
            print(reg, key, " / ".join(sorted(owners)), sep="\t", file=out)
    print(f"Comparing {len(entries)} prefixes to independent IEEE input", flush=True)
    subprocess.run(
        ["cargo", "test", "--offline", "--locked", "--", "--include-ignored", "--nocapture"],
        cwd=root, check=True, env=dict(os.environ, RUSTYIPSCANNER_PREFIXES=str(vectors)),
    )
