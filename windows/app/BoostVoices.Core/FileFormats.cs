// SPDX-License-Identifier: GPL-3.0-only

namespace BoostVoices.Core;

/// <summary>
/// The formats of the output file, by extension, as the engine knows them
/// (engine/src/format.rs). The extension of the output file decides, whether
/// it was chosen in the list or typed.
/// </summary>
public static class FileFormats
{
    /// <summary>Offered for a film, in the engine's order.</summary>
    public static readonly IReadOnlyList<string> Video = ["mkv", "mp4", "mov"];

    /// <summary>Offered for sound without picture, in the engine's order.</summary>
    public static readonly IReadOnlyList<string> Sound = ["mka", "flac", "wav", "m4a", "ogg", "mp3"];

    // Other extensions of films and sound files: replaced, not kept as a part
    // of the name, when a format is chosen.
    private static readonly string[] Others = ["avi", "ts", "m2ts", "mts", "webm", "mpg", "mpeg", "ac3", "eac3", "dts", "aac"];

    public static IReadOnlyList<string> Choices(bool hasVideo) => hasVideo ? Video : Sound;

    /// <summary>The setting that keeps the format chosen for films, or for sound files.</summary>
    public static string Setting(bool hasVideo) => hasVideo ? "video_format" : "sound_format";

    /// <summary>"mp4" as the settings write it: "Mp4".</summary>
    public static string Id(string format) => char.ToUpperInvariant(format[0]) + format[1..];

    /// <summary>The format of a file, or null when it is not in the lists.</summary>
    public static string? Of(string path)
    {
        var extension = Extension(path);
        return extension == "m4v" ? "mp4" : Video.Concat(Sound).FirstOrDefault(f => f == extension);
    }

    /// <summary>The same file name in this format.</summary>
    public static string Apply(string path, string format)
    {
        if (Of(path) == format)
        {
            return path;
        }
        // "Film 2.0": what follows the dot is not an extension.
        return Of(path) is not null || Others.Contains(Extension(path))
            ? Path.ChangeExtension(path, format)
            : path + "." + format;
    }

    /// <summary>
    /// These formats hold the new track alone, in a sound of their own: the
    /// choice of the audio format does not apply.
    /// </summary>
    public static bool OnlyNewTrack(string? format) => format is not null and not "mka" && Sound.Contains(format);

    private static string Extension(string path) => Path.GetExtension(path).TrimStart('.').ToLowerInvariant();
}
