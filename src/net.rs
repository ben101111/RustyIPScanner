use crate::{engine::*, model::*};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    Networking::WinSock::*,
    System::SystemInformation::*,
};
pub struct Windows;
pub fn address(ip: Ip) -> SOCKADDR_INET {
    let mut x = SOCKADDR_IN {
        sin_family: AF_INET,
        ..Default::default()
    };
    x.sin_addr.S_un.S_addr = ip.to_be();
    SOCKADDR_INET { Ipv4: x }
}
unsafe fn ipv4(a: SOCKET_ADDRESS) -> Option<Ip> {
    if a.lpSockaddr.is_null()
        || a.iSockaddrLength < size_of::<SOCKADDR_IN>() as i32
        || (*a.lpSockaddr).sa_family != AF_INET
    {
        return None;
    }
    Some(u32::from_be(
        (*a.lpSockaddr.cast::<SOCKADDR_IN>()).sin_addr.S_un.S_addr,
    ))
}
fn get_mac(bytes: &[u8], length: u32) -> Option<Mac> {
    if length != 6 || bytes.len() < 6 || bytes[0] & 1 != 0 || bytes[..6] == [0; 6] {
        return None;
    }
    bytes[..6].try_into().ok()
}
pub fn adapters() -> Result<Vec<Adapter>, u32> {
    unsafe {
        let mut size = 16384;
        for _ in 0..4 {
            if size > 16 * 1024 * 1024 {
                return Err(ERROR_BUFFER_OVERFLOW);
            }
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let mut ptr = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
            let result = GetAdaptersAddresses(
                AF_INET.into(),
                GAA_FLAG_INCLUDE_GATEWAYS
                    | GAA_FLAG_SKIP_ANYCAST
                    | GAA_FLAG_SKIP_MULTICAST
                    | GAA_FLAG_SKIP_DNS_SERVER,
                null(),
                ptr,
                &mut size,
            );
            if result == ERROR_BUFFER_OVERFLOW {
                continue;
            }
            if result == ERROR_NO_DATA {
                return Ok(Vec::new());
            }
            if result != 0 {
                return Err(result);
            }
            let mut all = vec![];
            while let Some(a) = ptr.as_ref() {
                ptr = a.Next;
                if a.OperStatus != IfOperStatusUp
                    || !matches!(a.IfType, IF_TYPE_ETHERNET_CSMACD | IF_TYPE_IEEE80211)
                {
                    continue;
                }
                let mut len = 0;
                while !a.FriendlyName.is_null() && len < 256 && *a.FriendlyName.add(len) != 0 {
                    len += 1
                }
                let name = if len > 0 {
                    String::from_utf16_lossy(std::slice::from_raw_parts(a.FriendlyName, len))
                } else {
                    "LAN".to_string()
                };
                let mut gw = a.FirstGatewayAddress;
                let mut gateway = None;
                while let Some(g) = gw.as_ref() {
                    gateway = ipv4(g.Address).filter(|v| *v != 0);
                    if gateway.is_some() {
                        break;
                    }
                    gw = g.Next;
                }
                let mut uni = a.FirstUnicastAddress;
                while let Some(u) = uni.as_ref() {
                    uni = u.Next;
                    if u.DadState != IpDadStatePreferred {
                        continue;
                    }
                    let Some(addr) = ipv4(u.Address) else {
                        continue;
                    };
                    let net = Adapter {
                        index: a.Anonymous1.Anonymous.IfIndex,
                        name: name.clone(),
                        addr,
                        prefix: u.OnLinkPrefixLength,
                        gateway,
                        mac: get_mac(&a.PhysicalAddress, a.PhysicalAddressLength),
                        wifi: a.IfType == IF_TYPE_IEEE80211,
                        metric: a.Ipv4Metric,
                    };
                    if net.range().is_some() {
                        all.push(net)
                    }
                }
            }
            all.sort_by_key(|a| (a.gateway.is_none(), a.metric, a.index, a.addr));
            return Ok(all);
        }
        Err(ERROR_BUFFER_OVERFLOW)
    }
}
pub fn local(a: &Adapter) -> Device {
    unsafe {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let mut d = Device::new(a.addr, State::Local, a.mac, false);
        if GetComputerNameExW(ComputerNameDnsHostname, buf.as_mut_ptr(), &mut len) != 0 {
            d.name = String::from_utf16_lossy(&buf[..len as usize]);
        }
        d
    }
}
pub fn resolve(i: Ip) -> String {
    unsafe {
        let mut buf = [0u16; 1025];
        let a = address(i);
        let res = GetNameInfoW(
            (&a as *const SOCKADDR_INET).cast(),
            size_of::<SOCKADDR_IN>() as _,
            buf.as_mut_ptr(),
            buf.len() as _,
            null_mut(),
            0,
            NI_NAMEREQD as i32,
        );
        if res != 0 {
            return String::new();
        }
        let len = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..len]);
        s.chars()
            .filter(|c| {
                !c.is_control() && !matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
            .take(255)
            .collect()
    }
}
pub struct Ping(HANDLE);
impl Drop for Ping {
    fn drop(&mut self) {
        unsafe {
            IcmpCloseHandle(self.0);
        }
    }
}
impl Network for Windows {
    type Handle = Ping;
    fn online(&self, a: &Adapter) -> bool {
        adapters().is_ok_and(|all| all.iter().any(|o| o.same_lan(a)))
    }
    fn neighbors(&self, a: &Adapter) -> Result<Vec<Device>, ()> {
        unsafe {
            let r = a.range().ok_or(())?;
            let mut table = null_mut();
            if GetIpNetTable2(AF_INET, &mut table) != 0 || table.is_null() {
                return Err(());
            }
            let mut result = Vec::new();
            let rows = std::slice::from_raw_parts(
                std::ptr::addr_of!((*table).Table).cast::<MIB_IPNET_ROW2>(),
                (*table).NumEntries as usize,
            );
            for row in rows {
                if row.InterfaceIndex != a.index
                    || row.Address.si_family != AF_INET
                    || row.State <= NlnsIncomplete
                    || row.Anonymous.Flags & 2 != 0
                {
                    continue;
                }
                let addr = u32::from_be(row.Address.Ipv4.sin_addr.S_un.S_addr);
                if !r.has(addr) || addr == a.addr {
                    continue;
                }
                let Some(mac) = get_mac(&row.PhysicalAddress, row.PhysicalAddressLength) else {
                    continue;
                };
                let state = if row.State == NlnsReachable {
                    State::Arp
                } else {
                    State::Cache
                };
                result.push(Device::new(addr, state, Some(mac), Some(addr) == a.gateway));
            }
            FreeMibTable(table.cast());
            Ok(result)
        }
    }
    fn open(&self) -> Option<Ping> {
        unsafe {
            let h = IcmpCreateFile();
            if h.is_null() || h == INVALID_HANDLE_VALUE {
                None
            } else {
                Some(Ping(h))
            }
        }
    }
}
pub fn adjacent(a: &Adapter, addr: Ip) -> bool {
    if !a.range().is_some_and(|r| r.has(addr)) {
        return false;
    }
    if a.addr == addr {
        return true;
    }
    unsafe {
        let src = address(a.addr);
        let dst = address(addr);
        let mut route = MIB_IPFORWARD_ROW2::default();
        let mut best = SOCKADDR_INET::default();
        GetBestRoute2(null(), a.index, &src, &dst, 0, &mut route, &mut best) == 0
            && route.InterfaceIndex == a.index
            && route.NextHop.Ipv4.sin_addr.S_un.S_addr == 0
            && route.DestinationPrefix.PrefixLength != 0
    }
}
impl Echo for Ping {
    fn check(&self, a: &Adapter, addr: Ip, timeout: u32) -> Result<Option<u32>, ()> {
        unsafe {
            if !a.range().is_some_and(|r| r.has(addr)) || addr == a.addr {
                return Err(());
            }
            if !adjacent(a, addr) {
                return Err(());
            }
            let mut reply = [0u64; 128];
            let request = b"RustyIPScanner";
            let count = IcmpSendEcho2Ex(
                self.0,
                null_mut(),
                None,
                null(),
                a.addr.to_be(),
                addr.to_be(),
                request.as_ptr().cast(),
                request.len() as _,
                null(),
                reply.as_mut_ptr().cast(),
                size_of_val(&reply) as _,
                timeout,
            );
            if count == 0 {
                return match GetLastError() {
                    IP_REQ_TIMED_OUT
                    | IP_DEST_HOST_UNREACHABLE
                    | IP_DEST_NET_UNREACHABLE
                    | ERROR_TIMEOUT => Ok(None),
                    _ => Err(()),
                };
            }
            let echo = &*reply.as_ptr().cast::<ICMP_ECHO_REPLY>();
            Ok((echo.Status == IP_SUCCESS && echo.Address == addr.to_be())
                .then_some(echo.RoundTripTime))
        }
    }
}
