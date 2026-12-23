//! Safe text transfer for both spreadsheet exports and the clipboard.
use crate::i18n::messages as msg;
use crate::model::Device;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

pub fn spreadsheet_cell(text: &str) -> String {
    let mut plain: String = text
        .chars()
        .map(|c| match c {
            '\u{2028}'
            | '\u{2029}'
            | '\u{feff}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    if plain
        .trim_start()
        .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
    {
        plain.insert(0, '\'');
    }
    plain
}

pub fn clipboard_row(device: &Device) -> String {
    device.row().map(|v| spreadsheet_cell(&v)).join("\t")
}

pub fn save_csv(path: &Path, data: &str) -> io::Result<()> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        || !path
            .file_name()
            .is_some_and(|f| !f.to_string_lossy().contains(':'))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            msg::BAD_CSV_NAME,
        ));
    }
    replace(path, |file| file.write_all(data.as_bytes()))
}

/// Finish and sync the new file before replacing a previous export. Never truncate the target.
pub(crate) fn replace(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, msg::BAD_FILE))
        }
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    for _ in 0..32 {
        let n = SERIAL.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(".RustyIPScanner-{}-{n}.tmp", std::process::id()));
        let mut file = match OpenOptions::new().create_new(true).write(true).open(&temp) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let res = write(&mut file).and_then(|_| file.sync_all());
        drop(file);
        let res = res.and_then(|_| fs::rename(&temp, path));
        if res.is_err() {
            let _ = fs::remove_file(temp);
        }
        return res;
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        msg::NO_TEMP_FILE,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{State, View};

    #[test]
    fn spreadsheet_text_is_consistent_across_clipboard_and_csv() {
        for txt in ["  +7", "@cmd", "\t=2+2", "-5", "\u{200b}＝9", "\u{202e}@x"] {
            let mut d = Device::new(1, State::Cache, None, false);
            d.name = txt.into();
            let row = clipboard_row(&d);
            assert_eq!(row.split('\t').count(), 11);
            let name = row.split('\t').nth(1).unwrap();
            assert!(name.starts_with('\''));
            let mut view = View::default();
            view.devices.insert(1, d);
            assert!(view.csv().contains(&format!("\"{name}\"")));
        }
        assert_eq!(spreadsheet_cell("Büro-NAS 7"), "Büro-NAS 7");
        assert_eq!(spreadsheet_cell("PC\t1\r\n2"), "PC 1  2");
    }

    #[test]
    fn csv_write_failure_keeps_previous_file() {
        let dir = std::env::temp_dir().join(format!(
            "rustyipscanner-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("Überblick.CSV");
        save_csv(&path, "vorher").unwrap();
        assert!(replace(&path, |f| {
            f.write_all(b"partial")?;
            Err(io::Error::other("simulated write error"))
        })
        .is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "vorher");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        assert!(save_csv(&dir.join("unexpected.txt"), "stop").is_err());
        assert!(save_csv(&dir.join("other:stream.csv"), "stop").is_err());
        save_csv(&path, "nachher").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "nachher");
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&dir).unwrap();
    }
}
