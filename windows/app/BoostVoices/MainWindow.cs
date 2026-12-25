// SPDX-License-Identifier: GPL-3.0-only

using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using BoostVoices.Core;
using BoostVoices.Core.Engine;
using BoostVoices.Core.Localization;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics;

namespace BoostVoices;

/// <summary>
/// The main window: the Windows counterpart of the GTK window of
/// the Linux version (linux/src/ui.rs), with the same tabs (Processing, Help, About), the
/// same ☰ menu (Preferences), the same settings and the same texts. It never
/// touches the sound itself: the engine (<c>engine\boost-voices-engine.exe</c>,
/// engine/ of this repository) does all the work, in its own process.
///
/// Built in code rather than in XAML, split over two files:
///   MainWindow.cs          frame, Processing tab, running the engine
///   MainWindow.Dialogs.cs  messages, pickers, advanced settings, preferences, Help, About
/// </summary>
public sealed partial class MainWindow : Window
{
    private readonly EngineRunner _engine = new(EngineCommand.Default());
    private readonly EngineInfo? _info;
    private readonly string? _engineProblem;
    private readonly Settings _settings;
    private readonly Translator _t;
    private readonly string? _unsupportedLanguage;
    private readonly string? _filmArgument;

    // The film being worked on.
    private Probed? _probe;
    private string _lastDefaultOutput = "";
    private (string Original, string Processed)? _excerpt;

    // The names and languages of tracks changed for this film, as the engine
    // reads them (engine/src/tracks.rs).
    private System.Text.Json.Nodes.JsonArray _trackEdits = [];

    // The last file written for this film, an excerpt or the whole film.
    private string? _written;

    // The task in progress (prepare, preview, export-excerpt, export, clean) and the excerpt player.
    private EngineRun? _run;
    private string _runCommand = "";
    private Process? _player;
    private bool _closeConfirmed;

    // One film, one set of settings: see ApplyLock.
    private readonly List<Control> _inputs = [];
    private readonly List<Control> _tunables = [];
    private bool _checkingLock;

    // Text of the log, shown in batches so that a long task does not redraw
    // the window for every line.
    private readonly StringBuilder _log = new();
    private readonly DispatcherQueueTimer _logTimer;
    private readonly DispatcherQueueTimer _filmTimer;

    // ---------------------------------------------------------- controls

    private readonly Grid _processingTab = new();
    private readonly TextBox _film = new() { HorizontalAlignment = HorizontalAlignment.Stretch };
    private readonly ComboBox _track = new() { HorizontalAlignment = HorizontalAlignment.Stretch, MinWidth = 300 };
    private readonly TextBlock _duration = Ui.Text("", dim: true, wrap: false);
    private readonly TextBlock _lockNote = Ui.Text("");
    private readonly TextBox _output = new() { HorizontalAlignment = HorizontalAlignment.Stretch };

    // Every slider of the form and of the advanced settings, by setting name.
    private readonly Dictionary<string, Slider> _sliders = [];
    private readonly Slider[] _finalLevels = new Slider[6];
    private readonly CheckBox _eq = new();
    private readonly CheckBox _voiceProcessing = new();
    private readonly CheckBox _duck = new();
    private readonly ComboBox _fileFormat = new() { MinWidth = 160 };
    private readonly TextBlock _formatNote = Ui.Text("");
    private bool _showingFormat;
    private readonly Button _trackNames = new();
    private readonly ComboBox _channels;
    private readonly ComboBox _codec;
    private readonly ComboBox _bitrate;
    private readonly ComboBox _quality;
    private readonly CheckBox _gpu = new();
    private readonly CheckBox _keepOriginal = new();
    private readonly CheckBox _forcedSubtitles = new();
    private readonly CheckBox _keepSubtitles = new();
    private readonly TextBlock _subtitlesNote = Ui.Text("", dim: true, wrap: false);

    private readonly Slider _excerptStart = new() { Minimum = 0, Maximum = 1, StepFrequency = 1, HorizontalAlignment = HorizontalAlignment.Stretch };
    private readonly TextBlock _excerptTime = Ui.Text("0:00:00", wrap: false);
    private readonly NumberBox _excerptLength = new()
    {
        Minimum = 5, Maximum = 600, SmallChange = 5, LargeChange = 30, Value = 30, MinWidth = 90,
        SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Compact,
        ValidationMode = NumberBoxValidationMode.InvalidInputOverwritten,
    };
    private readonly Button _listen = new();
    private readonly Button _exportExcerpt = new();
    private readonly Button _playOriginal = new() { IsEnabled = false };
    private readonly Button _playProcessed = new() { IsEnabled = false };
    private readonly Button _stopPlaying = new() { Content = "■" };

    private readonly Button _export;
    private readonly Button _prepare = new();
    private readonly Button _stop = new() { IsEnabled = false };
    private readonly Button _showResult = new() { IsEnabled = false };
    private readonly Button _clean = new();
    private readonly TextBlock _status = Ui.Text("");
    private readonly ProgressBar _progress = new() { Minimum = 0, Maximum = 100, Value = 0 };
    private readonly TextBlock _logText = new()
    {
        TextWrapping = TextWrapping.Wrap,
        IsTextSelectionEnabled = true,
        FontFamily = new FontFamily("Cascadia Mono, Consolas"),
        FontSize = 12,
    };
    private readonly ScrollViewer _logScroll = new()
    {
        HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
        VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
        MinHeight = 120,
    };

    public MainWindow(string? film)
    {
        _filmArgument = film;

        // The engine gives the settings (and where they are saved), the
        // default values and the fixed lists.
        try
        {
            var result = _engine.Run(["info"]);
            _info = result.First<EngineInfo>();
            if (_info is null)
            {
                _engineProblem = result.ErrorText;
            }
        }
        catch (EngineStartException e)
        {
            _engineProblem = $"{_engine.Command.FileName}: {e.Message}";
        }
        _settings = new Settings(
            (System.Text.Json.Nodes.JsonObject?)_info?.Settings.DeepClone() ?? [],
            _info?.Defaults ?? [],
            _info?.SettingsFile,
            _info?.UserDefaults,
            _info?.UserDefaultsFile);
        var preference = _settings.Text("language");
        string language;
        (language, _unsupportedLanguage) = Translator.Resolve(string.IsNullOrEmpty(preference) ? "system" : preference);
        _t = Translator.Load(_engine, language);

        Title = "Boost voices 5.1";
        SystemBackdrop = new MicaBackdrop();
        SetUpWindowFrame();

        _codec = Ui.Combo(CodecLabels(), Math.Max(0, Settings.Codecs.ToList().IndexOf(_settings.Text("codec"))));
        _bitrate = Ui.Combo(BitrateLabels(), Math.Max(0, Settings.Bitrates.ToList().IndexOf(_settings.Text("bitrate"))));
        _channels = Ui.Combo(ChannelLabels(), Math.Max(0, Settings.ChannelChoices.ToList().IndexOf(_settings.Text("channels"))));
        _codec.SelectionChanged += (_, _) => UpdateSound();
        _channels.SelectionChanged += (_, _) => UpdateSound();
        _quality = Ui.Combo([_t.T("best"), _t.T("fast (2× shorter)")], _settings.Number("overlap") >= 4 ? 0 : 1);
        _export = Ui.AccentButton(_t.T("Start the export"));
        _logTimer = NewTimer(150, ShowLog);
        _filmTimer = NewTimer(500, async () => await ProbeFilmAsync());

        BuildProcessingTab();
        Content = BuildFrame();
        ApplyTheme(_settings.Text("theme"));
        LoadControls();
        _excerptLength.Value = Math.Clamp(_settings.Number("excerpt_seconds"), _excerptLength.Minimum, _excerptLength.Maximum);
        UpdateButtons();
        if (_info?.ModelNote is { } modelNote)
        {
            AppendLog(modelNote);
        }

        AppWindow.Closing += OnWindowClosing;
        Closed += (_, _) => CleanUp();
        if (Content is FrameworkElement root)
        {
            root.Loaded += async (_, _) => await OnFirstShownAsync();
        }
    }

    private IEnumerable<string> CodecLabels()
    {
        var labels = _info?.List("codecs") ?? [];
        return labels.Count == Settings.Codecs.Count ? labels : Settings.Codecs;
    }

    private IEnumerable<string> ChannelLabels()
    {
        var labels = _info?.List("channel_choices") ?? [];
        return labels.Count == Settings.ChannelChoices.Count ? labels : Settings.ChannelChoices;
    }

    private IEnumerable<string> BitrateLabels()
    {
        var labels = _info?.List("bitrates") ?? [];
        return labels.Count == Settings.Bitrates.Count ? labels : Settings.Bitrates;
    }

    private bool IsFlac => _codec.SelectedIndex == Settings.Codecs.ToList().IndexOf("Flac");

    private DispatcherQueueTimer NewTimer(int milliseconds, Action tick)
    {
        var timer = DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(milliseconds);
        timer.IsRepeating = false;
        timer.Tick += (_, _) => tick();
        return timer;
    }

    private static void Restart(DispatcherQueueTimer timer)
    {
        timer.Stop();
        timer.Start();
    }

    /// <summary>Runs <paramref name="action"/> on the thread of the window (engine lines arrive on other threads).</summary>
    private void OnWindowThread(Action action) => DispatcherQueue.TryEnqueue(() => action());

    private async Task OnFirstShownAsync()
    {
        if (_engineProblem is not null)
        {
            await ShowMessageAsync(_t.T("ERROR:"), _engineProblem);
        }
        if (_unsupportedLanguage is not null)
        {
            await ShowMessageAsync(_t.T("Language not available"),
                _t.T("No translation is available for the language of your system ({code}). English is used instead.", ("code", _unsupportedLanguage)));
        }
        if (!string.IsNullOrEmpty(_filmArgument))
        {
            _film.Text = _filmArgument;
        }
    }

    // ------------------------------------------------------------- frame

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    private IntPtr Handle => WinRT.Interop.WindowNative.GetWindowHandle(this);

    private double Scale
    {
        get
        {
            var dpi = GetDpiForWindow(Handle);
            return dpi == 0 ? 1.0 : dpi / 96.0;
        }
    }

    /// <summary>Initial size (in the scale of the screen), minimum size and icon.</summary>
    private void SetUpWindowFrame()
    {
        var scale = Scale;
        var area = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        var width = Math.Min((int)(1100 * scale), area.Width);
        var height = Math.Min((int)(1080 * scale), area.Height);
        AppWindow.Resize(new SizeInt32(width, height));
        AppWindow.Move(new PointInt32(area.X + (area.Width - width) / 2, area.Y + (area.Height - height) / 2));
        if (AppWindow.Presenter is OverlappedPresenter presenter)
        {
            presenter.PreferredMinimumWidth = (int)(760 * scale);
            presenter.PreferredMinimumHeight = (int)(560 * scale);
        }
        var icon = Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico");
        if (File.Exists(icon))
        {
            AppWindow.SetIcon(icon);
        }
    }

    private Grid BuildFrame()
    {
        var root = new Grid();
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition { Height = Ui.Star() });

        // The tabs, and the ☰ menu at the end of their row (the menu button of
        // the Linux title bar), which holds the Preferences.
        var bar = new SelectorBar { Margin = new Thickness(16, 4, 0, 0) };
        var tabs = new (string Label, FrameworkElement Content)[]
        {
            (_t.T("Processing"), _processingTab), (_t.T("Help"), BuildHelpTab()), (_t.T("About"), BuildAboutTab()),
        };
        foreach (var (label, _) in tabs)
        {
            bar.Items.Add(new SelectorBarItem { Text = label });
        }
        var content = new Grid();
        foreach (var (_, panel) in tabs)
        {
            panel.Visibility = Visibility.Collapsed;
            content.Children.Add(panel);
        }
        bar.SelectionChanged += (sender, _) =>
        {
            var index = sender.Items.IndexOf(sender.SelectedItem);
            for (var i = 0; i < tabs.Length; i++)
            {
                tabs[i].Content.Visibility = Ui.ShownIf(i == index);
            }
        };
        bar.SelectedItem = bar.Items[0];
        tabs[0].Content.Visibility = Visibility.Visible;

        var preferences = new MenuFlyoutItem { Text = _t.T("Preferences") };
        preferences.Click += async (_, _) => await OpenPreferencesAsync();
        var menu = new MenuFlyout { Placement = FlyoutPlacementMode.BottomEdgeAlignedRight };
        menu.Items.Add(preferences);
        var menuButton = new Button
        {
            Content = new FontIcon { Glyph = "\uE700", FontSize = 16 },
            Flyout = menu,
            HorizontalAlignment = HorizontalAlignment.Right,
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(0, 4, 16, 0),
        };
        ToolTipService.SetToolTip(menuButton, _t.T("Menu"));
        AutomationProperties.SetName(menuButton, _t.T("Menu"));

        var header = new Grid();
        header.Children.Add(bar);
        header.Children.Add(menuButton);
        Ui.Place(root, header, row: 0);
        Ui.Place(root, content, row: 1);
        return root;
    }

    // -------------------------------------------------- Processing tab

    private void BuildProcessingTab()
    {
        // Two parts, as in the Linux window: the form, which scrolls on a
        // small screen, and the bottom (buttons, status, progress, log),
        // always visible.
        _processingTab.Padding = new Thickness(24, 12, 24, 16);
        _processingTab.RowSpacing = 10;
        foreach (var height in new[] { Ui.Star(3), GridLength.Auto, GridLength.Auto, GridLength.Auto, GridLength.Auto, Ui.Star(1) })
        {
            _processingTab.RowDefinitions.Add(new RowDefinition { Height = height });
        }

        var form = new StackPanel { Spacing = 12, Padding = new Thickness(0, 0, 16, 8) };
        Ui.Place(_processingTab, new ScrollViewer { Content = form, VerticalScrollBarVisibility = ScrollBarVisibility.Auto }, row: 0);

        // Film, track, output file.
        var files = Ui.Columns(GridLength.Auto, Ui.Star(), GridLength.Auto);
        Ui.Rows(files, 4);
        _film.PlaceholderText = _t.T("Choose a film (7.1, 5.1, stereo or mono track)");
        _film.TextChanged += (_, _) => Restart(_filmTimer);
        var chooseFilm = new Button { Content = _t.T("Choose…") };
        chooseFilm.Click += async (_, _) =>
        {
            if (await PickFilmAsync() is { } path)
            {
                _film.Text = path;
            }
        };
        AutomationProperties.SetName(chooseFilm, _t.T("Choose the film"));
        var trackRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        trackRow.Children.Add(_track);
        // Says when a pseudo 5.1 track will be built (stereo, mono track).
        _track.SelectionChanged += (_, _) =>
        {
            if (!Busy && _probe is not null && _track.SelectedIndex >= 0 && _track.SelectedIndex < _probe.Tracks.Count)
            {
                var chosen = _probe.Tracks[_track.SelectedIndex];
                ApplyLock();
                UpdateButtons();
                SetStatus(chosen.Usable ? chosen.Note : _t.T("This track cannot be used: choose a 7.1, 5.1, stereo or mono track."), error: !chosen.Usable);
            }
        };
        trackRow.Children.Add(_duration);
        var chooseOutput = new Button { Content = _t.T("Choose…") };
        chooseOutput.Click += async (_, _) =>
        {
            if (await PickOutputAsync() is { } path)
            {
                _output.Text = path;
            }
        };
        AutomationProperties.SetName(chooseOutput, _t.T("Save the processed film"));
        Ui.Place(files, Ui.Text(_t.T("Film:"), wrap: false), row: 0);
        Ui.Place(files, _film, row: 0, column: 1);
        Ui.Place(files, chooseFilm, row: 0, column: 2);
        var trackLabel = Ui.Text(_t.T("Audio track:"), wrap: false);
        Tip(_t.T("The audio track of the film to process. A 5.1 or 7.1 track is used as it is; a stereo or mono track becomes a pseudo 5.1 track."), trackLabel, _track);
        Ui.Place(files, trackLabel, row: 1);
        Ui.Place(files, trackRow, row: 1, column: 1, columnSpan: 2);
        var outputLabel = Ui.Text(_t.T("Output file:"), wrap: false);
        Tip(_t.T("The film written with the processed track. You can also type another name or folder here."), outputLabel, _output);
        Ui.Place(files, outputLabel, row: 2);
        Ui.Place(files, _output, row: 2, column: 1);
        var formatLabel = Ui.Text(_t.T("File format:"), wrap: false);
        Tip(_t.T("Format of the output file. For a film, MKV keeps everything; MP4 and MOV are read by more devices, but keep neither subtitles made of pictures nor every audio track. For sound without picture, MKA keeps the original tracks; the other formats hold the new track alone. What the chosen format does not keep is written next to it. It does not touch the processing: it can still be changed when the settings are locked."), formatLabel, _fileFormat);
        _fileFormat.SelectionChanged += (_, _) => OnFormatChosen();
        // A format typed at the end of the name is shown in the list.
        _output.TextChanged += (_, _) => UpdateSound();
        Ui.Place(files, chooseOutput, row: 2, column: 2);
        var formatRow = Ui.Columns(GridLength.Auto, Ui.Star());
        Ui.Rows(formatRow, 1);
        Ui.Place(formatRow, WithTip(_fileFormat), row: 0);
        _formatNote.VerticalAlignment = VerticalAlignment.Center;
        Ui.Place(formatRow, _formatNote, row: 0, column: 1);
        Ui.Place(files, formatLabel, row: 3);
        Ui.Place(files, formatRow, row: 3, column: 1);
        _trackNames.Content = _t.T("Track names…");
        _trackNames.Click += async (_, _) => await OpenTrackNamesAsync();
        Tip(_t.T("Changes the name and the language of each track of the output file: picture, sound, subtitles. They do not touch the sound: they can still be changed when the settings are locked."), _trackNames);
        Ui.Place(files, WithTip(_trackNames), row: 3, column: 2);
        form.Children.Add(files);

        // Says why the settings are greyed out, and how to change them.
        _lockNote.Visibility = Visibility.Collapsed;
        form.Children.Add(_lockNote);

        // Voice and ducking (left), final levels (right).
        var columns = Ui.Columns(Ui.Star(), GridLength.Auto, Ui.Star());
        Ui.Rows(columns, 1);
        var left = Ui.Columns(GridLength.Auto, Ui.Star(), Ui.Pixels(80));
        var right = Ui.Columns(GridLength.Auto, Ui.Star(), Ui.Pixels(80));
        var r = 0;
        Ui.Rows(left, 9);
        Ui.Place(left, Ui.Title(_t.T("Voice (Centre channel)")), row: r++, columnSpan: 3);
        SliderRow(left, r++, _t.T("Ambiance kept in the Centre:"), "ambiance_db", -40, 0, 0.5, "dB",
            tip: _t.T("How much of the music and effects stays in the Centre channel, under the voice. Lower = clearer voice; higher = closer to the original Centre."));
        _eq.Content = _t.T("Clarity EQ on the voice:");
        var eqTip = _t.T("Cuts the low frequencies of the voice and boosts the 2–6 kHz range. 100 % = the curve of the Audacity macros; lower it if the result sounds too bright.");
        SliderRow(left, r++, null, "eq_strength", 0, 100, 5, "%", decimals: 0, labelElement: _eq, tip: eqTip);
        _voiceProcessing.Content = _t.T("Even voice level (normalisation, compressor, limiter)");
        Tip(_t.T("Brings the voice to an even loudness (normalisation, compressor, limiter): quiet lines are raised, loud ones held back."), _voiceProcessing);
        Ui.Place(left, _voiceProcessing, row: r++, columnSpan: 3);
        Ui.Place(left, Ui.Title(_t.T("Lower the ambiance while people speak (fronts and rears)")), row: r++, columnSpan: 3);
        _duck.Content = _t.T("Enable ducking");
        Tip(_t.T("Lowers the music and effects of the other channels (fronts and rears) while someone speaks, so that the voice stands out."), _duck);
        Ui.Place(left, _duck, row: r++, columnSpan: 3);
        SliderRow(left, r++, _t.T("Reduction during dialogue:"), "duck_db", -30, 0, 0.5, "dB",
            tip: _t.T("How much the fronts and rears are lowered during the dialogue. 0 dB = no lowering."));
        SliderRow(left, r++, _t.T("Voice detection threshold:"), "duck_threshold_db", -60, -10, 1, "dB",
            tip: _t.T("Level of the separated voice above which it counts as speech. Lower it if quiet lines are missed; raise it if the ambiance drops while nobody speaks."));

        // The default settings, under the settings they concern.
        var saveDefaults = new Button { Content = _t.T("Save as default") };
        Tip(_t.T("Keeps the current settings, advanced ones included, as your default settings: the program starts with them, and “Reset” brings them back."), saveDefaults);
        saveDefaults.Click += (_, _) =>
        {
            SaveControls();
            if (_settings.SaveAsDefaults())
            {
                SetStatus(_t.T("Current settings saved as your default settings."));
            }
            else
            {
                SetStatus(_t.T("The default settings could not be saved: {err}", ("err", _info?.UserDefaultsFile ?? "")), error: true);
            }
        };
        var reset = new Button { Content = _t.T("Reset") };
        Tip(_t.T("Puts every setting back to its default value: yours if you saved some, or the original ones (the Preferences and the work folder are kept)."), reset);
        reset.Click += async (_, _) =>
        {
            var mine = false;
            if (_settings.UserDefaults is not null)
            {
                if (await AskWhichDefaultsAsync() is not { } answer)
                {
                    return;
                }
                mine = answer;
            }
            _settings.Reset(mine);
            LoadControls();
            SetStatus(_t.T("Default settings restored."));
        };
        var defaultsRow = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        defaultsRow.Children.Add(saveDefaults);
        defaultsRow.Children.Add(reset);
        Ui.Place(left, defaultsRow, row: r++, columnSpan: 3);

        Ui.Rows(right, 8);
        Ui.Place(right, Ui.Title(_t.T("Final level of each channel (after every effect)")), row: 0, columnSpan: 3);
        var names = _info?.List("channels") is { Count: 6 } channels ? channels : ["FL", "FR", "C", "LFE", "BL", "BR"];
        for (var i = 0; i < 6; i++)
        {
            _finalLevels[i] = SliderRow(right, i + 1, _t.T("{name}:", ("name", names[i])), null, -24, 6, 0.5, "dB",
                tip: _t.T("Level of this channel in the final track, applied after every effect (ducking, limiter). 0 dB = unchanged. Above 0 dB the channel is made louder; a safety limiter then keeps it from clipping, but loud scenes may sound crushed."));
        }
        SliderRow(right, 7, _t.T("Anti-clipping ceiling:"), "limiter_db", -6, 0, 0.1, "dBFS",
            tip: _t.T("Highest peak allowed on every channel: a limiter keeps the sound below it so that it never clips."));

        _inputs.AddRange([_film, chooseFilm, _track, _output, _fileFormat, chooseOutput, _excerptStart, _excerptLength]);
        _tunables.AddRange([_eq, _voiceProcessing, _duck, _channels, _codec, _quality, _gpu, _keepOriginal, saveDefaults, reset]);
        _tunables.AddRange(_sliders.Values);
        _tunables.AddRange(_finalLevels);

        Ui.Place(columns, left, row: 0);
        var separator = new Border { Width = 1, Margin = new Thickness(8, 0, 8, 0) };
        if (Ui.TryGetResource("DividerStrokeColorDefaultBrush") is Brush divider)
        {
            separator.Background = divider;
        }
        Ui.Place(columns, separator, row: 0, column: 1);
        Ui.Place(columns, right, row: 0, column: 2);
        form.Children.Add(columns);

        // Channels, format and bit rate of the new track, then separation quality, graphics card, original tracks.
        var format = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        var options = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        var channelsLabel = Ui.Text(_t.T("Channels:"), wrap: false);
        Tip(_t.T("Number of channels of the new track. 5.1: for a home cinema. As in the original: as many as the track you process. Stereo: for a television, a computer or headphones; the voices go to both sides, as loud as in 5.1. 7.1: from a track with fewer channels, the sides and the back share the two rears of the 5.1, so nothing more is heard; the sound is then written in FLAC, which fewer devices read."), channelsLabel, _channels);
        format.Children.Add(channelsLabel);
        format.Children.Add(WithTip(_channels));
        var codecLabel = Ui.Text(_t.T("Audio format:"), wrap: false);
        Tip(_t.T("Audio format of the new track. AC3 is read by every player and TV; E-AC3 sounds better but some older devices cannot read it; FLAC is lossless but makes a large file."), codecLabel, _codec);
        format.Children.Add(codecLabel);
        format.Children.Add(WithTip(_codec));
        var bitrateLabel = Ui.Text(_t.T("Bit rate:"), wrap: false);
        Tip(_t.T("Bit rate of the new track, for AC3 and E-AC3. Same as the original track: that of the track you process, but at least 384 kb/s. If it is above what the format allows (640 kb/s in AC3, 1024 kb/s in E-AC3), a window asks you to choose. If a player cannot read the new track, try 448 kb/s."), bitrateLabel, _bitrate);
        format.Children.Add(bitrateLabel);
        format.Children.Add(WithTip(_bitrate));
        form.Children.Add(format);
        var qualityLabel = Ui.Text(_t.T("Separation quality:"), wrap: false);
        Tip(_t.T("Best: each moment is separated in 4 overlapping blocks, for the cleanest voice. Fast: 2 blocks, about twice as fast, slightly less clean."), qualityLabel, _quality);
        options.Children.Add(qualityLabel);
        options.Children.Add(WithTip(_quality));
        _gpu.Content = _t.T("Graphics card");
        Tip(_t.T("Runs the voice separation on the graphics card (much faster). Unticked, or if the card cannot be used, the processor does it."), _gpu);
        _keepOriginal.Content = _t.T("Keep the original audio tracks");
        Tip(_t.T("Also copies the film's original audio tracks into the output file, after the new track (which stays the default one)."), _keepOriginal);
        options.Children.Add(WithTip(_gpu));
        options.Children.Add(WithTip(_keepOriginal));
        form.Children.Add(options);

        // Subtitles: greyed out for a sound file, or when the film has no
        // forced subtitles in the language of the window (UpdateSubtitles).
        var subtitles = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        _forcedSubtitles.Content = _t.T("Forced subtitles shown by default");
        Tip(_t.T("If the film has forced subtitles (those that translate only the foreign lines) in the language of the interface, puts them first and marks them “default” and “forced”, so that players show them by themselves."), _forcedSubtitles);
        _forcedSubtitles.Checked += (_, _) => UpdateSubtitles();
        _forcedSubtitles.Unchecked += (_, _) => UpdateSubtitles();
        _keepSubtitles.Content = _t.T("Keep the other subtitles");
        Tip(_t.T("Also copies the other subtitle tracks, after the forced ones. Unticked, only the forced subtitles are kept in the output file."), _keepSubtitles);
        subtitles.Children.Add(WithTip(_forcedSubtitles));
        subtitles.Children.Add(WithTip(_keepSubtitles));
        subtitles.Children.Add(_subtitlesNote);
        form.Children.Add(subtitles);

        // The excerpt: where and how long, then what to do with it.
        var excerpt = Ui.Columns(GridLength.Auto, Ui.Star(), GridLength.Auto, GridLength.Auto, GridLength.Auto);
        Ui.Rows(excerpt, 2);
        _excerptStart.ValueChanged += (_, e) => _excerptTime.Text = Hms(e.NewValue);
        _listen.Content = _t.T("Listen to the excerpt");
        ToolTipService.SetToolTip(_listen, _t.T("Renders the excerpt with the current settings, then plays it. Before “Prepare”, only this excerpt is separated (about a minute for 30 seconds)."));
        _listen.Click += (_, _) => StartTask("preview");
        _exportExcerpt.Content = _t.T("Export the excerpt");
        _exportExcerpt.Click += async (_, _) => await StartExportAsync("export-excerpt");
        Tip(_t.T("Writes the excerpt to a file, with the current settings, as the export would write the whole film: to try it on your television or your amplifier. The file is named “<film>-voice-test-<length>” and goes in the folder of the output file. An earlier excerpt is never replaced."), _exportExcerpt);
        var lengthLabel = Ui.Text(_t.T("Length (s):"), wrap: false);
        AutomationProperties.SetName(_excerptLength, Ui.Header(_t.T("Length (s):")));
        Tip(_t.T("Length of the excerpt, in seconds (5 to 600). Before “Prepare”, a longer excerpt takes longer to separate."), lengthLabel, _excerptLength);
        _excerptLength.ValueChanged += (_, e) =>
        {
            if (double.IsNaN(e.NewValue))
            {
                _excerptLength.Value = 30; // The field was emptied.
                return;
            }
            LimitExcerptStart();
        };
        _playOriginal.Content = _t.T("▶ Original");
        _playOriginal.Click += async (_, _) => await PlayAsync(_excerpt?.Original);
        _playProcessed.Content = _t.T("▶ Processed");
        _playProcessed.Click += async (_, _) => await PlayAsync(_excerpt?.Processed);
        _stopPlaying.Click += (_, _) => StopPlaying();
        Tip(_t.T("Plays the original excerpt, to compare."), _playOriginal);
        Tip(_t.T("Plays the processed excerpt."), _playProcessed);
        Tip(_t.T("Stops playback."), _stopPlaying);
        var excerptLabel = Ui.Text(_t.T("Excerpt from:"), wrap: false);
        Tip(_t.T("Moment of the film where the excerpt starts. With a picture, it can start a few seconds earlier: a film can only be cut on certain pictures."), excerptLabel, _excerptStart, _excerptTime);
        Ui.Place(excerpt, excerptLabel, row: 0);
        Ui.Place(excerpt, _excerptStart, row: 0, column: 1);
        Ui.Place(excerpt, _excerptTime, row: 0, column: 2);
        Ui.Place(excerpt, lengthLabel, row: 0, column: 3);
        Ui.Place(excerpt, WithTip(_excerptLength), row: 0, column: 4);
        var excerptButtons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var button in new[] { _listen, _playOriginal, _playProcessed, _stopPlaying, _exportExcerpt })
        {
            excerptButtons.Children.Add(WithTip(button));
        }
        Ui.Place(excerpt, excerptButtons, row: 1, columnSpan: 5);
        Ui.Place(_processingTab, excerpt, row: 1);

        // Buttons.
        var buttons = new Grid();
        var leftButtons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        _export.Click += async (_, _) => await StartExportAsync("export");
        Tip(_t.T("Processes the whole film and writes the output file (the voice separation is done first if needed). It locks the settings until “Clean up”: judge them first on an excerpt."), _export);
        _prepare.Content = _t.T("Prepare");
        ToolTipService.SetToolTip(_prepare, _t.T("AI voice separation: the longest step, done once per film. It locks the settings until “Clean up”: judge them first on an excerpt."));
        _prepare.Click += (_, _) => StartTask("prepare");
        _stop.Content = _t.T("Stop");
        _stop.Click += (_, _) => StopTask();
        Tip(_t.T("Stops the running processing. An interrupted voice separation resumes where it stopped the next time."), _stop);
        var advanced = new Button { Content = _t.T("Advanced settings…") };
        advanced.Click += async (_, _) => await OpenAdvancedSettingsAsync();
        _inputs.Add(advanced);
        Tip(_t.T("Finer settings: voice loudness and compressor, ducking timings, name of the new track, work folder, and where the separation model is."), advanced);
        _showResult.Content = _t.T("Show the result");
        _showResult.Click += (_, _) => ShowInExplorer(ResultFile);
        Tip(_t.T("Opens the folder of the file produced by the last export."), _showResult);
        _clean.Content = _t.T("Clean up");
        ToolTipService.SetToolTip(_clean, _t.T("Deletes this film's work files (about 5 GB for 2 hours) and unlocks the settings. Processing it again then starts from the beginning."));
        _clean.Click += (_, _) => StartTask("clean");
        foreach (var element in new FrameworkElement[] { _export, _prepare, _stop, advanced, _showResult, _clean })
        {
            leftButtons.Children.Add(WithTip(element));
        }
        var quit = new Button { Content = _t.T("Quit"), HorizontalAlignment = HorizontalAlignment.Right };
        quit.Click += async (_, _) => await RequestCloseAsync();
        buttons.Children.Add(leftButtons);
        buttons.Children.Add(quit);
        Ui.Place(_processingTab, buttons, row: 2);

        Ui.Place(_processingTab, _status, row: 3);
        Ui.Place(_processingTab, _progress, row: 4);

        // The log: selectable, copied in one click, scrolls by itself.
        var logPanel = new Grid { RowSpacing = 6 };
        logPanel.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        logPanel.RowDefinitions.Add(new RowDefinition { Height = Ui.Star() });
        var copy = new Button { Content = _t.T("Copy the log"), HorizontalAlignment = HorizontalAlignment.Right };
        copy.Click += (_, _) => CopyLog();
        var logHeader = new Grid();
        logHeader.Children.Add(Ui.Title(_t.T("Log")));
        logHeader.Children.Add(copy);
        Ui.Place(logPanel, logHeader, row: 0);
        _logScroll.Content = _logText;
        var logBorder = new Border
        {
            Child = _logScroll,
            Padding = new Thickness(8),
            CornerRadius = new CornerRadius(4),
            BorderThickness = new Thickness(1),
        };
        if (Ui.TryGetResource("ControlStrokeColorDefaultBrush") is Brush stroke)
        {
            logBorder.BorderBrush = stroke;
        }
        Ui.Place(logPanel, logBorder, row: 1);
        Ui.Place(_processingTab, logPanel, row: 5);
    }

    /// <summary>The same tooltip on several elements (a control and its label).</summary>
    private static void Tip(string text, params FrameworkElement[] elements)
    {
        foreach (var element in elements)
        {
            ToolTipService.SetToolTip(element, text);
            if (element is Slider slider)
            {
                TipOnThumb(slider, text);
            }
        }
    }

    /// <summary>
    /// The thumb of a slider has a tooltip of its own (the value), which hides
    /// that of the slider even when it is turned off: replaced by the same text.
    /// </summary>
    private static void TipOnThumb(Slider slider, string text)
    {
        slider.Loaded += (_, _) =>
        {
            slider.ApplyTemplate();
            foreach (var thumb in Thumbs(slider))
            {
                ToolTipService.SetToolTip(thumb, new ToolTip { Content = text });
            }
        };
    }

    private static IEnumerable<Thumb> Thumbs(DependencyObject parent)
    {
        for (var i = 0; i < VisualTreeHelper.GetChildrenCount(parent); i++)
        {
            var child = VisualTreeHelper.GetChild(parent, i);
            foreach (var thumb in child is Thumb found ? [found] : Thumbs(child))
            {
                yield return thumb;
            }
        }
    }

    /// <summary>
    /// The element inside an area that carries its tooltip: a greyed-out
    /// control shows none by itself.
    /// </summary>
    private static Border WithTip(FrameworkElement element)
    {
        var area = new Border { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent), Child = element };
        ToolTipService.SetToolTip(area, ToolTipService.GetToolTip(element));
        return area;
    }

    /// <summary>
    /// A label, a slider and its value. With <paramref name="setting"/>, the
    /// slider is bound to that setting (read by <see cref="LoadControls"/>,
    /// written at once when it moves).
    /// </summary>
    private Slider SliderRow(Grid grid, int row, string? label, string? setting, double minimum, double maximum,
        double step, string unit, int decimals = 1, FrameworkElement? labelElement = null, string? tip = null)
    {
        var slider = new Slider
        {
            Minimum = minimum,
            Maximum = maximum,
            StepFrequency = step,
            SnapsTo = SliderSnapsTo.StepValues,
            HorizontalAlignment = HorizontalAlignment.Stretch,
            MinWidth = 140,
            IsThumbToolTipEnabled = false,
        };
        // ValueChanged does not come when the setting is the value the slider
        // already has (0 dB for a final level).
        var value = Ui.Text(Settings.Format(slider.Value, unit, decimals), dim: true, wrap: false);
        value.HorizontalAlignment = HorizontalAlignment.Right;
        slider.ValueChanged += (_, e) =>
        {
            value.Text = Settings.Format(e.NewValue, unit, decimals);
            if (setting is not null)
            {
                _settings.SetNumber(setting, e.NewValue);
            }
        };
        var header = labelElement ?? Ui.Text(label ?? "", wrap: false);
        if (tip is not null)
        {
            // Also over the gaps and the value, and when the slider is greyed out.
            var area = new Border { Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent) };
            Tip(tip, area, header, slider, value);
            Ui.Place(grid, area, row: row, columnSpan: 3);
        }
        Ui.Place(grid, header, row: row);
        Ui.Place(grid, slider, row: row, column: 1);
        Ui.Place(grid, value, row: row, column: 2);
        if (setting is not null)
        {
            _sliders[setting] = slider;
        }
        if (label is not null)
        {
            AutomationProperties.SetName(slider, Ui.Header(label));
        }
        return slider;
    }

    /// <summary>Shows the settings in the controls.</summary>
    private void LoadControls()
    {
        foreach (var (name, slider) in _sliders)
        {
            slider.Value = Math.Clamp(_settings.Number(name), slider.Minimum, slider.Maximum);
        }
        for (var i = 0; i < 6; i++)
        {
            _finalLevels[i].Value = Math.Clamp(_settings.FinalLevel(i), _finalLevels[i].Minimum, _finalLevels[i].Maximum);
        }
        _eq.IsChecked = _settings.Flag("eq_enabled");
        _voiceProcessing.IsChecked = _settings.Flag("voice_processing");
        _duck.IsChecked = _settings.Flag("duck_enabled");
        _gpu.IsChecked = _settings.Flag("use_gpu");
        _keepOriginal.IsChecked = _settings.Flag("keep_original_audio");
        _forcedSubtitles.IsChecked = _settings.Flag("forced_subtitles");
        _keepSubtitles.IsChecked = _settings.Flag("keep_other_subtitles");
        UpdateSubtitles();
        // The format of the file is that of its name.
        if (_output.Text.Trim() is { Length: > 0 } output && FileFormats.Of(output) is not null)
        {
            SetOutputFormat(SavedFormat);
        }
        _channels.SelectedIndex = Math.Max(0, Settings.ChannelChoices.ToList().IndexOf(_settings.Text("channels")));
        _codec.SelectedIndex = Math.Max(0, Settings.Codecs.ToList().IndexOf(_settings.Text("codec")));
        _bitrate.SelectedIndex = Math.Max(0, Settings.Bitrates.ToList().IndexOf(_settings.Text("bitrate")));
        _quality.SelectedIndex = _settings.Number("overlap") >= 4 ? 0 : 1;
        UpdateSound();
    }

    /// <summary>Takes the values of the controls that are not bound live, then saves the settings.</summary>
    private void SaveControls()
    {
        // It does not touch the sound of the film: never locked. Whole seconds:
        // the engine refuses a fraction.
        _settings.SetPreference("excerpt_seconds", Math.Round(double.IsNaN(_excerptLength.Value) ? 30 : _excerptLength.Value));
        if (_settings.Locked)
        {
            _settings.Save();
            return;
        }
        for (var i = 0; i < 6; i++)
        {
            _settings.SetFinalLevel(i, _finalLevels[i].Value);
        }
        _settings.SetFlag("eq_enabled", _eq.IsChecked == true);
        _settings.SetFlag("voice_processing", _voiceProcessing.IsChecked == true);
        _settings.SetFlag("duck_enabled", _duck.IsChecked == true);
        _settings.SetFlag("use_gpu", _gpu.IsChecked == true);
        _settings.SetFlag("keep_original_audio", _keepOriginal.IsChecked == true);
        _settings.SetFlag("forced_subtitles", _forcedSubtitles.IsChecked == true);
        _settings.SetFlag("keep_other_subtitles", _keepSubtitles.IsChecked == true);
        _settings.SetText("channels", Settings.ChannelChoices[Math.Max(0, _channels.SelectedIndex)]);
        _settings.SetText("codec", Settings.Codecs[Math.Max(0, _codec.SelectedIndex)]);
        _settings.SetText("bitrate", Settings.Bitrates[Math.Max(0, _bitrate.SelectedIndex)]);
        _settings.SetNumber("overlap", _quality.SelectedIndex == 1 ? 2 : 4);
        _settings.Save();
    }

    // ------------------------------------------------------------- film

    /// <summary>Reads the tracks of the film (the engine's probe command).</summary>
    private async Task ProbeFilmAsync()
    {
        var path = _film.Text.Trim();
        _probe = null;
        _excerpt = null;
        _written = null;
        _playOriginal.IsEnabled = _playProcessed.IsEnabled = false;
        _track.Items.Clear();
        _duration.Text = "";
        if (path.Length == 0 || !File.Exists(path))
        {
            ApplyLock();
            UpdateButtons();
            return;
        }
        EngineResult result;
        try
        {
            result = await _engine.RunAsync(["probe", path, "--language", _t.Language]);
        }
        catch (EngineStartException e)
        {
            SetStatus(e.Message, error: true);
            return;
        }
        if (_film.Text.Trim() != path)
        {
            return; // The film changed meanwhile.
        }
        if (result.First<Probed>() is not { } probe)
        {
            SetStatus(result.ErrorText, error: true);
            ApplyLock();
            UpdateButtons();
            return;
        }
        _probe = probe;
        foreach (var track in probe.Tracks)
        {
            _track.Items.Add(track.Description);
        }
        _track.SelectedIndex = Math.Max(0, probe.FirstUsable);
        // Those of the last processing of this film.
        _trackEdits = (System.Text.Json.Nodes.JsonArray?)probe.Tracks.ElementAtOrDefault(_track.SelectedIndex)?.TrackEdits.DeepClone() ?? [];
        _duration.Text = _t.T("Duration {d}", ("d", probe.DurationText));
        LimitExcerptStart();
        _excerptStart.Value = Math.Min(_excerptStart.Maximum, probe.Duration / 3);
        // The output follows the film unless the user chose another one.
        var output = _output.Text.Trim();
        var proposed = FileFormats.Apply(probe.DefaultOutput, SavedFormat);
        if (output.Length == 0 || output == _lastDefaultOutput)
        {
            _output.Text = proposed;
        }
        else if (FileFormats.Of(output) is { } format && !FileFormats.Choices(probe.HasVideo).Contains(format))
        {
            // The last file was a film and this one is a sound, or the reverse.
            _output.Text = FileFormats.Apply(output, SavedFormat);
        }
        _lastDefaultOutput = proposed;
        if (probe.FirstUsable < 0)
        {
            SetStatus(_t.T("This file has no 7.1, 5.1, stereo or mono track."), error: true);
        }
        else
        {
            SetStatus(probe.Prepared ? _t.T("Separation done ✔") : probe.Tracks[probe.FirstUsable].Note);
        }
        ApplyLock();
        UpdateButtons();
    }

    /// <summary>The excerpt must end before the film does.</summary>
    private void LimitExcerptStart()
    {
        if (_probe is { } probe)
        {
            _excerptStart.Maximum = Math.Max(1, probe.Duration - _excerptLength.Value);
        }
    }

    /// <summary>
    /// One film, one set of settings: once the processing of the film has
    /// begun, the window shows the settings it began with, locked, until its
    /// work files are cleaned up. The user's own settings come back with
    /// another film.
    /// </summary>
    private void ApplyLock()
    {
        if (_probe?.Tracks.ElementAtOrDefault(_track.SelectedIndex)?.LockedSettings is { } film)
        {
            SaveControls();
            _settings.Lock(film);
        }
        else if (_settings.Locked)
        {
            _settings.Unlock();
        }
        else
        {
            return;
        }
        LoadControls();
    }

    /// <summary>Asks the engine again whether the film is locked, after a task or a change of work folder.</summary>
    private async Task CheckLockAsync()
    {
        var path = _film.Text.Trim();
        if (_probe is null)
        {
            return;
        }
        _checkingLock = true;
        UpdateButtons();
        try
        {
            var result = await _engine.RunAsync(["probe", path, "--language", _t.Language]);
            if (_probe is not null && _film.Text.Trim() == path && result.First<Probed>() is { } probe)
            {
                _probe = probe;
                ApplyLock();
            }
        }
        catch (EngineStartException e)
        {
            SetStatus(e.Message, error: true);
        }
        finally
        {
            _checkingLock = false;
            UpdateButtons();
        }
    }

    /// <summary>Why the settings of the film are locked, and how to unlock them.</summary>
    private string LockText() => "🔒 " + _t.T("Settings locked: this film keeps those with which its processing began, so that the sound stays the same from beginning to end. To change them, click “Clean up”: the processing then starts again from the beginning.");

    private static string Hms(double seconds)
    {
        var s = (long)Math.Round(Math.Max(0, seconds));
        return $"{s / 3600}:{s % 3600 / 60:00}:{s % 60:00}";
    }

    // ------------------------------------------------------- the engine

    private bool Busy => _run is not null;

    /// <summary>
    /// The file “Show the result” selects: the last one written, else the
    /// output file of an earlier session.
    /// </summary>
    private string ResultFile => File.Exists(_written) ? _written : _output.Text.Trim();
    /// <summary>The settings can be changed: no task is running and the film is not locked.</summary>
    private bool Tunable => !Busy && !_checkingLock && !_settings.Locked;

    // The formats offered are those of films until a sound file is opened.
    private bool HasVideo => _probe?.HasVideo ?? true;

    /// <summary>The format of the settings for the file opened.</summary>
    private string SavedFormat => _settings.Text(FileFormats.Setting(HasVideo)).ToLowerInvariant() is { Length: > 0 } saved
        ? saved : FileFormats.Choices(HasVideo)[0];

    /// <summary>The format of the output file, the one its extension says; null when it is not in the lists.</summary>
    private string? OutputFormat => _output.Text.Trim() is { Length: > 0 } output ? FileFormats.Of(output) : SavedFormat;

    /// <summary>The number of channels of the new track (as out_channels in the engine).</summary>
    private int OutputChannels
    {
        get
        {
            var channels = Settings.ChannelChoices[Math.Max(0, _channels.SelectedIndex)] switch
            {
                "Source" => _probe?.Tracks.ElementAtOrDefault(_track.SelectedIndex)?.Channels ?? 6,
                "Stereo" => 2,
                "C71" => 8,
                _ => 6,
            };
            return OutputFormat == "mp3" ? Math.Min(channels, 2) : channels;
        }
    }

    /// <summary>Gives the output file this format; a name proposed by the program stays one.</summary>
    private void SetOutputFormat(string format)
    {
        var output = _output.Text.Trim();
        if (output.Length == 0)
        {
            return;
        }
        var proposed = output == _lastDefaultOutput;
        output = FileFormats.Apply(output, format);
        if (proposed)
        {
            _lastDefaultOutput = output;
        }
        _output.Text = output;
    }

    private void OnFormatChosen()
    {
        if (_showingFormat || FileFormats.Choices(HasVideo).ElementAtOrDefault(_fileFormat.SelectedIndex) is not { } format)
        {
            return;
        }
        _settings.SetPreference(FileFormats.Setting(HasVideo), FileFormats.Id(format));
        SetOutputFormat(format);
        UpdateSound();
    }

    /// <summary>
    /// Shows the format of the output file and what it does not keep, and
    /// greys out the choices it leaves no room for: some formats hold the new
    /// track alone, in a sound of their own; MP3 stops at stereo, AC3 and
    /// E-AC3 at 5.1; FLAC is lossless and has no bit rate.
    /// </summary>
    private void UpdateSound()
    {
        var format = OutputFormat;
        if (format is not null && FileFormats.Choices(HasVideo).Contains(format))
        {
            _settings.SetPreference(FileFormats.Setting(HasVideo), FileFormats.Id(format));
        }
        _showingFormat = true;
        var labels = _info?.FileFormatLabels(HasVideo).Select(f => f.Label).ToList() is { Count: > 0 } known
            ? known : FileFormats.Choices(HasVideo).ToList();
        if (!_fileFormat.Items.OfType<string>().SequenceEqual(labels))
        {
            _fileFormat.Items.Clear();
            labels.ForEach(_fileFormat.Items.Add);
        }
        _fileFormat.SelectedIndex = format is null ? -1 : FileFormats.Choices(HasVideo).ToList().IndexOf(format);
        _showingFormat = false;

        var alone = FileFormats.OnlyNewTrack(format);
        var surround71 = OutputChannels == 8;
        var note = format is null ? "" : _probe?.FormatNote(format) ?? "";
        if (surround71 && !alone)
        {
            note = $"{note} {_info?.ChannelsNote}".Trim();
        }
        _formatNote.Text = note.Length > 0 ? "⚠ " + note : "";
        _channels.IsEnabled = Tunable && format != "mp3";
        _codec.IsEnabled = Tunable && !alone && !surround71;
        _bitrate.IsEnabled = _codec.IsEnabled && !IsFlac;
        _keepOriginal.IsEnabled = Tunable && !alone;
    }

    private void UpdateButtons()
    {
        var idle = !Busy && !_checkingLock;
        foreach (var input in _inputs)
        {
            input.IsEnabled = idle;
        }
        foreach (var tunable in _tunables)
        {
            tunable.IsEnabled = Tunable;
        }
        UpdateSound();
        _lockNote.Text = Busy ? "🔒 " + _t.T("Settings locked while the processing runs.") : LockText();
        _lockNote.Visibility = Ui.ShownIf(Busy || _settings.Locked);
        var ready = _probe is { FirstUsable: >= 0 } && idle;
        _export.IsEnabled = ready;
        _prepare.IsEnabled = ready;
        _listen.IsEnabled = ready;
        _exportExcerpt.IsEnabled = ready;
        _trackNames.IsEnabled = ready;
        _clean.IsEnabled = _probe is not null && idle;
        _stop.IsEnabled = Busy;
        _showResult.IsEnabled = File.Exists(ResultFile);
        UpdateSubtitles();
    }

    /// <summary>
    /// The choices about the subtitles only mean something for a film that
    /// has forced ones; with no film yet, they can be set for the defaults.
    /// </summary>
    private void UpdateSubtitles()
    {
        var possible = Tunable && _probe is not { ForcedSubtitles: false };
        _forcedSubtitles.IsEnabled = possible;
        _keepSubtitles.IsEnabled = possible && _forcedSubtitles.IsChecked == true;
        _subtitlesNote.Text = _probe?.SubtitlesNote ?? "";
    }

    /// <summary>
    /// Starts <paramref name="command"/> (export or export-excerpt), after asking for the bit rate when that of the track
    /// to process is too high for the format. The answer is for this film
    /// only: the setting does not change.
    /// </summary>
    private async Task StartExportAsync(string command)
    {
        string? bitrate = null;
        // The question is about 5.1, in the audio format of the settings.
        if (OutputChannels == 6 && !FileFormats.OnlyNewTrack(OutputFormat)
            && Settings.Bitrates[Math.Max(0, _bitrate.SelectedIndex)] == "Source"
            && _probe?.Tracks.ElementAtOrDefault(_track.SelectedIndex)?.BitrateQuestions
                .ElementAtOrDefault(_codec.SelectedIndex) is { } question)
        {
            bitrate = await AskBitrateAsync(question);
            if (bitrate is null)
            {
                return;
            }
        }
        StartTask(command, bitrate);
    }

    /// <summary>Gives the engine the names of the tracks; deleted when the window closes.</summary>
    private static string TrackEditsFile => Path.Combine(Path.GetTempPath(), $"boost-voices-tracks-{Environment.ProcessId}.json");

    /// <summary>
    /// The arguments of <paramref name="command"/> on this film: the track,
    /// the settings, the output file and the names of the tracks.
    /// </summary>
    private List<string> FilmArguments(string command, string film)
    {
        var arguments = new List<string>
        {
            command, film, "--track", (_track.SelectedIndex + 1).ToString(System.Globalization.CultureInfo.InvariantCulture),
            "--language", _t.Language,
        };
        if (_settings.File is { } file && File.Exists(file))
        {
            arguments.AddRange(["--settings", file]);
        }
        if (_output.Text.Trim() is { Length: > 0 } output)
        {
            arguments.AddRange(["--out", output]);
        }
        try
        {
            File.WriteAllText(TrackEditsFile, _trackEdits.ToJsonString());
            arguments.AddRange(["--track-edits", TrackEditsFile]);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            // Never lost in silence: the names would be the original ones.
            AppendLog($"{_t.T("ERROR:")} {e.Message}");
        }
        return arguments;
    }

    /// <summary>
    /// Starts the engine for <paramref name="command"/> (prepare, preview,
    /// export-excerpt, export, clean) on the film and track of the form, with the current
    /// settings.
    /// </summary>
    private void StartTask(string command, string? bitrate = null)
    {
        if (Busy || _checkingLock || _probe is null)
        {
            return;
        }
        SaveControls();
        var arguments = FilmArguments(command, _film.Text.Trim());
        if (bitrate is not null)
        {
            arguments.AddRange(["--bitrate", bitrate]);
        }
        if (command is "preview" or "export-excerpt")
        {
            StopPlaying();
            arguments.AddRange(["--start", ((int)_excerptStart.Value).ToString(System.Globalization.CultureInfo.InvariantCulture)]);
        }
        try
        {
            _run = _engine.Start(arguments, line => OnWindowThread(() => OnEngineLine(line)),
                line => OnWindowThread(() => { if (line.Trim().Length > 0) { AppendLog(line); } }));
        }
        catch (EngineStartException e)
        {
            SetStatus(e.Message, error: true);
            return;
        }
        _runCommand = command;
        _progress.Value = 0;
        SetStatus("");
        UpdateButtons();
        var run = _run;
        _ = run.Completion.ContinueWith(task => OnWindowThread(async () => await OnTaskEndedAsync(run, task.Result)), TaskScheduler.Default);
    }

    private async void OnEngineLine(string line)
    {
        switch (EngineEvent.Parse(line))
        {
            case LogLine log:
                AppendLog(log.Text);
                break;
            case ProgressMade progress:
                _progress.Value = Math.Clamp(progress.Fraction * 100, 0, 100);
                _status.Text = progress.Message;
                break;
            case Question question when _run is { } run:
                // The first line is the title of the dialog, the rest its text.
                var parts = question.Text.Split('\n', 2);
                var yes = await ConfirmAsync(parts[0].Trim(), parts.Length > 1 ? parts[1].Trim() : "",
                    _t.T("Continue on the processor"));
                run.Answer(yes);
                break;
            case PreviewReady preview:
                _excerpt = (preview.Original, preview.Processed);
                _playOriginal.IsEnabled = _playProcessed.IsEnabled = true;
                SetStatus(_t.T("Excerpt ready: playing the processed result."));
                await PlayAsync(preview.Processed);
                break;
            case Done done:
                if (_runCommand == "export" && !string.IsNullOrEmpty(done.Output))
                {
                    // The file really written: it can differ from the one chosen
                    // when that folder could not be written to.
                    _output.Text = done.Output;
                }
                if (!string.IsNullOrEmpty(done.Output))
                {
                    _written = done.Output;
                }
                SetStatus(_runCommand switch
                {
                    "export-excerpt" => _t.T("Excerpt written: {file}", ("file", done.Output ?? "")),
                    "export" => _t.T("Finished successfully: {file}", ("file", done.Output ?? "")),
                    "clean" => CleanedText(),
                    "prepare" => _t.T("Separation ready: listen to an excerpt, then start the export."),
                    _ => _t.T("Separation done ✔"),
                });
                _progress.Value = 100;
                if (_runCommand == "clean")
                {
                    // The settings of the film stay in the window, now
                    // unlocked: usually only one of them is to be changed.
                    _settings.Unlock(keepFilm: true);
                    // The status line alone is easy to miss: say it in a dialog too.
                    await ShowMessageAsync(_t.T("Clean-up complete"), CleanedText());
                }
                break;
            case EngineError error:
                AppendLog($"{_t.T("ERROR:")} {error.Message}");
                SetStatus(error.Message, error: true);
                break;
            default:
                if (line.Trim().Length > 0 && !line.TrimStart().StartsWith('{'))
                {
                    AppendLog(line);
                }
                break;
        }
    }

    /// <summary>Confirms the clean-up, naming the film of the form.</summary>
    private string CleanedText() => _t.T("The work files of the film “{film}” have been cleaned up.",
        ("film", Path.GetFileNameWithoutExtension(_film.Text.Trim())));

    private async Task OnTaskEndedAsync(EngineRun run, int exitCode)
    {
        if (!ReferenceEquals(run, _run))
        {
            return;
        }
        _run = null;
        if (run.Killed)
        {
            _progress.Value = 0;
            SetStatus(_t.T("Stopped."));
        }
        _ = exitCode;
        await CheckLockAsync();
        UpdateButtons();
    }

    private void StopTask()
    {
        if (_run is { } run)
        {
            SetStatus(_t.T("Stopping…"));
            run.Kill();
        }
    }

    private void SetStatus(string text, bool error = false)
    {
        _status.Text = text;
        _status.Foreground = error && Ui.TryGetResource("SystemFillColorCriticalBrush") is Brush critical
            ? critical
            : Ui.TryGetResource("TextFillColorPrimaryBrush") as Brush;
    }

    // -------------------------------------------------------------- log

    private void AppendLog(string line)
    {
        _log.AppendLine(line);
        if (!_logTimer.IsRunning)
        {
            _logTimer.Start();
        }
    }

    private void ShowLog()
    {
        _logText.Text = _log.ToString().TrimEnd();
        _logScroll.UpdateLayout();
        _logScroll.ChangeView(null, _logScroll.ScrollableHeight, null, disableAnimation: true);
    }

    private void CopyLog()
    {
        var package = new Windows.ApplicationModel.DataTransfer.DataPackage();
        package.SetText(_log.ToString());
        Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(package);
    }

    // ---------------------------------------------------------- excerpt

    /// <summary>Plays a WAV file with the ffplay shipped next to the engine (no window).</summary>
    private async Task PlayAsync(string? file)
    {
        StopPlaying();
        if (string.IsNullOrEmpty(file) || !File.Exists(file))
        {
            return;
        }
        var ffplay = Path.Combine(Path.GetDirectoryName(_engine.Command.FileName) ?? AppContext.BaseDirectory, "ffplay.exe");
        if (!File.Exists(ffplay))
        {
            await ShowMessageAsync(_t.T("ERROR:"), ffplay);
            return;
        }
        var start = new ProcessStartInfo(ffplay) { UseShellExecute = false, CreateNoWindow = true };
        foreach (var argument in new[] { "-nodisp", "-autoexit", "-loglevel", "quiet", file })
        {
            start.ArgumentList.Add(argument);
        }
        try
        {
            _player = Process.Start(start);
        }
        catch (System.ComponentModel.Win32Exception e)
        {
            await ShowMessageAsync(_t.T("ERROR:"), e.Message);
        }
    }

    private void StopPlaying()
    {
        try
        {
            if (_player is { HasExited: false })
            {
                _player.Kill();
            }
        }
        catch (Exception e) when (e is InvalidOperationException or System.ComponentModel.Win32Exception)
        {
            // Already stopped.
        }
        _player = null;
    }

    // ------------------------------------------------------------ theme

    /// <summary>The theme chosen in the Preferences, for the dialogs too.</summary>
    private ElementTheme CurrentTheme => (Content as FrameworkElement)?.RequestedTheme ?? ElementTheme.Default;

    /// <summary>"system" (follows Windows), "dark" or "light", applied at once.</summary>
    private void ApplyTheme(string theme)
    {
        var requested = theme switch
        {
            "dark" => ElementTheme.Dark,
            "light" => ElementTheme.Light,
            _ => ElementTheme.Default,
        };
        if (Content is FrameworkElement root)
        {
            root.RequestedTheme = requested;
        }
        AppWindow.TitleBar.PreferredTheme = requested switch
        {
            ElementTheme.Dark => TitleBarTheme.Dark,
            ElementTheme.Light => TitleBarTheme.Light,
            _ => TitleBarTheme.UseDefaultAppMode,
        };
    }

    // ---------------------------------------------------------- closing

    private async void OnWindowClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        if (_closeConfirmed)
        {
            return;
        }
        args.Cancel = true;
        await RequestCloseAsync();
    }

    private async Task RequestCloseAsync()
    {
        if (Busy && !await ConfirmAsync(_t.T("A processing is running"),
                _t.T("If you quit now, it stops. An interrupted voice separation resumes where it stopped the next time."),
                _t.T("Quit"), _t.T("Continue the processing")))
        {
            return;
        }
        // Its files cannot be deleted before the engine has stopped.
        if (_run is { } run)
        {
            StopTask();
            await run.Completion;
        }
        SaveControls();
        if (!await OfferCleanUpAsync())
        {
            return;
        }
        _closeConfirmed = true;
        Close();
    }

    /// <summary>
    /// Offers to delete the work files left in the work folder, ticked for
    /// the films that need them no more; false when the window must stay open.
    /// </summary>
    private async Task<bool> OfferCleanUpAsync()
    {
        if (_dialogOpen)
        {
            return true;
        }
        try
        {
            var result = await _engine.RunAsync(["work-files", "--language", _t.Language]);
            if (result.First<WorkFiles>() is not { Films.Count: > 0 } left)
            {
                return true;
            }
            if (await AskCleanUpAsync(left.Films) is not { } folders)
            {
                return false;
            }
            if (folders.Count == 0)
            {
                return true;
            }
            var arguments = new List<string> { "clean-work-files", "--language", _t.Language };
            foreach (var folder in folders)
            {
                arguments.AddRange(["--dir", folder]);
            }
            var cleaned = await _engine.RunAsync(arguments);
            if (cleaned.ExitCode == 0)
            {
                return true;
            }
            await CheckLockAsync();
            SetStatus(_t.T("The work files could not be deleted: {err}", ("err", cleaned.ErrorText)), error: true);
            return false;
        }
        catch (EngineStartException)
        {
            return true; // No engine, nothing to offer.
        }
    }

    private void CleanUp()
    {
        StopPlaying();
        _run?.Kill();
        SaveControls();
        try
        {
            File.Delete(TrackEditsFile);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            // A small file left in the temporary folder.
        }
    }
}
