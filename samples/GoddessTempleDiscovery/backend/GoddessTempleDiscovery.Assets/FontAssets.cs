namespace GoddessTempleDiscovery.Assets;

/// <summary>
/// The fonts the game draws its card faces, its canvas text and its Field Journal with, embedded so that they look the
/// same everywhere, each family with its licence file beside it: Merriweather (Regular, Bold, Italic) for titles and
/// text, and Noto Sans Cuneiform for the cuneiform lines. Both are under the SIL Open Font License 1.1, in this sample
/// only. The constants are the files' names in the file source.
/// </summary>
/// <remarks>
/// THE CUNEIFORM SWITCH. The Noto Sans Cuneiform folder (<c>Fonts/noto-sans-cuneiform/</c>: the font and its licence
/// file; the application's own font, which no CodeBrix font package carries) is in the sample, so
/// <see cref="HasCuneiformFont"/> is true and the Field Journal here and the card faces in the frontend set the
/// cuneiform lines. Should the folder be missing, the
/// switch turns false by itself and everything that would set a cuneiform line leaves it out (the readings are still
/// printed): the project embeds every file below <c>Fonts/</c>, and the frontend reads the source's list.
/// </remarks>
public static class FontAssets
{
    /// <summary>The folder of the Merriweather files.</summary>
    public const string MerriweatherFolder = AssetFiles.FontsFolder + "merriweather/";

    /// <summary>Merriweather Regular.</summary>
    public const string MerriweatherRegular = MerriweatherFolder + "Merriweather-Regular.ttf";

    /// <summary>Merriweather Bold.</summary>
    public const string MerriweatherBold = MerriweatherFolder + "Merriweather-Bold.ttf";

    /// <summary>Merriweather Italic.</summary>
    public const string MerriweatherItalic = MerriweatherFolder + "Merriweather-Italic.ttf";

    /// <summary>The licence file of Merriweather, as the font's repository has it.</summary>
    public const string MerriweatherLicense = MerriweatherFolder + "OFL.txt";

    /// <summary>The folder of the Noto Sans Cuneiform files.</summary>
    public const string NotoSansCuneiformFolder = AssetFiles.FontsFolder + "noto-sans-cuneiform/";

    /// <summary>Noto Sans Cuneiform Regular.</summary>
    public const string NotoSansCuneiform = NotoSansCuneiformFolder + "NotoSansCuneiform-Regular.ttf";

    /// <summary>The licence file of Noto Sans Cuneiform, kept beside the font.</summary>
    public const string NotoSansCuneiformLicense = NotoSansCuneiformFolder + "OFL-NotoSansCuneiform.txt";

    /// <summary>
    /// THE CUNEIFORM SWITCH: true when Noto Sans Cuneiform (<see cref="NotoSansCuneiform"/>) is embedded. While it is
    /// false, the cuneiform lines are left out.
    /// </summary>
    public static bool HasCuneiformFont => AssetFiles.Contains(NotoSansCuneiform);

    /// <summary>Reads a font's bytes.</summary>
    /// <param name="fileName">One of the file-name constants of this class.</param>
    /// <returns>The bytes.</returns>
    /// <exception cref="System.Collections.Generic.KeyNotFoundException">No such file is embedded.</exception>
    public static byte[] ReadBytes(string fileName) => AssetFiles.ReadBytes(fileName);
}
