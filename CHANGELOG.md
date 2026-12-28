# Changelog

🇫🇷 [Version française](CHANGELOG.fr.md)

All notable changes to **Boost voices 5.1**, for Linux and Windows, will be documented in this file.

The project follows the recommendations of **Keep a Changelog** and **Semantic Versioning (SemVer)** as closely as possible. Since 1.3.0, Linux and Windows share one version number and one release. The earlier history of each system is in [linux/CHANGELOG.md](linux/CHANGELOG.md) (up to 1.2.3) and [windows/CHANGELOG.md](windows/CHANGELOG.md) (up to 1.2.1).

## [Unreleased]

## [2.4.1] - 2026-12-28

### Fixed

- **New track ahead of the picture**: when the original track starts after the picture, or has holes, the new track lost that silence and played too early, by a fixed delay or by more after each hole. It now keeps both, and follows a track stretched in MKVToolNix to the end. This defect has existed since the first version; excerpts did not show a late start, only the export of the whole file did. When a file separated by an earlier version is exported again, the program checks it and separates the voices again only if they were out of step.

## [2.4.0] - 2026-12-28

### Added

- **Analyse and adjust**: an optional button for those who do not want to look for the settings. The program finds the dialogue in up to 60 samples spread over the file, measures the voices and the ambiance, then suggests settings according to the original track (mono, stereo, 5.1 or 7.1). A window explains what was found and shows each setting that would change: you accept or keep yours, and can change everything afterwards. It takes a few minutes, once per file, and does not make the export longer. On the Linux command line: `--auto`.

## [2.3.1] - 2026-12-27

### Changed

- **“File to process” instead of “Film”** in the main window: the program also processes other videos and sound recordings without picture. The text of the empty field, the other windows, the tooltips, the messages and the log also speak of a file, or of a video where the picture matters. So do the About tab, the installer, the manuals and the documentation.

## [2.3.0] - 2026-12-27

### Added

- **Quiet and loud voices**: two new settings work line by line. “Raise the quiet voices” brings the quiet or whispered lines closer to the others, “Lower the loud voices” does the same for shouts, each by the share you choose (0 to 100 %, at most 10 dB). Some difference is left between the lines, so that the dialogue does not become uniform. Both are at 0 % by default: the levels of your films do not change until you choose otherwise. On the Linux command line: `--raise-quiet` and `--lower-loud`.
- **All the work files can be cleaned up at any time**: ☰ › “Work files…” lists every film that still has some, including those of earlier versions and of films moved or deleted, and cleans up the ticked films or all of them, after a confirmation. A film being processed cannot be cleaned up. When the work folder has been changed, the original one is listed too, also when closing.

### Changed

- **More faithful excerpts**: before the whole film is separated, the voice level of an excerpt is no longer measured on that excerpt alone but on short samples of the whole film. A whispered or shouted scene is therefore heard at about the level it will have in the exported film. The first excerpt of each film takes longer, only once.

### Fixed

- **Quiet voices missed by the separation**: below a certain level, the model found no voice at all, and whispers, or even the ordinary dialogue of a film with a low sound level, went whole into the ambiance, which is lowered. Each block is now raised before the model and brought back to its level afterwards. A film already separated keeps its separation; to benefit from this, click “Clean up” and process it again. A separation begun with an earlier version and not finished starts again from the beginning.
- **Error messages of the graphics card on Windows**: the log showed "ONNX Runtime : `<decode error>`" and unreadable accents when a variant of the model was refused during the speed test. It now says that this variant is not compatible with the graphics card and is set aside, with no effect on the result, with the text of Windows and its accents.

## [2.2.1] - 2026-12-26

### Fixed

- **File chooser on Linux**: its texts follow the language chosen in the Preferences, and no longer only that of the system (if the system has them in that language).

## [2.2.0] - 2026-12-26

### Added

- **Names and languages of the tracks**: the “Track names…” button opens a window to change the name and the language of each track of the output file (picture, new track, original audio tracks, subtitles), or to remove a useless name. The original film is not changed. The names can still be changed when the settings are locked, without separating the voices again, and are kept with the work files of the film. The window warns when the chosen format does not keep them well. On the Linux command line: `--track-name` and `--track-language`.

### Fixed

- **Names of the tracks in MP4 and MOV**: they are also written where other players look for them, and the names of the tracks of an MP4 film are taken up when somebody named them.
- **Languages in MOV**: Swedish, Croatian, Serbian, Slovak and Irish were not kept.

## [2.1.0] - 2026-12-26

### Added

- **Saved logs**: after each processing, whether it succeeded, failed or was stopped, a window offers to save the log; nothing is kept without your agreement. “Saved logs…” opens them again, next to the main window, and deletes some or all of them. A clean-up of the work files does not delete them.
- **Settings in the log**: each task starts with the film, the track and every setting used, with the original value of those you changed.

### Changed

- **Date in the log**: each line of the log shows the date as well as the time, in the window and in the saved file.
- **The log follows the film**: it goes on as long as the film stays the same, and is cleared from the window when another film is processed. On Linux, it was cleared at every task; on Windows, never.
- **Main window without scrolling**: the settings are laid out in three columns and the window opens wider, so that they are all visible at a glance when the screen allows it, on Linux and Windows. The film and its audio track share a row, the excerpt and its buttons another. In a narrow window, the third column moves below the other two.

### Removed

- **“Prepare” button**: *Start the export* already separates the voices when needed, then writes the file. Settings are judged on an excerpt. A stopped export still resumes the separation where it was, and a separation made with *Prepare* in an earlier version is reused.

### Fixed

- **Channel names, formats and other lists on Windows**: they stayed in English when the window was in another language.

## [2.0.0] - 2026-12-26

### Added

- **Format of the output file**: MKV, MP4 or MOV for a film; MKA, FLAC, WAV, M4A, OGG or MP3 for sound without picture. The window says what the chosen format does not keep of the film. It can still be changed when the settings are locked. It also applies to the exported excerpt. On the Linux command line: `--format`, or the extension given to `--out`.
- **Number of channels**: 5.1 (default, as before), as in the original, stereo or 7.1. In stereo, for those who have no home cinema, the voices stay as loud as in 5.1. From a track with fewer channels, 7.1 is made up and brings nothing more to hear: the manual explains it. On the Linux command line: `--channels`.
- **7.1 tracks** can be processed.
- **The format is tried before the voice separation**: if the film does not fit in it, the program says so at once and advises MKV.

### Changed

- **“Format” is now called “Audio format”**, to tell it apart from the format of the file. The default name of the new track follows its number of channels.

### Fixed

- **New track placed far behind the picture in two more cases**: when an original audio track ends early or starts late (a commentary, for example), and when the film was already exported by a version before 1.5.0 that had misplaced its track. ffmpeg wrote the picture without waiting for the new track, up to two hours apart in a film that loaded forever on a Freebox Player Pop. Each original audio track is now read separately, and the gap stays at 0.1 s or less. Exporting such a film again also puts its earlier track back in place. The content of the tracks does not change.

## [1.7.0] - 2026-12-25

### Added

- **Work folder chosen in a window**: in the advanced settings, the “Choose…” button opens a dialog to choose a folder, with no path to type, and “Default folder” goes back to the original one.
- **Path of the separation model** shown in the advanced settings, read-only.
- **Manuals**: every setting is explained in detail (what it does, the effect of raising or lowering it, its original value), with a short glossary and a “Which setting to change?” table.
- **Length of the test excerpt**: choose it in the window, from 5 to 600 seconds (30 by default, kept for the next time). On the Linux command line: `--excerpt-length`.
- **Export the excerpt**: writes the excerpt to a file named `<film>-voice-test-<length>`, as the export would write the whole film, to try the settings on your television or amplifier before the full processing. An earlier excerpt is never replaced. On the Linux command line: `--export-excerpt`.
- **Clean-up offered when closing**: if work files are left, a window lists the films, with the space they take and how far their processing got. Films already exported are ticked in advance.

### Changed

- **One film, one set of settings**: as soon as the full processing begins, all the settings are locked, on Windows as on Linux, and stay so until the work files are cleaned up. When the same film is opened again, the window brings back the settings its processing began with. On Windows, they could still be changed during the processing. Listening to an excerpt locks nothing.
- **Clearer tooltips in the advanced settings**, with the effect of the setting in both directions and its original value. On Windows they show over the whole row, over the handle of the sliders, and over greyed-out controls too.
- **Wider advanced settings window**, with the settings grouped by theme. On Windows, its content was cut on the right.

### Fixed

- **Final levels at 0 dB on Windows**: the window wrote “-24.0 dB” next to a slider set at 0 dB (Centre and LFE, at start-up). The sound produced was right.
- **Ducking times on Linux**: steps of 0.05 s are now possible and shown.
- **Ticked boxes that looked empty on Linux**: with the light Ubuntu theme, a ticked box lost its colour and its tick when the settings were greyed out, so it looked unticked. The setting itself was right.

### Documentation

- **Graphics cards**: the Titan X Pascal has now been tried on Windows; the README and the manuals say that the gain depends on the model of the card as much as on its generation.

## [1.6.2] - 2026-12-25

### Fixed

- **The program always uses the separation model supplied with it.** An earlier version saved the path of the model in the settings, so the program could keep using an old copy, without its fp16 variants, and skip the speed test without a word. A path saved this way is no longer used and is named in the log, missing fp16 variants are too, and the "Model (bandit.onnx)" field is gone from the advanced settings.

### Documentation

- **Which graphics card?** The README and the manuals say from which model the program works (GTX 10xx on Linux, a DirectX 12 card on Windows) and what gain to expect from each generation, keeping what has been tried apart from what is expected.
- **Command installing the CUDA libraries (Linux) corrected**: it installed a version of cuDNN that no longer accepts GTX 10xx cards; it now asks for cuDNN 9.10. If you have a GTX 10xx and used the former command, run the new one.

## [1.6.1] - 2026-12-25

### Changed

- **ffmpeg without libdvdcss**: the ffmpeg shipped with the AppImage and with the Windows version no longer contains this library, which decrypts protected DVDs and which the program did not use. The sound and the formats read do not change. The `.deb` package still uses the ffmpeg of the system.

## [1.6.0] - 2026-12-25

### Added

- **Save as default**: keeps the current settings, advanced ones included, as your default settings. The program then always starts with them, and **Reset** offers to bring back yours or the original ones.
- **Forced subtitles shown by default**: if the film has forced subtitles in the language of the interface, they become the first subtitle track, marked "default" and "forced". **Keep the other subtitles** chooses whether the other tracks stay in the file. These choices are greyed out for a soundtrack without video, or when the film has no such subtitles. On the Linux command line: `--subtitles forced|forced-only|unchanged`.
- **README and manual**: the accessibility purpose of the program (people who are hard of hearing), the terms of legal use (necessary rights to the files, no circumvention of protection), the absence of any right to redistribute the transformed film, and local processing (no audio data sent to a server).

### Changed

- **Reset** is now under the voice settings, next to **Save as default**, and no longer changes the theme and the calculation precision chosen in the Preferences.
- The French interface now uses the formal **"vous"**, like the German and Spanish ones and the manuals.

### Fixed

- Films in MP4 with text subtitles could not be exported (ffmpeg refused this kind of subtitles in an MKV file): they are now converted to SRT.

## [1.5.0] - 2026-12-24

### Added

- **Bit rate of the new track**: a new setting next to the format, for AC3 and E-AC3. Three choices: **same as the original track**, **640 kb/s** or **448 kb/s**. On the Linux command line: `--bitrate source|640|448`. The log shows the bit rate written.

### Changed

- By default, the new track now takes the **bit rate of the processed track** instead of always 640 kb/s in AC3 (1024 kb/s in E-AC3), with a minimum of 384 kb/s. If it is above what the format allows (640 kb/s in AC3, 1024 kb/s in E-AC3), a window offers 640 or 448 kb/s for this film at the start of the export; on the command line, the highest one of the format is used. When the film does not state it, the bit rate is the same as before.
- In AC3 and E-AC3, the new track is always written at **48 kHz**, even if the original track is at 44.1 kHz.

### Fixed

- **New track placed far behind the picture in the file.** With infrequent (forced) subtitles, attached fonts or an embedded cover, ffmpeg wrote the picture without waiting for the new track: up to 15 minutes apart in a 15-minute test film. This can hinder players that read the file in order. The endless loading of some films seen on the Freebox Player Pop is still being investigated: this fix is not confirmed to solve it. These elements are now read separately and the gap stays at 0.2 s.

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
