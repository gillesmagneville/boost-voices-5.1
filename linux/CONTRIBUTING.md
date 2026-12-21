# Contributing to Boost voices 5.1

🇫🇷 [Version française](CONTRIBUTING.fr.md)

Thank you for your interest in contributing to **Boost voices 5.1**.

Contributions of all kinds are welcome: bug reports, feature requests, listening reports on real films, documentation improvements, translations and code.

This repository is the Linux version. The Windows version is a separate project, [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows): bug reports and contributions about Windows belong there.

By taking part in this project, you agree to follow its [Code of Conduct](CODE_OF_CONDUCT.md).

To report a **security problem**, please do not open a public Issue: follow the [Security Policy](SECURITY.md).

## Reporting Bugs

If you discover a bug, please open an Issue on GitHub and provide as much information as possible:

- Operating system and version, graphics card;
- Boost voices version (*About* tab, or `boost-voices --version`) and how you installed it (`.deb`, AppImage, built from source);
- steps to reproduce the problem;
- expected and actual behaviour;
- **the log**: the *Copy the log* button puts the whole log in the clipboard. It shows on which device the separation ran and why.

A sound problem is easier to understand with the timestamp of a passage and, if you may share it, a short excerpt.

## Suggesting Enhancements

Suggestions are welcome. Before opening a new Issue, please check whether the feature has already been requested, and explain the problem you are trying to solve, why the proposed solution would help, and possible alternatives.

## Contributing Code

1. Fork the repository.
2. Create a feature branch.
3. Keep your changes focused on a single feature or bug fix.
4. Run `cargo test` and try the program on a film before submitting.
5. Submit a Pull Request with a clear description of your changes.

## Working method

The maintainer works as for Planche-Contact:

- **Nothing is pushed directly to `main`.** Each change has its own branch, named after its kind: `fix/…`, `feat/…`, `docs/…`, `chore/…`, `ci/…`, and `release/X.Y.Z` for a release.
- **One pull request per change**, with a [Conventional Commits](https://www.conventionalcommits.org/) title: `fix(ui): …`, `feat(pipeline): …`, `docs: …`, `chore: …`, `ci: …`, `release: X.Y.Z`. The maintainer reviews and merges it (squash merge: the title becomes the commit of `main`, with the number of the pull request).
- The workflow builds and tests every pull request. A change that alters what the user sees adds its lines to the `[Unreleased]` section of `CHANGELOG.md` and `CHANGELOG.fr.md`.
- Versions follow SemVer: patch (`1.2.3` → `1.2.4`) for fixes, minor (`1.3.0`) as soon as there is a new feature, major for an incompatible change.
- A change to the audio processing is made in [boost-voices-5.1-windows](https://github.com/gillesmagneville/boost-voices-5.1-windows) too, ideally in two pull requests that point to each other.
- An AI assistant (Claude) works the same way: it opens the pull request, never merges it, and never publishes a release.

## Publishing a release

1. On a `release/X.Y.Z` branch, set the version everywhere it is written: `tools/set-version.sh X.Y.Z`. It also turns the `[Unreleased]` (`[Non publié]`) section into the section of the release, dated today, and opens a new empty one above it.
2. Check the notes that will be published, `tools/release-notes.sh X.Y.Z` (it fails if a section is missing or empty), and `tools/set-version.sh --check`.
3. Open the pull request `release: X.Y.Z`; the maintainer merges it.
4. On `main`, the workflow builds and tests everything, then prepares a **draft** release `vX.Y.Z` with the `.deb` and the AppImage, their `.sha256` and the notes (English, then French). Pushing the tag yourself (`git tag vX.Y.Z && git push origin vX.Y.Z`) does the same.
5. The maintainer reviews the draft on the Releases page, tries it, then **publishes** it: this creates the tag `vX.Y.Z` on the commit that was built.

As long as the draft is not published, each new push to `main` replaces it with the latest build. A published release is never changed by the workflow. The workflow fails if `VERSION`, `Cargo.toml`, `Cargo.lock`, the READMEs and the AppStream metadata disagree, or if a CHANGELOG lacks the section of `VERSION`.

The version is only set by `tools/set-version.sh`. For a local package, use `./build-deb.sh --no-version-change` (its version questions change `VERSION` alone, which the workflow then refuses).

## Coding Guidelines

- Rust 2024 edition, formatted with `cargo fmt`; no new warnings from `cargo build`.
- Keep the code readable and commented where the *why* is not obvious (audio processing choices in particular).
- Every text shown to the user goes through `t("...")` or `tf("...", &[...])` (see Translations).
- The audio processing must stay identical between the window, the excerpt and the command line: it lives in `src/pipeline.rs` and `src/dsp.rs`, never in `src/ui.rs`.

## Documentation

The project documentation (`README.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md` and `PROJECT_CONTEXT.md`) is bilingual: the English version is the default file (`X.md`) and the French version sits next to it (`X.fr.md`). When you change one of them, please update the other too, or say so in your Pull Request.

The user manual (`docs/boost-voices-manual*.html`) exists in four languages: French (`boost-voices-manual.html`), English (`.en.html`), German (`.de.html`) and Spanish (`.es.html`).

## Translations

The interface is available in English, French, German and Spanish. The English text in the source code is the key; the translations live in `src/locales/` (`fr.rs`, `de.rs`, `es.rs`). The test `every_text_is_translated` (`cargo test`) checks that every text of the sources is translated in every language, with the same `{placeholders}`, and that no translation is left unused.

The French interface says "tu", the German one "Sie", the Spanish one "usted". New languages are welcome: add a file in `src/locales/`, then the language in `src/i18n.rs`.

## Questions

If you have questions, feel free to open a GitHub Issue.

## License

By contributing to this project, you agree that your contributions will be distributed under the GNU GPL v3.0 license (GPL-3.0-only).

The Code of Conduct is the Contributor Covenant 3.0, adapted for this project, and is distributed under its own license, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
