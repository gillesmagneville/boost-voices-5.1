# Contributing to Boost voices 5.1

🇫🇷 [Version française](CONTRIBUTING.fr.md)

Thank you for your interest in contributing to **Boost voices 5.1**.

Contributions of all kinds are welcome: bug reports, feature requests, listening reports on real videos, documentation improvements, translations and code.

This repository holds both versions: Linux in [`linux/`](linux/README.md), Windows in [`windows/`](windows/README.md). The audio processing is shared by both (see [ARCHITECTURE.md](ARCHITECTURE.md#what-must-change-together)).

By taking part in this project, you agree to follow its [Code of Conduct](CODE_OF_CONDUCT.md).

To report a **security problem**, please do not open a public Issue: follow the [Security Policy](SECURITY.md).

## Reporting Bugs

If you discover a bug, please open an Issue on GitHub and provide as much information as possible:

- operating system and version (Linux distribution or Windows version), graphics card and its driver version;
- Boost voices version (*About* tab, or `boost-voices --version` on Linux) and how you installed it (`.deb`, AppImage, Windows installer, built from source);
- steps to reproduce the problem;
- expected and actual behaviour;
- **the log**: the *Copy the log* button puts the whole log in the clipboard (and *Saved logs…* lets you copy an older one). It shows on which device the separation ran and why;
- on Windows, if the window closed by itself: the file `%TEMP%\boost-voices-app.log`.

A sound problem is easier to understand with the timestamp of a passage and, if you may share it, a short excerpt.

## Suggesting Enhancements

Suggestions are welcome. Before opening a new Issue, please check whether the feature has already been requested, and explain the problem you are trying to solve, why the proposed solution would help, and possible alternatives.

## Building

- **Linux**: see [linux/README.md](linux/README.md#building-from-source) (`cargo build` in `linux/`, then `build-deb.sh` and `build-appimage.sh`).
- **Windows**: see [windows/README.md](windows/README.md#building-from-source) (the engine is cross-compiled on Linux, the window is built on Windows, the installer on Linux).

The GitHub Actions workflow (`.github/workflows/build.yml`) builds and tests both on every pull request; its artifacts are the `.deb`, the AppImage and the Windows installer.

## Contributing Code

1. Fork the repository.
2. Create a feature branch.
3. Keep your changes focused on a single feature or bug fix.
4. Run the tests of the system you changed (`cargo test` in `linux/` or `windows/`, and the core tests of the Windows window), and try the program on a file before submitting.
5. Submit a Pull Request with a clear description of your changes.

## Working method

The maintainer works as for Planche-Contact:

- **Nothing is pushed directly to `main`.** Each change has its own branch, named after its kind: `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, and `release/X.Y.Z` for a release.
- **One pull request per change**, with a [Conventional Commits](https://www.conventionalcommits.org/) title: `fix(ui): …`, `feat(pipeline): …`, `docs: …`, `chore: …`, `ci: …`, `release: X.Y.Z`; the scope may name the system, e.g. `fix(linux): …`, `fix(windows): …`. The maintainer reviews and merges it (squash merge: the title becomes the commit of `main`, with the number of the pull request).
- The workflow builds and tests every pull request, for both systems, unless it only edits `.md` files. The Windows installer and zip of a pull request are hardly compressed, to save time: they are bigger than the published ones. A change that alters what the user sees adds its lines to the `[Unreleased]` section of `CHANGELOG.md` and `CHANGELOG.fr.md`, saying which system it concerns when it is only one.
- Versions follow SemVer and are **shared by Linux and Windows**: patch (`1.3.0` → `1.3.1`) for fixes, minor (`1.4.0`) as soon as there is a new feature, major for an incompatible change. A fix that concerns one system only still makes a release of both.
- A change to the audio processing is made once, in the same pull request, in `linux/src/` and `windows/engine/src/` (the CI checks that the shared modules are identical: `tools/check-shared-code.sh`).
- An AI assistant (Claude) works the same way: it opens the pull request, never merges it, and therefore never publishes a release.

## Publishing a release

1. On a `release/X.Y.Z` branch, set the version everywhere it is written: `tools/set-version.sh X.Y.Z`. It also turns the `[Unreleased]` (`[Non publié]`) section into the section of the release, dated today, and opens a new empty one above it.
2. Check the notes that will be published, `tools/release-notes.sh X.Y.Z` (it fails if a section is missing or empty), and `tools/set-version.sh --check`.
3. Open the pull request, titled exactly `release: X.Y.Z`. Merging it publishes the release: the maintainer merges it when the version is ready.
4. On `main`, the workflow builds and tests everything again. If all of it succeeds, on Linux and Windows, it **publishes** the release `vX.Y.Z` with the `.deb`, the AppImage, the Windows installer, the portable zip, their `.sha256` and the notes (English, then French). This creates the tag `vX.Y.Z` on the commit that was built, and starts no new build. Do not push the tag yourself.

An ordinary merge publishes nothing, and does not build everything again: its pull request has just been built and tested. A conflict between two pull requests that each passed on its own therefore shows in the next pull request, at the latest in that of the release, before anything is published. To build `main` at any time: *Actions → Build → Run workflow*.

If a job fails, nothing is published: after a passing failure (network…), use *Re-run failed jobs* on that run; otherwise, fix the problem and prepare the next version.

**If a published release is defective**, delete it on the Releases page and report the problem. Nothing publishes it again, unless its workflow run is re-run by hand. The fix is released under a new number, never the same one: some users may already have the defective files, and the tag stays on the old commit.

A published release is never changed by the workflow. The workflow fails if `VERSION`, `linux/Cargo.toml`, `linux/Cargo.lock`, `windows/engine/Cargo.toml`, `windows/Cargo.lock`, the READMEs and the AppStream metadata disagree, if a CHANGELOG lacks the section of `VERSION`, or if the title of the release pull request does not name `VERSION`.

The version is only set by `tools/set-version.sh`. For a local Linux package, use `linux/build-deb.sh --no-version-change` (its version questions change `VERSION` alone, which the workflow then refuses).

## Coding Guidelines

- Rust 2024 edition, formatted with `cargo fmt`; no new warnings from `cargo build`.
- C# (Windows window): built in code, without XAML pages; keep the engine's logic out of it (it only starts the engine and shows what it says).
- Keep the code readable and commented where the *why* is not obvious (audio processing choices in particular).
- Every text shown to the user goes through `t("...")` / `tf("...", &[...])` in Rust and `_t.T("...")` in C# (see Translations).
- The audio processing lives in `pipeline.rs`, `separate.rs`, `analysis.rs`, `balance.rs`, `dsp.rs`, `stft.rs`, `ffmpeg.rs`, `format.rs`, `work.rs` and `report.rs`, never in the window (`linux/src/ui.rs`, `windows/app/`); these files must stay identical in `linux/src/` and `windows/engine/src/`.

## Documentation

The project documentation is bilingual: the English version is the default file (`X.md`) and the French version sits next to it (`X.fr.md`). What concerns both systems is at the root (`README`, `CHANGELOG`, `CONTRIBUTING`, `CODE_OF_CONDUCT`, `SECURITY`, `PROJECT_CONTEXT`, `ARCHITECTURE`); what concerns one system only is in its folder (`linux/README.md`, `windows/README.md`, and the history of each version before 1.3.0 in `linux/CHANGELOG.md` and `windows/CHANGELOG.md`). When you change one language, please update the other too, or say so in your Pull Request.

The user manual exists for each system (`linux/docs/`, `windows/docs/`) in four languages: French (`boost-voices-manual.html`), English (`.en.html`), German (`.de.html`) and Spanish (`.es.html`).

## Translations

The interface is available in English, French, German and Spanish. The English text in the source code is the key; the translations live in `linux/src/locales/` and `windows/engine/src/locales/` (`fr.rs`, `de.rs`, `es.rs`; on Windows they serve both the engine and the window, which reads them with `boost-voices-engine strings`). The test `every_text_is_translated` (`cargo test`) checks that every text of the sources (and, on Windows, of the window's `.cs` files) is translated in every language, with the same `{placeholders}`, and that no translation is left unused. The test `no_text_escapes_the_translation` finds the texts written without `t(…)` or `T(…)`: translate them, or, for a name or a unit that is the same in every language, add them to its `NOT_TRANSLATED` list. It also refuses a call such as `t(label)`, whose text it cannot read. On Windows, the CI then checks that the engine and the real window show no English text in the other languages.

The interface uses the formal address in every language: "vous" in French, "Sie" in German, "usted" in Spanish (the test `formal_address` refuses the familiar forms it knows). The Windows installer has its own texts, in `windows/installer/installer.nsi`. New languages are welcome: add a file in both `locales/` folders, then the language in both `i18n.rs`.

## Questions

If you have questions, feel free to open a GitHub Issue.

## License

By contributing to this project, you agree that your contributions will be distributed under the GNU GPL v3.0 license (GPL-3.0-only).

The Code of Conduct is the Contributor Covenant 3.0, adapted for this project, and is distributed under its own license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
