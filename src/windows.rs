use crate::services::*;
use crate::{
    app::App,
    engine::Network,
    i18n::{self, tr},
    model::*,
    net,
    paint::{self, px},
    tf,
    ui::*,
};
use std::{
    cell::RefCell,
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
    UI::Shell::ShellExecuteW,
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{
            Gdi::*,
            GdiPlus::{GdiplusShutdown, GdiplusStartup, GdiplusStartupInput},
        },
        Networking::WinSock::{WSAStartup, WSADATA},
        System::{
            DataExchange::*,
            LibraryLoader::{
                GetModuleHandleW, SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32,
            },
            Memory::*,
            SystemInformation::GetLocalTime,
        },
        UI::{
            Controls::{Dialogs::*, *},
            HiDpi::*,
            Input::KeyboardAndMouse::*,
            WindowsAndMessaging::*,
        },
    },
};
thread_local! {static STATE: RefCell<App>=RefCell::new(App::new(net::resolve));}
// All UI data stays on this thread. Release the borrow before dispatching any Win32 calls
// that might issue synchronous notifications or run a nested message loop.
fn app<T>(f: impl FnOnce(&mut App) -> T) -> T {
    STATE.with(|a| f(&mut a.borrow_mut()))
}
const EDIT: i32 = 300;
const TITLE: &str = concat!("RustyIPScanner  ·  ", env!("CARGO_PKG_VERSION"));
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn message(h: HWND, s: &str) {
    MessageBoxW(
        h,
        wide(s).as_ptr(),
        wide(TITLE).as_ptr(),
        MB_OK | MB_ICONINFORMATION,
    );
}
unsafe fn redraw(h: HWND) {
    InvalidateRect(h, null(), 0);
}
unsafe fn clipboard(h: HWND, s: &str) -> bool {
    if s.is_empty() || OpenClipboard(h) == 0 {
        return false;
    }
    let buf = wide(s);
    let block = GlobalAlloc(GMEM_MOVEABLE, buf.len() * 2);
    let mut ok = false;
    if !block.is_null() {
        let p = GlobalLock(block);
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(buf.as_ptr(), p.cast(), buf.len());
            GlobalUnlock(block);
            ok = EmptyClipboard() != 0 && !SetClipboardData(13, block).is_null();
        }
        if !ok {
            GlobalFree(block);
        }
    }
    CloseClipboard();
    ok
}
unsafe fn copy(h: HWND, s: &str) {
    let ok = clipboard(h, s);
    app(|a| {
        a.note(if ok {
            tr("In die Zwischenablage kopiert.", "Copied to clipboard.")
        } else {
            tr(
                "Kopieren fehlgeschlagen.",
                "Could not copy to the clipboard.",
            )
        })
    });
    redraw(h)
}
unsafe fn export(h: HWND) {
    let Some(data) = app(|a| a.csv_data()) else {
        return;
    };
    let mut dt = SYSTEMTIME::default();
    GetLocalTime(&mut dt);
    let default = wide(&format!(
        "RustyIPScanner-{:04}-{:02}-{:02}-{:02}{:02}.csv",
        dt.wYear, dt.wMonth, dt.wDay, dt.wHour, dt.wMinute
    ));
    let mut name = vec![0u16; 32768];
    name[..default.len()].copy_from_slice(&default);
    let filter = wide(tr(
        "CSV-Datei (*.csv)\0*.csv\0",
        "CSV file (*.csv)\0*.csv\0",
    ));
    let title = wide(tr("Aktuelle Ansicht speichern", "Save current view"));
    let mut o = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: name.len() as _,
        lpstrTitle: title.as_ptr(),
        lpstrDefExt: w!("csv"),
        Flags: OFN_OVERWRITEPROMPT
            | OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | OFN_HIDEREADONLY,
        ..Default::default()
    };
    if GetSaveFileNameW(&mut o) != 0 {
        let n = name.iter().position(|&n| n == 0).unwrap_or(name.len());
        let path = PathBuf::from(OsString::from_wide(&name[..n]));
        match crate::export::save_csv(&path, &data) {
            Ok(()) => app(|a| a.note(tr("CSV-Datei gespeichert.", "CSV file saved."))),
            Err(err) => {
                let reason = i18n::message(&err.to_string());
                message(
                    h,
                    &tf!(
                        "Speichern fehlgeschlagen.\n{reason}",
                        "Could not save the file.\n{reason}"
                    ),
                )
            }
        }
    } else if CommDlgExtendedError() != 0 {
        message(
            h,
            tr(
                "Der Speicherdialog konnte nicht geöffnet werden.",
                "Could not open the Save dialog.",
            ),
        )
    }
}
unsafe fn menu_item(m: HMENU, id: usize, text: &str, checked: bool, enabled: bool) {
    let flags =
        MF_STRING | if checked { MF_CHECKED } else { 0 } | if enabled { 0 } else { MF_GRAYED };
    AppendMenuW(m, flags, id, wide(&text.replace('&', "&&")).as_ptr());
}
unsafe fn divider(m: HMENU) {
    AppendMenuW(m, MF_SEPARATOR, 0, null());
}
unsafe fn popup(h: HWND, m: HMENU, corner: Option<(i32, i32)>) -> usize {
    let mut pos = POINT::default();
    if let Some((x, y)) = corner {
        let s = app(|a| a.scale);
        pos.x = px(x, s);
        pos.y = px(y, s);
        ClientToScreen(h, &mut pos);
    } else {
        GetCursorPos(&mut pos);
    }
    let cmd = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pos.x,
        pos.y,
        0,
        h,
        null(),
    );
    DestroyMenu(m);
    cmd as usize
}
unsafe fn set_adapter(h: HWND, ad: Option<Adapter>) {
    let mut list = Vec::new();
    if let Some(a) = &ad {
        list.push(net::local(a));
        if let Ok(rows) = net::Windows.neighbors(a) {
            list.extend(rows)
        }
    }
    app(|a| a.choose(ad, list));
    if !h.is_null() {
        SetWindowTextW(GetDlgItem(h, EDIT), w!(""));
        redraw(h)
    }
}
unsafe fn refresh(h: HWND, ask: bool) {
    if app(|a| a.ui.busy()) {
        return;
    }
    let candidates = match net::adapters() {
        Ok(all) => all,
        Err(code) => {
            set_adapter(h, None);
            app(|a| a.ui.warning = Some(i18n::Warning::Adapter(code)));
            return;
        }
    };
    let current = app(|a| a.ui.adapter.clone());
    if !ask || candidates.is_empty() {
        let old = candidates
            .iter()
            .find(|x| current.as_ref().is_some_and(|c| c.same_lan(x)));
        set_adapter(h, old.or_else(|| candidates.first()).cloned());
        return;
    }
    let menu = CreatePopupMenu();
    for (k, a) in candidates.iter().enumerate() {
        let checked = current.as_ref().is_some_and(|c| c.same_lan(a));
        let entry = format!(
            "{}   ·   {}/{}     {}",
            a.name,
            ip(a.addr),
            a.prefix,
            if a.gateway.is_some() { "Gateway" } else { "" }
        );
        menu_item(menu, k + 1, &entry, checked, true);
    }
    divider(menu);
    menu_item(
        menu,
        candidates.len() + 1,
        tr("Adapter neu laden", "Reload adapters"),
        false,
        true,
    );
    let chosen = popup(h, menu, Some((app(|a| a.layout().adapter().0), 54)));
    if chosen == 0 {
        return;
    }
    if chosen > candidates.len() {
        refresh(h, false)
    } else {
        set_adapter(h, Some(candidates[chosen - 1].clone()))
    }
}
unsafe fn set_search_hint(edit: HWND) {
    if edit.is_null() {
        return;
    }
    let hint = wide(tr("IP, Name, MAC, Port", "IP, name, MAC, port"));
    SendMessageW(edit, EM_SETCUEBANNER, 1, hint.as_ptr() as isize);
    InvalidateRect(edit, null(), 1);
}
unsafe fn language(h: HWND) {
    let auto = i18n::is_automatic();
    let en = i18n::is_english();
    let m = CreatePopupMenu();
    menu_item(
        m,
        1,
        tr("Automatisch (Windows)", "Automatic (Windows)"),
        auto,
        true,
    );
    divider(m);
    menu_item(m, 2, "Deutsch", !auto && !en, true);
    menu_item(m, 3, "English", !auto && en, true);
    let r = app(|a| a.layout().language());
    let pref = match popup(h, m, Some((r.0, r.1 + r.3 + 2))) {
        1 => None,
        2 => Some(false),
        3 => Some(true),
        _ => return,
    };
    app(|a| a.switch_language(|| i18n::choose(pref)));
    set_search_hint(GetDlgItem(h, EDIT));
    resize(h, false);
    sync(h);
}
unsafe fn options(h: HWND) {
    let (busy, thorough, dns, width) = app(|a| (a.ui.busy(), a.ui.thorough, a.ui.dns, a.width));
    let m = CreatePopupMenu();
    menu_item(
        m,
        1,
        tr("Schnell    ·    240 ms", "Fast    ·    240 ms"),
        !thorough,
        !busy,
    );
    menu_item(
        m,
        2,
        tr("Gründlich    ·    900 ms", "Thorough    ·    900 ms"),
        thorough,
        !busy,
    );
    divider(m);
    menu_item(
        m,
        3,
        tr(
            "Gerätenamen über Windows auflösen",
            "Resolve device names using Windows",
        ),
        dns,
        !busy,
    );
    divider(m);
    menu_item(
        m,
        4,
        tr("Adapter aktualisieren", "Refresh adapters"),
        false,
        !busy,
    );
    divider(m);
    menu_item(
        m,
        5,
        tr("Sprache / Language …", "Language / Sprache …"),
        false,
        true,
    );
    let selected = popup(h, m, Some((width - 325, 54)));
    match selected {
        1 | 2 => app(|a| {
            a.ui.thorough = selected == 2;
            a.note(tr(
                "Zeitlimit für den nächsten Scan geändert.",
                "Timeout updated for the next scan.",
            ))
        }),
        3 => app(|a| {
            a.ui.dns = !a.ui.dns;
            if !a.ui.dns {
                a.clear_names()
            }
            a.note(if a.ui.dns {
                tr(
                    "Namensauflösung beim nächsten Scan aktiv.",
                    "Device names will be resolved on the next scan.",
                )
            } else {
                tr("Namensauflösung deaktiviert.", "Name resolution disabled.")
            })
        }),
        4 => refresh(h, false),
        5 => language(h),
        _ => {}
    }
}
unsafe fn sync(h: HWND) {
    let edit = GetDlgItem(h, EDIT);
    let hidden = app(|a| a.ui.detail.is_some());
    if !edit.is_null() && (IsWindowVisible(edit) != 0) == hidden {
        ShowWindow(edit, if hidden { SW_HIDE } else { SW_SHOWNA });
    }
    redraw(h);
}
unsafe fn profiles(h: HWND, single: Option<Ip>) {
    if app(|a| a.ui.busy()) {
        return;
    }
    let m = CreatePopupMenu();
    let (w, current) = app(|a| {
        (
            a.width,
            single
                .and_then(|i| a.ui.view.devices.get(&i).map(|d| d.report.profile))
                .unwrap_or(a.ui.profile),
        )
    });
    menu_item(
        m,
        0,
        if single.is_some() {
            tr("Nur diese IP prüfen", "Check only this IP address")
        } else {
            tr(
                "Automatisch nach der Gerätesuche",
                "Run automatically after device discovery",
            )
        },
        false,
        false,
    );
    divider(m);
    for (n, p) in Profile::SET.iter().enumerate() {
        if p != &Profile::Off || single.is_none() {
            menu_item(m, n + 1, &p.description(), *p == current, true);
        }
    }
    let pos = if single.is_some() {
        (w - 475, 215)
    } else {
        (app(|a| a.layout().profile().0), 52)
    };
    let id = popup(h, m, Some(pos));
    if let Some(&p) = id.checked_sub(1).and_then(|n| Profile::SET.get(n)) {
        if let Some(i) = single {
            app(|a| a.begin_services(Task::Single(i), p, false))
        } else {
            app(|a| {
                a.ui.profile = p;
                a.note(&tf!(
                    "Nächster Scan   ·   Portprofil {}",
                    "Next scan   ·   Port profile {}",
                    p.name()
                ))
            })
        }
    }
    sync(h)
}
unsafe fn inspect(h: HWND, i: Ip) {
    app(|a| {
        a.select(i);
        a.ui.note.clear();
        a.ui.detail = Some(Detail::profile(i));
        a.web_after = None;
    });
    sync(h)
}
unsafe fn inventory(h: HWND, i: Ip) {
    let Some(adapter) = app(|a| {
        if a.ui.busy() || !a.ready_target(i) {
            return None;
        }
        a.ui.adapter.clone()
    }) else {
        app(|a| {
            a.note(tr(
                "Nur für aktuelle Geräte nach Abschluss der Prüfung verfügbar.",
                "Select an active device after the check finishes.",
            ))
        });
        redraw(h);
        return;
    };
    if adapter.addr != i {
        let question=tf!(
            "Windows-Portliste von {} lesen?\n\nRustyIPScanner startet dafür die lokale Windows PowerShell. DNS, WinRM und Kerberos verwenden dein angemeldetes Windows-Konto. Die Abfrage liest IP-Adressen, TCP-Listener, UDP-Bindungen und Prozess-IDs.\n\nNur für von dir verwaltete Computer bestätigen.",
            "Read the Windows port list from {}?\n\nRustyIPScanner will start Windows PowerShell on this PC and use DNS, WinRM and Kerberos with your signed-in Windows account. The query reads IP addresses, TCP listeners, UDP bindings and process IDs.\n\nOnly confirm for a computer you manage.",
            ip(i)
        );
        if MessageBoxW(
            h,
            wide(&question).as_ptr(),
            wide(tr(
                "RustyIPScanner  ·  Windows-Fernabfrage",
                "RustyIPScanner  ·  Remote Windows query",
            ))
            .as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
        ) != IDYES
        {
            return;
        }
        if !app(|a| {
            a.ui.adapter
                .as_ref()
                .is_some_and(|now| now.same_lan(&adapter))
                && !a.ui.busy()
                && a.ready_target(i)
        }) {
            message(
                h,
                tr(
                    "Die Auswahl hat sich geändert. Bitte erneut prüfen.",
                    "The selection changed. Please check again.",
                ),
            );
            return;
        }
    }
    app(|a| {
        a.select(i);
        a.begin_services(Task::Listeners(i), Profile::Off, false)
    });
    sync(h)
}
unsafe fn open_link(h: HWND, i: Ip, port: Option<u16>) {
    let Some((ad, url)) = app(|a| {
        if !a.ready_target(i) {
            return None;
        }
        Some((
            a.ui.adapter.clone()?,
            a.ui.view.devices.get(&i)?.report.url(i, port)?,
        ))
    }) else {
        return;
    };
    if !net::Windows.online(&ad) || !net::adjacent(&ad, i) {
        message(
            h,
            tr(
                "Der Netzwerkadapter hat sich geändert. Bitte neu scannen.",
                "The network adapter changed. Please run a new scan.",
            ),
        );
        return;
    }
    let result = ShellExecuteW(
        h,
        w!("open"),
        wide(&url).as_ptr(),
        null(),
        null(),
        SW_SHOWNORMAL,
    );
    if result as isize <= 32 {
        message(
            h,
            &tf!(
                "Der Standardbrowser konnte {url} nicht öffnen.",
                "Your default browser could not open {url}."
            ),
        )
    }
}
unsafe fn activate(h: HWND, i: Ip) {
    let Some(d) = app(|a| a.ui.view.devices.get(&i).cloned()) else {
        return;
    };
    if !app(|a| a.ready_target(i)) {
        inspect(h, i);
        return;
    }
    if d.report.pending()
        && d.report
            .results
            .iter()
            .any(|&(p, c)| matches!(p, 80 | 443) && c == Check::Pending)
    {
        app(|a| {
            a.web_after = Some(i);
            a.note(tr(
                "Webprüfung läuft. Die erreichbare Oberfläche öffnet sich anschließend.",
                "Checking web access. The browser will open if a web port responds.",
            ))
        });
    } else if d.report.url(i, None).is_some() {
        app(|a| a.web_after = None);
        open_link(h, i, None)
    } else if !app(|a| a.ui.busy())
        && (!d
            .report
            .results
            .iter()
            .any(|&(p, c)| p == 443 && c != Check::Cancelled)
            || app(|a| a.ui.detail.is_some()))
    {
        app(|a| a.begin_services(Task::Single(i), Profile::Web, true))
    } else {
        inspect(h, i)
    }
    sync(h)
}
unsafe fn current_ip() -> Option<Ip> {
    app(|a| a.ui.detail.as_ref().map(|d| d.ip).or(a.ui.view.selected))
}
unsafe fn close_page(h: HWND) {
    app(|a| {
        if matches!(a.ui.task, Some(Task::Listeners(_))) {
            a.stop_services()
        }
        a.ui.detail = None;
        a.scroll(0);
        a.ui.note.clear();
        a.web_after = None;
        a.ui.hover = Action::None;
    });
    sync(h)
}

unsafe fn details(h: HWND, i: Ip) {
    let Some(d) = app(|a| a.ui.view.devices.get(&i).cloned()) else {
        return;
    };
    let val = |s: &str| {
        if s.is_empty() {
            "–".to_string()
        } else {
            s.to_string()
        }
    };
    let state = match d.state {
        State::Ping => tr("ICMP-Antwort empfangen", "ICMP reply received"),
        State::Arp => tr(
            "Laut Windows-Nachbartabelle erreichbar",
            "Reachable in the Windows neighbor table",
        ),
        State::Cache => tr("Erreichbarkeit nicht bestätigt", "Reachability unconfirmed"),
        State::Local => tr("Lokaler Netzwerkadapter", "Local network adapter"),
    };
    let gateway = if d.gw { "   ·   Gateway" } else { "" };
    let fresh = if d.fresh {
        tr("   ·   Neu", "   ·   New")
    } else {
        ""
    };
    message(h, &tf!(
        "{}{gateway}{fresh}\n{state}\n\nGerätename     {}\nMAC-Adresse    {}\nHersteller         {}\nPing                  {}\n\n{}",
        "{}{gateway}{fresh}\n{state}\n\nDevice name    {}\nMAC address    {}\nVendor               {}\nPing                   {}\n\n{}",
        ip(i),val(&d.name),val(&mac(d.mac)),val(vendor(d.mac)),val(&d.time()),crate::registry::details(d.mac)
    ));
}
unsafe fn row_menu(h: HWND, i: Ip) {
    let Some(d) = app(|a| {
        a.select(i);
        a.ui.view.devices.get(&i).cloned()
    }) else {
        return;
    };
    redraw(h);
    let m = CreatePopupMenu();
    let ready = app(|a| a.ready_target(i) && !a.ui.busy());
    menu_item(m, 6, tr("Portübersicht", "Port overview"), false, true);
    menu_item(
        m,
        7,
        tr(
            "Portprofil für diese IP prüfen …",
            "Check a port profile for this IP …",
        ),
        false,
        ready,
    );
    menu_item(
        m,
        8,
        tr("Alle Windows-Ports auslesen", "List all Windows ports"),
        false,
        ready,
    );
    divider(m);
    if d.report.has(443) {
        menu_item(
            m,
            9,
            tr("HTTPS öffnen    ·    443", "Open HTTPS    ·    443"),
            false,
            true,
        )
    }
    if d.report.has(80) {
        menu_item(
            m,
            10,
            tr("HTTP öffnen    ·    80", "Open HTTP    ·    80"),
            false,
            true,
        )
    }
    if !d.report.has(80) && !d.report.has(443) {
        menu_item(
            m,
            11,
            tr(
                "Weboberfläche prüfen und öffnen",
                "Check and open web interface",
            ),
            false,
            ready,
        )
    }
    divider(m);
    menu_item(m, 1, &tf!("{} kopieren", "Copy {}", ip(i)), false, true);
    menu_item(
        m,
        2,
        tr("MAC-Adresse kopieren", "Copy MAC address"),
        false,
        d.mac.is_some(),
    );
    menu_item(
        m,
        3,
        tr("Gerätenamen kopieren", "Copy device name"),
        false,
        !d.name.is_empty(),
    );
    menu_item(m, 4, tr("Zeile kopieren", "Copy row"), false, true);
    divider(m);
    menu_item(m, 5, tr("Gerätedetails", "Device details"), false, true);
    match popup(h, m, None) {
        1 => copy(h, &ip(i)),
        2 => copy(h, &mac(d.mac)),
        3 => copy(h, &crate::export::spreadsheet_cell(&d.name)),
        4 => copy(h, &crate::export::clipboard_row(&d)),
        5 => details(h, i),
        6 => inspect(h, i),
        7 => profiles(h, Some(i)),
        8 => inventory(h, i),
        9 => open_link(h, i, Some(443)),
        10 => open_link(h, i, Some(80)),
        11 => app(|a| a.begin_services(Task::Single(i), Profile::Web, true)),
        _ => {}
    }
}
unsafe fn action(h: HWND, act: Action) {
    let edit = GetDlgItem(h, EDIT);
    if act != Action::Search {
        SetFocus(h);
    }
    match act {
        Action::Scan => {
            if app(|a| a.ui.busy()) {
                app(|a| a.stop_scan())
            } else if let Some(ad) = app(|a| a.ui.adapter.clone()) {
                let d = net::local(&ad);
                app(|a| a.start(net::Windows, d));
            } else {
                refresh(h, false)
            }
        }
        Action::Profile => profiles(h, None),
        Action::ToggleMap | Action::Density => {
            app(|a| a.toggle_layout(act));
            resize(h, false)
        }
        Action::OpenFor(i) => activate(h, i),
        Action::Return => close_page(h),
        Action::Inspect => {
            if let Some(i) = current_ip() {
                inspect(h, i)
            }
        }
        Action::Inventory => {
            if let Some(i) = current_ip() {
                inventory(h, i)
            }
        }
        Action::DetailProfile => {
            if let Some(i) = current_ip() {
                profiles(h, Some(i))
            }
        }
        Action::Web => {
            if let Some(i) = current_ip() {
                activate(h, i)
            }
        }
        Action::Filter(f) => app(|a| a.filter(f)),
        Action::Sort(c) => app(|a| a.sort(c)),
        Action::Row(i) => app(|a| a.select(i)),
        Action::More(i) => inspect(h, i),
        Action::Copy(i) => copy(h, &ip(i)),
        Action::Cell(i) => {
            if app(|a| a.ui.view.devices.contains_key(&i)) {
                SetWindowTextW(edit, w!(""));
                app(|a| {
                    a.search(String::new());
                    a.filter(Filter::All);
                    a.select(i)
                })
            } else {
                app(|a| {
                    a.note(&tf!(
                        "{}  ·  Kein Gerät in der Ergebnisliste.",
                        "{}  ·  No matching device in the results.",
                        ip(i)
                    ))
                })
            }
        }
        Action::Next | Action::Prev => app(|a| {
            let n = if a.ui.detail.is_some() {
                detail_capacity(a.height)
            } else {
                a.layout().capacity()
            };
            a.scroll(n as i32 * if act == Action::Prev { -1 } else { 1 })
        }),
        Action::Search => {
            SetFocus(edit);
            SendMessageW(edit, EM_SETSEL, 0, -1);
        }
        Action::Clear => {
            SetWindowTextW(edit, w!(""));
            app(|a| a.search(String::new()));
        }
        Action::Options => options(h),
        Action::Language => language(h),
        Action::Adapter => refresh(h, app(|a| a.ui.adapter.is_some())),
        Action::Help => message(h, tr(HELP_DE, HELP_EN)),
        Action::Export => export(h),
        _ => {}
    }
    sync(h)
}
const HELP_DE: &str = "Nur im eigenen oder freigegebenen lokalen Netzwerk verwenden.

Ansicht   ·   „Kompakt“ ändert die Zeilenhöhe. „Karte“ blendet die Netzansicht ein oder aus. Bei genügend Platz erscheinen rechts die Details zur markierten Zeile.

Hersteller   ·   Rechtsklick → Gerätedetails zeigt das IEEE-Präfix und den registrierten Namen. Die Zuordnung erfolgt lokal.

Ports   ·   Wähle vor dem Scan ein Profil. Die Prüfung umfasst aktive Geräte und diesen PC im direkt angeschlossenen privaten IPv4-Netz (höchstens /24). Cache-Einträge werden übersprungen.

Weboberfläche   ·   Doppelklick oder Eingabe öffnet den Browser. HTTPS hat Vorrang. Falls nötig, werden zuerst TCP 443 und 80 für dieses Gerät geprüft.

Portübersicht   ·   Dienstnamen sind typische Zuordnungen. Zeitlimits und Fehler belegen keinen geschlossenen Port. Suche mit port:443 oder web.

Windows-Ports   ·   Zeigt TCP-Listener und UDP-Bindungen. Fernabfragen starten nach Bestätigung per Windows PowerShell mit DNS, WinRM und Kerberos. Eine Firewall kann den Zugriff blockieren.

Antwort   ·   Ping erhalten       ARP   ·   Laut Windows erreichbar
Cache   ·   Unbestätigt             Neu   ·   Neue aktive IP oder andere MAC

F5    Start / Stopp      Esc    Abbrechen oder zurück
Strg+F    Suchen         Strg+E    CSV exportieren
Strg+P    Portprofil     Strg+L    Adapter wählen
Strg+C    IP kopieren   F1    Hilfe
Strg+M    Karte           Strg+K    Kompakte Zeilen
Strg+Umschalt+L    Sprache / Language";

const HELP_EN: &str = "Use only on local networks you own or have permission to manage.

View   ·   Compact changes the row height. Map shows or hides the network view. Wider windows show the selected device on the right.

Vendor   ·   Right-click → Device details shows the IEEE prefix and registered name. The lookup runs locally.

Ports   ·   Choose a profile before scanning. Checks cover active devices and this PC on the directly connected private IPv4 network (up to /24). Cached entries are skipped.

Web interface   ·   Double-click a device or press Enter to open the browser. HTTPS takes priority. If needed, TCP ports 443 and 80 are checked for that device first.

Port overview   ·   Service names are typical assignments. A timeout or error does not prove a port is closed. Search with port:443 or web.

Windows ports   ·   Lists TCP listeners and UDP bindings. Remote queries require confirmation and use Windows PowerShell, DNS, WinRM and Kerberos. A firewall may block access.

Reply   ·   Ping received        ARP   ·   Reachable according to Windows
Cache   ·   Unconfirmed        New   ·   Newly active IP or changed MAC

F5    Start / Stop       Esc    Cancel or go back
Ctrl+F    Search         Ctrl+E    Export CSV
Ctrl+P    Port profile    Ctrl+L    Select adapter
Ctrl+C    Copy IP        F1    Help
Ctrl+M    Map            Ctrl+K    Compact rows
Ctrl+Shift+L    Language / Sprache";

unsafe fn key(h: HWND, msg: &MSG) -> bool {
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    let editing = msg.hwnd == GetDlgItem(h, EDIT);
    let k = msg.wParam as u16;
    // Auto-repeat is useful for navigation, never for starting work or opening URLs.
    if msg.lParam & (1 << 30) != 0
        && (matches!(k, VK_F1 | VK_F5 | VK_ESCAPE | VK_RETURN | VK_TAB)
            || (ctrl
                && (k == VK_OEM_COMMA || b"FELPKM".iter().copied().any(|c| k == u16::from(c)))))
    {
        return true;
    }
    if ctrl && k == b'L' as u16 && GetKeyState(VK_SHIFT as i32) < 0 {
        language(h);
        return true;
    }
    if app(|a| a.ui.detail.is_some()) {
        match k {
            VK_ESCAPE => {
                if app(|a| a.ui.busy()) {
                    app(|a| a.stop_scan())
                } else {
                    close_page(h)
                }
            }
            VK_F1 => message(h, tr(HELP_DE, HELP_EN)),
            VK_F5 => {
                if app(|a| a.ui.busy()) {
                    app(|a| a.stop_scan())
                } else if app(|a| {
                    a.ui.detail
                        .as_ref()
                        .is_some_and(|d| matches!(d.page, Page::Profile))
                }) {
                    action(h, Action::DetailProfile)
                } else {
                    action(h, Action::Inventory)
                }
            }
            VK_UP | VK_DOWN => app(|a| a.detail_scroll(if k == VK_UP { -1 } else { 1 })),
            VK_PRIOR | VK_NEXT => action(
                h,
                if k == VK_PRIOR {
                    Action::Prev
                } else {
                    Action::Next
                },
            ),
            VK_HOME | VK_END => {
                app(|a| a.detail_scroll(if k == VK_HOME { -1000000 } else { 1000000 }))
            }
            VK_RETURN => action(h, Action::Web),
            _ if ctrl && k == b'E' as u16 => export(h),
            _ if ctrl && k == b'P' as u16 => action(h, Action::DetailProfile),
            _ if ctrl && k == b'C' as u16 => {
                if let Some(i) = current_ip() {
                    copy(h, &ip(i))
                }
            }
            _ => return false,
        }
        sync(h);
        return true;
    }
    if ctrl && (k == b'M' as u16 || k == b'K' as u16) {
        if msg.lParam & (1 << 30) == 0 {
            action(
                h,
                if k == b'M' as u16 {
                    Action::ToggleMap
                } else {
                    Action::Density
                },
            )
        }
        return true;
    }
    if ctrl && k == b'P' as u16 {
        profiles(h, None);
        return true;
    }
    if k == VK_F5 || k == VK_F1 {
        if msg.lParam & (1 << 30) == 0 {
            action(
                h,
                if k == VK_F1 {
                    Action::Help
                } else {
                    Action::Scan
                },
            )
        }
    } else if k == VK_ESCAPE {
        if app(|a| a.ui.busy()) {
            app(|a| a.stop_scan())
        } else {
            action(h, Action::Clear)
        }
    } else if ctrl && k == b'F' as u16 {
        action(h, Action::Search)
    } else if ctrl && k == b'E' as u16 {
        action(h, Action::Export)
    } else if ctrl && k == b'L' as u16 {
        action(h, Action::Adapter)
    } else if ctrl && k == VK_OEM_COMMA {
        action(h, Action::Options)
    } else if ctrl && k == b'A' as u16 && editing {
        SendMessageW(msg.hwnd, EM_SETSEL, 0, -1);
    } else if k == VK_TAB || (editing && k == VK_RETURN) {
        if editing {
            SetFocus(h);
        } else {
            action(h, Action::Search)
        }
    } else if editing {
        return false;
    } else if ctrl && k == b'C' as u16 {
        if let Some(i) = app(|a| a.ui.view.selected) {
            copy(h, &ip(i))
        }
    } else if k == VK_UP || k == VK_DOWN {
        app(|a| a.navigate(if k == VK_DOWN { 1 } else { -1 }));
    } else if k == VK_PRIOR || k == VK_NEXT {
        action(
            h,
            if k == VK_NEXT {
                Action::Next
            } else {
                Action::Prev
            },
        )
    } else if k == VK_HOME || k == VK_END {
        app(|a| a.navigate(if k == VK_HOME { -1000 } else { 1000 }));
    } else if k == VK_RETURN {
        if let Some(i) = app(|a| a.ui.view.selected) {
            activate(h, i)
        } else {
            // Enter with no target is selection only. Scans require F5 or the scan button.
            app(|a| a.navigate(1));
        }
    } else {
        return false;
    }
    redraw(h);
    true
}
unsafe fn dpi(hwnd: HWND) -> u32 {
    GetDpiForWindow(hwnd).max(96)
}
unsafe fn resize(h: HWND, force: bool) {
    let mut rc = RECT::default();
    GetClientRect(h, &mut rc);
    if rc.right == 0 || rc.bottom == 0 {
        return;
    }
    let s = (dpi(h) as f32 / 96.)
        .min(rc.right as f32 / 850.)
        .min(rc.bottom as f32 / 510.)
        .max(0.5);
    let w = (rc.right as f32 / s).round() as i32;
    let height = (rc.bottom as f32 / s).round() as i32;
    let changed = app(|a| {
        let diff = (a.scale - s).abs() > 0.001;
        a.resize_view(w, height);
        a.scale = s;
        diff
    });
    let edit = GetDlgItem(h, EDIT);
    if !edit.is_null() {
        if changed || force {
            let prev = GetWindowLongPtrW(edit, GWLP_USERDATA) as HFONT;
            let font = paint::font(14, 400, s);
            if !font.is_null() {
                SendMessageW(edit, WM_SETFONT, font as usize, 1);
                SetWindowLongPtrW(edit, GWLP_USERDATA, font as isize);
                if !prev.is_null() {
                    DeleteObject(prev);
                }
            }
        }
        let r = app(|a| a.layout().search());
        MoveWindow(
            edit,
            px(r.0 + 34, s),
            px(r.1 + 7, s),
            px(r.2 - 68, s),
            px(21, s),
            1,
        );
    }
    redraw(h)
}
fn coords(lp: isize) -> (i32, i32) {
    app(|a| {
        (
            ((lp as i16) as f32 / a.scale) as i32,
            (((lp >> 16) as i16) as f32 / a.scale) as i32,
        )
    })
}
unsafe extern "system" fn wnd(h: HWND, msg: u32, wp: usize, lp: isize) -> LRESULT {
    match msg {
        WM_CREATE => {
            let edit = CreateWindowExW(
                0,
                w!("EDIT"),
                w!(""),
                WS_VISIBLE | WS_CHILD | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                0,
                0,
                1,
                1,
                h,
                EDIT as usize as HMENU,
                GetModuleHandleW(null()),
                null(),
            );
            if edit.is_null() {
                return -1;
            }
            SendMessageW(edit, EM_LIMITTEXT, 128, 0);
            set_search_hint(edit);
            resize(h, true);
            if SetTimer(h, 1, 60, None) == 0 {
                return -1;
            }
            0
        }
        WM_GETMINMAXINFO => {
            let m = &mut *(lp as *mut MINMAXINFO);
            let d = dpi(h);
            let mut r = RECT {
                left: 0,
                top: 0,
                right: px(850, d as f32 / 96.),
                bottom: px(510, d as f32 / 96.),
            };
            AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, 0, 0, d);
            m.ptMinTrackSize = POINT {
                x: (r.right - r.left).min(GetSystemMetrics(SM_CXSCREEN)),
                y: (r.bottom - r.top).min(GetSystemMetrics(SM_CYSCREEN) - 50),
            };
            0
        }
        WM_SIZE => {
            resize(h, false);
            0
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            resize(h, true);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let (frame, s) = app(|a| (a.ui.build(a.width, a.height), a.scale));
            paint::paint(h, &frame, s);
            app(|a| a.frame = frame);
            0
        }
        WM_COMMAND
            if (wp & 0xffff) == EDIT as usize && lp != 0 && lp as HWND == GetDlgItem(h, EDIT) =>
        {
            let code = (wp >> 16) as u32;
            if code == EN_CHANGE {
                let mut buf = [0u16; 130];
                let n = GetWindowTextW(lp as HWND, buf.as_mut_ptr(), buf.len() as i32) as usize;
                app(|a| a.search(String::from_utf16_lossy(&buf[..n])));
            } else if code == EN_SETFOCUS || code == EN_KILLFOCUS {
                app(|a| a.ui.focused = code == EN_SETFOCUS);
            }
            redraw(h);
            0
        }
        WM_CTLCOLOREDIT => {
            SetTextColor(wp as HDC, 0x332912);
            SetBkColor(wp as HDC, 0xffffff);
            GetStockObject(WHITE_BRUSH) as isize
        }
        WM_SETCURSOR if (lp as u32 & 0xffff) == HTCLIENT && wp == h as usize => {
            let id = match app(|a| a.ui.hover) {
                Action::None | Action::Row(_) => IDC_ARROW,
                Action::Search => IDC_IBEAM,
                _ => IDC_HAND,
            };
            SetCursor(LoadCursorW(null_mut(), id));
            1
        }
        WM_MOUSEMOVE => {
            let (x, y) = coords(lp);
            let change = app(|a| {
                if a.drag {
                    a.scroll_to(y);
                    return true;
                }
                let act = a.frame.at(x, y);
                let change = act != a.ui.hover;
                a.ui.hover = act;
                change
            });
            if change {
                redraw(h)
            }
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut track);
            0
        }
        WM_MOUSELEAVE => {
            app(|a| a.ui.hover = Action::None);
            redraw(h);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) as i16) as i32;
            if delta != 0 {
                app(|a| a.scroll(-delta.signum() * (delta.abs() / 40).max(1)));
                redraw(h)
            }
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONUP => {
            let (x, y) = coords(lp);
            let hit = app(|a| a.frame.at(x, y));
            if msg == WM_RBUTTONUP {
                if let Action::Row(i) | Action::Copy(i) | Action::Cell(i) | Action::More(i) = hit {
                    row_menu(h, i)
                }
            } else if msg == WM_LBUTTONDBLCLK {
                if let Action::Row(i) = hit {
                    if app(|a| a.ui.view.selected == Some(i)) {
                        activate(h, i)
                    }
                }
            } else if hit == Action::Scroll {
                SetCapture(h);
                app(|a| {
                    a.drag = true;
                    a.scroll_to(y)
                });
                redraw(h)
            } else {
                action(h, hit)
            }
            0
        }
        WM_LBUTTONUP => {
            if app(|a| std::mem::take(&mut a.drag)) {
                ReleaseCapture();
            }
            0
        }
        WM_CAPTURECHANGED => {
            app(|a| a.drag = false);
            0
        }
        WM_TIMER if wp == 1 => {
            let mut dt = SYSTEMTIME::default();
            if app(|a| a.ui.scanning()) {
                GetLocalTime(&mut dt);
            }
            if app(|a| {
                if a.ui.busy() || a.ui.pending > 0 || !a.ui.note.is_empty() {
                    a.tick(&format!(
                        "{:02}:{:02}:{:02}",
                        dt.wHour, dt.wMinute, dt.wSecond
                    ))
                } else {
                    false
                }
            }) {
                sync(h);
                if let Some(i) = app(|a| a.web_ready.take()) {
                    open_link(h, i, None)
                }
            }
            0
        }
        WM_DESTROY => {
            app(|a| a.stop_scan());
            KillTimer(h, 1);
            let edit = GetDlgItem(h, EDIT);
            if !edit.is_null() {
                let font = GetWindowLongPtrW(edit, GWLP_USERDATA) as HFONT;
                if !font.is_null() {
                    SendMessageW(edit, WM_SETFONT, 0, 0);
                    DeleteObject(font);
                }
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}
pub fn run() {
    unsafe {
        let restricted = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
        i18n::initialize();
        if restricted == 0 {
            message(
                null_mut(),
                tr(
                    "Windows konnte den DLL-Suchpfad nicht einschränken.",
                    "Windows could not restrict the DLL search path.",
                ),
            );
            return;
        }
        let mut token = 0usize;
        let start = GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        if GdiplusStartup(&mut token, &start, null_mut()) != 0 {
            message(
                null_mut(),
                tr(
                    "Windows-Grafikfunktionen nicht verfügbar.",
                    "Windows graphics services are unavailable.",
                ),
            );
            return;
        }
        let mut ws = WSADATA::default();
        if WSAStartup(0x0202, &mut ws) != 0 {
            message(
                null_mut(),
                tr(
                    "Windows-Netzwerkfunktionen nicht verfügbar.",
                    "Windows network services are unavailable.",
                ),
            );
            GdiplusShutdown(token);
            return;
        }
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        });
        let inst = GetModuleHandleW(null());
        let name = w!("RustyIPScanner.Main.Win32");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(wnd),
            hInstance: inst,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(inst, 101 as _),
            hIconSm: LoadImageW(inst, 101 as _, IMAGE_ICON, 16, 16, LR_SHARED),
            lpszClassName: name,
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            message(
                null_mut(),
                tr(
                    "Fensterklasse konnte nicht angelegt werden.",
                    "Could not register the window class.",
                ),
            );
            GdiplusShutdown(token);
            return;
        }
        let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        app(|a| {
            a.client = Some(std::sync::Arc::new(net::Windows));
            a.ui.profile = Profile::Web
        });
        refresh(null_mut(), false);
        let d = GetDpiForSystem().max(96);
        let s = d as f32 / 96.;
        let mut area = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        if area.right <= area.left || area.bottom <= area.top {
            area = RECT {
                left: 0,
                top: 0,
                right: 1280,
                bottom: 800,
            }
        }
        let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
        let mut r = RECT {
            left: 0,
            top: 0,
            right: px(1360, s),
            bottom: px(820, s),
        };
        AdjustWindowRectExForDpi(&mut r, style, 0, 0, d);
        let w = (r.right - r.left).min(area.right - area.left - 16);
        let height = (r.bottom - r.top).min(area.bottom - area.top - 12);
        let h = CreateWindowExW(
            0,
            name,
            wide(TITLE).as_ptr(),
            style,
            (area.right + area.left - w) / 2,
            (area.top + area.bottom - height) / 2,
            w,
            height,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if h.is_null() {
            let e = GetLastError();
            message(
                null_mut(),
                &tf!(
                    "Fenster konnte nicht geöffnet werden (Fehler {e}).",
                    "Could not open the window (error {e})."
                ),
            );
            if com >= 0 {
                CoUninitialize();
            }
            GdiplusShutdown(token);
            return;
        }
        ShowWindow(h, SW_SHOW);
        UpdateWindow(h);
        let mut msg = MSG::default();
        loop {
            let code = GetMessageW(&mut msg, null_mut(), 0, 0);
            if code == 0 {
                break;
            }
            if code < 0 {
                let err = GetLastError();
                message(
                    h,
                    &tf!(
                        "Windows-Nachricht konnte nicht gelesen werden (Fehler {err}).",
                        "Could not read the Windows message (error {err})."
                    ),
                );
                DestroyWindow(h);
                break;
            }
            if msg.message == WM_KEYDOWN
                && (msg.hwnd == h || msg.hwnd == GetDlgItem(h, EDIT))
                && key(h, &msg)
            {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if com >= 0 {
            CoUninitialize();
        }
        GdiplusShutdown(token);
        // Lookup threads can still be in the system resolver when the process exits.
        // Winsock remains initialized for their full lifetime.
    }
}
