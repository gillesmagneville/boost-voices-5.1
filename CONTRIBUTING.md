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
