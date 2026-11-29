using System;
using System.IO;
using System.Reflection;
using System.Text;
using CodeBrix.WebPlatform.Core.Crates;
using CodeBrix.WebPlatform.WebGpu.Animation;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice;

/// <summary>
/// The Rust crate <c>codebrix-gameengine-cardsanddice</c> of this repository - cards, decks, piles,
/// dice and an animated tabletop on the game engine - in vendored form, and the third-party crates
/// only it needs (none today), with the notices for them. The package carries them as ONE archive,
/// which it copies beside the build program as
/// <c>&lt;build program folder&gt;/gameengine-cardsanddice-crates/gameengine-cardsanddice-crates.zip</c>,
/// with <c>THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt</c> beside it. The archive holds only
/// what this package adds: the crates the CardsAndDice crate builds on come from the GameEngine
/// package's bundle (and the bundles it registers) and the Animation package's, and
/// <see cref="Register"/> registers those first. The build program calls <see cref="Register"/>
/// before it materializes the frontend; the frontend build then writes the crates into the frontend
/// beside the platform's, and the frontend names <c>codebrix-gameengine-cardsanddice</c> in its own
/// <c>Cargo.toml</c>. The members also report the package's identity (<see cref="PackageId"/>,
/// <see cref="AssemblyName"/>, <see cref="PackageVersion"/>). The card and dice artwork is not in
/// the archive: it travels in the assets assembly this package also carries, for the backend.
/// </summary>
/// <example>
/// <code>
/// CardsAndDiceCrates.Register();
/// await PlatformFrontend.MaterializeAsync(options);
/// </code>
/// </example>
public static class CardsAndDiceCrates
{
    /// <summary>The name of the crate bundle this package registers, unique among the bundles of one build.</summary>
    public const string BundleName = "gameengine-cardsanddice";

    /// <summary>The id of the NuGet package that carries the crates; error messages name it.</summary>
    public const string PackageId = "CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever";

    /// <summary>
    /// The name of this assembly, which is also its root namespace: the package id without its
    /// licence suffix.
    /// </summary>
    public const string AssemblyName = "CodeBrix.WebPlatform.GameEngine.CardsAndDice";

    /// <summary>The name of the first-party crate the archive carries, as a frontend's <c>Cargo.toml</c> names it.</summary>
    public const string CrateName = "codebrix-gameengine-cardsanddice";

    /// <summary>The folder, beside the build program, that holds the archive and the notices.</summary>
    public const string FolderName = "gameengine-cardsanddice-crates";

    /// <summary>The file name of the archive of the crates.</summary>
    public const string ArchiveFileName = "gameengine-cardsanddice-crates.zip";

    /// <summary>
    /// The file name of the generated third-party notices for the crates in the archive. Every
    /// crate this package brings into an application's WebAssembly file is recorded in it; a
    /// built site that uses the crates should carry it, beside the notices of the packages the
    /// CardsAndDice crate builds on.
    /// </summary>
    public const string NoticesFileName = "THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt";

    /// <summary>
    /// The version of this package, read from the assembly (the date-stamp version it was built
    /// with), in the form NuGet gives a package version: <c>1.&lt;years&gt;.&lt;day of
    /// year&gt;.&lt;minute of day&gt;</c>, with the last part left out when it is zero. The
    /// registered bundle names this version.
    /// </summary>
    public static string PackageVersion { get; } = NormalizeVersion(
        typeof(CardsAndDiceCrates).GetTypeInfo().Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion
        ?? typeof(CardsAndDiceCrates).GetTypeInfo().Assembly.GetName().Version.ToString());

    /// <summary>
    /// Registers the crates the CardsAndDice crate builds on FIRST - the GameEngine package's
    /// (<see cref="GameEngineCrates.Register"/>, which registers the crates the engine builds on
    /// before its own) and the Animation package's (<see cref="AnimationCrates.Register"/>) - and
    /// then this package's crates, as the bundle named <see cref="BundleName"/>
    /// (<see cref="CrateBundles.Register(CrateBundle)"/>). Call it in the build program, before the
    /// frontend is materialized; calling it again (or after any of those calls) changes nothing.
    /// The archive is opened from <see cref="GetArchivePath"/> when the build needs it.
    /// </summary>
    /// <exception cref="InvalidOperationException">Another package, or another version of this
    /// package or of a package the CardsAndDice crate builds on, has already registered a bundle of
    /// the same name.</exception>
    public static void Register()
    {
        GameEngineCrates.Register();
        AnimationCrates.Register();
        CrateBundles.Register(CreateBundle(null));
    }

    /// <summary>
    /// The folder that holds the archive and the notices below an application's base folder.
    /// </summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/>.</param>
    public static string GetDirectory(string applicationBaseDirectory = null)
        => Path.Combine(string.IsNullOrWhiteSpace(applicationBaseDirectory) ? AppContext.BaseDirectory : applicationBaseDirectory, FolderName);

    /// <summary>The archive of the crates below an application's base folder.</summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/>.</param>
    public static string GetArchivePath(string applicationBaseDirectory = null) => Path.Combine(GetDirectory(applicationBaseDirectory), ArchiveFileName);

    /// <summary>The notices file below an application's base folder.</summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/>.</param>
    public static string GetNoticesPath(string applicationBaseDirectory = null) => Path.Combine(GetDirectory(applicationBaseDirectory), NoticesFileName);

    /// <summary>
    /// The third-party notices for the crates this package brings into an application's
    /// WebAssembly file, each with its licence and licence text. Neither the platform's notices
    /// nor those of the packages the CardsAndDice crate builds on cover them: an application serves these
    /// beside those and its own.
    /// </summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/>.</param>
    /// <returns>The text (UTF-8, line feeds).</returns>
    /// <exception cref="FileNotFoundException">The notices file is not beside the build program
    /// (the package is not referenced from the build program, was not restored, or the program
    /// was copied without its gameengine-cardsanddice-crates folder).</exception>
    public static string ReadNotices(string applicationBaseDirectory = null)
    {
        var path = GetNoticesPath(applicationBaseDirectory);
        if (!File.Exists(path))
        {
            throw new FileNotFoundException(MissingMessage(path), path);
        }

        return File.ReadAllText(path, Encoding.UTF8);
    }

    /// <summary>The bundle <see cref="Register"/> hands over, opening the archive below a base folder.</summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/> at the time the archive is opened.</param>
    internal static CrateBundle CreateBundle(string applicationBaseDirectory)
        => new CrateBundle(BundleName, PackageId, PackageVersion, () => OpenArchive(applicationBaseDirectory));

    /// <summary>Opens the archive below a base folder for reading.</summary>
    /// <param name="applicationBaseDirectory">The build program's base folder; <c>null</c> means
    /// <see cref="AppContext.BaseDirectory"/>.</param>
    /// <exception cref="FileNotFoundException">The archive is not there.</exception>
    internal static Stream OpenArchive(string applicationBaseDirectory)
    {
        var path = GetArchivePath(applicationBaseDirectory);
        if (!File.Exists(path))
        {
            throw new FileNotFoundException(MissingMessage(path), path);
        }

        return File.OpenRead(path);
    }

    /// <summary>
    /// A version as NuGet writes a package version: without build metadata (the text after a
    /// <c>+</c>) and without a fourth part that is zero.
    /// </summary>
    /// <param name="version">The version text.</param>
    /// <exception cref="ArgumentNullException"><paramref name="version"/> is <c>null</c>.</exception>
    internal static string NormalizeVersion(string version)
    {
        ArgumentNullException.ThrowIfNull(version);

        var text = version.Trim();
        var plus = text.IndexOf('+');
        if (plus >= 0)
        {
            text = text.Substring(0, plus);
        }

        var parts = text.Split('.');
        return parts.Length == 4 && parts[3] == "0" ? string.Join(".", parts, 0, 3) : text;
    }

    /// <summary>What to do when the archive or the notices are not beside the build program.</summary>
    /// <param name="path">The missing file.</param>
    internal static string MissingMessage(string path)
        => $"'{path}' does not exist. The {PackageId} package copies its {FolderName} folder beside the build program when the program is built: reference the package from the build program (not only from the frontend's other projects), then restore and build the build program again.";
}
