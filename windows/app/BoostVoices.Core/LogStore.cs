// SPDX-License-Identifier: GPL-3.0-only

using System.Globalization;

namespace BoostVoices.Core;

/// <summary>A saved log; <c>Date</c> is written "2026-12-25 21:04".</summary>
public sealed record SavedLog(string Path, string Film, string Date);

/// <summary>
/// The logs that the user chose to save: one text file each, outside the work
/// folder so that a clean-up leaves them. The same as linux/src/logs.rs.
/// </summary>
public sealed class LogStore(string folder)
{
    // "2026-12-25 21.04.12 - Film.txt": sorted by date, accepted by Windows.
    private const string Stamp = "yyyy-MM-dd HH.mm.ss";
    private const string Separator = " - ";

    /// <summary>The file for the log of <paramref name="film"/> begun at <paramref name="start"/>: one that does not exist.</summary>
    public string NewFile(string film, DateTime start)
    {
        var name = System.IO.Path.GetFileNameWithoutExtension(film);
        name = name.Length > 100 ? name[..100] : name;
        name = string.Concat(name.Select(c => char.IsControl(c) || "<>:\"/\\|?*".Contains(c) ? '_' : c));
        var stem = start.ToString(Stamp, CultureInfo.InvariantCulture) + Separator + name;
        var path = System.IO.Path.Combine(folder, stem + ".txt");
        for (var n = 2; File.Exists(path); n++)
        {
            path = System.IO.Path.Combine(folder, $"{stem} ({n}).txt");
        }
        return path;
    }

    public static void Write(string path, string text)
    {
        Directory.CreateDirectory(System.IO.Path.GetDirectoryName(path)!);
        File.WriteAllText(path, text.ReplaceLineEndings());
    }

    /// <summary>The saved logs, the latest first. Any other file of the folder is ignored.</summary>
    public IReadOnlyList<SavedLog> List()
    {
        if (!Directory.Exists(folder))
        {
            return [];
        }
        return Directory.EnumerateFiles(folder, "*.txt")
            .Select(Parse).OfType<SavedLog>()
            .OrderByDescending(log => log.Path, StringComparer.Ordinal)
            .ToList();
    }

    /// <summary>Deletes the files; one that is already gone is not an error.</summary>
    public static void Delete(IEnumerable<string> paths)
    {
        foreach (var path in paths)
        {
            File.Delete(path);
        }
    }

    private static SavedLog? Parse(string path)
    {
        var name = System.IO.Path.GetFileNameWithoutExtension(path);
        if (name.Length < Stamp.Length + Separator.Length
            || name.Substring(Stamp.Length, Separator.Length) != Separator
            || !DateTime.TryParseExact(name[..Stamp.Length], Stamp, CultureInfo.InvariantCulture, DateTimeStyles.None, out var date))
        {
            return null;
        }
        return new SavedLog(path, name[(Stamp.Length + Separator.Length)..],
            date.ToString("yyyy-MM-dd HH:mm", CultureInfo.InvariantCulture));
    }
}
