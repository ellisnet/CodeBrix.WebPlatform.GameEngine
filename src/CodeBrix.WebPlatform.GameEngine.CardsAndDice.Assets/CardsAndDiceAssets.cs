using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

/// <summary>
/// The card and dice artwork of the CardsAndDice package, carried in this assembly as embedded
/// resources for an application's BACKEND (the frontend crate asks for cards by name and the
/// backend serves the files: <see cref="CardsAndDiceFileSource"/>). This assembly ships inside the
/// CodeBrix.WebPlatform.GameEngine.CardsAndDice package; it references the platform's Core only and
/// is never compiled into the WebAssembly file. The catalog of the artwork is
/// <see cref="AssetCatalog"/>.
/// </summary>
/// <remarks>
/// Every embedded file has a FILE NAME - for the artwork and the sounds, the catalog key
/// (<c>playing/traditional/AS.svg</c>, <c>sounds/card-shuffle.ogg</c>); besides them
/// <see cref="CatalogFileName"/>, <see cref="TarotProvenanceFileName"/>,
/// <see cref="OriginalArtworkLicenseFileName"/> and the licence files below
/// <see cref="ProvenanceFolder"/> - and is embedded under the resource name
/// <see cref="ResourcePrefix"/> followed by that file name.
/// </remarks>
public static class CardsAndDiceAssets
{
    /// <summary>The name of this assembly, which is also its root namespace.</summary>
    public const string AssemblyName = "CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets";

    /// <summary>What every embedded resource's name starts with: <c>cardsdice/</c>, then the file's name.</summary>
    public const string ResourcePrefix = "cardsdice/";

    /// <summary>The file name of the catalog (<see cref="AssetCatalog"/>): <c>catalog.json</c>.</summary>
    public const string CatalogFileName = "catalog.json";

    /// <summary>
    /// The file name of the per-card provenance record of the tarot cards (the scans each card
    /// was traced from, their public-domain designation and hashes): <c>tarot-provenance.json</c>.
    /// </summary>
    public const string TarotProvenanceFileName = "tarot-provenance.json";

    /// <summary>
    /// The file name of the MIT licence text of the project's own artwork - the catalog entries
    /// labelled <c>MIT</c> (the simple playing cards and jokers, the card-back frames, the dice and
    /// die faces, the value glyphs and original symbols), offered under the MIT licence as they were
    /// first released in the .NET CodeBrix.Platform.GameEngine repository, whose root licence this is,
    /// word for word: <c>LICENSE-CardsAndDiceOriginalArtwork.txt</c>. The package itself is
    /// Apache-2.0.
    /// </summary>
    public const string OriginalArtworkLicenseFileName = "LICENSE-CardsAndDiceOriginalArtwork.txt";

    /// <summary>
    /// The folder of the original licence files of the outside art packs the catalog names
    /// (<c>Provenance/Casino-Audio-License.txt</c>, ...), with no slash at its end.
    /// </summary>
    public const string ProvenanceFolder = "Provenance";

    /// <summary>The names of the embedded resources this assembly carries, in ordinal order.</summary>
    public static IReadOnlyList<string> ResourceNames { get; } =
        typeof(CardsAndDiceAssets).GetTypeInfo().Assembly.GetManifestResourceNames().OrderBy(n => n, StringComparer.Ordinal).ToArray();

    /// <summary>
    /// The file names of every embedded file, in ordinal order: each resource name without
    /// <see cref="ResourcePrefix"/>. They are the names <see cref="CardsAndDiceFileSource"/> serves.
    /// </summary>
    public static IReadOnlyList<string> FileNames { get; } =
        ResourceNames.Where(n => n.StartsWith(ResourcePrefix, StringComparison.Ordinal)).Select(n => n.Substring(ResourcePrefix.Length)).ToArray();

    /// <summary>The embedded resource name of a file name (<see cref="ResourcePrefix"/> + the name).</summary>
    /// <param name="fileName">The file's name, such as <c>playing/traditional/AS.svg</c>.</param>
    /// <returns>The resource name.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="fileName"/> is null.</exception>
    public static string ResourceNameOf(string fileName)
    {
        ArgumentNullException.ThrowIfNull(fileName);
        return ResourcePrefix + fileName;
    }
}
