using System.Collections.Generic;
using System.Threading;
using CodeBrix.PdfDocuments.Fonts;
using GoddessTempleDiscovery.Assets;

namespace GoddessTempleDiscovery.Journal.Pdf;

/// <summary>
/// Registers the Assets library's embedded faces with the CodeBrix.PdfDocuments font system, as the desktop game's
/// <c>JournalFonts</c> does: Merriweather under one family alias (its Bold-Italic face maps to Bold, which the set does
/// not carry) and, when it is embedded (<see cref="FontAssets.HasCuneiformFont"/>), Noto Sans Cuneiform under another.
/// Whatever a page uses is embedded in the PDF as a subset. No system font is ever used: the journal names only these
/// two aliases, and it names the cuneiform one only when that font is there.
/// </summary>
public static class JournalFonts
{
    /// <summary>The Merriweather family alias.</summary>
    public const string Serif = "GoddessTempleSerif";

    /// <summary>The Noto Sans Cuneiform family alias.</summary>
    public const string Cuneiform = "GoddessTempleCuneiform";

    private static readonly Lock Gate = new Lock();
    private static bool _registered;
    private static bool _cuneiform;

    /// <summary>
    /// True when the cuneiform face is registered (<see cref="FontAssets.HasCuneiformFont"/>, once
    /// <see cref="EnsureRegistered"/> has run): only then does the journal set cuneiform signs.
    /// </summary>
    public static bool HasCuneiform
    {
        get
        {
            EnsureRegistered();
            return _cuneiform;
        }
    }

    /// <summary>Registers the resolvers once per process. Safe to call from anywhere.</summary>
    public static void EnsureRegistered()
    {
        if (_registered)
        {
            return;
        }

        lock (Gate)
        {
            if (_registered)
            {
                return;
            }

            var assembly = AssetFiles.Assembly;
            Register(Serif, new Dictionary<string, string>
            {
                ["-Regular"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherRegular),
                ["-Bold"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherBold),
                ["-Italic"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherItalic),
                ["-BoldItalic"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherBold),
            }, assembly);

            if (FontAssets.HasCuneiformFont)
            {
                var face = AssetFiles.ResourceNameOf(FontAssets.NotoSansCuneiform);
                Register(Cuneiform, new Dictionary<string, string>
                {
                    ["-Regular"] = face,
                    ["-Bold"] = face,
                    ["-Italic"] = face,
                    ["-BoldItalic"] = face,
                }, assembly);
                _cuneiform = true;
            }

            _registered = true;
        }
    }

    private static void Register(string family, IReadOnlyDictionary<string, string> faces, System.Reflection.Assembly assembly)
    {
        var resources = new List<EmbeddedResourceFontFace>();
        foreach (var (suffix, resource) in faces)
        {
            resources.Add(new EmbeddedResourceFontFace(FaceName: family + suffix, EmbeddedResourceName: resource));
        }

        var resolver = new EmbeddedFontResolver(fontFamilyName: family, fontFaceResources: resources, fontEmbeddedResourceAssembly: assembly);
        foreach (var suffix in faces.Keys)
        {
            MetaFontResolver.Instance.RegisterFontResolver(family + suffix, resolver);
        }
    }
}
