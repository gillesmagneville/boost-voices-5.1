// SPDX-License-Identifier: GPL-3.0-only

using System.Diagnostics;
using System.Reflection;
using System.Runtime.InteropServices;
using BoostVoices.Core;
using BoostVoices.Core.Engine;
using BoostVoices.Core.Localization;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Media;

namespace BoostVoices;

/// <summary>
/// Messages, file dialogs, advanced settings, preferences, and the Help and
/// About tabs. WinUI shows one dialog at a time: <see cref="_dialogOpen"/>
/// keeps a second one from being opened over it.
/// </summary>
public sealed partial class MainWindow
{
    private const string AuthorName = "Gilles MAGNEVILLE";
    private const string RepositoryUrl = "https://github.com/gillesmagneville/boost-voices-5.1";

    private bool _dialogOpen;
    private bool _askingAboutLog;

    // ---------------------------------------------------------- messages

    /// <summary>A message with an OK button; written to the log if another dialog is already shown.</summary>
    private async Task ShowMessageAsync(string title, string detail)
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            AppendLog($"{title} {detail}");
            return;
        }
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = title,
            Content = new TextBlock { Text = detail, TextWrapping = TextWrapping.Wrap, IsTextSelectionEnabled = true },
            CloseButtonText = _t.T("OK"),
            DefaultButton = ContentDialogButton.Close,
        };
        _dialogOpen = true;
        try
        {
            await dialog.ShowAsync();
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    /// <summary>A question; true when the user confirms with <paramref name="confirm"/>.</summary>
    private async Task<bool> ConfirmAsync(string title, string detail, string confirm, string? cancel = null)
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            return false;
        }
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = title,
            Content = new ScrollViewer
            {
                Content = new TextBlock { Text = detail, TextWrapping = TextWrapping.Wrap, IsTextSelectionEnabled = true },
                MaxHeight = 360,
            },
            PrimaryButtonText = confirm,
            CloseButtonText = cancel ?? _t.T("Cancel"),
            DefaultButton = ContentDialogButton.Close,
        };
        _dialogOpen = true;
        try
        {
            return await dialog.ShowAsync() == ContentDialogResult.Primary;
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    /// <summary>Whether to save the log of <paramref name="film"/>.</summary>
    private async Task<bool> AskSaveLogAsync(string film)
    {
        if (Content?.XamlRoot is null)
        {
            return false;
        }
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Save the log of the film “{film}”?", ("film", film)),
            Content = Ui.Text(_t.T("It holds the settings used and each step of the processing: useful to compare settings or to report a problem. If you do not save it, it is lost when another film is processed or when the program closes.")),
            PrimaryButtonText = _t.T("Save"),
            CloseButtonText = _t.T("Do not save"),
            DefaultButton = ContentDialogButton.Primary,
        };
        _dialogOpen = _askingAboutLog = true;
        try
        {
            return await dialog.ShowAsync() == ContentDialogResult.Primary;
        }
        finally
        {
            _dialogOpen = _askingAboutLog = false;
        }
    }

    /// <summary>
    /// Asks for the bit rate of the new track (the first line of
    /// <paramref name="question"/> is the title): "640", "448", or null when
    /// the user cancels.
    /// </summary>
    private async Task<string?> AskBitrateAsync(string question)
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            return null;
        }
        var parts = question.Split('\n', 2);
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = parts[0].Trim(),
            Content = new TextBlock { Text = parts.Length > 1 ? parts[1].Trim() : "", TextWrapping = TextWrapping.Wrap },
            PrimaryButtonText = "640 kb/s",
            SecondaryButtonText = "448 kb/s",
            CloseButtonText = _t.T("Cancel"),
            DefaultButton = ContentDialogButton.Primary,
        };
        _dialogOpen = true;
        try
        {
            return await dialog.ShowAsync() switch
            {
                ContentDialogResult.Primary => "640",
                ContentDialogResult.Secondary => "448",
                _ => null,
            };
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    /// <summary>
    /// Which defaults to restore, once the user saved some: true = the
    /// user's, false = the program's, null = cancelled.
    /// </summary>
    private async Task<bool?> AskWhichDefaultsAsync()
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            return null;
        }
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Which default settings?"),
            Content = new TextBlock
            {
                Text = _t.T("You saved your own default settings. Bring them back, or go back to the original settings of the program? Your saved settings are not deleted."),
                TextWrapping = TextWrapping.Wrap,
            },
            PrimaryButtonText = _t.T("My settings"),
            SecondaryButtonText = _t.T("Original settings"),
            CloseButtonText = _t.T("Cancel"),
            DefaultButton = ContentDialogButton.Primary,
        };
        _dialogOpen = true;
        try
        {
            return await dialog.ShowAsync() switch
            {
                ContentDialogResult.Primary => true,
                ContentDialogResult.Secondary => false,
                _ => null,
            };
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    /// <summary>
    /// Before quitting: the folders of the work files to delete (none: quit
    /// without cleaning up), or null when the user cancels.
    /// </summary>
    private async Task<IReadOnlyList<string>?> AskCleanUpAsync(IReadOnlyList<FilmFiles> films)
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            return [];
        }
        var (list, boxes) = FilmList(films);
        var panel = new StackPanel { Spacing = 12 };
        panel.Children.Add(Ui.Text(_t.T("The work folder still holds the files of these films. Tick those to clean up before quitting.")));
        panel.Children.Add(list);
        panel.Children.Add(Ui.Text(_t.T("After a clean-up, processing the film again starts from the beginning, voice separation included. The exported films are not deleted.")));
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Clean up the work files?"),
            Content = panel,
            PrimaryButtonText = _t.T("Clean up and quit"),
            SecondaryButtonText = _t.T("Quit without cleaning up"),
            CloseButtonText = _t.T("Cancel"),
            DefaultButton = ContentDialogButton.Close,
        };
        // Room for the three buttons in every language.
        dialog.Resources["ContentDialogMaxWidth"] = 760.0;
        NeedsATick(dialog, boxes);
        _dialogOpen = true;
        try
        {
            return await dialog.ShowAsync() switch
            {
                ContentDialogResult.Primary => Ticked(boxes),
                ContentDialogResult.Secondary => [],
                _ => null,
            };
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    /// <summary>
    /// A box to tick for each film that has work files, already ticked for
    /// those that need them no more, and greyed out for one being processed.
    /// </summary>
    private static (ScrollViewer List, List<CheckBox> Boxes) FilmList(IReadOnlyList<FilmFiles> films)
    {
        var list = new StackPanel { Spacing = 4, Padding = new Thickness(0, 0, 16, 0) };
        var boxes = new List<CheckBox>();
        foreach (var film in films)
        {
            var box = new CheckBox
            {
                Content = new TextBlock { Text = film.Description, TextWrapping = TextWrapping.Wrap },
                IsChecked = film.Finished,
                IsEnabled = !film.InUse,
                Tag = film.Folder,
            };
            AutomationProperties.SetName(box, film.Description);
            boxes.Add(box);
            list.Children.Add(box);
        }
        return (new ScrollViewer { Content = list, MaxHeight = 260 }, boxes);
    }

    private static List<string> Ticked(IEnumerable<CheckBox> boxes) =>
        boxes.Where(box => box.IsChecked == true).Select(box => (string)box.Tag).ToList();

    /// <summary>The first button of the dialog can be used while at least one box is ticked.</summary>
    private static void NeedsATick(ContentDialog dialog, List<CheckBox> boxes)
    {
        void Update() => dialog.IsPrimaryButtonEnabled = Ticked(boxes).Count > 0;
        foreach (var box in boxes)
        {
            box.Checked += (_, _) => Update();
            box.Unchecked += (_, _) => Update();
        }
        Update();
    }

    /// <summary>The folders of the work files to clean up, all of them or those of the ticked films; null when closed.</summary>
    private async Task<(bool All, IReadOnlyList<string> Folders)?> ChooseWorkFilesAsync(WorkFiles files)
    {
        if (_dialogOpen || Content?.XamlRoot is null)
        {
            return null;
        }
        var (list, boxes) = FilmList(files.Films);
        var panel = new StackPanel { Spacing = 12 };
        panel.Children.Add(Ui.Text(_t.T("The work files take {size} in all. Tick the films whose files you no longer need.", ("size", files.Total))));
        panel.Children.Add(list);
        panel.Children.Add(Ui.Text(_t.T("After a clean-up, processing the film again starts from the beginning, voice separation included. The exported films are not deleted.")));
        var cleanable = files.Films.Where(film => !film.InUse).Select(film => film.Folder).ToList();
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Work files"),
            Content = panel,
            PrimaryButtonText = _t.T("Clean up the ticked films"),
            SecondaryButtonText = _t.T("Clean up all"),
            IsSecondaryButtonEnabled = cleanable.Count > 0,
            CloseButtonText = _t.T("Close"),
            DefaultButton = ContentDialogButton.Close,
        };
        dialog.Resources["ContentDialogMaxWidth"] = 760.0;
        NeedsATick(dialog, boxes);
        _dialogOpen = true;
        try
        {
            return await dialog.ShowAsync() switch
            {
                ContentDialogResult.Primary => (false, Ticked(boxes)),
                ContentDialogResult.Secondary => (true, cleanable),
                _ => null,
            };
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    // ------------------------------------------------------ track names

    /// <summary>
    /// Shows the tracks of the output file with their names and languages;
    /// the changes go in <see cref="_trackEdits"/>. The dialog counterpart of
    /// linux/src/tracks_ui.rs.
    /// </summary>
    private async Task OpenTrackNamesAsync()
    {
        if (_dialogOpen || Busy || _probe is null || Content?.XamlRoot is null)
        {
            return;
        }
        SaveControls();
        var film = _film.Text.Trim();
        var arguments = FilmArguments("tracks", film);
        TrackNames? found;
        try
        {
            var result = await _engine.RunAsync(arguments);
            found = result.First<TrackNames>();
            if (found is null)
            {
                SetStatus(result.ErrorText, error: true);
                return;
            }
        }
        catch (EngineStartException e)
        {
            SetStatus(e.Message, error: true);
            return;
        }
        // Another film or a processing may have come meanwhile.
        if (_dialogOpen || Busy || _film.Text.Trim() != film)
        {
            return;
        }

        var languages = found.Languages;
        int LanguageIndex(string code) => Math.Max(0, languages.ToList().FindIndex(l => l.Code == code));
        var table = Ui.Columns(Ui.Pixels(230), Ui.Star(), Ui.Pixels(180));
        table.Padding = new Thickness(0, 0, 16, 0);
        var fields = new List<(NamedTrack Track, TextBox Name, ComboBox Language)>();
        var section = "";
        foreach (var track in found.Tracks)
        {
            var title = track.Kind switch
            {
                "video" => _t.T("Picture"),
                "subtitle" => _t.T("Subtitles"),
                _ => _t.T("Sound"),
            };
            if (title != section)
            {
                Ui.Rows(table, 1);
                Ui.Place(table, Ui.Title(title), row: table.RowDefinitions.Count - 1);
                if (section.Length == 0)
                {
                    // The titles of the columns, once.
                    Ui.Place(table, Ui.Title(_t.T("Name")), row: 0, column: 1);
                    Ui.Place(table, Ui.Title(_t.T("Language")), row: 0, column: 2);
                }
                section = title;
            }
            var usable = track.Kept && found.Editable;
            var name = new TextBox { Text = track.Name, MaxLength = 200, PlaceholderText = _t.T("No name"), IsEnabled = usable };
            var language = Ui.Combo(languages.Select(l => l.Label), LanguageIndex(track.Language));
            language.HorizontalAlignment = HorizontalAlignment.Stretch;
            language.IsEnabled = usable;
            ToolTipService.SetToolTip(name, _t.T("The name shown in the menus of players. Empty: the track has no name."));
            ToolTipService.SetToolTip(language, _t.T("The language of the track: many players use it to choose the sound and the subtitles by themselves."));
            AutomationProperties.SetName(name, $"{track.Label}, {_t.T("Name")}");
            AutomationProperties.SetName(language, $"{track.Label}, {_t.T("Language")}");
            Ui.Rows(table, 1);
            var row = table.RowDefinitions.Count - 1;
            Ui.Place(table, Ui.Text(track.Kept ? track.Label : $"{track.Label}\n{_t.T("(not in the output file)")}", dim: !usable), row);
            Ui.Place(table, name, row, column: 1);
            Ui.Place(table, language, row, column: 2);
            fields.Add((track, name, language));
        }

        var restore = new Button { Content = _t.T("Restore the original names"), IsEnabled = found.Editable };
        ToolTipService.SetToolTip(restore, _t.T("Puts back the names and languages of the film and, for the new track, the name of the advanced settings."));
        restore.Click += (_, _) =>
        {
            foreach (var (track, name, language) in fields)
            {
                name.Text = track.OriginalName;
                language.SelectedIndex = LanguageIndex(track.OriginalLanguage);
            }
        };
        var panel = new Grid { RowSpacing = 12, Width = 760 };
        foreach (var height in new[] { GridLength.Auto, GridLength.Auto, Ui.Star(), GridLength.Auto })
        {
            panel.RowDefinitions.Add(new RowDefinition { Height = height });
        }
        Ui.Place(panel, Ui.Text(_t.T("The names and languages that players show for each track of the output file. The original film is not changed, and neither is the sound.")), row: 0);
        if (found.Note.Length > 0)
        {
            Ui.Place(panel, Ui.Text("⚠ " + found.Note), row: 1);
        }
        // The tracks scroll on a small screen; the buttons stay visible.
        Ui.Place(panel, new ScrollViewer { Content = table, VerticalScrollBarVisibility = ScrollBarVisibility.Auto }, row: 2);
        Ui.Place(panel, restore, row: 3);
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Names of the tracks"),
            Content = panel,
            PrimaryButtonText = _t.T("OK"),
            IsPrimaryButtonEnabled = found.Editable,
            CloseButtonText = _t.T("Cancel"),
            DefaultButton = ContentDialogButton.Primary,
        };
        dialog.Resources["ContentDialogMaxWidth"] = 860.0;
        _dialogOpen = true;
        try
        {
            if (await dialog.ShowAsync() != ContentDialogResult.Primary)
            {
                return;
            }
        }
        finally
        {
            _dialogOpen = false;
        }
        var edits = new System.Text.Json.Nodes.JsonArray();
        foreach (var (track, name, language) in fields)
        {
            if (track.Edit(name.Text, languages[Math.Max(0, language.SelectedIndex)].Code) is { } edit)
            {
                edits.Add((System.Text.Json.Nodes.JsonNode)edit);
            }
        }
        _trackEdits = edits;
    }

    // ------------------------------------------------------ file dialogs

    private static readonly string[] FilmTypes = [".mkv", ".mp4", ".m4v", ".mov", ".avi", ".ts", ".m2ts", ".mka", ".ac3", ".eac3", ".dts", ".wav", ".flac"];

    /// <summary>The system dialog to choose a film; null when the user cancels.</summary>
    private async Task<string?> PickFilmAsync()
    {
        try
        {
            var picker = new Windows.Storage.Pickers.FileOpenPicker
            {
                SuggestedStartLocation = Windows.Storage.Pickers.PickerLocationId.VideosLibrary,
            };
            // A desktop application must tell the dialog which window owns it.
            WinRT.Interop.InitializeWithWindow.Initialize(picker, Handle);
            foreach (var type in FilmTypes)
            {
                picker.FileTypeFilter.Add(type);
            }
            var file = await picker.PickSingleFileAsync();
            return file?.Path;
        }
        catch (COMException)
        {
            return null;
        }
    }

    /// <summary>The system dialog to choose where to save the processed film.</summary>
    private async Task<string?> PickOutputAsync()
    {
        try
        {
            var picker = new Windows.Storage.Pickers.FileSavePicker
            {
                SuggestedStartLocation = Windows.Storage.Pickers.PickerLocationId.VideosLibrary,
                SuggestedFileName = Path.GetFileNameWithoutExtension(_output.Text.Trim()),
            };
            WinRT.Interop.InitializeWithWindow.Initialize(picker, Handle);
            // The current format first: it is the one the dialog proposes.
            var labels = _info?.FileFormatLabels(HasVideo) ?? [];
            foreach (var (format, label) in labels.OrderBy(f => f.Format != OutputFormat))
            {
                picker.FileTypeChoices.Add(label, ["." + format]);
            }
            if (labels.Count == 0)
            {
                picker.FileTypeChoices.Add(_t.T("Videos and audio"), [".mkv"]);
            }
            var file = await picker.PickSaveFileAsync();
            return file?.Path;
        }
        catch (COMException)
        {
            return null;
        }
    }

    /// <summary>The system dialog to choose a folder: the folder (null when the user cancels), or why the dialog did not open.</summary>
    private async Task<(string? Folder, string? Error)> PickFolderAsync()
    {
        try
        {
            // The picker of the Windows App SDK: unlike that of Windows, it
            // also opens when the program runs as administrator.
            var picker = new Microsoft.Windows.Storage.Pickers.FolderPicker(AppWindow.Id)
            {
                SuggestedStartLocation = Microsoft.Windows.Storage.Pickers.PickerLocationId.ComputerFolder,
            };
            var folder = await picker.PickSingleFolderAsync();
            return (folder?.Path, null);
        }
        catch (COMException e)
        {
            return (null, e.Message);
        }
    }

    /// <summary>Opens File Explorer on the folder of <paramref name="path"/>, with the file selected.</summary>
    private static void ShowInExplorer(string path)
    {
        if (!File.Exists(path))
        {
            return;
        }
        var start = new ProcessStartInfo("explorer.exe") { UseShellExecute = false };
        start.ArgumentList.Add("/select," + path);
        try
        {
            Process.Start(start);
        }
        catch (System.ComponentModel.Win32Exception)
        {
            // Nothing to do: the file is there anyway.
        }
    }

    private static bool OpenWithDefaultApp(string target)
    {
        try
        {
            Process.Start(new ProcessStartInfo(target) { UseShellExecute = true });
            return true;
        }
        catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException)
        {
            return false;
        }
    }

    // ------------------------------------------------ advanced settings

    /// <summary>The less common settings (same list as the Linux window).</summary>
    private async Task OpenAdvancedSettingsAsync()
    {
        if (_dialogOpen)
        {
            return;
        }
        // Wide enough for the folder and model paths, within the main window.
        var available = Content.XamlRoot.Size;
        var grid = Ui.Columns(GridLength.Auto, Ui.Star(), Ui.Pixels(90));
        grid.Width = Math.Clamp(available.Width - 110, 440, 880);
        grid.Padding = new Thickness(0, 0, 20, 0); // room for the scroll bar
        Ui.Rows(grid, 17);
        // Settings of a film whose processing has begun: shown, not changed.
        var locked = _settings.Locked;
        var rows = new (string Label, string Setting, double Min, double Max, double Step, string Unit, string Tip)[]
        {
            (_t.T("Voice loudness before compression:"), "loudness1_lufs", -40, -10, 0.5, "LUFS", _t.T("Average loudness given to the voice before the compressor. Higher: the voice is compressed more, its level is more even. Lower: it is compressed less. Original value: −23 LUFS.")),
            (_t.T("Compressor threshold:"), "comp_threshold_db", -60, 0, 0.5, "dB", _t.T("Level above which the compressor holds the voice back. Lower: quiet and loud lines come closer together. Higher: only the loudest lines are held back. Original value: −30 dB.")),
            (_t.T("Compression ratio:"), "comp_ratio", 1, 10, 0.1, ": 1", _t.T("How strongly the voice is held back above the threshold: at 3 : 1, a line 3 dB louder comes out only 1 dB louder. 1 : 1 = no compression; very high, the voice loses its natural variations. Original value: 3 : 1.")),
            (_t.T("Attack:"), "comp_attack_ms", 1, 100, 1, "ms", _t.T("Time the compressor takes to react when the voice gets louder. Shorter: shouts are held back at once, but words can sound dull. Longer: words keep their bite, but the start of a shout gets through. Original value: 15 ms.")),
            (_t.T("Release:"), "comp_release_ms", 20, 1000, 10, "ms", _t.T("Time the compressor takes to let go when the voice gets quieter. Too short: the level wavers between words. Too long: a quiet line right after a shout stays too quiet. Original value: 250 ms.")),
            (_t.T("Final voice loudness:"), "loudness2_lufs", -40, -10, 0.5, "LUFS", _t.T("Average loudness given to the voice after the compressor: the main setting for the volume of the dialogue. Raise it by 1 or 2 dB if the voices are still too quiet, lower it if they are too loud. Original value: −18 LUFS.")),
            (_t.T("Voice limiter threshold:"), "voice_limit_db", -12, 0, 0.5, "dB", _t.T("Voice peaks above this level are held back; the whole voice is then moved so that this level becomes the “Voice peak level”. Lower: a louder, denser voice, crushed if too low. Original value: −3 dB.")),
            (_t.T("Voice peak level:"), "voice_ceiling_db", -6, 0, 0.1, "dB", _t.T("Highest peak of the processed voice. The whole voice moves with it: 1 dB lower here makes the dialogue 1 dB quieter. Original value: −1 dB.")),
            (_t.T("Ducking: longest pause within dialogue:"), "duck_max_pause", 0.2, 5, 0.1, "s", _t.T("Longest silence between two lines during which the ambiance stays lowered. Longer: it stays low through the whole conversation. Shorter: it comes back up in each pause and may seem to pump. Original value: 1.5 s.")),
            (_t.T("Ducking: fade-down time:"), "duck_fade_down", 0, 2, 0.05, "s", _t.T("Time the ambiance takes to go down, just before the first word. Shorter: a more abrupt drop. Longer: a gentler drop, which starts earlier. Original value: 0.4 s.")),
            (_t.T("Ducking: fade-up time:"), "duck_fade_up", 0, 2, 0.05, "s", _t.T("Time the ambiance takes to come back up after the last word. Shorter: a more abrupt return. Longer: a gentler, less noticeable one. Original value: 0.5 s.")),
        };
        var sliders = new List<(string Setting, Slider Slider)>();
        var r = 0;
        void Section(string text)
        {
            var heading = Ui.Title(text);
            heading.Margin = new Thickness(0, r == 0 ? 0 : 10, 0, 0);
            Ui.Place(grid, heading, row: r++, columnSpan: 3);
        }
        // The tooltip shows over the whole row, gaps and value included.
        void Row(string label, string tip, FrameworkElement control, FrameworkElement? value = null)
        {
            var area = new Border { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent) };
            var header = Ui.Text(label, wrap: false);
            Tip(tip, area, header, control);
            AutomationProperties.SetName(control, Ui.Header(label));
            Ui.Place(grid, area, row: r, columnSpan: 3);
            Ui.Place(grid, header, row: r);
            Ui.Place(grid, control, row: r, column: 1, columnSpan: value is null ? 2 : 1);
            if (value is not null)
            {
                Tip(tip, value);
                Ui.Place(grid, value, row: r, column: 2);
            }
            r++;
        }
        Section(_t.T("Voice (when “Even voice level” is ticked)"));
        foreach (var (label, setting, min, max, step, unit, tip) in rows)
        {
            if (setting == "duck_max_pause")
            {
                Section(_t.T("Ducking (when “Enable ducking” is ticked)"));
            }
            var slider = new Slider { Minimum = min, Maximum = max, StepFrequency = step, IsThumbToolTipEnabled = false, IsEnabled = !locked };
            var decimals = step >= 1 ? 0 : step >= 0.1 ? 1 : 2;
            var value = Ui.Text("", dim: true, wrap: false);
            slider.ValueChanged += (_, e) => value.Text = Settings.Format(e.NewValue, unit, decimals);
            slider.Value = Math.Clamp(_settings.Number(setting), min, max);
            value.Text = Settings.Format(slider.Value, unit, decimals);
            Row(label, tip, slider, value);
            sliders.Add((setting, slider));
        }
        Section(_t.T("New track and folders"));
        var defaultTitle = _info?.DefaultTrackTitle(OutputChannels) ?? "";
        var title = new TextBox { Text = _settings.Text("track_title") is { Length: > 0 } t ? t : defaultTitle, IsEnabled = !locked };
        Row(_t.T("Name of the new track:"), _t.T("Name of the new audio track, shown in the audio menu of players. If you empty this field, the program's own name is used again."), title);

        // Chosen in a dialog, never typed: the field only shows the folder.
        var work = new TextBox { Text = _settings.Text("work_dir"), IsReadOnly = true, IsTabStop = !locked };
        var workTip = _t.T("Folder of the work files (separated voice and ambiance: about 5 GB for 2 hours of film). Choose a disk with enough free space. After a change, the films already separated must be separated again.");
        var choose = new Button { Content = _t.T("Choose…"), IsEnabled = !locked };
        Tip(_t.T("Opens a window to choose the work folder."), choose);
        AutomationProperties.SetName(choose, _t.T("Choose the work folder"));
        var byDefault = new Button { Content = _t.T("Default folder"), IsEnabled = !locked };
        Tip(_t.T("Goes back to the work folder the program uses when none is chosen."), byDefault);
        var problem = Ui.Text("");
        problem.Visibility = Visibility.Collapsed;
        choose.Click += async (_, _) =>
        {
            var (folder, error) = await PickFolderAsync();
            problem.Text = error is null ? "" : _t.T("The folder window could not be opened ({err}).", ("err", error));
            problem.Visibility = Ui.ShownIf(error is not null);
            if (folder is not null)
            {
                work.Text = folder;
            }
        };
        byDefault.Click += (_, _) => work.Text = _settings.DefaultText("work_dir");
        var workRow = Ui.Columns(Ui.Star(), GridLength.Auto, GridLength.Auto);
        workRow.ColumnSpacing = 8;
        Tip(workTip, work);
        Ui.Place(workRow, work, row: 0);
        Ui.Place(workRow, choose, row: 0, column: 1);
        Ui.Place(workRow, byDefault, row: 0, column: 2);
        AutomationProperties.SetName(work, Ui.Header(_t.T("Work folder:")));
        Row(_t.T("Work folder:"), workTip, workRow);
        Ui.Place(grid, problem, row: r++, column: 1, columnSpan: 2);

        // For information: the model is the one supplied with the program.
        var model = new TextBox { Text = _info?.Model ?? "", IsReadOnly = true, IsTabStop = !locked };
        Row(_t.T("Separation model:"), _t.T("The separation model used, supplied with the program. For information only: it cannot be changed. Its fp16 variants are in the same folder."), model);

        // When locked, the reason stays above the scrolling settings.
        var content = new StackPanel { Spacing = 12 };
        if (locked)
        {
            var note = Ui.Text(LockText());
            note.MaxWidth = grid.Width;
            note.HorizontalAlignment = HorizontalAlignment.Left;
            content.Children.Add(note);
        }
        content.Children.Add(new ScrollViewer { Content = grid, MaxHeight = Math.Clamp(available.Height - (locked ? 260 : 200), 200, 760) });
        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Advanced settings"),
            Content = content,
            PrimaryButtonText = _t.T("OK"),
            IsPrimaryButtonEnabled = !locked,
            CloseButtonText = _t.T("Cancel"),
            DefaultButton = locked ? ContentDialogButton.Close : ContentDialogButton.Primary,
        };
        // Without this, WinUI cuts the content at 548 pixels.
        dialog.Resources["ContentDialogMaxWidth"] = 960.0;
        dialog.Resources["ContentDialogMaxHeight"] = 960.0;
        _dialogOpen = true;
        try
        {
            if (await dialog.ShowAsync() != ContentDialogResult.Primary)
            {
                return;
            }
        }
        finally
        {
            _dialogOpen = false;
        }
        foreach (var (setting, slider) in sliders)
        {
            _settings.SetNumber(setting, slider.Value);
        }
        // The default name stays empty in the settings: it then follows the language.
        _settings.SetText("track_title", title.Text.Trim() == defaultTitle ? "" : title.Text.Trim());
        _settings.SetText("work_dir", work.Text.Trim());
        _settings.Save();
        await CheckLockAsync();
    }

    // ------------------------------------------------------- preferences

    /// <summary>
    /// The language of the interface, applied at the next start, and the
    /// calculation precision, as in the Linux window.
    /// </summary>
    private async Task OpenPreferencesAsync()
    {
        if (_dialogOpen)
        {
            return;
        }
        var current = _settings.Text("language");
        var combo = Ui.Combo(Translator.Preferences.Select(_t.LanguageName),
            Math.Max(0, Translator.Preferences.ToList().IndexOf(string.IsNullOrEmpty(current) ? "system" : current)),
            Ui.Header(_t.T("Language:")));
        Tip(_t.T("Language of the interface and of the manual."), combo);
        var notice = Ui.Text(_t.T("Restart the application to apply this change of language."), dim: true);
        notice.Visibility = Visibility.Collapsed;
        combo.SelectionChanged += (_, _) =>
        {
            var preference = Translator.Preferences[Math.Max(0, combo.SelectedIndex)];
            _settings.SetPreference("language", preference);
            _settings.Save();
            notice.Visibility = Visibility.Visible;
        };
        var panel = new StackPanel { Spacing = 14, MinWidth = 320, MaxWidth = 460 };
        panel.Children.Add(combo);
        panel.Children.Add(notice);

        // Interface theme, applied at once (as in the Linux window).
        var themes = new[] { "system", "dark", "light" };
        var theme = Ui.Combo([_t.T("System theme"), _t.T("Dark"), _t.T("Light")],
            Math.Max(0, Array.IndexOf(themes, _settings.Text("theme"))), Ui.Header(_t.T("Theme:")));
        Tip(_t.T("Colours of the interface: those of the system, dark or light."), theme);
        theme.SelectionChanged += (_, _) =>
        {
            var chosen = themes[Math.Max(0, theme.SelectedIndex)];
            _settings.SetPreference("theme", chosen);
            _settings.Save();
            ApplyTheme(chosen);
        };
        panel.Children.Add(theme);

        // Number format of the model on the graphics card, as in the Linux
        // window: "Auto" runs a speed test at the first separation.
        var ids = _info?.List("precision_ids") ?? [];
        var labels = _info?.List("precisions") ?? [];
        if (ids.Count > 0 && ids.Count == labels.Count)
        {
            var currentPrecision = _settings.Text("precision");
            var precision = Ui.Combo(labels, Math.Max(0, ids.ToList().IndexOf(currentPrecision)),
                Ui.Header(_t.T("Calculation precision:")));
            Tip(_t.T("Number format used by the separation model on the graphics card. Automatic picks the fastest one for this computer."), precision);
            // It changes the sound: locked like the settings of the film.
            precision.IsEnabled = Tunable;
            precision.SelectionChanged += (_, _) =>
            {
                _settings.SetText("precision", ids[Math.Max(0, precision.SelectedIndex)]);
                _settings.Save();
            };
            panel.Children.Add(precision);
            panel.Children.Add(Ui.Text(_t.T("In automatic mode, the first separation on a graphics card starts with a speed test of each precision (about a minute), and the fastest one is remembered. fp16 gives the same sound (difference below −60 dB)."), dim: true));
            var speedTest = _info?.SpeedTest;
            var speedTestFile = _info?.SpeedTestFile;
            if (!string.IsNullOrEmpty(speedTest) && File.Exists(speedTestFile))
            {
                var last = Ui.Text(speedTest);
                var again = new Button { Content = _t.T("Test again") };
                ToolTipService.SetToolTip(again, _t.T("The speed test will be made again at the next separation."));
                again.Click += (_, _) =>
                {
                    try
                    {
                        File.Delete(speedTestFile!);
                    }
                    catch (IOException)
                    {
                    }
                    catch (UnauthorizedAccessException)
                    {
                    }
                    last.Text = _t.T("The speed test will be made again at the next separation.");
                    again.IsEnabled = false;
                };
                panel.Children.Add(last);
                panel.Children.Add(again);
            }
        }

        var dialog = new ContentDialog
        {
            RequestedTheme = CurrentTheme,
            XamlRoot = Content.XamlRoot,
            Title = _t.T("Preferences"),
            Content = panel,
            CloseButtonText = _t.T("OK"),
            DefaultButton = ContentDialogButton.Close,
        };
        _dialogOpen = true;
        try
        {
            await dialog.ShowAsync();
        }
        finally
        {
            _dialogOpen = false;
        }
    }

    // ---------------------------------------------------------- Help tab

    private FrameworkElement BuildHelpTab()
    {
        var panel = new StackPanel { Spacing = 16, Padding = new Thickness(32, 24, 32, 24), MaxWidth = 720, HorizontalAlignment = HorizontalAlignment.Left };
        panel.Children.Add(Ui.Title(_t.T("Help - Boost Voices 5.1"), "SubtitleTextBlockStyle"));
        panel.Children.Add(Ui.Text(_t.T("Click the button below to open the full manual in your browser.")));
        var open = Ui.AccentButton(_t.T("Open the full manual in the browser"));
        var fallback = Ui.Text("", dim: true);
        fallback.IsTextSelectionEnabled = true;
        open.Click += (_, _) =>
        {
            var manual = ManualPath();
            if (manual is null)
            {
                fallback.Text = _t.T("The detailed manual should be in {path}.", ("path", @"docs\boost-voices-manual.html"));
                return;
            }
            fallback.Text = _t.T("Manual: {path}", ("path", manual));
            try
            {
                Process.Start(new ProcessStartInfo(manual) { UseShellExecute = true });
            }
            catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException)
            {
                fallback.Text = _t.T("The manual could not be opened ({err}). Open this file in your browser: {path}",
                    ("err", e.Message), ("path", manual));
            }
        };
        panel.Children.Add(open);
        panel.Children.Add(fallback);
        return new ScrollViewer { Content = panel };
    }

    /// <summary>The manual of the interface language (French: boost-voices-manual.html), else English, else French.</summary>
    private string? ManualPath()
    {
        var docs = Path.Combine(AppContext.BaseDirectory, "docs");
        string Name(string language) => language == "fr" ? "boost-voices-manual.html" : $"boost-voices-manual.{language}.html";
        foreach (var language in new[] { _t.Language, "en", "fr" })
        {
            var path = Path.Combine(docs, Name(language));
            if (File.Exists(path))
            {
                return path;
            }
        }
        return null;
    }

    // --------------------------------------------------------- About tab

    private FrameworkElement BuildAboutTab()
    {
        var panel = new StackPanel { Spacing = 8, Padding = new Thickness(32, 40, 32, 24), HorizontalAlignment = HorizontalAlignment.Center };
        TextBlock Centered(TextBlock block, double top = 0)
        {
            block.TextAlignment = TextAlignment.Center;
            block.HorizontalAlignment = HorizontalAlignment.Center;
            block.Margin = new Thickness(0, top, 0, 0);
            return block;
        }

        var icon = Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico");
        if (File.Exists(icon))
        {
            panel.Children.Add(new Image
            {
                Source = new Microsoft.UI.Xaml.Media.Imaging.BitmapImage(new Uri(icon)),
                Width = 96,
                Height = 96,
                HorizontalAlignment = HorizontalAlignment.Center,
            });
        }
        panel.Children.Add(Centered(Ui.Title("Boost voices 5.1", "TitleTextBlockStyle")));
        panel.Children.Add(Centered(Ui.Text(_t.T("Version {version}", ("version", VersionText()))), top: 6));
        panel.Children.Add(Centered(Ui.Text(_t.T("Clearer dialogue in 5.1 film soundtracks"), dim: true), top: 16));
        panel.Children.Add(Centered(Ui.Text(_t.T("Developed by {name}", ("name", AuthorName))), top: 20));

        // "Designed with the help of {link} (Anthropic)": the link in the middle of the text.
        var credit = Centered(new TextBlock { TextWrapping = TextWrapping.Wrap });
        var template = _t.T("Designed with the help of {link} (Anthropic)");
        var at = template.IndexOf("{link}", StringComparison.Ordinal);
        if (at < 0)
        {
            credit.Text = template;
        }
        else
        {
            credit.Inlines.Add(new Run { Text = template[..at] });
            var link = new Hyperlink { NavigateUri = new Uri("https://claude.ai") };
            link.Inlines.Add(new Run { Text = "Claude.ai" });
            credit.Inlines.Add(link);
            credit.Inlines.Add(new Run { Text = template[(at + "{link}".Length)..] });
        }
        panel.Children.Add(credit);

        panel.Children.Add(Centered(Ui.Text(_t.T("Distributed under the GNU GPL v3 license")), top: 8));
        panel.Children.Add(new HyperlinkButton
        {
            Content = "github.com/gillesmagneville/boost-voices-5.1",
            NavigateUri = new Uri(RepositoryUrl),
            HorizontalAlignment = HorizontalAlignment.Center,
        });
        panel.Children.Add(Centered(Ui.Text(_t.T("Voice separation: Bandit Plus model (K. N. Watcharasupat et al.),\nweights published by Music-Source-Separation-Training (ZFTurbo).")
            + "\nffmpeg · ONNX Runtime (DirectML) · Windows App SDK", dim: true), top: 16));
        return new ScrollViewer { Content = panel };
    }

    /// <summary>The version of the program, without the "+commit" the build may append.</summary>
    private static string VersionText()
    {
        var version = typeof(MainWindow).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion
            ?? typeof(MainWindow).Assembly.GetName().Version?.ToString() ?? "?";
        var plus = version.IndexOf('+');
        return plus > 0 ? version[..plus] : version;
    }
}
