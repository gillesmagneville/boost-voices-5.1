// SPDX-License-Identifier: GPL-3.0-only
//
// Tests of the core library of the window, as a plain console program (no
// test framework to download). Exit code 0 when everything passes.
//
//   dotnet run --project app/BoostVoices.Core.Tests
//
// With BOOST_VOICES_ENGINE pointing to a built engine, the tests also talk to
// it (info, strings); BOOST_VOICES_REQUIRE_ENGINE=1 makes its absence a
// failure (CI).

using System.Globalization;
using System.Text.Json.Nodes;
using BoostVoices.Core;
using BoostVoices.Core.Engine;
using BoostVoices.Core.Localization;

var failures = 0;
var count = 0;

void Check(string name, bool condition, string detail = "")
{
    count++;
    if (!condition)
    {
        failures++;
        Console.WriteLine($"FAIL {name} {detail}");
    }
}

// --- engine events
Check("log", EngineEvent.Parse("{\"event\":\"log\",\"text\":\"12:00:00  ▶ step…\"}") is LogLine { Text: "12:00:00  ▶ step…" });
Check("progress", EngineEvent.Parse("{\"event\":\"progress\",\"fraction\":0.5,\"message\":\"half\"}") is ProgressMade { Fraction: 0.5, Message: "half" });
Check("question", EngineEvent.Parse("{\"event\":\"question\",\"text\":\"Title\\n\\nDetail\"}") is Question q && q.Text.StartsWith("Title\n", StringComparison.Ordinal));
Check("preview", EngineEvent.Parse("{\"event\":\"preview\",\"original\":\"a.wav\",\"processed\":\"b.wav\"}") is PreviewReady { Original: "a.wav", Processed: "b.wav" });
Check("done", EngineEvent.Parse("{\"event\":\"done\",\"output\":\"f.mkv\"}") is Done { Output: "f.mkv" });
Check("done without output", EngineEvent.Parse("{\"event\":\"done\"}") is Done { Output: null });
Check("error", EngineEvent.Parse("{\"event\":\"error\",\"message\":\"boom\"}") is EngineError { Message: "boom" });
Check("not json", EngineEvent.Parse("hello") is null);
Check("broken json", EngineEvent.Parse("{\"event\":") is null);
Check("unknown event", EngineEvent.Parse("{\"event\":\"whatever\"}") is null);
var probe = EngineEvent.Parse("{\"event\":\"probe\",\"duration\":60.0,\"duration_text\":\"0:01:00\",\"has_video\":true,\"tracks\":[{\"index\":0,\"description\":\"Track 1\",\"usable\":false},{\"index\":1,\"description\":\"Track 2\",\"usable\":true}],\"first_usable\":1,\"default_output\":\"x [voix+].mkv\",\"prepared\":true}") as Probed;
Check("probe", probe is { Duration: 60, FirstUsable: 1, Prepared: true, DefaultOutput: "x [voix+].mkv" } && probe.Tracks.Count == 2 && probe.Tracks[1].Usable && !probe.Tracks[0].Usable);

var asked = EngineEvent.Parse("{\"event\":\"probe\",\"tracks\":[{\"index\":0,\"description\":\"DTS\",\"usable\":true,\"bitrate_questions\":[\"Too high\",null,null]}]}") as Probed;
Check("bitrate questions", asked?.Tracks[0].BitrateQuestions is ["Too high", null, null] && probe!.Tracks[0].BitrateQuestions.Count == 0);

var subtitles = EngineEvent.Parse("{\"event\":\"probe\",\"forced_subtitles\":true,\"subtitles_note\":\"Found\"}") as Probed;
Check("forced subtitles", subtitles is { ForcedSubtitles: true, SubtitlesNote: "Found" } && probe is { ForcedSubtitles: false, SubtitlesNote: "" });

var locked = EngineEvent.Parse("{\"event\":\"probe\",\"tracks\":[{\"index\":0,\"locked_settings\":{\"duck_db\":-7.0}},{\"index\":1,\"locked_settings\":null}]}") as Probed;
Check("locked settings", locked?.Tracks[0].LockedSettings?["duck_db"]?.GetValue<double>() == -7 && locked.Tracks[1].LockedSettings is null);
var left = EngineEvent.Parse("{\"event\":\"work_files\",\"films\":[{\"dir\":\"d\",\"description\":\"Film: 5 GB\",\"finished\":true},{\"dir\":\"e\",\"in_use\":true}],\"total\":\"5 GB\"}") as WorkFiles;
Check("work files", left is { Total: "5 GB", Films: [{ Folder: "d", Description: "Film: 5 GB", Finished: true, InUse: false }, { Folder: "e", Finished: false, InUse: true }] });

var named = EngineEvent.Parse("{\"event\":\"tracks\",\"editable\":true,\"note\":\"\",\"languages\":[{\"code\":\"und\",\"label\":\"Not specified\"}],\"tracks\":[{\"kind\":\"audio\",\"index\":1,\"label\":\"Track\",\"name\":\"VO\",\"language\":\"eng\",\"original_name\":\"\",\"original_language\":\"eng\",\"kept\":true}]}") as TrackNames;
Check("tracks", named is { Editable: true, Note: "", Languages: [("und", "Not specified")], Tracks: [{ Kind: "audio", Index: 1, Name: "VO", OriginalName: "", Kept: true }] });
Check("a track put back as it was is not a change", named!.Tracks[0].Edit(" ", "eng") is null);
Check("a change holds only what differs", named.Tracks[0].Edit("VO ", "eng")?.ToJsonString() == "{\"kind\":\"audio\",\"index\":1,\"name\":\"VO\"}"
    && named.Tracks[0].Edit("", "fre")?.ToJsonString() == "{\"kind\":\"audio\",\"index\":1,\"language\":\"fre\"}");
var edited = EngineEvent.Parse("{\"event\":\"probe\",\"tracks\":[{\"index\":0,\"track_edits\":[{\"kind\":\"new\",\"index\":0,\"name\":\"Voices\"}]},{\"index\":1}]}") as Probed;
Check("names kept with the film", edited?.Tracks[0].TrackEdits.Count == 1 && edited.Tracks[1].TrackEdits.Count == 0);

// --- languages
Check("resolve explicit", Translator.Resolve("de").Language == "de");
Check("resolve system fr", Translator.Resolve("system", new CultureInfo("fr-FR")) == ("fr", null));
Check("resolve unsupported", Translator.Resolve("system", new CultureInfo("ja-JP")) == ("en", "ja"));
Check("resolve unknown preference", Translator.Resolve("xx", new CultureInfo("es-ES")).Language == "es");
var tr = new Translator("fr", new Dictionary<string, string> { ["Duration {d}"] = "Durée {d}" });
Check("translate", tr.T("Duration {d}", ("d", "0:01:00")) == "Durée 0:01:00");
Check("fallback text", tr.T("Quit") == "Quit");

// --- settings
var defaults = new JsonObject { ["ambiance_db"] = -12.0, ["eq_enabled"] = true, ["codec"] = "Ac3", ["final_db"] = new JsonArray(-3.0, -3.0, 0.0, 0.0, -3.0, -3.0), ["language"] = "system" };
var file = Path.Combine(Path.GetTempPath(), $"boost-voices-test-{Environment.ProcessId}.json");
var settings = new Settings(new JsonObject { ["language"] = "fr" }, defaults, file);
Check("default number", settings.Number("ambiance_db") == -12);
Check("default flag", settings.Flag("eq_enabled"));
Check("final level default", settings.FinalLevel(2) == 0 && settings.FinalLevel(0) == -3);
settings.SetFinalLevel(2, -1.5);
settings.SetNumber("ambiance_db", -9);
Check("set values", settings.FinalLevel(2) == -1.5 && settings.Number("ambiance_db") == -9);
Check("save", settings.Save() && File.ReadAllText(file).Contains("\"final_db\"", StringComparison.Ordinal));
settings.Reset();
Check("reset keeps language", settings.Text("language") == "fr" && settings.Number("ambiance_db") == -12);
settings.SetFlag("eq_enabled", false);
settings.SetText("theme", "dark");
Check("no user defaults", settings.UserDefaults is null && !settings.SaveAsDefaults());
var mineFile = file + ".defaults";
settings = new Settings(settings.Values, defaults, file, null, mineFile);
Check("save as defaults", settings.SaveAsDefaults() && File.Exists(mineFile) && settings.UserDefaults is not null);
settings.SetText("theme", "light");
settings.Reset();
Check("reset to the program's defaults", settings.Flag("eq_enabled") && settings.Text("theme") == "light");
settings.Reset(mine: true);
Check("reset to the user's defaults", !settings.Flag("eq_enabled") && settings.Text("theme") == "light" && settings.Text("language") == "fr");
var analysis = EngineEvent.Parse("{\"event\":\"analysis\",\"text\":\"Found\",\"settings\":{\"ambiance_db\":-15.0,\"theme\":\"dark\",\"comp_ratio\":2.0}}") as AnalysisReady;
settings.Use(analysis!.Settings!);
Check("the settings of the analysis, without the Preferences", analysis.Text == "Found" && settings.Number("ambiance_db") == -15
    && settings.Number("comp_ratio") == 2 && settings.Text("theme") == "light" && settings.Text("language") == "fr");
Check("nothing suggested", EngineEvent.Parse("{\"event\":\"analysis\",\"text\":\"Found\",\"settings\":null}") is AnalysisReady { Settings: null });
settings.SetNumber("ambiance_db", -9);
settings.Lock(new JsonObject { ["ambiance_db"] = -20.0 });
settings.Lock(new JsonObject { ["ambiance_db"] = -21.0 });
settings.SetPreference("theme", "dark");
settings.SetPreference("excerpt_seconds", 45.0);
Check("the settings of a film are not saved", settings.Locked && settings.Number("ambiance_db") == -21 && settings.Save()
    && JsonNode.Parse(File.ReadAllText(file))!["ambiance_db"]!.GetValue<double>() == -9);
settings.Unlock();
Check("the user's own settings come back", !settings.Locked && settings.Number("ambiance_db") == -9 && settings.Text("theme") == "dark");
Check("the length of the excerpt is not locked", settings.Number("excerpt_seconds") == 45);
settings.Lock(new JsonObject { ["ambiance_db"] = -20.0 });
settings.Unlock(keepFilm: true);
Check("a clean-up keeps the settings of the film", !settings.Locked && settings.Number("ambiance_db") == -20);
File.Delete(mineFile);
File.Delete(file);

// --- saved logs
var logsFolder = Path.Combine(Path.GetTempPath(), $"boost-voices-logs-{Environment.ProcessId}");
var store = new LogStore(logsFolder);
Check("no saved log", store.List().Count == 0);
var evening = new DateTime(2026, 12, 25, 21, 4, 12);
var firstLog = store.NewFile(Path.Combine("films", "Alpha - 2.mkv"), evening);
LogStore.Write(firstLog, "first");
var sameSecond = store.NewFile(Path.Combine("films", "Alpha - 2.mkv"), evening);
Check("a new log replaces no other", sameSecond != firstLog && sameSecond.EndsWith("Alpha - 2 (2).txt", StringComparison.Ordinal));
LogStore.Write(store.NewFile("Beta.mkv", evening.AddHours(1)), "second");
File.WriteAllText(Path.Combine(logsFolder, "letter.txt"), "not ours");
Check("saved logs, the latest first", store.List() is [{ Film: "Beta", Date: "2026-12-25 22:04" }, { Film: "Alpha - 2", Date: "2026-12-25 21:04" }]);
LogStore.Delete([firstLog, firstLog]);
Check("delete a log", store.List() is [{ Film: "Beta" }] && File.Exists(Path.Combine(logsFolder, "letter.txt")));
Directory.Delete(logsFolder, recursive: true);
settings = new Settings(new JsonObject { ["sound_format"] = "Mp3" }, defaults, null);
settings.Lock(new JsonObject { ["sound_format"] = "Mka", ["channels"] = "Stereo" });
Check("the format of the file is not locked", settings.Text("sound_format") == "Mp3" && settings.Text("channels") == "Stereo");

// --- format of the output file
Check("format of a file", FileFormats.Of(@"C:\f\A.M4V") == "mp4" && FileFormats.Of("a.avi") is null && FileFormats.Of("a") is null);
Check("format applied", FileFormats.Apply("A [voix+].mkv", "mp4") == "A [voix+].mp4" && FileFormats.Apply("A.avi", "mov") == "A.mov"
    && FileFormats.Apply("Film 2.0", "mp3") == "Film 2.0.mp3" && FileFormats.Apply("A.m4v", "mp4") == "A.m4v");
Check("formats with the new track alone", FileFormats.OnlyNewTrack("mp3") && !FileFormats.OnlyNewTrack("mka") && !FileFormats.OnlyNewTrack("mp4") && !FileFormats.OnlyNewTrack(null));
var noted = EngineEvent.Parse("{\"event\":\"probe\",\"has_video\":true,\"format_notes\":{\"mp4\":\"Lost\",\"mkv\":\"\"},\"tracks\":[{\"index\":0,\"channels\":8}]}") as Probed;
Check("format notes", noted is { HasVideo: true } && noted.FormatNote("mp4") == "Lost" && noted.FormatNote("mkv") == "" && noted.Tracks[0].Channels == 8);

// --- the real engine
var enginePath = Environment.GetEnvironmentVariable(EngineCommand.EngineVariable);
if (!string.IsNullOrEmpty(enginePath))
{
    var engine = new EngineRunner(EngineCommand.Default());
    var info = engine.Run(["info"]).First<EngineInfo>();
    Check("engine info", info is not null && info.Version.Length > 0 && info.Defaults.ContainsKey("final_db") && info.List("channels").Count == 6);
    Check("the engine gives the model it uses, not as a setting", info!.Model.EndsWith("bandit.onnx", StringComparison.Ordinal) && !info.Settings.ContainsKey("model_path"));
    Check("the engine gives the default work folder", info.Defaults["work_dir"]?.GetValue<string>() is { Length: > 0 });
    Check("the engine gives the folder of the logs", info.LogsFolder is { Length: > 0 } && !info.LogsFolder.Contains("cache", StringComparison.OrdinalIgnoreCase));
    Check("the engine offers the same file formats", new[] { true, false }.All(video =>
        info.FileFormatLabels(video).Select(f => f.Format).SequenceEqual(FileFormats.Choices(video)) && info.FileFormatLabels(video).All(f => f.Label.Length > 0)
        && info.Defaults[FileFormats.Setting(video)]?.GetValue<string>() == FileFormats.Id(FileFormats.Choices(video)[0])));
    Check("the engine offers the same channels", info.List("channel_choices").Count == Settings.ChannelChoices.Count
        && info.Defaults["channels"]?.GetValue<string>() == Settings.ChannelChoices[0] && info.DefaultTrackTitle(2) != info.DefaultTrackTitle(6) && info.ChannelsNote.Length > 0);
    // Windows has none of these variables, and hides nothing when they are missing.
    foreach (var variable in new[] { "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG", "BOOST_VOICES_LANG" })
    {
        Environment.SetEnvironmentVariable(variable, null);
    }
    var systemCulture = CultureInfo.CurrentUICulture;
    foreach (var language in new[] { "fr", "de", "es" })
    {
        var t = Translator.Load(engine, language);
        Check($"engine strings {language}", t.Language == language && t.T("Quit") != "Quit");

        // What the engine sends ready to show (channels, formats...) must be
        // in the language of the window, chosen in the Preferences or, as
        // here, the one of the system, with no "--language" to say so.
        CultureInfo.CurrentUICulture = new CultureInfo(language);
        var shown = engine.Run(["info"]).First<EngineInfo>();
        CultureInfo.CurrentUICulture = systemCulture;
        Check($"engine info answers in {language}", shown?.Language == language);
        var english = Texts(shown?.Json).Where(text => t.T(text) != text).ToList();
        Check($"engine info has no English text in {language}: {string.Join(" | ", english)}", shown is not null && english.Count == 0);
    }
    Check("engine work files", engine.Run(["work-files"]).First<WorkFiles>() is not null);
    var bad = engine.Run(["probe", Path.Combine(Path.GetTempPath(), "does-not-exist.mkv")]);
    Check("engine error event", bad.ExitCode != 0 && bad.ErrorText.Length > 0);
}
else if (Environment.GetEnvironmentVariable("BOOST_VOICES_REQUIRE_ENGINE") == "1")
{
    Check("engine required", false, "BOOST_VOICES_ENGINE is not set");
}

Console.WriteLine($"{count - failures}/{count} tests passed");
return failures == 0 ? 0 : 1;

// Every text of an answer of the engine, whatever the field.
static IEnumerable<string> Texts(JsonNode? node) => node switch
{
    JsonObject o => o.SelectMany(p => Texts(p.Value)),
    JsonArray a => a.SelectMany(Texts),
    JsonValue v when v.TryGetValue<string>(out var text) => [text],
    _ => [],
};
