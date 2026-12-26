// SPDX-License-Identifier: GPL-3.0-only

using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace BoostVoices;

/// <summary>Small helpers to build the window in code (as in planche-contact-windows).</summary>
internal static class Ui
{
    /// <summary>A label of the Linux window used as the header of a WinUI control, without its colon.</summary>
    public static string Header(string label) => label.TrimEnd().TrimEnd(':').TrimEnd();

    public static void Place(Grid grid, FrameworkElement element, int row, int column = 0, int columnSpan = 1)
    {
        Grid.SetRow(element, row);
        Grid.SetColumn(element, column);
        Grid.SetColumnSpan(element, columnSpan);
        grid.Children.Add(element);
    }

    public static Grid Columns(params GridLength[] widths)
    {
        var grid = new Grid { ColumnSpacing = 12, RowSpacing = 8 };
        foreach (var width in widths)
        {
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = width });
        }
        return grid;
    }

    public static void Rows(Grid grid, int count)
    {
        for (var i = 0; i < count; i++)
        {
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        }
    }

    public static GridLength Star(double value = 1) => new(value, GridUnitType.Star);

    public static GridLength Pixels(double value) => new(value, GridUnitType.Pixel);

    public static Visibility ShownIf(bool shown) => shown ? Visibility.Visible : Visibility.Collapsed;

    public static TextBlock Text(string text, bool dim = false, bool wrap = true)
    {
        var block = new TextBlock
        {
            Text = text,
            TextWrapping = wrap ? TextWrapping.Wrap : TextWrapping.NoWrap,
            VerticalAlignment = VerticalAlignment.Center,
        };
        if (dim && TryGetResource("TextFillColorSecondaryBrush") is Microsoft.UI.Xaml.Media.Brush brush)
        {
            block.Foreground = brush;
        }
        return block;
    }

    public static TextBlock Title(string text, string style = "BodyStrongTextBlockStyle")
    {
        var block = new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap };
        if (TryGetResource(style) is Style found)
        {
            block.Style = found;
        }
        else
        {
            block.FontWeight = Microsoft.UI.Text.FontWeights.SemiBold;
        }
        return block;
    }

    /// <summary>A standard resource of the WinUI controls, or null.</summary>
    public static object? TryGetResource(string key)
    {
        try
        {
            return Application.Current.Resources.TryGetValue(key, out var value) ? value : null;
        }
        catch (Exception)
        {
            // Purely cosmetic: the default look will do.
            return null;
        }
    }

    /// <summary>The text of a log: it can be selected.</summary>
    public static TextBlock LogText() => new()
    {
        TextWrapping = TextWrapping.Wrap,
        IsTextSelectionEnabled = true,
        FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Cascadia Mono, Consolas"),
        FontSize = 12,
    };

    /// <summary>The thin frame around a log.</summary>
    public static Border LogFrame(ScrollViewer log)
    {
        var frame = new Border
        {
            Child = log,
            Padding = new Thickness(8),
            CornerRadius = new CornerRadius(4),
            BorderThickness = new Thickness(1),
        };
        if (TryGetResource("ControlStrokeColorDefaultBrush") is Microsoft.UI.Xaml.Media.Brush stroke)
        {
            frame.BorderBrush = stroke;
        }
        return frame;
    }

    public static void CopyText(string text)
    {
        var package = new Windows.ApplicationModel.DataTransfer.DataPackage();
        package.SetText(text);
        Windows.ApplicationModel.DataTransfer.Clipboard.SetContent(package);
    }

    public static TitleBarTheme TitleBarThemeOf(ElementTheme theme) => theme switch
    {
        ElementTheme.Dark => TitleBarTheme.Dark,
        ElementTheme.Light => TitleBarTheme.Light,
        _ => TitleBarTheme.UseDefaultAppMode,
    };

    public static Button AccentButton(string text)
    {
        var button = new Button { Content = text };
        if (TryGetResource("AccentButtonStyle") is Style accent)
        {
            button.Style = accent;
        }
        return button;
    }

    public static ComboBox Combo(IEnumerable<string> items, int selected = 0, string? header = null)
    {
        var combo = new ComboBox { MinWidth = 160 };
        if (header is not null)
        {
            combo.Header = header;
        }
        foreach (var item in items)
        {
            combo.Items.Add(item);
        }
        combo.SelectedIndex = selected;
        return combo;
    }
}
