# Changelog

[Project overview](README.md) · [Deutsch](docs/de/changelog.md)

## Website and release status · 2026-12-23

- Added bilingual status and file details with a copyable SHA-256. The [Microsoft review](SECURITY.md) is in progress. The status button opens those details during review.
- The direct Windows link checks the version, release type, repository, filename and digest for approved releases. The source archive stays separate.
- Added tests for pending reviews, draft releases, mismatched checksums, ambiguous assets and release candidates. Application code and build settings are unchanged.

## 0.5.0-rc.2 · 2026-12-23

- Added English and German throughout the application, including help, errors, CSV headers and clipboard labels. Both CSV formats keep the same column order and semicolon delimiter.
- Added a language menu in the status bar and options menu. Press **Ctrl+Shift+L** to open it. Switching languages preserves results, searches and the selected device.
- Added **Automatic (Windows)**. German display languages select German. All others select English. The app saves manual overrides in `%LOCALAPPDATA%\RustyIPScanner\language.txt` and removes the file when automatic mode is restored.
- Added English and German documentation with matching sample previews. The repository opens in [English](README.md). [German documentation](docs/de/README.md) is available separately.

## 0.5.0-rc.1 · 2026-12-23

- Adopted the RustyIPScanner name in the window, file properties, help and exports.
- Stopped late replies from changing a cancelled scan. Incomplete runs preserve the previous comparison baseline.
- Invalidated port results after a network change and discarded stale device names when a MAC address changed.
- Cancelled pending browser actions after selection or filter changes. Holding Enter no longer opens repeated browser windows.
- Distinguished unchecked, cancelled and inconclusive results in the details panel. Reports retain the database profile when a web check is added.
- Added confirmation before a remote Windows inventory query. Ambiguous DNS results, including additional IPv6 entries, stop the query. The helper process cannot outlive the application.
- Protected existing CSV files against incomplete writes. Clipboard rows and CSV exports now use the same handling for formula-like names.
- Added Windows and Linux checks in GitHub Actions. The workflow does not publish binaries.
