using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;

namespace GoddessTempleDiscovery.Assets;

/// <summary>
/// Every file this assembly embeds - the art below <c>art/</c> and the fonts below <c>fonts/</c> - by its FILE NAME,
/// which is the name the file source serves it under: the path below the project's <c>Art/</c> or <c>Fonts/</c> folder
/// with that folder in lower case and <c>/</c> between the parts (<c>art/deities/deity-inanna.svg</c>,
/// <c>fonts/merriweather/Merriweather-Regular.ttf</c>).
/// </summary>
public static class AssetFiles
{
    /// <summary>The first part of the name of every art file.</summary>
    public const string ArtFolder = "art/";

    /// <summary>The first part of the name of every font file and font licence file.</summary>
    public const string FontsFolder = "fonts/";

    private static readonly Lazy<IReadOnlyDictionary<string, string>> Index = new(BuildIndex);

    /// <summary>The assembly the files are embedded in.</summary>
    public static Assembly Assembly => typeof(AssetFiles).Assembly;

    /// <summary>Every file name, in ordinal order.</summary>
    public static IReadOnlyList<string> Names => SortedNames.Value;

    private static readonly Lazy<IReadOnlyList<string>> SortedNames =
        new(() => Index.Value.Keys.OrderBy(n => n, StringComparer.Ordinal).ToArray());

    /// <summary>Whether a file of exactly that name is embedded.</summary>
    /// <param name="name">The file name, such as <c>art/ART-LICENSE.md</c>.</param>
    /// <returns>True when it is.</returns>
    public static bool Contains(string name) => name != null && Index.Value.ContainsKey(name);

    /// <summary>The name of the embedded resource that holds a file (for a reader that opens resources itself).</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The resource name, or null when no file of that name is embedded.</returns>
    public static string ResourceNameOf(string name) =>
        name != null && Index.Value.TryGetValue(name, out var resource) ? resource : null;

    /// <summary>Opens an embedded file as a read-only, seekable stream at its start; the caller disposes it.</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The stream, or null when no file of that name is embedded.</returns>
    public static Stream Open(string name) =>
        name != null && Index.Value.TryGetValue(name, out var resource) ? Assembly.GetManifestResourceStream(resource) : null;

    /// <summary>Reads an embedded file's bytes.</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The bytes.</returns>
    /// <exception cref="KeyNotFoundException">No file of that name is embedded.</exception>
    public static byte[] ReadBytes(string name)
    {
        using var stream = Open(name) ?? throw new KeyNotFoundException($"No file is embedded under the name '{name}'.");
        using var memory = new MemoryStream();
        stream.CopyTo(memory);
        return memory.ToArray();
    }

    //The resource names are the file names already (LogicalName in the project file); a resource made on Windows has
    //  a backslash between the folders of its path, which is turned into the "/" the file names use
    private static IReadOnlyDictionary<string, string> BuildIndex()
    {
        var index = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var resource in Assembly.GetManifestResourceNames())
        {
            var name = resource.Replace('\\', '/');
            if (name.StartsWith(ArtFolder, StringComparison.Ordinal) || name.StartsWith(FontsFolder, StringComparison.Ordinal))
            {
                index[name] = resource;
            }
        }

        return index;
    }
}
