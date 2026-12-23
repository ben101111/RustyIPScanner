//! Only the UI thread chooses and renders a language. Worker events are
//! translated on display so that existing results survive a language change.
use std::{
    cell::Cell,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub mod messages;

#[derive(Clone, Copy)]
struct Language {
    automatic: bool,
    english: bool,
}
thread_local! {
    static LANGUAGE: Cell<Language> = const { Cell::new(Language { automatic: true, english: false }) };
}

pub fn is_english() -> bool {
    LANGUAGE.get().english
}
pub fn is_automatic() -> bool {
    LANGUAGE.get().automatic
}

pub fn tr<'a>(de: &'a str, en: &'a str) -> &'a str {
    if is_english() {
        en
    } else {
        de
    }
}

// Both variants are checked by format! at compile time. Only one is formatted.
#[macro_export]
macro_rules! tf {
    ($de:literal, $en:literal $(, $($args:tt)*)?) => {
        if $crate::i18n::is_english() {
            format!($en $(, $($args)*)?)
        } else {
            format!($de $(, $($args)*)?)
        }
    };
}

fn apply(preference: Option<bool>, lang_id: u16) {
    // Primary LANGID is the low ten bits. German includes de-AT, de-CH etc.
    LANGUAGE.set(Language {
        automatic: preference.is_none(),
        english: preference.unwrap_or(lang_id & 0x03ff != 0x07),
    });
}

#[cfg(test)]
pub fn set_english(english: bool) {
    apply(Some(english), 0);
}

fn settings_path() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    dir.is_absolute()
        .then(|| dir.join("RustyIPScanner").join("language.txt"))
}

fn read_choice(file: &Path) -> Option<bool> {
    let meta = fs::symlink_metadata(file).ok()?;
    if !meta.is_file() || meta.len() != 2 {
        return None;
    }
    let mut tag = [0; 2];
    io::Read::read_exact(&mut fs::File::open(file).ok()?, &mut tag).ok()?;
    match &tag {
        b"en" => Some(true),
        b"de" => Some(false),
        _ => None,
    }
}

fn save_choice(file: &Path, preference: Option<bool>) -> io::Result<()> {
    if let Some(english) = preference {
        fs::create_dir_all(file.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        let tag = if english { b"en" } else { b"de" };
        crate::export::replace(file, |f| f.write_all(tag))
    } else {
        match fs::remove_file(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

#[cfg(windows)]
pub fn initialize() {
    let preference = settings_path().as_deref().and_then(read_choice);
    apply(preference, unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultUILanguage()
    });
}

/// Apply immediately. If persistence fails, the UI can report a session-only choice.
#[cfg(windows)]
pub fn choose(preference: Option<bool>) -> bool {
    apply(preference, unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultUILanguage()
    });
    settings_path().map_or_else(
        || preference.is_none(),
        |p| save_choice(&p, preference).is_ok(),
    )
}

/// Only for program messages. Device names, paths, and vendor names are data.
pub fn message(text: &str) -> String {
    if is_english() {
        messages::english(text)
    } else {
        text
    }
    .to_owned()
}

/// Store numbers rather than a formatted sentence so the UI can change
/// languages even while a persistent diagnostic is being displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    Status(&'static str),
    Incomplete(usize),
    Adapter(u32),
}

impl Warning {
    pub fn text(self) -> String {
        match self {
            Self::Status(key) => message(key),
            Self::Incomplete(1) => tr(
                "Eine Adresse nicht prüfbar. Ergebnis unvollständig.",
                "One address could not be checked. Results are incomplete.",
            )
            .into(),
            Self::Incomplete(n) => crate::tf!(
                "{n} Adressen nicht prüfbar. Ergebnis unvollständig.",
                "{n} addresses could not be checked. Results are incomplete."
            ),
            Self::Adapter(code) => crate::tf!(
                "Netzwerkadapter nicht lesbar (Windows-Fehler {code}).",
                "Unable to read network adapters (Windows error {code})."
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_follows_display_language_and_manual_selection_takes_precedence() {
        for id in [0x0407, 0x0807, 0x0c07, 0x1007, 0x1407] {
            apply(None, id);
            assert!(is_automatic());
            assert!(!is_english());
            apply(Some(true), id);
            assert!(is_english() && !is_automatic());
        }
        for id in [0x0409, 0x0809, 0x040c, 0x0411, 0] {
            apply(None, id);
            assert!(is_automatic() && is_english());
            apply(Some(false), id);
            assert!(!is_automatic() && !is_english());
        }
    }

    #[test]
    fn preference_roundtrip_reset_invalid_and_failed_writes() {
        let dir = std::env::temp_dir().join(format!(
            "rusty-language-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("Übersetzung").join("language.txt");
        assert_eq!(read_choice(&path), None);
        save_choice(&path, None).unwrap();
        assert!(!dir.exists());
        for selected in [true, false, true] {
            save_choice(&path, Some(selected)).unwrap();
            assert_eq!(read_choice(&path), Some(selected));
            assert_eq!(fs::metadata(&path).unwrap().len(), 2);
        }
        for invalid in [b"".as_slice(), b"no", b"english", b"\xff\xff"] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(read_choice(&path), None);
        }
        save_choice(&path, None).unwrap();
        assert!(!path.exists());
        fs::create_dir(&path).unwrap();
        assert!(save_choice(&path, Some(true)).is_err());
        assert_eq!(read_choice(&path), None);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn queued_status_text_and_errors_follow_live_switch() {
        let saved = messages::NETWORK_CHANGED;
        let warning = Warning::Incomplete(1);
        let adapter = Warning::Adapter(1168);
        set_english(true);
        assert!(message(saved).starts_with("Network"));
        assert!(warning.text().starts_with("One address "));
        assert!(Warning::Incomplete(12).text().starts_with("12 addresses "));
        assert!(adapter.text().ends_with("(Windows error 1168)."));
        assert_eq!(message("I/O error 10"), "I/O error 10");
        set_english(false);
        assert_eq!(
            adapter.text(),
            "Netzwerkadapter nicht lesbar (Windows-Fehler 1168)."
        );
        assert_eq!(message(saved), saved);
        assert!(warning.text().starts_with("Eine Adresse "));
    }
}
