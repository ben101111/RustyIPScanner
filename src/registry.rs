//! Offline MAC attribution. The embedded data is built by assets/oui.py.
//! No DNS, network, or filesystem operations are needed to identify a prefix.
use crate::{i18n::tr, model::Mac};
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use std::sync::OnceLock;

const SOURCE: &[u8] = include_bytes!("../assets/oui.bin");
const BLOCKS: [(&str, u32); 4] = [("MA-L", 24), ("MA-M", 28), ("MA-S", 36), ("IAB", 36)];
const MAX_BYTES: usize = 4 * 1024 * 1024;
static STORE: OnceLock<Option<Registry>> = OnceLock::new();

struct Registry {
    date: String,
    iso_date: String,
    // Prefix in the upper bits, 16-bit index into the shared name pool below.
    tables: [Vec<u64>; 4],
    names: String,
    offsets: Vec<u32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Identity<'a> {
    pub label: &'a str,
    pub original: &'a str,
    block: Option<usize>,
}
impl<'a> Identity<'a> {
    // The compressed snapshot stores canonical short labels. Translate only
    // generated status labels. Registered organization names remain intact.
    pub fn english_label(self) -> &'a str {
        match (self.block, self.label) {
            (None, "Lokal vergeben") => "Locally assigned",
            (None, "Datenfehler") => "Data error",
            (None, "Unbekannt") => "Unknown",
            (Some(_), "Mehrdeutig") => "Multiple matches",
            (Some(_), "Private Registrierung") => "Private registration",
            (Some(_), "IEEE-Adressblock") => "IEEE address block",
            _ => self.label,
        }
    }
    fn status(label: &'static str) -> Self {
        Self {
            label,
            original: "",
            block: None,
        }
    }
}
fn number(input: &mut &[u8]) -> Option<usize> {
    let (b, tail) = input.split_at_checked(4)?;
    *input = tail;
    Some(u32::from_le_bytes(b.try_into().ok()?) as usize)
}
// Prefixes are strictly increasing in each block. Only the unused gap is stored.
fn gap(input: &mut &[u8]) -> Option<u64> {
    let mut result = 0;
    for shift in (0..36).step_by(7) {
        let (&first, rest) = input.split_first()?;
        *input = rest;
        result |= ((first & 127) as u64) << shift;
        if first < 128 {
            return Some(result);
        }
    }
    None
}
impl Registry {
    fn decode(source: &[u8]) -> Option<Self> {
        let bytes = decompress_to_vec_zlib_with_limit(source, MAX_BYTES).ok()?;
        let (stamp, mut input) = bytes.strip_prefix(b"LBR1")?.split_at_checked(10)?;
        let stamp = std::str::from_utf8(stamp).ok()?;
        if !stamp.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        }) {
            return None;
        }
        let date = format!("{}.{}.{}", &stamp[8..], &stamp[5..7], &stamp[..4]);
        let mut counts = [0usize; 4];
        for count in &mut counts {
            *count = number(&mut input)?;
            if *count == 0 || *count > 200000 {
                return None;
            }
        }
        let name_count = number(&mut input)?;
        if !(1..=65536).contains(&name_count) {
            return None;
        }
        let mut tables: [Vec<u64>; 4] = std::array::from_fn(|i| Vec::with_capacity(counts[i]));
        for (i, table) in tables.iter_mut().enumerate() {
            let mut next = 0u64;
            for _ in 0..counts[i] {
                let key = next + gap(&mut input)?;
                if key >= 1 << BLOCKS[i].1 {
                    return None;
                }
                table.push(key << 16);
                next = key + 1;
            }
        }
        for item in tables.iter_mut().flatten() {
            let (id, rest) = input.split_at_checked(2)?;
            input = rest;
            let name = u16::from_le_bytes(id.try_into().ok()?);
            if name as usize >= name_count {
                return None;
            }
            *item |= name as u64;
        }
        let names = std::str::from_utf8(input).ok()?.to_string();
        let mut offsets = Vec::with_capacity(name_count + 1);
        offsets.push(0);
        let mut pos = 0;
        for text in names.split('\n') {
            if text.is_empty()
                || text.starts_with('\t')
                || text.ends_with('\t')
                || offsets.len() > name_count
            {
                return None;
            }
            pos += text.len() as u32 + 1;
            offsets.push(pos);
        }
        if offsets.len() != name_count + 1 {
            return None;
        }
        Some(Self {
            date,
            iso_date: stamp.to_owned(),
            tables,
            names,
            offsets,
        })
    }
    fn find(&self, mac: Mac) -> Option<Identity<'_>> {
        let [a, b, c, d, e, f] = mac;
        let address = u64::from_be_bytes([0, 0, a, b, c, d, e, f]);
        // Never allow an IEEE umbrella /24 to shadow a more specific assignment.
        for i in [2, 3, 1, 0] {
            let key = address >> (48 - BLOCKS[i].1);
            let table = &self.tables[i];
            if let Ok(pos) = table.binary_search_by_key(&key, |row| row >> 16) {
                let n = table[pos] as u16 as usize;
                let entry = &self.names[self.offsets[n] as usize..self.offsets[n + 1] as usize - 1];
                let (original, label) = entry.split_once('\t').unwrap_or((entry, entry));
                return Some(Identity {
                    label,
                    original,
                    block: Some(i),
                });
            }
        }
        None
    }
}
fn db() -> Option<&'static Registry> {
    STORE.get_or_init(|| Registry::decode(SOURCE)).as_ref()
}
pub fn identify(m: Option<Mac>) -> Identity<'static> {
    let Some(mac) = m else {
        return Identity::status("");
    };
    if mac == [0; 6] || mac[0] & 1 != 0 {
        return Identity::status("");
    }
    if mac[0] & 2 != 0 {
        return Identity::status("Lokal vergeben");
    }
    let Some(registry) = db() else {
        return Identity::status("Datenfehler");
    };
    registry
        .find(mac)
        .unwrap_or_else(|| Identity::status("Unbekannt"))
}
pub fn vendor(m: Option<Mac>) -> &'static str {
    let id = identify(m);
    tr(id.label, id.english_label())
}

pub fn details(m: Option<Mac>) -> String {
    let Some(mac) = m else {
        return tr("Keine MAC-Adresse verfügbar.", "No MAC address available.").into();
    };
    let id = identify(m);
    let Some(index) = id.block else {
        return match id.label {
            "Lokal vergeben" => tr("Lokal vergebene oder zufällige Adresse.\nEine Herstellerzuordnung ist hier unzuverlässig.",
                "Locally assigned or randomised address.\nThe vendor cannot be identified reliably."),
            "Unbekannt" => tr("Kein passendes Präfix in den eingebetteten IEEE-Listen.",
                "No matching prefix in the built-in IEEE registries."),
            "Datenfehler" => tr("Die integrierte MAC-Datenbank konnte nicht geladen werden.",
                "The built-in MAC database could not be loaded."),
            _ => tr("Keine gültige Einzeladresse.", "Invalid unicast address."),
        }.to_string();
    };
    let (name, bits) = BLOCKS[index];
    let mut start = mac;
    for bit in bits..48 {
        start[bit as usize / 8] &= !(128 >> (bit % 8))
    }
    let prefix = crate::model::mac(Some(start));
    let date = db().map_or("", |r| tr(&r.date, &r.iso_date));
    let explanation = match id.label {
        "Mehrdeutig" => crate::tf!(
            "Mehrere Einträge für dieses Präfix\n{}",
            "Multiple entries for this prefix\n{}",
            id.original
        ),
        "Private Registrierung" => tr(
            "Der Inhaber ist im IEEE-Verzeichnis nicht veröffentlicht.",
            "The IEEE registry does not disclose the owner.",
        )
        .to_string(),
        "IEEE-Adressblock" => tr(
            "Für diesen IEEE-Block ist kein genauerer Inhaber bekannt.",
            "No more specific owner is known for this IEEE block.",
        )
        .to_string(),
        _ => crate::tf!(
            "Registriert für\n{}\n\nDer Eintrag kann zum Netzwerkadapter gehören.",
            "Registered to\n{}\n\nThe entry may identify the network adapter vendor.",
            id.original
        ),
    };
    crate::tf!(
        "IEEE {name}   ·   {prefix}/{bits}   ·   Stand {date}\n{explanation}",
        "IEEE {name}   ·   {prefix}/{bits}   ·   As of {date}\n{explanation}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Device, State, View};

    fn test_mac(hex: &str) -> Mac {
        let bytes = u64::from_str_radix(hex, 16).unwrap().to_be_bytes();
        bytes[2..].try_into().unwrap()
    }

    #[test]
    fn coverage_and_unique_sorted_keys() {
        let r = db().unwrap();
        let audit = include_str!("../assets/ieee.txt");
        let stamp = audit
            .lines()
            .find_map(|s| s.strip_prefix("Snapshot "))
            .unwrap();
        assert_eq!(r.date, stamp.split('-').rev().collect::<Vec<_>>().join("."));
        for (i, (reg, _)) in BLOCKS.iter().enumerate() {
            let line = audit.lines().find(|line| line.starts_with(reg)).unwrap();
            assert!(line.ends_with(&format!("  {} prefixes", r.tables[i].len())));
        }
        for table in &r.tables {
            assert!(table.windows(2).all(|pair| pair[0] >> 16 < pair[1] >> 16));
            for entry in table {
                let idx = *entry as u16 as usize;
                assert!(r.offsets[idx + 1] > r.offsets[idx] + 1)
            }
        }
        let masked = std::collections::BTreeSet::from_iter(r.tables[2].iter().map(|x| x >> 16));
        assert!(r.tables[3].iter().all(|x| !masked.contains(&(x >> 16))));
    }
    #[test]
    fn short_names_and_registered_names() {
        for (hex, label, owner) in [
            ("000732000001", "AAEON", "AAEON Technology Inc."),
            (
                "1C697AFFFFFF",
                "Elitegroup (ECS)",
                "EliteGroup Computer Systems Co., LTD",
            ),
            ("48210B0000AA", "Pegatron", "PEGATRON CORPORATION"),
            ("C006C3000001", "TP-Link", "TP-Link Systems Inc"),
            ("BC05430000FF", "AVM / FRITZ!", "AVM GmbH"),
        ] {
            let m = Some(test_mac(hex));
            let hit = identify(m);
            assert_eq!(hit.label, label);
            assert_eq!(hit.original, owner);
            assert_eq!(hit.block, Some(0));
            assert!(details(m).contains(owner));
        }
    }
    #[test]
    fn prefer_the_longest_matching_prefix() {
        for (hex, index, name, mask) in [
            (
                "0055DA300000",
                1,
                "Novexx Solutions GmbH",
                "00:55:DA:30:00:00/28",
            ),
            (
                "0055DA3FFFFF",
                1,
                "Novexx Solutions GmbH",
                "00:55:DA:30:00:00/28",
            ),
            (
                "0055DA400000",
                1,
                "Datapath Limited",
                "00:55:DA:40:00:00/28",
            ),
            (
                "001BC5030FFF",
                2,
                "OctoGate IT Security Systems GmbH",
                "00:1B:C5:03:00:00/36",
            ),
            (
                "001BC5025ABC",
                2,
                "andersen lighting GmbH",
                "00:1B:C5:02:50:00/36",
            ),
            (
                "0050C2011FFF",
                3,
                "Bihl + Wiedemann GmbH",
                "00:50:C2:01:10:00/36",
            ),
            ("0050C2018000", 3, "CAD-UL GmbH", "00:50:C2:01:80:00/36"),
        ] {
            let m = Some(test_mac(hex));
            let hit = identify(m);
            assert_eq!(hit.block, Some(index));
            assert_eq!(hit.original, name);
            let d = details(m);
            assert!(d.contains(mask) && d.contains(BLOCKS[index].0), "{d}");
        }
    }
    #[test]
    fn no_invented_vendor_for_private_ambiguous_or_invalid_addresses() {
        for hex in [
            "063344000011",
            "960ABC000011",
            "1E3500000011",
            "02C08C000011",
            "AA0000000011",
        ] {
            let id = identify(Some(test_mac(hex)));
            assert_eq!(id.label, "Lokal vergeben");
            assert!(id.original.is_empty() && id.block.is_none());
        }
        for m in [
            None,
            Some([0; 6]),
            Some([255; 6]),
            Some([1, 0, 94, 0, 0, 1]),
        ] {
            assert_eq!(vendor(m), "");
        }
        assert_eq!(vendor(Some(test_mac("FCAAAA000001"))), "Unbekannt");
        assert_eq!(
            vendor(Some(test_mac("0055DAF00000"))),
            "Private Registrierung"
        );
        let d = details(Some(test_mac("080030000011")));
        for owner in [
            "CERN",
            "NETWORK RESEARCH CORPORATION",
            "ROYAL MELBOURNE INST OF TECH",
        ] {
            assert!(d.contains(owner));
        }
        assert_eq!(vendor(Some(test_mac("0001C8000011"))), "Mehrdeutig");
    }
    #[test]
    fn unicode_labels_are_searchable() {
        let d = Device::new(1, State::Cache, Some(test_mac("646266512345")), false);
        assert!(d.matches("bühler"));
        assert_eq!(vendor(d.mac), "Bühler AG");
        assert!(details(Some(test_mac("8C1F64627001"))).contains("ibg Prüfcomputer GmbH"));
    }
    #[test]
    fn registry_search_and_csv() {
        let d = Device::new(1, State::Cache, Some(test_mac("1C697A010203")), false);
        for term in [
            "elitegroup",
            "ecs",
            "computer systems",
            "1c-69-7a",
            "1c69.7a01.0203",
        ] {
            assert!(d.matches(term), "{term}");
        }
        let mut v = View::default();
        v.devices.insert(1, d);
        v.devices.insert(
            2,
            Device::new(2, State::Cache, Some(test_mac("000604010203")), false),
        );
        v.devices.insert(
            3,
            Device::new(3, State::Arp, Some(test_mac("0055DA312345")), false),
        );
        let csv = v.csv();
        assert!(csv.contains("\"Elitegroup (ECS)\""));
        assert!(csv.contains("\"'@Track Communications, Inc.\""));
        assert!(csv.contains("Novexx Solutions GmbH"));
        v.query = "computer systems".into();
        assert_eq!(v.visible(), [1]);
    }
    #[test]
    fn damaged_data_is_rejected() {
        assert!(Registry::decode(&[]).is_none());
        assert!(Registry::decode(&SOURCE[..SOURCE.len() / 2]).is_none());
        let mut copy = SOURCE.to_vec();
        let n = copy.len();
        copy[n - 1] ^= 1;
        assert!(Registry::decode(&copy).is_none());
    }
    // Called with vectors generated from the snapshot or the original public CSVs.
    #[test]
    #[ignore = "requires a fixture from tests/verify_snapshot.py or tests/verify_ieee.py"]
    fn source_comparison() {
        use std::collections::HashMap;
        let fixture =
            std::fs::read_to_string(std::env::var("RUSTYIPSCANNER_PREFIXES").unwrap()).unwrap();
        let mut keys = HashMap::new();
        let r = db().unwrap();
        for row in fixture.lines() {
            let mut fields = row.splitn(3, '\t');
            let reg = fields.next().unwrap();
            let key = fields.next().unwrap();
            let full = fields.next().unwrap();
            let i = BLOCKS.iter().position(|&(name, _)| name == reg).unwrap();
            assert_eq!(key.len() * 4, BLOCKS[i].1 as usize);
            assert!(keys.insert(key, (i, full)).is_none());
        }
        let mut boundary_count = 0;
        for (i, t) in r.tables.iter().enumerate() {
            let digits = BLOCKS[i].1 as usize / 4;
            for &entry in t {
                let key = format!("{:0digits$X}", entry >> 16);
                let idx = entry as u16 as usize;
                let data = &r.names[r.offsets[idx] as usize..r.offsets[idx + 1] as usize - 1];
                let original = data.split('\t').next().unwrap();
                assert_eq!(keys.get(key.as_str()), Some(&(i, original)), "{key}");
                for fill in ["000000000000", "FFFFFFFFFFFF"] {
                    let hex = format!("{key}{}", &fill[digits..]);
                    let m = test_mac(&hex);
                    let &(block, owner) =
                        [9, 7, 6].iter().find_map(|&n| keys.get(&hex[..n])).unwrap();
                    let hit = r.find(m).unwrap();
                    assert_eq!((hit.block, hit.original), (Some(block), owner), "{hex}");
                    if m[0] & 3 == 0 && m != [0; 6] {
                        assert_eq!(identify(Some(m)).original, owner)
                    } else {
                        assert!(identify(Some(m)).original.is_empty())
                    }
                    boundary_count += 1;
                }
            }
        }
        assert_eq!(keys.len() * 2, boundary_count);
        println!(
            "{} IEEE prefixes, {} boundary cases verified",
            keys.len(),
            boundary_count
        );
    }
}
