# Release checklist

[Overview](../README.md) · [Build and tests](development.md) · [Security](../SECURITY.md) · [Changelog](../CHANGELOG.md) · [German edition](de/release.md)

> [!WARNING]
> **Windows distribution is on hold.** The [Defender reports](../SECURITY.md) for 0.4.0 and 0.5.0-rc.2 remain unresolved. Keep flagged files quarantined. Do not start the app, add exclusions or distribute a Windows build while the report for that build is open.

## Source and workflow

- [ ] Choose a license for the project code. Review third-party notices and the redistribution terms for the IEEE registry data. Publishing a repository does not grant an open-source license.
- [ ] Confirm that the repository includes the project files, hidden configuration files and the `.github` directory. Before the first push, check for customer data, credentials, private keys and local build artifacts.
- [ ] Enable private vulnerability reporting in the repository or provide a confidential reporting channel.
- [ ] Confirm that the Windows status button opens the review details and the actual download is disabled. Both `windows-release-tag` and `windows-sha256` in `docs/index.html` must stay empty during the hold.
- [ ] Confirm that a separate text link offers the source ZIP for `de526eb55c54bdc4ee2160636d435963df006a2e`. This snapshot was checked for program binaries and none were found.
- [ ] Run `python3 tests/verify_pages.py` before pushing. Keep archives and executables out of `docs/`. Never publish `docs/downloads/`. GitHub Pages deploys from `main` → `/docs` independently of CI.
- [ ] Confirm that both jobs in [Build and verify](../.github/workflows/check.yml) pass on the intended commit. The workflow publishes no files. The Windows GUI startup test is suspended. The other checks remain active.

## Conditions for resuming Windows tests

- [ ] Document the vendor decision for the exact executable under review. Track the unrelated historical report separately. A passing CI run does not clear a detection.
- [ ] Check the intended build in an isolated Windows x64 environment with current security intelligence. Record the date, SHA-256 and security intelligence version. If flagged, stop and resolve the detection with the security vendor. Do not add an exclusion.

## Functional tests after clearance

- [ ] Launch and exit the app as a standard user. Confirm that the window remains usable without a selected adapter.
- [ ] On Windows 10 and 11, test 100%, 125% and 150% display scaling. Move the window between monitors and check the search field, buttons, detail view and row selection.
- [ ] In an authorized test network, compare results with a known inventory. Distinguish cached entries, the local computer, unresponsive devices and randomized MAC addresses.
- [ ] Change filters while a scan runs, cancel repeatedly and switch adapters. Verify that stale device names and pending browser actions never carry over to another target.
- [ ] Confirm that the browser opens only after a deliberate user action. Leave the default browser and its certificate checks unchanged.
- [ ] Test the local Windows port inventory. Decline the first remote query. If a remote test is needed, use only an approved test computer with the required read permissions. Keep existing security policies in place.
- [ ] Test CSV export with accented characters, a locked destination and an existing file. Check how exports and clipboard rows handle names that resemble spreadsheet formulas.

### Languages and exports

- [ ] Test automatic selection in a fresh user profile. A German Windows display language should produce a German interface. Test English and one other display language and confirm that both produce an English interface.
- [ ] Open the selector using **DE** or **EN** in the status bar, **Language / Sprache** in the options menu and **Ctrl+Shift+L**. Confirm that **Ctrl+L** still opens the adapter selector.
- [ ] Select each language manually and restart after each change. The file `%LOCALAPPDATA%\RustyIPScanner\language.txt` should contain only `de` or `en`. Returning to **Automatic (Windows)** should remove the file and restore the default language selection.
- [ ] Test a profile where the preference cannot be written. The app should remain usable and the change should apply only to the current session.
- [ ] Check both languages at the minimum window size and at each display scaling level. Check buttons, menus, help, status messages, confirmations and errors for readability. Changing the language with a device selected must not trigger a device action.
- [ ] Export the same test data in both languages. Check labels in the device list, port view and copied row. Addresses and port numbers should match. Both CSV files should use UTF-8 with a byte order mark and a semicolon delimiter.
- [ ] Verify that the [English overview](../README.md) and [German overview](de/README.md) link to each other and show the corresponding [English](preview.png) and [German](de/preview.png) previews.

## Future release files after clearance

- [ ] Require independent review and explicit approval of the future public Windows x64 GitHub release. The main button may link only to the direct `.exe` download of the reviewed release. Keep release candidates marked as prereleases. A metadata match cannot grant approval.
- [ ] Use `node --test tests/windows-download.test.js` with simulated metadata to check that the button stays disabled for drafts, mismatched release types and missing or mismatched repository, tag, filename or SHA-256 metadata. See the [release criteria](development.md#project-website-on-github-pages).
- [ ] If a code-signing certificate is available, sign the final binary and verify its signature. Keep private keys out of both the repository and the ZIP archive.
- [ ] Recompute the checksum of the actual release file after every change, including signing. Compare a freshly downloaded copy with the published checksum.
- [ ] Document a Defender scan of the final file and resolve any alerts. Record the tag, version, verification status and Windows versions tested. Keep the prerelease label until all required checks pass.

[GitHub licensing](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository) · [Microsoft file analysis](https://www.microsoft.com/en-us/wdsi/filesubmission) · [Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)
