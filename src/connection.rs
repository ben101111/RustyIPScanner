use crate::i18n::messages as msg;
use crate::{
    engine::Network,
    model::*,
    net::{self, Windows},
    services::*,
};
use std::{
    ffi::OsString,
    io::Read,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::PathBuf,
    process::{Command, Stdio},
    ptr::null_mut,
    sync::atomic::Ordering::Relaxed,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    NetworkManagement::IpHelper::*,
    Networking::WinSock::*,
    System::{JobObjects::*, SystemInformation::GetSystemDirectoryW},
};

struct Socket(SOCKET);
impl Drop for Socket {
    fn drop(&mut self) {
        unsafe {
            closesocket(self.0);
        }
    }
}
fn result(code: i32) -> Check {
    match code {
        0 => Check::Open,
        WSAECONNREFUSED => Check::Rejected,
        WSAETIMEDOUT => Check::Timeout,
        _ => Check::Error,
    }
}
impl Client for Windows {
    fn valid(&self, ad: &Adapter) -> bool {
        self.online(ad)
    }
    fn check(&self, ad: &Adapter, addr: Ip, port: u16, slow: bool) -> Check {
        if !Profile::Both.targets().contains(&port) || !net::adjacent(ad, addr) {
            return Check::Error;
        }
        unsafe {
            let s = socket(AF_INET.into(), SOCK_STREAM, IPPROTO_TCP);
            if s == INVALID_SOCKET {
                return Check::Error;
            }
            let _owner = Socket(s);
            let src = net::address(ad.addr);
            let mut dst = net::address(addr);
            dst.Ipv4.sin_port = port.to_be();
            let len = size_of::<SOCKADDR_IN>() as i32;
            let mut mode = 1u32;
            if addr != ad.addr
                && setsockopt(
                    s,
                    IPPROTO_IP,
                    IP_UNICAST_IF,
                    ad.index.to_be_bytes().as_ptr(),
                    4,
                ) != 0
            {
                return Check::Error;
            }
            if bind(s, (&src as *const SOCKADDR_INET).cast(), len) != 0
                || ioctlsocket(s, FIONBIO, &mut mode) != 0
            {
                return Check::Error;
            }
            if connect(s, (&dst as *const SOCKADDR_INET).cast(), len) == 0 {
                return Check::Open;
            }
            let code = WSAGetLastError();
            if code != WSAEWOULDBLOCK {
                return result(code);
            }
            let mut ok = FD_SET {
                fd_count: 1,
                ..Default::default()
            };
            ok.fd_array[0] = s;
            let mut fail = ok;
            let timeout = TIMEVAL {
                tv_sec: if slow { 1 } else { 0 },
                tv_usec: if slow { 250_000 } else { 450_000 },
            };
            match select(0, null_mut(), &mut ok, &mut fail, &timeout) {
                0 => Check::Timeout,
                n if n > 0 => {
                    let mut code = 0i32;
                    let mut size = 4;
                    if getsockopt(
                        s,
                        SOL_SOCKET,
                        SO_ERROR,
                        (&mut code as *mut i32).cast(),
                        &mut size,
                    ) != 0
                        || (code == 0 && (fail.fd_count > 0 || ok.fd_count == 0))
                    {
                        return Check::Error;
                    }
                    result(code)
                }
                _ => Check::Error,
            }
        }
    }
    fn inventory(&self, ad: &Adapter, addr: Ip, stop: &Cancel) -> Inventory {
        if !net::adjacent(ad, addr) {
            return Err(msg::NOT_DIRECT);
        }
        if ad.addr == addr {
            local_table(addr)
        } else {
            remote_table(addr, stop)
        }
    }
}
fn local_table(addr: Ip) -> Inventory {
    let mut rows = Vec::new();
    for udp in [false, true] {
        let mut size = 8192u32;
        let mut success = false;
        for _ in 0..5 {
            if size > 16 * 1024 * 1024 {
                break;
            }
            let mut buf = vec![0u32; (size as usize).div_ceil(4)];
            let res = unsafe {
                if udp {
                    GetExtendedUdpTable(
                        buf.as_mut_ptr().cast(),
                        &mut size,
                        0,
                        AF_INET.into(),
                        UDP_TABLE_OWNER_PID,
                        0,
                    )
                } else {
                    GetExtendedTcpTable(
                        buf.as_mut_ptr().cast(),
                        &mut size,
                        0,
                        AF_INET.into(),
                        TCP_TABLE_OWNER_PID_LISTENER,
                        0,
                    )
                }
            };
            if res == ERROR_INSUFFICIENT_BUFFER {
                continue;
            }
            if res == ERROR_NO_DATA {
                success = true;
                break;
            }
            if res != 0 {
                break;
            }
            let stride = (if udp {
                size_of::<MIB_UDPROW_OWNER_PID>()
            } else {
                size_of::<MIB_TCPROW_OWNER_PID>()
            }) / size_of::<u32>();
            rows.extend(decode_local(&buf, stride, udp, addr)?);
            success = true;
            break;
        }
        if !success {
            return Err(msg::LOCAL_TABLES);
        }
    }
    rows.sort_unstable();
    rows.dedup();
    Ok(rows)
}
// Bind the approved read-only helper to our lifetime. If Windows cannot provide
// this guarantee (for instance in a restricted parent job) fail closed.
fn inventory_job() -> Result<OwnedHandle, &'static str> {
    const ERROR: &str = msg::TIME_LIMIT;
    unsafe {
        let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if handle.is_null() {
            return Err(ERROR);
        }
        let owner = OwnedHandle::from_raw_handle(handle);
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&info) as u32,
        ) == 0
        {
            return Err(ERROR);
        }
        Ok(owner)
    }
}
fn remote_table(addr: Ip, stop: &Cancel) -> Inventory {
    if stop.load(Relaxed) {
        return Err(msg::CANCELLED);
    }
    let job = inventory_job()?;
    let mut buf = [0u16; 512];
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(msg::NO_SYSTEM_DIR);
    }
    let dir = PathBuf::from(OsString::from_wide(&buf[..n]));
    let ps = dir.join(r"WindowsPowerShell\v1.0\powershell.exe");
    let mut child = Command::new(ps)
        .current_dir(&dir)
        .env("PSModulePath", dir.join(r"WindowsPowerShell\v1.0\Modules"))
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("inventory.ps1"),
        ])
        .env("RUSTYIPSCANNER_INVENTORY_IP", ip(addr))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| msg::NO_POWERSHELL)?;
    if unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) } == 0
        || stop.load(Relaxed)
    {
        let _ = child.kill();
        let _ = child.wait();
        return Err(msg::MONITOR_FAILED);
    }
    let Some(pipe) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(msg::NO_PIPE);
    };
    let Ok(reader) = thread::Builder::new().spawn(move || {
        let mut text = String::new();
        pipe.take(MAX_INVENTORY_BYTES as u64 + 1)
            .read_to_string(&mut text)
            .ok()?;
        Some(text)
    }) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(msg::UNREADABLE);
    };
    let t = Instant::now();
    let code = loop {
        if stop.load(Relaxed) || t.elapsed() > Duration::from_secs(22) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(msg::CHECK_WINRM);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) => thread::sleep(Duration::from_millis(60)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(msg::QUERY_FAILED);
            }
        }
    };
    // Closing the job after the helper exits also closes pipes inherited by descendants.
    drop(job);
    if stop.load(Relaxed) {
        return Err(msg::CANCELLED);
    }
    match code {
        Some(0) => parse_remote(
            &reader.join().ok().flatten().ok_or(msg::INVALID_RESPONSE)?,
            addr,
        ),
        Some(21) => Err(msg::DNS_MISMATCH),
        Some(22) => Err(msg::ADDRESS_MISMATCH),
        _ => Err(msg::CHECK_ACCESS),
    }
}
