using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace GoddessTempleDiscovery.Assets;

/// <summary>
/// The game's vector art, as the desktop game's <c>ArtCatalog</c> has it: every SVG travels inside this assembly and
/// is reached by its KEY, the file name without its extension (for example <c>building-limestone-temple</c>). Its file
/// name in the file source is <c>art/&lt;category&gt;/&lt;key&gt;.svg</c> (<see cref="FileNameOf"/>). The art is
/// original work made for the game and is licensed under the Apache License 2.0; <see cref="LicenseText"/> is the
/// notice that travels with it, and <c>art/ART-LICENSE.md</c> its full page.
/// </summary>
public static class ArtCatalog
{
    /// <summary>The file name of the art's licence page.</summary>
    public const string LicenseFileName = AssetFiles.ArtFolder + "ART-LICENSE.md";

    private static readonly Lazy<IReadOnlyDictionary<string, string>> Index = new(BuildIndex);

    /// <summary>Every art key, sorted (ordinal).</summary>
    public static IReadOnlyList<string> Keys => Index.Value.Keys.OrderBy(k => k, StringComparer.Ordinal).ToArray();

    /// <summary>Whether <paramref name="key"/> names an embedded picture.</summary>
    /// <param name="key">The key, such as <c>symbol-eight-pointed-star</c>.</param>
    /// <returns>True when it does.</returns>
    public static bool Contains(string key) => key != null && Index.Value.ContainsKey(key);

    /// <summary>The file name of a picture in the file source, such as <c>art/deities/deity-inanna.svg</c>.</summary>
    /// <param name="key">The key.</param>
    /// <returns>The file name.</returns>
    /// <exception cref="KeyNotFoundException">No picture has that key.</exception>
    public static string FileNameOf(string key) => Index.Value[Check(key)];

    /// <summary>The category folder a key lives in: buildings, chrome, deco, deities, objects, plates, scenes or symbols.</summary>
    /// <param name="key">The key.</param>
    /// <returns>The category.</returns>
    /// <exception cref="KeyNotFoundException">No picture has that key.</exception>
    public static string CategoryOf(string key)
    {
        var inner = FileNameOf(key).Substring(AssetFiles.ArtFolder.Length);
        return inner.Substring(0, inner.IndexOf('/'));
    }

    /// <summary>Opens the SVG text of a picture as a caller-owned stream.</summary>
    /// <param name="key">The key.</param>
    /// <returns>The stream.</returns>
    /// <exception cref="KeyNotFoundException">No picture has that key.</exception>
    public static Stream Open(string key) => AssetFiles.Open(FileNameOf(key));

    /// <summary>Reads the SVG text of a picture.</summary>
    /// <param name="key">The key.</param>
    /// <returns>The SVG text.</returns>
    /// <exception cref="KeyNotFoundException">No picture has that key.</exception>
    public static string ReadSvg(string key)
    {
        using var stream = Open(key);
        using var reader = new StreamReader(stream);
        return reader.ReadToEnd();
    }

    /// <summary>The license notice for the art.</summary>
    public const string LicenseText =
        "The vector art of Goddess Temple Discovery (every picture under art/) is original work made for this " +
        "application and is licensed under the Apache License, Version 2.0. Traced plates name their public-domain " +
        "source in their header comment. You may use the art in your own projects under that license; keep the notice.";

    private static string Check(string key)
    {
        if (key == null || !Index.Value.ContainsKey(key))
        {
            throw new KeyNotFoundException($"No art is embedded under the key '{key}'.");
        }

        return key;
    }

    //art/<category>/<key>.svg; a file directly in art/ (the licence page) is no picture
    private static IReadOnlyDictionary<string, string> BuildIndex()
    {
        var index = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var name in AssetFiles.Names)
        {
            if (!name.StartsWith(AssetFiles.ArtFolder, StringComparison.Ordinal) || !name.EndsWith(".svg", StringComparison.Ordinal))
            {
                continue;
            }

            var inner = name.Substring(AssetFiles.ArtFolder.Length, name.Length - AssetFiles.ArtFolder.Length - 4);
            var slash = inner.LastIndexOf('/');
            if (slash <= 0)
            {
                continue;
            }

            index[inner.Substring(slash + 1)] = name;
        }

        return index;
    }
}
