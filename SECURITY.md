# Security

[Project overview](README.md) · [Release checklist](docs/release.md) · [Deutsch](docs/de/security.md)

## Known detection

Microsoft Defender flagged a reported copy of version 0.4.0. Its SHA-256 digest matched both the archived executable and a rebuild from the corresponding source. This identifies the reported build. The reason for the detection remains unresolved.

The 0.5.0-rc.2 candidate is unsigned. Native Windows testing and a Defender check of the exact candidate are still pending. A matching checksum alone cannot establish that a file is safe.

If security software flags a file, leave it quarantined. Do not run it or add an exclusion. If you already allowed a threat in Windows Security, review **Virus & threat protection → Allowed threats** and revoke the allowance. Update security intelligence and run a full scan. On managed systems, involve the responsible security team.

When reporting a detection, include the application version, Windows version, detection name, security intelligence version, timestamp and SHA-256 when available without restoring the file. Only submit files you have permission to share.

[Windows Security guidance](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/virus-and-threat-protection-in-the-windows-security-app) · [Microsoft file analysis](https://www.microsoft.com/en-us/wdsi/filesubmission)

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
