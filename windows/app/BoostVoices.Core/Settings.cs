// SPDX-License-Identifier: GPL-3.0-only

using System.Globalization;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace BoostVoices.Core;

/// <summary>
/// The settings, as the engine reads them (engine/src/settings.rs): a JSON
/// object whose fields keep the engine's names. The window changes the fields
/// it shows and leaves the others alone, then writes the file and gives it to
/// the engine (<c>--settings FILE</c>). The engine gives the file and the
/// default values with its <c>info</c> command.
/// </summary>
public sealed class Settings(JsonObject values, JsonObject defaults, string? file,
    JsonObject? userDefaults = null, string? userDefaultsFile = null)
{
    private static readonly JsonSerializerOptions Indented = new() { WriteIndented = true };

    // The user's own values while those of a film are in use.
    private JsonObject? _own;

    public JsonObject Values { get; private set; } = values;
    public JsonObject Defaults { get; } = defaults;
    public string? File { get; } = file;

    /// <summary>The defaults saved by the user (<see cref="SaveAsDefaults"/>), or null.</summary>
    public JsonObject? UserDefaults { get; private set; } = userDefaults;

    public double Number(string name) =>
        Values[name] is JsonValue v && v.TryGetValue<double>(out var d) ? d
        : Defaults[name] is JsonValue dv && dv.TryGetValue<double>(out var dd) ? dd : 0;

    public void SetNumber(string name, double value) => Values[name] = Math.Round(value, 3);

    public bool Flag(string name) =>
        Values[name] is JsonValue v && v.TryGetValue<bool>(out var b) ? b
        : Defaults[name] is JsonValue dv && dv.TryGetValue<bool>(out var db) && db;

    public void SetFlag(string name, bool value) => Values[name] = value;

    public string Text(string name) =>
        Values[name] is JsonValue v && v.TryGetValue<string>(out var s) ? s
        : Defaults[name] is JsonValue dv && dv.TryGetValue<string>(out var ds) ? ds : "";

    /// <summary>The program's own value of <paramref name="name"/>, whatever the user chose.</summary>
    public string DefaultText(string name) =>
        Defaults[name] is JsonValue v && v.TryGetValue<string>(out var s) ? s : "";

    public void SetText(string name, string value) => Values[name] = value;

    /// <summary>The final level of channel <paramref name="index"/> (0 to 5), in dB.</summary>
    public double FinalLevel(int index) =>
        (Values["final_db"] as JsonArray ?? Defaults["final_db"] as JsonArray) is { } levels
        && index < levels.Count && levels[index] is JsonValue v && v.TryGetValue<double>(out var d) ? d : 0;

    public void SetFinalLevel(int index, double value)
    {
        var levels = Values["final_db"] as JsonArray ?? (JsonArray)Defaults["final_db"]!.DeepClone();
        while (levels.Count < 6)
        {
            levels.Add(0.0);
        }
        levels[index] = Math.Round(value, 3);
        Values["final_db"] = levels;
    }

    /// <summary>The codecs in the engine's order: "Ac3", "Eac3", "Flac".</summary>
    public static readonly IReadOnlyList<string> Codecs = ["Ac3", "Eac3", "Flac"];

    /// <summary>The numbers of channels in the engine's order: 5.1, that of the original, stereo, 7.1.</summary>
    public static readonly IReadOnlyList<string> ChannelChoices = ["C51", "Source", "Stereo", "C71"];

    /// <summary>The bit rates in the engine's order: "Source", "K640", "K448".</summary>
    public static readonly IReadOnlyList<string> Bitrates = ["Source", "K640", "K448"];

    /// <summary>
    /// Back to the default values: those of the program or, with
    /// <paramref name="mine"/>, those saved by the user. The Preferences and
    /// the folders are kept (as with_preferences_of in settings.rs).
    /// </summary>
    public void Reset(bool mine = false) => Use(mine && UserDefaults is not null ? UserDefaults : Defaults);

    /// <summary>
    /// Takes <paramref name="values"/> (defaults, or those the analysis
    /// suggests); the Preferences and the folders are kept.
    /// </summary>
    public void Use(JsonObject values)
    {
        var keep = new[] { "language", "theme", "precision", "work_dir", "excerpt_seconds" };
        var fresh = (JsonObject)values.DeepClone();
        foreach (var name in keep)
        {
            if (Values[name] is { } value)
            {
                fresh[name] = value.DeepClone();
            }
        }
        Values = fresh;
    }

    /// <summary>
    /// True while the values are those of a film whose processing has begun:
    /// they do not change until its work files are cleaned up.
    /// </summary>
    public bool Locked => _own is not null;

    /// <summary>
    /// Uses the values of a film, setting the user's own aside. The format of
    /// the file does not touch the processing: it is never locked.
    /// </summary>
    public void Lock(JsonObject film)
    {
        _own ??= Values;
        Values = (JsonObject)film.DeepClone();
        foreach (var name in new[] { "video_format", "sound_format" })
        {
            if (_own[name] is { } format)
            {
                Values[name] = format.DeepClone();
            }
        }
    }

    /// <summary>
    /// The user's own values again or, with <paramref name="keepFilm"/>
    /// (after a clean-up), those of the film, now free to change.
    /// </summary>
    public void Unlock(bool keepFilm = false)
    {
        if (_own is not null && !keepFilm)
        {
            Values = _own;
        }
        _own = null;
    }

    /// <summary>Changes a preference, which does not depend on the film.</summary>
    public void SetPreference(string name, JsonNode value)
    {
        Values[name] = value;
        if (_own is not null)
        {
            _own[name] = value.DeepClone();
        }
    }

    /// <summary>
    /// Writes the settings file, with the user's own values even while those
    /// of a film are in use; false when it cannot be written.
    /// </summary>
    public bool Save() => Write(File, _own ?? Values);

    /// <summary>
    /// Keeps the current values as the user's defaults, with which the engine
    /// starts the window from now on; false when they cannot be written.
    /// </summary>
    public bool SaveAsDefaults()
    {
        if (!Write(userDefaultsFile, Values))
        {
            return false;
        }
        UserDefaults = (JsonObject)Values.DeepClone();
        return true;
    }

    private static bool Write(string? file, JsonObject values)
    {
        if (string.IsNullOrEmpty(file))
        {
            return false;
        }
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(file)!);
            System.IO.File.WriteAllText(file, values.ToJsonString(Indented));
            return true;
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return false;
        }
    }

    /// <summary>"-3.0 dB": a value with one decimal and its unit.</summary>
    public static string Format(double value, string unit, int decimals = 1) =>
        value.ToString("F" + decimals.ToString(CultureInfo.InvariantCulture), CultureInfo.CurrentCulture) + " " + unit;
}
