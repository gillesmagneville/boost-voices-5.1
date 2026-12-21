// SPDX-License-Identifier: GPL-3.0-only

using Microsoft.UI.Xaml;

namespace BoostVoices;

/// <summary>
/// Entry point of the application. "Open with" in File Explorer starts it
/// with the path of a film; the Start menu shortcut starts it with nothing.
/// </summary>
public partial class App : Application
{
    private Window? _window;

    public App()
    {
        // Before anything else, so that an error at start-up leaves a trace too.
        UnhandledException += (_, e) => CrashLog.Write(e.Exception);
        AppDomain.CurrentDomain.UnhandledException += (_, e) => CrashLog.Write(
            e.ExceptionObject as Exception ?? new InvalidOperationException(e.ExceptionObject?.ToString()));
        try
        {
            InitializeComponent();
        }
        catch (Exception exception)
        {
            CrashLog.Write(exception);
            throw;
        }
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        try
        {
            // The first element is the path of the program itself.
            var film = Environment.GetCommandLineArgs().Skip(1).FirstOrDefault(a => !a.StartsWith("--", StringComparison.Ordinal));
            _window = new MainWindow(film);
            _window.Activate();
        }
        catch (Exception exception)
        {
            CrashLog.Write(exception);
            throw;
        }
    }
}

/// <summary>
/// Last-resort trace: an error nobody handled is appended to
/// <c>boost-voices-app.log</c> in the temporary folder of the user before the
/// application stops, so that a crash can be reported with something to go on.
/// </summary>
internal static class CrashLog
{
    private static Exception? _lastWritten;

    public static void Write(Exception exception)
    {
        if (ReferenceEquals(exception, _lastWritten))
        {
            return;
        }
        _lastWritten = exception;
        try
        {
            var file = Path.Combine(Path.GetTempPath(), "boost-voices-app.log");
            File.AppendAllText(file, $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] {exception}{Environment.NewLine}");
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            // Nothing more can be done.
        }
    }
}
