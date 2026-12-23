# Changelog

🇫🇷 [Version française](CHANGELOG.fr.md)

All notable changes to **Boost voices 5.1**, for Linux and Windows, will be documented in this file.

The project follows the recommendations of **Keep a Changelog** and **Semantic Versioning (SemVer)** as closely as possible. Since 1.3.0, Linux and Windows share one version number and one release. The earlier history of each system is in [linux/CHANGELOG.md](linux/CHANGELOG.md) (up to 1.2.3) and [windows/CHANGELOG.md](windows/CHANGELOG.md) (up to 1.2.1).

## [Unreleased]

## [1.4.1] - 2026-12-23

### Changed

- **Clean up** now confirms what it did: a message says that the work files of the film, named in it, have been cleaned up. Until now only the small status line said "Work files deleted.", without the name of the film.

## [1.4.0] - 2026-12-22

### Added

- **Portable version for Windows**: `boost-voices-X.Y.Z-windows-portable.zip`, published with each release next to the installer. Unzip it anywhere (a USB stick too) and run `BoostVoices.exe`: nothing to install, nothing left in the system once the folder is deleted (except the settings and work files, as for the installed version). The workflow unzips it and starts it on Windows before each release.

### Changed

- The Linux version gets the same number (no change to the Linux program), so that both systems keep one version.
- README: new sections *Why use it?*, *What makes it different?* (with a comparison table), contents, roadmap and contributing.

## [1.3.0] - 2026-12-21

### Changed

- **One project for Linux and Windows.** The former repositories boost-voices-5.1-linux and boost-voices-5.1-windows are merged into [boost-voices-5.1](https://github.com/gillesmagneville/boost-voices-5.1), with their history: one version number, one release with the `.deb`, the AppImage and the Windows installer, one set of documents.
- The Windows version goes from 1.2.1 to 1.3.0 and the Linux version from 1.2.3 to 1.3.0, with no change to the program: the fixes of Linux 1.2.2 and 1.2.3 (thumbnails of the GTK file chooser) only concern Linux.
- The *About* tab, the package metadata and the installer now point to the new repository.
