# Development and testing

[Overview](../README.md) · [Usage](usage.md) · [Release checklist](release.md) · [German edition](de/development.md)

> [!WARNING]
> The [Defender reports](../SECURITY.md) for 0.4.0 and 0.5.0-rc.2 remain unresolved. Windows distribution and the GUI startup test are on hold. Do not launch the application or bypass security controls. Leave flagged files quarantined.

The commands below document the build and verification process. All paths are relative to the repository root.

## Build the reference executable on Linux

The reference build uses Rust 1.100.1, Cargo and the `x86_64-pc-windows-gnu` target. Install the Rust standard library for that target and the MinGW-w64 tools `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-windres`. The reference toolchain uses GCC 14 with POSIX threads and Binutils 2.44.

```sh
cargo fetch --locked
bash scripts/build-gnu.sh
```

The [build script](../scripts/build-gnu.sh) builds offline with the dependencies pinned in [Cargo.lock](../Cargo.lock). It remaps the local Cargo cache path to `/cargo`. The release settings are in [Cargo.toml](../Cargo.toml). The output is `target/x86_64-pc-windows-gnu/release/rustyipscanner.exe`.

The repository includes the compiled MAC registry. Building the executable requires neither Python nor the original IEEE files.

## Project website on GitHub Pages

Open [docs/index.html](index.html) directly in a browser to preview the site. It starts in English and includes a switch to German. The static site needs no build or external scripts. Keep `docs/.nojekyll` alongside the HTML file.

During the [Microsoft review](../SECURITY.md) the status link shows file details. The public download is disabled. The release tag and checksum fields in the HTML remain empty. A local configuration change or a new GitHub release cannot clear a reported digest. The review state is maintained in this repository. There is no automatic connection to the Microsoft case.

The Windows button supports approved stable releases and explicitly reviewed release candidates. It uses [public release metadata](https://docs.github.com/en/rest/releases/releases#get-a-release-by-tag-name) to check the repository, exact tag, publication status, release type, asset name, nonzero size and SHA-256. A candidate such as `vX.Y.Z-rc.N` requires a GitHub prerelease and the full version in the filename. A stable tag such as `vX.Y.Z` requires a stable release. The website never selects the latest release implicitly. A failed check leaves the download unavailable. A matching digest does not replace a security review.

Run `node --test tests/windows-download.test.js` to test the button with simulated release metadata.

A separate text link offers the source ZIP for commit `de526eb55c54bdc4ee2160636d435963df006a2e`. The snapshot was checked for program binaries and none were found. Keep archives and executables out of `docs/`. Never publish `docs/downloads/`.

Run `python3 tests/verify_pages.py` before pushing to `main`. GitHub Actions also runs this check for archives and executables under `docs/`. Pages publishes from the branch independently of CI, so a failed check cannot block publication.

Once the files are on GitHub, open **Settings → Pages** in the repository. Under **Source**, choose **Deploy from a branch**. Select `main` and `/docs`, then click **Save**. See [GitHub’s publishing guide](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).

For standard project URLs such as `https://owner.github.io/repository/`, the site derives the repository links from the URL. No username edits are needed. For a custom domain, set `<meta name="github-repository" content="owner/repository">` in `docs/index.html`, replacing `owner/repository` with the actual GitHub owner and repository name.

## Run local checks

Use Rust 1.100.1 with Cargo, Clippy and rustfmt, plus Python 3.11 or later. Once Cargo has fetched the dependencies, subsequent checks can run offline.

```sh
cargo fetch --locked
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
python3 tests/verify_pages.py
python tests/verify_snapshot.py
```

The [snapshot check](../tests/verify_snapshot.py) verifies the bundled database’s SHA-256 checksum, decodes its contents independently in Python and runs the full Rust test suite. It checks both ends of each address block against the Rust lookup. Comparing the snapshot with the original IEEE files is a separate step.

Run `cargo test --locked` for the regular Rust tests. This skips the separate registry comparison that needs external test data. Networking tests use simulated data. To generate SVG previews from sample data, set `RUSTYIPSCANNER_PREVIEW` to an existing directory before running the tests.

Run the PowerShell inventory test with simulated DNS and CIM responses to check the script’s syntax and result filtering.

```powershell
.\tests\Test-WindowsInventory.ps1
```

## Build and test on Windows

The Windows job uses an x64 developer shell with the Windows SDK, `rc.exe` on `PATH` and the Rust MSVC toolchain. These steps test and compile the code without opening the GUI.

```powershell
cargo test --locked
cargo build --locked --release
```

The [Build and verify workflow](../.github/workflows/check.yml) runs separate Linux and Windows jobs. The GUI startup test is suspended. All other checks remain active. The workflow publishes no binaries. MSVC and GNU builds produce different bytes. For a byte-for-byte comparison, use the same toolchain, target libraries, dependencies and build settings.

## Check both interface languages

By default, the app uses German when the Windows display language is German and English otherwise. A manual selection in **Language / Sprache** writes only `de` or `en` to `%LOCALAPPDATA%\RustyIPScanner\language.txt`. Choosing **Automatic (Windows)** removes the file.

[src/i18n.rs](../src/i18n.rs) handles language selection and storage. Use `tr` for fixed text and `tf!` for formatted text. [src/i18n/messages.rs](../src/i18n/messages.rs) groups background messages by key. Rendering these messages in the current language lets the interface update earlier results when the user switches languages.

When changing visible text, check the device list, port view, context menus, notices, errors, copied rows and CSV headers in both languages. CSV files use a semicolon delimiter in both languages. The [English preview](preview.png) and [German preview](de/preview.png) use simulated data. Follow the [release checklist](release.md) for native Windows testing.

## Update the offline MAC registry

The [snapshot record](../assets/ieee.txt) documents the source files, date and checksums. Place all four public CSV files in a directory named `ieee` for the commands below.

| IEEE registry | Source file |
| --- | --- |
| MA-L | [oui.csv](https://standards-oui.ieee.org/oui/oui.csv) |
| MA-M | [mam.csv](https://standards-oui.ieee.org/oui28/mam.csv) |
| MA-S | [oui36.csv](https://standards-oui.ieee.org/oui36/oui36.csv) |
| IAB | [iab.csv](https://standards-oui.ieee.org/iab/iab.csv) |

1. Run `python assets/oui.py ieee 2026-12-21`, replacing the example date with the new snapshot date. The generator retains prefixes and organization names and omits postal addresses.
2. Run `python tests/verify_ieee.py ieee` with the matching original CSV files and cached Cargo dependencies. This checks every entry and both boundary addresses of each block against the Rust lookup. Review affected test cases if assignments have changed.
3. Update the snapshot date in the documentation and program resources, then rebuild the executable.

## Source guide

| Files | Responsibility |
| --- | --- |
| `src/model.rs` | Address bounds, result comparison, sorting and CSV output |
| `src/engine.rs`, `src/net.rs`, `src/app.rs` | Discovery coordination, Windows networking and application state |
| `src/dashboard.rs`, `src/ui.rs`, `src/paint.rs`, `src/windows.rs` | Layout, controls, drawing and Windows integration |
| `src/services.rs`, `src/jobs.rs`, `src/connection.rs` | TCP profiles, result processing, Windows connection checks and local port tables |
| `src/inventory.ps1` | Script embedded as text in the EXE for a manually requested inventory of another Windows computer |
| `src/registry.rs` | Loads `assets/oui.bin` once, searches sorted prefix tables and shares the name table in memory |

[Third-party notices](../licenses/) cover Rust, windows-sys, windows-link, miniz_oxide and adler2. The executable includes additional notices as a resource.

Microsoft references include [GetExtendedTcpTable](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable), [GetExtendedUdpTable](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedudptable), [New-CimSession](https://learn.microsoft.com/powershell/module/cimcmdlets/new-cimsession) and [ShellExecuteW](https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-shellexecutew).
