# Using RustyIPScanner

[Project overview](../README.md) · [Deutsch](de/usage.md) · [Security notes](../SECURITY.md)

> [!WARNING]
> The Windows download is on hold. Do not run the flagged files. Keep them quarantined and review the [Defender reports](../SECURITY.md) before using this guide.

Use RustyIPScanner only on local networks you own or have permission to manage. The app runs without installation.

## Quick start

1. Select the Ethernet or Wi-Fi adapter at the top left. Choose a [TCP profile](#tcp-profiles) under **Ports** at the top right. **Web** is the default at startup. Your choice lasts for the current session.
2. Click **Start scan** or press **F5**. RustyIPScanner discovers devices on the directly connected private network, then checks the selected ports on active devices and this PC. It skips devices known only from the Windows cache.
3. Click a column heading to sort. Press **Ctrl+F** to search by IP address, device name, MAC address or vendor. To filter by reachable ports, try `web`, `port:443`, `tcp:1433` or `PostgreSQL`.
4. Double-click a device or select it and press **Enter** to [open its web interface](#open-a-web-interface).
5. Click **Export CSV** or press **Ctrl+E** to [save the filtered list](#export-and-copy-results) in the displayed order.

Press **Esc** to stop a scan or check. The results collected so far stay visible. The last completed scan remains the basis for identifying new devices.

## Choose a language

Click **DE** or **EN** in the status bar, press **Ctrl+Shift+L**, or select **Language / Sprache …** in the options menu.

- **Automatic (Windows)** is the default. The app uses German when the Windows display language is German and English otherwise.
- **Deutsch** and **English** save your choice for future sessions. RustyIPScanner writes only `de` or `en` to `%LOCALAPPDATA%\RustyIPScanner\language.txt` in your Windows profile. Switching back to automatic mode removes the file. If the setting cannot be saved, the change applies only to the current session.

The selected language also controls CSV headers and labels in copied rows. If you import data by column name, select the language your import expects before exporting.

## Read the device list

| Status or filter | Meaning |
| --- | --- |
| **Reply** | The device replied to an ICMP request during this scan. |
| **ARP** | Windows marked the IPv4 neighbor as reachable at the end of the scan. |
| **Cache** | The address is in the Windows neighbor table. Current reachability is unconfirmed. |
| **This PC** | The selected local adapter. |
| **Active** | Includes **Reply**, **ARP** and **This PC**. |
| **New** | An IP address became active or its known MAC address changed since the last completed scan in this session. |

A blank spot on the map does not prove that an address is free. Filtering rules, sleeping devices and Wi-Fi client isolation can affect discovery. An IP address alone cannot identify a device over time.

### Adjust the layout

- **Compact** is on by default. It reduces the minimum row height from 44 to 34 logical pixels while keeping the same font size. A window measuring 1916 × 997 logical pixels without the title bar fits 23 compact rows or 17 regular rows. Windows display scaling can affect the count.
- **Map** shows or hides the network map. At 1260 × 650 logical pixels or larger, the map and device details appear to the right of the list. In smaller windows, the map moves above the list. Hide it to make room for more rows.

Both settings last for the session, even when you switch adapters.

Click a row to see the device and its reachable TCP ports in the sidebar. With no selection, the sidebar previews the first visible device. Clicking an occupied point on the map clears the filter and jumps to that device.

Columns adjust to the available width. If the **Vendor** column is hidden, right-click a device and select **Device details**. **+N** shows how many additional reachable ports did not fit in the row.

## TCP profiles

| Profile | TCP ports and typical services |
| --- | --- |
| **Off** | Device discovery only |
| **Web** | 443 HTTPS, 80 HTTP |
| **Standard** | Both Web ports plus 22 SSH, 445 SMB, 631 IPP, 3389 RDP and 9100 RAW printing |
| **Databases** | 1433 Microsoft SQL Server, 1521 Oracle Net, 3306 MySQL / MariaDB, 5432 PostgreSQL and 3050 Firebird |
| **Standard + DB** | All 12 ports in Standard and Databases |

Right-click a device and choose **Check a port profile for this IP …** to check it without changing the list’s profile. Right-click and select **Port overview** or click **+N** to see individual results. Select **Back to list** to return.

RustyIPScanner opens and closes ordinary TCP connections without logging in, sending database commands or querying application protocols. **Reachable** confirms that a TCP connection succeeded. **Typical service** shows the conventional use of the port. The actual service may differ. Checks can miss services on other or dynamically assigned ports.

| Result | Meaning |
| --- | --- |
| **Refused** | The connection was explicitly rejected. |
| **Timeout** or **Error** | The result does not establish whether the port is closed. |
| **Unknown** | No connection succeeded and at least one check was inconclusive. |
| **None** | All connection attempts were refused. |

### Open a web interface

Double-click a device row or press **Enter** with the row selected. If web results are missing, RustyIPScanner checks ports 443 and 80 for that device first.

- If port 443 responds, the default browser opens HTTPS.
- If only port 80 responds, the browser opens HTTP.
- If neither responds, RustyIPScanner shows **Port overview**.

When both ports respond, right-click the device and choose **Open HTTPS** or **Open HTTP**. RustyIPScanner passes the numeric IPv4 address with a fixed HTTP or HTTPS scheme to the browser. The browser handles certificate validation. A reachable port does not guarantee a working web interface.

## Windows port inventory

Right-click a device and select **List all Windows ports**. The **All Windows ports** tab lists TCP listeners and UDP bindings for the selected IPv4 address, including bindings on `0.0.0.0`. Each row shows the protocol, port, typical service, binding and process ID. The selected TCP profile has no effect on this list.

- On **This PC**, RustyIPScanner reads the local Windows network tables directly.
- For **other managed Windows computers**, confirm the target address in the prompt. Only then does Windows PowerShell on this PC start a CIM session over WinRM using Kerberos. Your signed-in Windows account needs read access.

For remote queries, the DNS name must resolve only to the selected IPv4 address. Even an additional IPv6 address stops the query. The target computer must also report the selected address as its own. Windows chooses the route for WinRM. Remote queries use DNS even when name resolution is off for the device list.

RustyIPScanner leaves WinRM and firewall settings unchanged, never prompts for passwords and stops if Kerberos authentication fails.

The inventory reflects what Windows reports. A firewall may block incoming connections, and UDP bindings can belong to clients. The list excludes loopback addresses, bindings specific to other adapters and IPv6-only entries.

RustyIPScanner does not actively test all 65,535 TCP ports on a remote device. For printers, routers, Linux systems and other devices without compatible Windows management, use the fixed [TCP profiles](#tcp-profiles).

## MAC vendor lookup

**Vendor** shows the MAC prefix owner’s short or registered name. This may identify the network adapter manufacturer. The device’s brand and model can differ.

Right-click a device and select **Device details** to see the address block, source registry, snapshot date and all registered names for the prefix. **Ctrl+F** searches both short and registered names. Enter MAC addresses with colons, hyphens, dots or no separators.

| Vendor label | Meaning |
| --- | --- |
| **Locally assigned** | The MAC address has the U/L bit set and may be randomized. RustyIPScanner leaves the vendor unattributed. |
| **Private registration** | The IEEE registry does not disclose the owner. |
| **IEEE address block** | The registry lists an IEEE allocation without a more specific owner. |
| **Unknown** | No prefix matches in the built-in registries. |
| **–** | No usable MAC address was available. |

Lookup runs entirely offline. The executable includes **59,438 distinct prefixes** from four public [IEEE registries](https://standards.ieee.org/products-programs/regauth/) as of December 21, 2026. It requires no separate database file, sends no MAC addresses to third parties and downloads no updates automatically.

| Registry | Prefix length | Distinct prefixes |
| --- | ---: | ---: |
| MA-L | 24 bits | 40,753 |
| MA-M | 28 bits | 6,750 |
| MA-S | 36 bits | 7,360 |
| IAB | 36 bits | 4,575 |

RustyIPScanner uses the longest matching prefix. Two MAC addresses that share their first three bytes can therefore have different registered owners. The prefix count does not predict the match rate on your network. See the [registry sources and checksums](../assets/ieee.txt).

## Network scope and timing

Discovery covers the selected adapter’s directly connected private IPv4 subnet. On larger networks it stays within the adapter’s local `/24`. On smaller networks it follows the subnet mask. It excludes the actual network and broadcast addresses, `/31` and `/32` networks, IPv6 and routed networks.

RustyIPScanner runs up to 24 Windows ICMP requests in parallel during discovery and up to six TCP connection attempts in parallel during port checks.

| Mode | ICMP timeout per request | TCP timeout per attempt |
| --- | ---: | ---: |
| **Fast** | 240 ms | 450 ms |
| **Thorough** | 900 ms | 1,250 ms |

The displayed scan time covers device discovery. TCP checks and Windows name resolution may continue afterward. Total time depends on network conditions and device responses.

Windows name resolution may contact the configured DNS servers. To disable it for the device list, click the sliders icon and clear **Resolve device names using Windows**.

## Export and copy results

**Export CSV** (**Ctrl+E**) saves all filtered rows in their current order. In **Port overview**, it saves the entire selected table for that device. During a check, the export captures the results so far.

Both languages use UTF-8 with a byte order mark (BOM) and a semicolon delimiter. RustyIPScanner writes a temporary file in the destination folder and replaces an existing CSV only after the write succeeds.

Click a copy icon to put the IP address on the clipboard. When copying or exporting text that resembles a spreadsheet formula, RustyIPScanner adds a leading apostrophe.

RustyIPScanner keeps device lists and profile choices in memory. Only a manual export saves a list to disk. Handle customer data in CSV files and on the clipboard according to the customer’s requirements.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| **F5** | Start or stop a scan. |
| **Esc** | Stop the current check or return from the port overview when idle. |
| **Ctrl+P** | Choose a profile for the list or, in the port overview, for the selected device. |
| **Ctrl+L** | Select an adapter. |
| **Ctrl+Shift+L** | Choose a language. |
| **Ctrl+,** | Open options. |
| **Ctrl+F** | Focus the device search field. |
| **Ctrl+K** | Toggle compact rows. |
| **Ctrl+M** | Toggle the map and, when available, the sidebar. |
| **Up** / **Down** | Move the selection by one row. |
| **Page Up** / **Page Down** | Move through the list one page at a time. |
| **Ctrl+C** | Copy the selected IP address or the selected text in the search field. |
| **Enter** | In the device list, select the first visible row if none is selected. Otherwise, check or open the selected device’s web interface. |
| **Ctrl+E** | Export CSV. |
| **F1** | Open help. |
