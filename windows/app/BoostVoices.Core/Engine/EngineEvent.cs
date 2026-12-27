// SPDX-License-Identifier: GPL-3.0-only

using System.Text.Json;
using System.Text.Json.Nodes;

namespace BoostVoices.Core.Engine;

/// <summary>
/// One event written by the engine: a line of JSON (engine/src/events.rs and
/// engine/src/main.rs). An event or a field this window does not know is
/// ignored.
/// </summary>
public abstract record EngineEvent
{
    /// <summary>The event of a line, or null for anything else.</summary>
    public static EngineEvent? Parse(string line)
    {
        var text = line.Trim();
        if (text.Length == 0 || text[0] != '{')
        {
            return null;
        }
        JsonObject? json;
        try
        {
            json = JsonNode.Parse(text) as JsonObject;
        }
        catch (JsonException)
        {
            return null;
        }
        if (json is null)
        {
            return null;
        }
        return Str(json, "event") switch
        {
            "log" => new LogLine(Str(json, "text") ?? ""),
            "progress" => new ProgressMade(Num(json, "fraction"), Str(json, "message") ?? ""),
            "question" => new Question(Str(json, "text") ?? ""),
            "preview" => new PreviewReady(Str(json, "original") ?? "", Str(json, "processed") ?? ""),
            "analysis" => new AnalysisReady(Str(json, "text") ?? "", json["settings"] as JsonObject),
            "done" => new Done(Str(json, "output")),
            "error" => new EngineError(Str(json, "message") ?? ""),
            "probe" => new Probed(json),
            "info" => new EngineInfo(json),
            "work_files" => new WorkFiles(json),
            "tracks" => new TrackNames(json),
            "strings" => new StringsTable(
                Str(json, "language") ?? "en",
                json["strings"] is JsonObject table
                    ? table.Where(p => p.Value is JsonValue).ToDictionary(p => p.Key, p => p.Value!.GetValue<string>())
                    : []),
            _ => null,
        };
    }

    internal static string? Str(JsonObject json, string name) =>
        json[name] is JsonValue value && value.TryGetValue<string>(out var text) ? text : null;

    internal static double Num(JsonObject json, string name) =>
        json[name] is JsonValue value && value.TryGetValue<double>(out var number) ? number : 0;
}

public sealed record LogLine(string Text) : EngineEvent;

public sealed record ProgressMade(double Fraction, string Message) : EngineEvent;

/// <summary>A yes/no question the engine waits for (answer with <see cref="EngineRun.Answer"/>).</summary>
public sealed record Question(string Text) : EngineEvent;

public sealed record PreviewReady(string Original, string Processed) : EngineEvent;

/// <summary>
/// What the analysis of the file found, already translated, and the settings
/// it suggests; null when there is nothing to change.
/// </summary>
public sealed record AnalysisReady(string Text, JsonObject? Settings) : EngineEvent;

public sealed record Done(string? Output) : EngineEvent;

public sealed record EngineError(string Message) : EngineEvent;

public sealed record StringsTable(string Language, IReadOnlyDictionary<string, string> Strings) : EngineEvent;

/// <summary>An audio track; <c>Note</c> says when a pseudo 5.1 track is built from it (stereo, mono).</summary>
public sealed record Track(int Index, string Description, bool Usable, string Note = "")
{
    public int Channels { get; init; }

    /// <summary>
    /// In the order of <see cref="Settings.Codecs"/>, what to ask before an
    /// export at the bit rate of this track when it is too high for the
    /// codec; null when there is nothing to ask.
    /// </summary>
    public IReadOnlyList<string?> BitrateQuestions { get; init; } = [];

    /// <summary>
    /// The settings with which the processing of this track began: the window
    /// locks its own on them until the clean-up. Null when it has not begun.
    /// </summary>
    public JsonObject? LockedSettings { get; init; }

    /// <summary>The names and languages of tracks changed when this track was last processed (never locked).</summary>
    public JsonArray TrackEdits { get; init; } = [];
}

/// <summary>
/// A track of the output file, with its name and its language
/// (engine/src/tracks.rs). <c>Kept</c>: written in the output file.
/// </summary>
public sealed record NamedTrack(string Kind, int Index, string Label, string Name, string Language)
{
    public string OriginalName { get; init; } = "";
    public string OriginalLanguage { get; init; } = "";
    public bool Kept { get; init; }

    /// <summary>
    /// What the user changed to get this name and this language, as the engine
    /// reads it; null when nothing did.
    /// </summary>
    public JsonObject? Edit(string name, string language)
    {
        name = name.Trim();
        var edit = new JsonObject { ["kind"] = Kind, ["index"] = Index };
        if (name != OriginalName)
        {
            edit["name"] = name;
        }
        if (language != OriginalLanguage)
        {
            edit["language"] = language;
        }
        return edit.Count > 2 ? edit : null;
    }
}

/// <summary>The tracks of the output file and the languages to choose from (the <c>tracks</c> command).</summary>
public sealed record TrackNames(JsonObject Json) : EngineEvent
{
    /// <summary>False when the format of the output file has no room for names.</summary>
    public bool Editable => Json["editable"] is JsonValue v && v.TryGetValue<bool>(out var editable) && editable;

    /// <summary>What the format does with the names, already translated; empty when it keeps them all.</summary>
    public string Note => Str(Json, "note") ?? "";

    public IReadOnlyList<(string Code, string Label)> Languages =>
        Json["languages"] is JsonArray languages
            ? languages.OfType<JsonObject>().Select(l => (Str(l, "code") ?? "", Str(l, "label") ?? "")).ToList()
            : [];

    public IReadOnlyList<NamedTrack> Tracks =>
        Json["tracks"] is JsonArray tracks
            ? tracks.OfType<JsonObject>().Select(t => new NamedTrack(
                Str(t, "kind") ?? "", (int)Num(t, "index"), Str(t, "label") ?? "", Str(t, "name") ?? "", Str(t, "language") ?? "")
            {
                OriginalName = Str(t, "original_name") ?? "",
                OriginalLanguage = Str(t, "original_language") ?? "",
                Kept = t["kept"] is JsonValue k && k.TryGetValue<bool>(out var kept) && kept,
            }).ToList()
            : [];
}

/// <summary>
/// A film that still has files in the work folder; <c>Finished</c> when
/// nothing is left to do with them, <c>InUse</c> while it is being processed.
/// </summary>
public sealed record FilmFiles(string Folder, string Description, bool Finished, bool InUse = false);

/// <summary>The films that still have files in the work folder (the <c>work-files</c> command).</summary>
public sealed record WorkFiles(JsonObject Json) : EngineEvent
{
    /// <summary>The space they take in all, already translated ("5.2 GB").</summary>
    public string Total => Str(Json, "total") ?? "";

    public IReadOnlyList<FilmFiles> Films =>
        Json["films"] is JsonArray films
            ? films.OfType<JsonObject>().Select(f => new FilmFiles(
                Str(f, "dir") ?? "",
                Str(f, "description") ?? "",
                f["finished"] is JsonValue v && v.TryGetValue<bool>(out var finished) && finished,
                f["in_use"] is JsonValue u && u.TryGetValue<bool>(out var used) && used)).ToList()
            : [];
}

/// <summary>What the engine found in a film (the <c>probe</c> command).</summary>
public sealed record Probed(JsonObject Json) : EngineEvent
{
    public double Duration => Num(Json, "duration");
    public string DurationText => Str(Json, "duration_text") ?? "";
    public string DefaultOutput => Str(Json, "default_output") ?? "";
    public bool HasVideo => Json["has_video"] is JsonValue h && h.TryGetValue<bool>(out var video) && video;
    /// <summary>What a format (by extension) does not keep of this film, already translated; empty when nothing is lost.</summary>
    public string FormatNote(string format) => Json["format_notes"] is JsonObject notes ? Str(notes, format) ?? "" : "";
    /// <summary>The film has forced subtitles in the language of the window.</summary>
    public bool ForcedSubtitles => Json["forced_subtitles"] is JsonValue f && f.TryGetValue<bool>(out var found) && found;
    /// <summary>What to say next to the choices about the subtitles, already translated.</summary>
    public string SubtitlesNote => Str(Json, "subtitles_note") ?? "";
    public bool Prepared => Json["prepared"] is JsonValue v && v.TryGetValue<bool>(out var b) && b;

    public IReadOnlyList<Track> Tracks =>
        Json["tracks"] is JsonArray tracks
            ? tracks.OfType<JsonObject>().Select(t => new Track(
                t["index"] is JsonValue i && i.TryGetValue<int>(out var n) ? n : 0,
                Str(t, "description") ?? "",
                t["usable"] is JsonValue u && u.TryGetValue<bool>(out var ok) && ok,
                Str(t, "note") ?? "")
            {
                Channels = (int)Num(t, "channels"),
                BitrateQuestions = t["bitrate_questions"] is JsonArray questions
                    ? questions.Select(q => q is JsonValue v && v.TryGetValue<string>(out var text) ? text : null).ToList()
                    : [],
                LockedSettings = t["locked_settings"] as JsonObject,
                TrackEdits = t["track_edits"] as JsonArray ?? [],
            }).ToList()
            : [];

    /// <summary>The first 5.1 track, else stereo, else mono, or -1.</summary>
    public int FirstUsable => Json["first_usable"] is JsonValue v && v.TryGetValue<int>(out var n) ? n : -1;
}

/// <summary>The engine's version, settings and fixed lists (the <c>info</c> command).</summary>
public sealed record EngineInfo(JsonObject Json) : EngineEvent
{
    public string Version => Str(Json, "version") ?? "";
    /// <summary>Where the logs the user chooses to save are written.</summary>
    public string? LogsFolder => Str(Json, "logs_folder");
    public string? SettingsFile => Str(Json, "settings_file");
    public JsonObject Settings => Json["settings"] as JsonObject ?? [];
    public JsonObject Defaults => Json["defaults"] as JsonObject ?? [];
    /// <summary>The defaults saved by the user, or null.</summary>
    public JsonObject? UserDefaults => Json["user_defaults"] as JsonObject;
    public string? UserDefaultsFile => Str(Json, "user_defaults_file");
    /// <summary>What to say in the log when a saved model path is not used, already translated, or null.</summary>
    public string? ModelNote => Str(Json, "model_note");
    /// <summary>The separation model used, supplied with the program: shown, never changed.</summary>
    public string Model => Str(Json, "model") ?? "";
    /// <summary>The name given by default to a new track of this number of channels.</summary>
    public string DefaultTrackTitle(int channels) =>
        Json["default_track_titles"] is JsonObject titles ? Str(titles, channels.ToString(System.Globalization.CultureInfo.InvariantCulture)) ?? "" : "";
    /// <summary>What to say when 7.1 decides the audio format, already translated.</summary>
    public string ChannelsNote => Str(Json, "channels_note") ?? "";

    /// <summary>The label of each format offered, by extension, in order.</summary>
    public IReadOnlyList<(string Format, string Label)> FileFormatLabels(bool hasVideo) =>
        Json[hasVideo ? "video_formats" : "sound_formats"] is JsonArray formats
            ? formats.OfType<JsonObject>().Select(f => (Str(f, "extension") ?? "", Str(f, "label") ?? "")).ToList()
            : [];
    /// <summary>Result of the last speed test of the graphics card, already translated, or null.</summary>
    public string? SpeedTest => Str(Json, "speed_test");
    public string? SpeedTestFile => Str(Json, "speed_test_file");

    /// <summary>The language the engine answered in.</summary>
    public string Language => Str(Json, "language") ?? "en";

    public IReadOnlyList<string> List(string name) =>
        Json[name] is JsonArray values ? values.Select(v => v?.GetValue<string>() ?? "").ToList() : [];
}
