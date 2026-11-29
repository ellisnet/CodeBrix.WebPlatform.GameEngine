using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.Json;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

/// <summary>
/// The offline catalog of the embedded SVG artwork and sounds, read once from the embedded
/// <c>catalog.json</c>. Opening a file never extracts it to disk. The frontend crate reads the
/// same <c>catalog.json</c> (served by <see cref="CardsAndDiceFileSource"/>) with its own reader.
/// </summary>
public static class AssetCatalog
{
    private static readonly Assembly Assembly = typeof(AssetCatalog).Assembly;

    private static readonly Lazy<IReadOnlyList<AssetEntry>> Catalog = new(() =>
    {
        using var stream = Assembly.GetManifestResourceStream(CardsAndDiceAssets.ResourceNameOf(CardsAndDiceAssets.CatalogFileName))
            ?? throw new InvalidOperationException("The embedded catalog is missing.");
        var entries = JsonSerializer.Deserialize(stream, AssetCatalogJsonContext.Default.AssetEntryArray)
            ?? throw new InvalidOperationException("The embedded catalog is empty.");
        return Array.AsReadOnly(entries);
    });

    private static readonly Lazy<IReadOnlyDictionary<string, AssetEntry>> ByKey = new(() =>
        All.ToDictionary(e => e.Key, StringComparer.Ordinal));

    /// <summary>Every catalogued file, sorted by key (ordinal).</summary>
    public static IReadOnlyList<AssetEntry> All => Catalog.Value;

    /// <summary>Finds entries whose key or readable name contains the text (ignoring case).</summary>
    /// <param name="query">The text; null or empty finds every entry.</param>
    /// <returns>The matching entries, in catalog order.</returns>
    public static IEnumerable<AssetEntry> Search(string query) => All.Where(a =>
        a.Key.Contains(query ?? string.Empty, StringComparison.OrdinalIgnoreCase) || a.Name.Contains(query ?? string.Empty, StringComparison.OrdinalIgnoreCase));

    /// <summary>The entry of a key (exact, ordinal), or null when the catalog has none.</summary>
    /// <param name="key">The key, such as <c>playing/traditional/AS.svg</c>.</param>
    /// <returns>The entry, or null.</returns>
    public static AssetEntry Find(string key)
        => key != null && ByKey.Value.TryGetValue(key, out var entry) ? entry : null;

    /// <summary>Opens an independent, read-only, seekable stream over an embedded file. The caller disposes it.</summary>
    /// <param name="key">The file's key (or another embedded file's name, such as <c>catalog.json</c>).</param>
    /// <returns>The stream, at its start.</returns>
    /// <exception cref="ArgumentException"><paramref name="key"/> is null, empty or white space.</exception>
    /// <exception cref="KeyNotFoundException">No file of that name is embedded.</exception>
    public static Stream Open(string key)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(key);
        return Assembly.GetManifestResourceStream(CardsAndDiceAssets.ResourceNameOf(key))
            ?? throw new KeyNotFoundException($"No CardsAndDice asset named '{key}'.");
    }

    /// <summary>Reads an embedded SVG file as text.</summary>
    /// <param name="key">The key of an SVG file (ending in <c>.svg</c>).</param>
    /// <returns>The SVG document's text.</returns>
    /// <exception cref="ArgumentException">The key does not end in <c>.svg</c>.</exception>
    /// <exception cref="KeyNotFoundException">No file of that name is embedded.</exception>
    public static string ReadSvg(string key)
    {
        if (key == null || !key.EndsWith(".svg", StringComparison.Ordinal))
        {
            throw new ArgumentException("Expected an SVG key.", nameof(key));
        }

        using var stream = Open(key);
        using var reader = new StreamReader(stream);
        return reader.ReadToEnd();
    }
}
