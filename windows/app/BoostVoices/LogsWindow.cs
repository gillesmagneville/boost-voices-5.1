// SPDX-License-Identifier: GPL-3.0-only

using BoostVoices.Core;
using BoostVoices.Core.Localization;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics;

namespace BoostVoices;

/// <summary>
/// The saved logs: a list to choose from, the text of the chosen one, and what
/// deletes them. A window of its own, so that the settings of the main window
/// can be compared with those of a log, even during a processing.
/// </summary>
public sealed class LogsWindow : Window
{
    private readonly LogStore _store;
    private readonly Translator _t;
    private readonly ListView _list = new() { SelectionMode = ListViewSelectionMode.Single };
    private readonly TextBlock _none;
    private readonly TextBlock _text = Ui.LogText();
    private readonly TextBlock _error = Ui.Text("");
    private readonly Button _delete = new();
    private readonly Button _deleteAll = new();
    private readonly Button _copy = new();

    // The logs of the list, in its order, with their boxes.
    private List<(SavedLog Log, CheckBox Box)> _shown = [];

    public LogsWindow(LogStore store, Translator translator, ElementTheme theme, double scale)
    {
        _store = store;
        _t = translator;
        Title = _t.T("Saved logs");
        SystemBackdrop = new MicaBackdrop();
        var area = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        AppWindow.Resize(new SizeInt32(Math.Min((int)(1000 * scale), area.Width), Math.Min((int)(680 * scale), area.Height)));
        var icon = Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico");
        if (File.Exists(icon))
        {
            AppWindow.SetIcon(icon);
        }

        AutomationProperties.SetName(_list, _t.T("Saved logs"));
        _none = Ui.Text(_t.T("No saved log."), dim: true);
        _none.VerticalAlignment = VerticalAlignment.Top;
        _list.SelectionChanged += (_, _) => ShowSelected();
        var root = Ui.Columns(Ui.Pixels(320), Ui.Star());
        root.Padding = new Thickness(16);
        root.RowDefinitions.Add(new RowDefinition { Height = Ui.Star() });
        Ui.Rows(root, 2);
        Ui.Place(root, _list, row: 0);
        Ui.Place(root, _none, row: 0);
        Ui.Place(root, Ui.LogFrame(new ScrollViewer { Content = _text }), row: 0, column: 1);
        Ui.Place(root, _error, row: 1, columnSpan: 2);

        _delete.Content = _t.T("Delete the ticked logs");
        _delete.Flyout = Confirmation(_t.T("Delete the ticked logs?"), all: false);
        _deleteAll.Content = _t.T("Delete all");
        _deleteAll.Flyout = Confirmation(_t.T("Delete all the saved logs?"), all: true);
        _copy.Content = _t.T("Copy the log");
        _copy.Click += (_, _) => Ui.CopyText(_text.Text);
        var close = new Button { Content = _t.T("Close") };
        // Once the click is over: a window closed during it takes its button away
        // from the screen readers that pressed it, which get an error.
        close.Click += (_, _) => DispatcherQueue.TryEnqueue(Close);
        var left = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        left.Children.Add(_delete);
        left.Children.Add(_deleteAll);
        var right = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, HorizontalAlignment = HorizontalAlignment.Right };
        right.Children.Add(_copy);
        right.Children.Add(close);
        var buttons = new Grid();
        buttons.Children.Add(left);
        buttons.Children.Add(right);
        Ui.Place(root, buttons, row: 2, columnSpan: 2);
        Content = root;
        ApplyTheme(theme);
        Reload();
    }

    public void ApplyTheme(ElementTheme theme)
    {
        ((FrameworkElement)Content).RequestedTheme = theme;
        AppWindow.TitleBar.PreferredTheme = Ui.TitleBarThemeOf(theme);
    }

    /// <summary>Reads the folder again; the log being read and the ticks stay.</summary>
    public void Reload()
    {
        var read = Selected?.Path;
        var ticked = Ticked.Select(log => log.Path).ToHashSet();
        IReadOnlyList<SavedLog> logs = [];
        try
        {
            logs = _store.List();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            ShowError(e.Message);
        }
        _shown = logs.Select(log => (log, new CheckBox { MinWidth = 0, IsChecked = ticked.Contains(log.Path) })).ToList();
        _list.Items.Clear();
        foreach (var (log, box) in _shown)
        {
            AutomationProperties.SetName(box, $"{log.Film}, {log.Date}");
            box.Checked += (_, _) => UpdateDelete();
            box.Unchecked += (_, _) => UpdateDelete();
            var name = Ui.Text(log.Film, wrap: false);
            name.TextTrimming = TextTrimming.CharacterEllipsis;
            ToolTipService.SetToolTip(name, log.Film);
            var texts = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            texts.Children.Add(name);
            texts.Children.Add(Ui.Text(log.Date, dim: true, wrap: false));
            var line = Ui.Columns(GridLength.Auto, Ui.Star());
            line.Padding = new Thickness(0, 4, 0, 4);
            Ui.Place(line, box, row: 0);
            Ui.Place(line, texts, row: 0, column: 1);
            var item = new ListViewItem { Content = line, HorizontalContentAlignment = HorizontalAlignment.Stretch };
            AutomationProperties.SetName(item, $"{log.Film}, {log.Date}");
            _list.Items.Add(item);
        }
        _none.Visibility = Ui.ShownIf(_shown.Count == 0);
        _deleteAll.IsEnabled = _shown.Count > 0;
        UpdateDelete();
        _list.SelectedIndex = _shown.Count == 0 ? -1 : Math.Max(0, _shown.FindIndex(s => s.Log.Path == read));
        ShowSelected();
    }

    private SavedLog? Selected => _shown.ElementAtOrDefault(_list.SelectedIndex).Log;

    private IEnumerable<SavedLog> Ticked => _shown.Where(s => s.Box.IsChecked == true).Select(s => s.Log);

    private void UpdateDelete() => _delete.IsEnabled = Ticked.Any();

    private void ShowSelected()
    {
        _copy.IsEnabled = Selected is not null;
        try
        {
            _text.Text = Selected is { } log ? File.ReadAllText(log.Path) : "";
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            _text.Text = e.Message;
        }
    }

    private void ShowError(string text)
    {
        _error.Text = text;
        _error.Visibility = Ui.ShownIf(text.Length > 0);
    }

    /// <summary>What a button that deletes logs opens: the question and the button that does it.</summary>
    private Flyout Confirmation(string question, bool all)
    {
        var confirm = new Button { Content = _t.T("Delete") };
        var panel = new StackPanel { Spacing = 12, MaxWidth = 320 };
        panel.Children.Add(Ui.Title(question));
        panel.Children.Add(Ui.Text(_t.T("They cannot be brought back. Your files and their work files are not touched.")));
        panel.Children.Add(confirm);
        var flyout = new Flyout { Content = panel };
        confirm.Click += (_, _) =>
        {
            flyout.Hide();
            ShowError("");
            try
            {
                LogStore.Delete((all ? _shown.Select(s => s.Log) : Ticked).Select(log => log.Path).ToList());
            }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException)
            {
                ShowError(_t.T("The logs could not be deleted: {err}", ("err", e.Message)));
            }
            Reload();
        };
        return flyout;
    }
}
