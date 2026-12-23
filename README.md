# <img src="assets/mark.svg" width="32" height="32" alt=""> RustyIPScanner

**Portable LAN inventory for Windows x64** · Rust · 0.5.0-rc.2

[User guide](docs/usage.md) · [Build and test](docs/development.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [Deutsch](docs/de/README.md)

RustyIPScanner shows which devices have responded on your local IPv4 network and which ones Windows only remembers from its neighbor cache. Select a device to see its MAC vendor, response time and TCP results alongside the network map.

> [!IMPORTANT]
> This is a release candidate. A Microsoft Defender detection reported for version 0.4.0 remains unresolved. The 0.5.0-rc.2 build is unsigned and still needs native Windows testing and a Defender check. See the [security notes](SECURITY.md) and [release checklist](docs/release.md) before deployment.

![The device list, network map and TCP results for an example NAS in RustyIPScanner](docs/preview.png)

*Preview with sample data. The Windows application may render fonts differently.*

## What it does

- **Local discovery** shows ICMP responses, reachable ARP neighbors and cached entries separately. The **New** filter highlights changes since the last complete scan in the current session.
- **Offline vendor lookup** uses 59,438 MAC prefixes from four IEEE registries. The prefix owner may be the adapter vendor. Locally assigned addresses are marked separately.
- **TCP profiles** cover web, standard and database ports. Connection results distinguish refusals, timeouts, errors and cancelled checks. Service names are hints.
- **Device details** include links to available web interfaces. An optional Windows inventory lists TCP listeners and UDP bindings.
- **CSV export** saves the filtered device list or the selected device’s port table. Scan history stays in memory.

## Build from source

This repository contains source code and the embedded vendor database. For a Windows build, use an x64 Visual Studio developer shell with the Windows SDK and the Rust MSVC toolchain.

~~~powershell
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
~~~

The executable will be in `target\x86_64-pc-windows-msvc\release\rustyipscanner.exe`. The [development guide](docs/development.md) covers the full test suite, the GNU cross-build and the vendor database. The application requires no installer or elevation prompt.

## Quick start

Use only a local network you own or have permission to inspect. Choose the correct adapter before starting. Discovery covers the directly connected private IPv4 subnet, capped at the local /24. A missing response does not prove that an address is free.

1. Choose a **Ports** profile. **Web** is selected by default. Choose **Off** for device discovery alone.
2. Press **F5** to start and **Esc** to stop. Click a column heading to sort. Press **Ctrl+F** to search by name, address, vendor or a reachable port such as `port:443`.
3. Double-click a device to open its web interface in the default browser. HTTPS takes priority. If web results are missing, the app checks that device first.
4. Press **Ctrl+E** to export the current view. Treat the clipboard and exported lists as confidential.

The [user guide](docs/usage.md) explains the status labels, Windows inventory permissions, network limits and shortcuts.

## Language

Choose **DE / EN** in the status bar or press **Ctrl+Shift+L**. **Automatic (Windows)** uses German for a German Windows display language and English otherwise. A manual selection saves only `de` or `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Returning to automatic mode removes the file.

CSV headers and copied labels follow the selected language. Both modes use UTF-8 with a byte order mark and a semicolon delimiter.

## GitHub Pages

Open [docs/index.html](docs/index.html) locally to preview the bilingual landing page. To publish it, follow the [GitHub Pages instructions](docs/development.md#project-website-on-github-pages). The site uses local fonts and images and requires no build step.

## Project information

[Release checklist](docs/release.md) · [Third-party licenses](licenses/) · [Dependency notices](assets/dependencies.txt) · [Inter font license](docs/site/Inter-OFL.txt) · [IEEE sources and checksums](assets/ieee.txt)

The project’s own source code has no license assigned yet. The third-party notices apply to their respective components.
