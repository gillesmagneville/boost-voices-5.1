// SPDX-License-Identifier: GPL-3.0-only

using System.Globalization;
using BoostVoices.Core.Engine;

namespace BoostVoices.Core.Localization;

/// <summary>
/// The texts of the window. As in the engine and in the Linux version, the
/// English text itself is the key: <c>T("Prepare")</c>. The translations are
/// those of the engine (engine/src/locales/), asked once at start-up with its
/// <c>strings</c> command: one table for the engine, the Linux window and this
/// one. A text missing from the table stays in English.
/// </summary>
public sealed class Translator
{
    /// <summary>Choices offered in the Preferences, in display order.</summary>
    public static readonly IReadOnlyList<string> Preferences = ["system", "en", "fr", "de", "es"];

    /// <summary>Languages that have a translation (English is the fallback).</summary>
    public static readonly IReadOnlyList<string> Supported = ["en", "fr", "de", "es"];

    private readonly IReadOnlyDictionary<string, string> _table;

    public Translator(string language, IReadOnlyDictionary<string, string> table)
    {
        Language = language;
        _table = table;
    }

    /// <summary>The language code ("en", "fr", "de", "es").</summary>
    public string Language { get; }

    /// <summary>
    /// Resolves a preference ("system", "en"…) into the language to use. The
    /// second value is the system language when it has no translation (English
    /// is used instead), for the warning shown at start-up.
    /// </summary>
    public static (string Language, string? Unsupported) Resolve(string? preference, CultureInfo? system = null)
    {
        if (preference is not null && preference != "system" && Supported.Contains(preference))
        {
            return (preference, null);
        }
        var code = (system ?? CultureInfo.CurrentUICulture).TwoLetterISOLanguageName.ToLowerInvariant();
        return Supported.Contains(code) ? (code, null) : ("en", code);
    }

    /// <summary>The texts of <paramref name="language"/>, read from the engine; English if it cannot be asked.</summary>
    public static Translator Load(EngineRunner engine, string language)
    {
        if (language == "en")
        {
            return new Translator("en", new Dictionary<string, string>());
        }
        try
        {
            var result = engine.Run(["strings", "--language", language]);
            if (result.First<StringsTable>() is { } table)
            {
                return new Translator(table.Language, table.Strings);
            }
        }
        catch (EngineStartException)
        {
            // No engine: the window says so later, in English.
        }
        return new Translator("en", new Dictionary<string, string>());
    }

    /// <summary>Translates an English text; <paramref name="args"/> fill its {placeholders}.</summary>
    public string T(string english, params (string Name, object? Value)[] args)
    {
        var text = _table.TryGetValue(english, out var translated) ? translated : english;
        foreach (var (name, value) in args)
        {
            text = text.Replace("{" + name + "}", Convert.ToString(value, CultureInfo.CurrentCulture));
        }
        return text;
    }

    /// <summary>The name of a language in itself (for the Preferences).</summary>
    public string LanguageName(string code) => code switch
    {
        "system" => T("System language"),
        "en" => "English",
        "fr" => "Français",
        "de" => "Deutsch",
        "es" => "Español",
        _ => code,
    };
}
