# Security

[Project overview](README.md) · [Release checklist](docs/release.md) · [Deutsch](docs/de/security.md)

## Defender review

**23 December 2026 · Microsoft analysis pending.** Public Windows downloads are paused. The maintainer reports that the alert no longer appears on one computer after a local security intelligence refresh. This observation does not resolve the earlier detection. No final determination is available.

| Reference | Value |
| --- | --- |
| File | `RustyIPScanner-0.5.0-rc.2-x64.exe` |
| Size | 1,050,624 bytes |
| Signature | No embedded Authenticode signature |
| SHA-256 | `0b193a1f13bf3f2249d6e9e02d3fe10aa03d9c973e826c0fcbf29457c9da60b5` |
| Application source | `de526eb55c54bdc4ee2160636d435963df006a2e` |
| Reported detection | `Trojan:Win32/Wacatac.C!ml` |

Defender reported the EXE inside the earlier download ZIP. The user reported downloading it without launching it. The original download on that computer has no independent hash on record. A locked rebuild from the corresponding source in the same Linux toolchain reproduced the archived Windows executable byte for byte. Matching bytes identify the build. They cannot establish its safety.

An earlier report for **0.4.0** relates to a different file and remains separate. No previous release serves as a fallback download.

## What to do if a file is flagged

If security software flags a file, leave it quarantined. Do not run it or add an exclusion. If you already allowed a threat in Windows Security, review **Virus & threat protection → Allowed threats** and revoke the allowance. Update security intelligence and run a full scan. On managed systems, involve the responsible security team.

When reporting a detection, include the application version, Windows version, detection name, security intelligence version, timestamp and SHA-256 when available without restoring the file. Only submit files you have permission to share.

[Windows Security guidance](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/virus-and-threat-protection-in-the-windows-security-app) · [Microsoft file analysis](https://www.microsoft.com/en-us/wdsi/filesubmission)

## Following up with Microsoft

Use the [Microsoft submission portal](https://www.microsoft.com/en-us/wdsi/filesubmission) to check the existing case. Compare the verdict with the **EXE** digest above. The ZIP has a different digest. Retain the report privately and record the result for the exact build before a release decision. Never publish submission credentials or personal case details.

## What the application accesses

- At startup, the app reads local adapters and the Windows neighbor table. Active discovery requires a user action. The scope is the directly connected private IPv4 network.
- Optional name resolution can contact the configured DNS servers. The offline MAC lookup uses the bundled IEEE registry data.
- The fixed TCP checks do not submit credentials. A successful connection only establishes reachability. It provides no assurance about the service’s identity or its certificate.
- Web actions pass a numeric IPv4 address to the default browser over HTTP or HTTPS. The browser handles redirects and certificate validation. Avoid entering sensitive credentials on unfamiliar devices.
- A remote Windows inventory requires explicit confirmation. The embedded [PowerShell script](src/inventory.ps1) runs locally under the signed-in account. It uses Kerberos to query the selected device. It does not ask for passwords or change permissions, WinRM settings or firewall rules.
- The app leaves Defender settings unchanged. Scan history stays in memory. An explicit language preference saves a two-letter code in the local user profile. CSV exports and clipboard contents can include sensitive device information.

## Report a security issue privately

Use **Security → Report a vulnerability** if the repository has [private vulnerability reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) enabled. Otherwise, ask the maintainer for a private contact channel without disclosing technical details publicly.

Keep customer records, internal hostnames, credentials, complete event logs and suspect files out of public issues.
