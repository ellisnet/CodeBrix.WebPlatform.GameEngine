using System;
using System.Collections.Generic;
using System.IO;
using System.Text.RegularExpressions;

namespace BrixInvaders.Assets.Tests;

/// <summary>
/// The game crate's asset manifest (frontend/crates/brixinvaders-game/src/assets/manifest.rs), read from the sample's
/// source tree: every file path it names, and the number of paths its arrays declare. The manifest is the one list
/// both sides take the names from; the tests hold the file source to it.
/// </summary>
internal static class AssetManifest
{
    /// <summary>The manifest's path below the sample's folder.</summary>
    public const string RelativePath = "frontend/crates/brixinvaders-game/src/assets/manifest.rs";

    private static readonly Lazy<string> Text = new(() => File.ReadAllText(Path.Combine(SampleFolder.Path, RelativePath)));

    /// <summary>
    /// Every string literal of the manifest's code (its test module left out) that is a file path: a name with one of
    /// the extensions the game loads, in the order written.
    /// </summary>
    public static IReadOnlyList<string> Paths()
    {
        var code = CodeWithoutTests();
        var paths = new List<string>();
        foreach (Match match in Regex.Matches(code, "\"([^\"\\\\]+\\.(?:png|xml|ttf|ogg|txt))\""))
        {
            paths.Add(match.Groups[1].Value);
        }

        return paths;
    }

    /// <summary>
    /// The number of paths the manifest's arrays declare by their lengths: two per atlas (the picture and the
    /// document), one per entry of every other array (<c>pub const NAME: [Type; n]</c>).
    /// </summary>
    public static int DeclaredPathCount()
    {
        var total = 0;
        foreach (Match match in Regex.Matches(CodeWithoutTests(), @"pub const (\w+): \[([^;\]]+); (\d+)\]"))
        {
            var count = int.Parse(match.Groups[3].Value, System.Globalization.CultureInfo.InvariantCulture);
            total += match.Groups[2].Value.Trim() == "AtlasAsset" ? 2 * count : count;
        }

        return total;
    }

    private static string CodeWithoutTests()
    {
        var text = Text.Value;
        var tests = text.IndexOf("#[cfg(test)]", StringComparison.Ordinal);
        return tests < 0 ? text : text.Substring(0, tests);
    }
}

/// <summary>The sample's folder (the one with BrixInvaders.slnx), found above the test assembly.</summary>
internal static class SampleFolder
{
    private static readonly Lazy<string> Found = new(Find);

    /// <summary>The folder's full path.</summary>
    public static string Path => Found.Value;

    private static string Find()
    {
        for (var directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(System.IO.Path.Combine(directory.FullName, "BrixInvaders.slnx")))
            {
                return directory.FullName;
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with BrixInvaders.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
}
