"""Rebuild RustyIPScanner's offline prefix database from four local public IEEE CSVs.

Usage: python assets/oui.py path/to/csv-folder YYYY-MM-DD
Only assignment numbers and organization names are used. No network access.
"""
import csv
import hashlib
import pathlib
import re
import struct
import sys
import zlib
from datetime import date

folder = pathlib.Path(__file__).parent
sources = (
    ("MA-L", 6, "oui/oui.csv"),
    ("MA-M", 7, "oui28/mam.csv"),
    ("MA-S", 9, "oui36/oui36.csv"),
    ("IAB",  9, "iab/iab.csv"),
)
# Preserve the language-independent binary schema, including the original
# German status keys interpreted by the bilingual renderer in src/registry.rs.
# Friendly names for the table. The normalized IEEE name is always retained.
aliases = {
    "AVM / FRITZ!":"AVM (?:GmbH|Audiovisuelles)|FRITZ! Technology", "HPE":"Hewlett Packard Enterprise|HPE |Hewlett-Packard Enterprise",
    "HP":"Hewlett[- ]Packard|HP Inc|HP Computing", "ASUS":"Asustek", "TP-Link":"tp[ -]?link",
    "Yealink":"(?:Xiamen )?Yealink", "MikroTik":"(?:SIA )?Mikrotik|Routerboard", "Hikvision":"Hangzhou Hikvision",
    "Dahua":"Zhejiang Dahua", "Epson":"(?:Seiko )?Epson", "Aruba":"Aruba Networks",
    "Axis":"Axis Communications","VMware":"VMware", "Intel":"Intel (?:Corporate|Corp|Mobile)", "Dell":"Dell Inc|Dell Computer|Dell EMC",
    "Raspberry Pi":"Raspberry Pi", "Lenovo":"(?:Beijing )?Lenovo", "Xiaomi":"(?:Beijing )?Xiaomi", "Zyxel":"Zyxel",
    "LG":"LG Electronics", "Canon":"Canon Inc|Canon Electronics", "Xerox":"Xerox", "Kyocera":"Kyocera",
    "Konica Minolta":"Konica Minolta", "Fujitsu":"Fujitsu", "Grandstream":"Grandstream", "Siemens":"Siemens",
    "Ubiquiti":"Ubiquiti", "D-Link":"D[- ]?link", "Lancom":"Lancom Systems", "Cisco Meraki":"Cisco Meraki","Cisco":"Cisco", "Microsoft":"Microsoft",
    "Intelbras":"Intelbras", "Apple":"Apple[ ,.]|Apple$", "Google":"Google[ ,.]|Google$", "Amazon":"Amazon[ ,.]",
    "Sophos":"Sophos", "Gigaset":"Gigaset", "Netgear":"Netgear","Samsung":"Samsung Electronics","Huawei":"Huawei (?:Device|Technologies)",
    "Realtek":"Realtek","Synology":"Synology","QNAP":"QNAP","Zebra":"Zebra Technologies","Snom":"Snom technology",
    "Brother":"Brother Industries","Eaton":"Eaton","APC":"American Power Conversion","Logitech":"Logitech",
    "Supermicro":"Super Micro Computer","Fortinet":"Fortinet","Ruckus":"Ruckus Wireless","Juniper":"Juniper Networks",
    "Devolo":"Devolo","Espressif":"Espressif","Bintec":"Bintec","Ricoh":"Ricoh","Lexmark":"Lexmark","Polycom":"Polycom",
    "Panasonic":"Panasonic", "GIGABYTE":"Giga[- ]?byte Technology","NEC":"NEC Corporation","Auerswald":"Auerswald",
    "Sonos":r"Sonos\b","NVIDIA":"NVIDIA","Sony":"Sony Corporation|Sony Interactive","LG Innotek":"LG Innotek","Buffalo":"Buffalo",
    "Texas Instruments":"Texas Instruments","ZTE":"ZTE Corporation","Nokia":"Nokia","Extreme Networks":"Extreme Networks",
    "AVer":"AVer Information","NETGEAR ProSafe":"Netgear ProSafe","Lenbrook":"Lenbrook","Bose":"Bose Corporation",
    "WatchGuard":"WatchGuard","DrayTek":"DrayTek","Proxmox":"Proxmox", "XCP-ng":"Vates SAS",
    "Fanvil":"Fanvil","Mitel":"Mitel","2N":"2N TELEKOMUNIKACE","Starface":"STARFACE GmbH",
    "Intel (Killer)":"Rivet Networks","Elgato":"Elgato","Mercusys":"Mercusys","Sharp":"Sharp Corporation",
    "Xiaomi / Redmi":"Redmi", "Belkin":"Belkin","Sagemcom":"Sagemcom","Citrix":"Citrix","Beckhoff":"Beckhoff",
    "WAGO":"WAGO","Schneider Electric":"Schneider Electric","SEH":"SEH Computertechnik","Foscam":"Shenzhen Foscam",
    "Reolink":"Reolink","Unify":"Unify GmbH","Patton":"Patton Electronics","EIZO":"EIZO",
    "AAEON":"AAEON Technology", "Elitegroup (ECS)":"Elitegroup Computer Systems", "Pegatron":"Pegatron Corporation",
    "Medion":"MEDION AG", "ASRock":r"ASRock\b", "Broadcom":r"Broadcom (?:Corp|Inc)",
    "Arista":"Arista Networks","Moxa":r"Moxa (?:Inc|Technologies)",
    "Kontron":"Kontron Europe", "Allied Telesis":"Allied Telesis",
    "Rohde & Schwarz":"Rohde & Schwarz", "Schrack":"Schrack Technik", "Acer":r"Acer (?:Inc|Computer)",
    "Private Registrierung":r"Private$", "IEEE-Adressblock":r"IEEE Registration Authority$",
}
patterns = [(k, re.compile(p, re.I)) for k, p in aliases.items()]


def read_csv(path, registry, length):
    result = {}
    count = 0
    with path.open(encoding="utf-8-sig", newline="") as stream:
        for row in csv.DictReader(stream, strict=True):
            prefix = row["Assignment"].strip().upper()
            name = " ".join(row["Organization Name"].split())
            if (row["Registry"] != registry or len(prefix) != length or
                    not re.fullmatch("[0-9A-F]+", prefix) or not name or "\0" in name):
                raise ValueError(f"{path} has an invalid entry at record {count + 1}")
            result.setdefault(int(prefix, 16), set()).add(name)
            count += 1
    if not result:
        raise ValueError(f"{path} is empty")
    return result, count


def label(names):
    if len(names) != 1:
        return " / ".join(sorted(names)) + "\tMehrdeutig"
    full, = names
    short = next((name for name, rx in patterns if rx.match(full)), full)
    return full if short == full else full + "\t" + short


def varint(value):
    out = bytearray()
    while value >= 128:
        out.append((value & 127) | 128)
        value >>= 7
    out.append(value)
    return out


def build(src, stamp):
    tables = []
    audit = ["IEEE Registration Authority", "https://standards.ieee.org/products-programs/regauth/",
             f"Snapshot {stamp.isoformat()}", ""]
    for registry, length, url in sources:
        file = src / pathlib.Path(url).name
        entries, count = read_csv(file, registry, length)
        tables.append({k: label(v) for k, v in entries.items()})
        audit += [f"{registry}  {4 * length} bits  {count} rows  {len(entries)} prefixes",
                  f"https://standards-oui.ieee.org/{url}",
                  f"SHA-256  {hashlib.sha256(file.read_bytes()).hexdigest()}", ""]
    if tables[2].keys() & tables[3].keys():
        raise ValueError("MA-S and IAB assignment collision")
    # Sort by suffix to group common company suffixes for DEFLATE.
    names = sorted({n for table in tables for n in table.values()}, key=lambda x: x[::-1])
    if len(names) > 65536:
        raise ValueError("More than 65536 names require a format change")
    ids = {n: i for i, n in enumerate(names)}
    header = struct.pack("<4s10s5I", b"LBR1", stamp.isoformat().encode(), *(len(t) for t in tables), len(names))
    keys, values = bytearray(), bytearray()
    for table in tables:
        prev = -1
        for key in sorted(table):
            keys += varint(key - prev - 1)
            values += struct.pack("<H", ids[table[key]])
            prev = key
    raw = header + keys + values + "\n".join(names).encode("utf-8")
    compressed = zlib.compress(raw, 9)
    if zlib.decompress(compressed) != raw or len(raw) > 4 * 1024 * 1024:
        raise ValueError("Invalid output length or compression")
    audit.append(f"Total  {sum(map(len, tables))} prefixes  {len(names)} name entries")
    audit.append(f"oui.bin  {len(compressed)} bytes  SHA-256  {hashlib.sha256(compressed).hexdigest()}")
    (folder / "oui.bin").write_bytes(compressed)
    (folder / "ieee.txt").write_bytes(("\n".join(audit) + "\n").encode("utf-8"))
    print("\n".join(audit))


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    build(pathlib.Path(sys.argv[1]), date.fromisoformat(sys.argv[2]))
