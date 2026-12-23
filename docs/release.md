# Release checklist

[Overview](../README.md) · [Build and tests](development.md) · [Security](../SECURITY.md) · [Changelog](../CHANGELOG.md) · [German edition](de/release.md)

Use this checklist to record what has been verified before marking a build as stable. Keep the prerelease designation while any required checks remain open.

## Source and workflow

- [ ] Choose a license for the project code. Review third-party notices and the redistribution terms for the IEEE registry data. Publishing a repository does not grant an open-source license.
- [ ] Confirm that the repository includes the project files, hidden configuration files and the `.github` directory. Before the first push, check for customer data, credentials, private keys and local build artifacts.
- [ ] Enable private vulnerability reporting in the repository or provide a confidential reporting channel.
- [ ] Confirm that both jobs in [Build and verify](../.github/workflows/check.yml) pass on the intended commit. The workflow publishes no files.

## Windows and application behavior

- [ ] Check the intended build in an isolated Windows x64 environment with current security intelligence. If the file is flagged, stop and resolve the detection with the security vendor. Do not add an exclusion.
- [ ] Launch and exit the app as a standard user. Confirm that the window remains usable without a selected adapter.
- [ ] On Windows 10 and 11, test 100%, 125% and 150% display scaling. Move the window between monitors and check the search field, buttons, detail view and row selection.
- [ ] In an authorized test network, compare results with a known inventory. Distinguish cached entries, the local computer, unresponsive devices and randomized MAC addresses.
- [ ] Change filters while a scan runs, cancel repeatedly and switch adapters. Verify that stale device names and pending browser actions never carry over to another target.
- [ ] Confirm that the browser opens only after a deliberate user action. Leave the default browser and its certificate checks unchanged.
- [ ] Test the local Windows port inventory. Decline the first remote query. If a remote test is needed, use only an approved test computer with the required read permissions. Keep existing security policies in place.
- [ ] Test CSV export with accented characters, a locked destination and an existing file. Check how exports and clipboard rows handle names that resemble spreadsheet formulas.

## Languages and exports

- [ ] Test automatic selection in a fresh user profile. A German Windows display language should produce a German interface. Test English and one other display language and confirm that both produce an English interface.
- [ ] Open the selector using **DE** or **EN** in the status bar, **Language / Sprache** in the options menu and **Ctrl+Shift+L**. Confirm that **Ctrl+L** still opens the adapter selector.
- [ ] Select each language manually and restart after each change. The file `%LOCALAPPDATA%\RustyIPScanner\language.txt` should contain only `de` or `en`. Returning to **Automatic (Windows)** should remove the file and restore the default language selection.
- [ ] Test a profile where the preference cannot be written. The app should remain usable and the change should apply only to the current session.
- [ ] Check both languages at the minimum window size and at each display scaling level. Check buttons, menus, help, status messages, confirmations and errors for readability. Changing the language with a device selected must not trigger a device action.
- [ ] Export the same test data in both languages. Check labels in the device list, port view and copied row. Addresses and port numbers should match. Both CSV files should use UTF-8 with a byte order mark and a semicolon delimiter.
- [ ] Verify that the [English overview](../README.md) and [German overview](de/README.md) link to each other and show the corresponding [English](preview.png) and [German](de/preview.png) previews.

## Release files

- [ ] Resolve the reported Defender detection for the earlier version. For the final executable, record the Defender scan date, SHA-256 hash and security intelligence version. Resolve any security alerts before release.
- [ ] If a code-signing certificate is available, sign the final binary and verify its signature. Keep private keys out of both the repository and the ZIP archive.
- [ ] Recompute the checksum of the actual release file after every change, including signing. Compare a freshly downloaded copy with the published checksum.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\RustyIPScanner-0.5.0-rc.2-x64.exe
Get-AuthenticodeSignature -LiteralPath .\RustyIPScanner-0.5.0-rc.2-x64.exe
```

- [ ] Record the tag, version, verification status and Windows versions actually tested. Publish the verified EXE and its matching checksum together as release assets. Keep the prerelease label if any tests are pending.

[GitHub licensing](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository) · [Microsoft file analysis](https://www.microsoft.com/en-us/wdsi/filesubmission) · [Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool)
