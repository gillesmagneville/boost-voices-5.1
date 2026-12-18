# Security Policy

🇫🇷 [Version française](SECURITY.fr.md)

Boost voices 5.1 for Windows is maintained by one person, on a voluntary basis. This page explains how to report a security problem and what you can expect in return.

## Supported versions

Only the **latest release** receives security fixes. If you use an older version, please update first: the releases are on the [Releases page](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases) and the changes are listed in the [CHANGELOG](CHANGELOG.md).

## Reporting a vulnerability

**Please do not report a vulnerability in a public Issue, Pull Request or discussion**: anyone could read it before a fix exists.

Report it privately, in one of these two ways:

1. **On GitHub**: open the [Security tab](https://github.com/gillesmagneville/boost-voices-5.1-windows/security) of the repository and click **Report a vulnerability**. Only you and the maintainer can see the report.
2. **By email**: write to [gilles@magneville.fr](mailto:gilles@magneville.fr) with the subject "Boost voices security".

Please include, as far as you can:

- the Boost voices version (shown in the *About* tab) and how you installed it (installer, or from the source code);
- your Windows version;
- a description of the problem and the steps to reproduce it;
- what you think the impact is;
- if the problem comes from a particular file, the file itself — only if you may share it.

## What to expect

These are goals, not guarantees, since there is only one maintainer:

- an acknowledgement of your report within **7 days**;
- an answer on whether it is considered a vulnerability, then news at least every few weeks until it is settled;
- a fix published in a **new release**, mentioned in the CHANGELOG; for a serious problem, a GitHub security advisory too;
- you are credited in the release notes, unless you prefer to stay anonymous.

Please keep the details private until a fixed version is available, so that users have the time to update.

## What is covered

Boost voices works on your computer, on your own films, and sends nothing anywhere. A report is relevant, for example, if:

- a film file, a file name or a settings file (`settings.json`) makes the program run code or read or write files it should not;
- the installer, the uninstaller or the registry entries they write (*Open with*, *Settings › Apps*) can be abused, for example to run code with another folder or user;
- the engine can be made to load a DLL or a program from an unexpected place;
- a file of a release does not match its published `.sha256` fingerprint;
- the build scripts accept a downloaded component (model, ONNX Runtime, DirectML, ffmpeg) whose fingerprint does not match.

## What is not covered

- A vulnerability inside a **component developed by someone else** (ffmpeg, ONNX Runtime, DirectML, the Windows App SDK, .NET…): please report it to that project. Do tell me if the version shipped with Boost voices is affected, so that I can update it.
- Problems that need a computer which is already compromised, or physical access to it.
- Ordinary bugs without security consequences: please open an [Issue](https://github.com/gillesmagneville/boost-voices-5.1-windows/issues) instead.

## Checking what you download

Download Boost voices only from the [Releases page](https://github.com/gillesmagneville/boost-voices-5.1-windows/releases) of this repository. Each file is published with its `.sha256` fingerprint (in PowerShell: `Get-FileHash boost-voices-X.Y.Z-setup.exe`, then compare). The installer is not signed, so Windows SmartScreen warns about it: check the fingerprint rather than trusting a copy found elsewhere. The Linux version is a separate project, [boost-voices-5.1-linux](https://github.com/gillesmagneville/boost-voices-5.1-linux), with its own [security policy](https://github.com/gillesmagneville/boost-voices-5.1-linux/blob/main/SECURITY.md): report a vulnerability of the Linux version there.
