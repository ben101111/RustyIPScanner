# <img src="assets/mark.svg" width="32" height="32" alt=""> RustyIPScanner

**Portable LAN inventory for Windows x64** · Rust · 0.5.0-rc.2

[User guide](docs/usage.md) · [Build and test](docs/development.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [Deutsch](docs/de/README.md)

RustyIPScanner shows which devices have responded on your local IPv4 network and which ones Windows only remembers from its neighbor cache. Select a device to see its MAC vendor, response time and TCP results alongside the network map.

> [!IMPORTANT]
> **Windows x64 · Microsoft review pending.** The portable 0.5.0-rc.2 EXE is unsigned. Public downloads are paused following a Defender report. Keep flagged copies quarantined. [Review status and SHA-256](SECURITY.md#defender-review) · [Release checklist](docs/release.md)

![The device list, network map and TCP results for an example NAS in RustyIPScanner](docs/preview.png)

*Preview with sample data. The Windows application may render fonts differently.*

## What it does

- **Local discovery** shows ICMP responses, reachable ARP neighbors and cached entries separately. The **New** filter highlights changes since the last complete scan in the current session.
- **Offline vendor lookup** uses 59,438 MAC prefixes from four IEEE registries. The prefix owner may be the adapter vendor. Locally assigned addresses are marked separately.
- **TCP profiles** cover web, standard and database ports. Connection results distinguish refusals, timeouts, errors and cancelled checks. Service names are hints.
- **Device details** include links to available web interfaces. An optional Windows inventory lists TCP listeners and UDP bindings.
- **CSV export** saves the filtered device list or the selected device’s port table. Scan history stays in memory.

## Windows download and source code

The [project website](docs/index.html) shows the release status, exact filename, size and SHA-256. After review and approval, the Windows button points directly to the matching EXE on GitHub Releases. The website does not start downloads automatically.

The separate **Source code (ZIP)** link points to commit `de526eb55c54bdc4ee2160636d435963df006a2e`. That archive contains the RC2 application sources without an executable. The current website and release checks live on `main`.

Discovery covers the directly connected private IPv4 subnet, capped at the local /24. A missing response does not prove that an address is free. See the [user guide](docs/usage.md) for permissions and limitations.

## Language

Choose **DE / EN** in the status bar or press **Ctrl+Shift+L**. **Automatic (Windows)** uses German for a German Windows display language and English otherwise. A manual selection saves only `de` or `en` in `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Returning to automatic mode removes the file.

CSV headers and copied labels follow the selected language. Both modes use UTF-8 with a byte order mark and a semicolon delimiter.

## GitHub Pages

Open [docs/index.html](docs/index.html) locally to preview the bilingual landing page. To publish it, follow the [GitHub Pages instructions](docs/development.md#project-website-on-github-pages). The site uses local fonts and images and requires no build step.

## Project information

[Release checklist](docs/release.md) · [Third-party licenses](licenses/) · [Dependency notices](assets/dependencies.txt) · [Inter font license](docs/site/Inter-OFL.txt) · [IEEE sources and checksums](assets/ieee.txt)

The project’s own source code has no license assigned yet. The third-party notices apply to their respective components.
