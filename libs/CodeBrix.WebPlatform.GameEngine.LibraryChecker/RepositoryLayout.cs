using System;
using System.Collections.Generic;
using System.IO;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker;

/// <summary>
/// The folders and files of the CodeBrix.WebPlatform.GameEngine repository that the maintainer
/// tool checks, all derived from the repository root (the folder that holds
/// CodeBrix.WebPlatform.GameEngine.slnx and the licence allowlist): the two crate-carrying packages
/// (<see cref="GameEngine"/>, <see cref="CardsAndDice"/>) with their crate sets, locks, vendor
/// folders, first-party crates and notices, the assets assembly packed into the CardsAndDice
/// package, the family versions, the licence allowlist, the project files and the documents.
/// Nothing under <c>samples/</c> is checked.
/// </summary>
public sealed class RepositoryLayout
{
    /// <summary>The file, relative to the repository root, that marks it (with the solution).</summary>
    public const string MarkerFile = "tools/licensing/license-allowlist.json";

    /// <summary>The solution file at the repository root.</summary>
    public const string SolutionFile = "CodeBrix.WebPlatform.GameEngine.slnx";

    /// <summary>The project of the assets assembly, which the CardsAndDice package carries in its lib folder.</summary>
    public const string AssetsProjectRelative = "src/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.csproj";

    /// <summary>The file that holds the versions of the other CodeBrix.WebPlatform packages, relative to the root.</summary>
    public const string FamilyVersionsRelative = "src/CodeBrix.WebPlatform.GameEngine/FamilyVersions.props";

    /// <summary>
    /// The library projects whose assemblies ship in a package, relative to the repository root:
    /// the two packable libraries and the assets assembly packed into the CardsAndDice package.
    /// </summary>
    public static readonly IReadOnlyList<string> PackageProjectFiles = new[]
    {
        "src/CodeBrix.WebPlatform.GameEngine/CodeBrix.WebPlatform.GameEngine.csproj",
        "src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/CodeBrix.WebPlatform.GameEngine.CardsAndDice.csproj",
        AssetsProjectRelative,
    };

    /// <summary>
    /// Creates a layout for a known root folder.
    /// </summary>
    /// <param name="root">The repository root.</param>
    public RepositoryLayout(string root)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(root);
        Root = Path.GetFullPath(root);
        GameEngine = new CratePackage(Root, "GameEngine", "CodeBrix.WebPlatform.GameEngine", "gameengine-crates", "codebrix-gameengine", "GameEngineCrates", "gameengine-crates", keepsPrivateCopies: true);
        CardsAndDice = new CratePackage(Root, "CardsAndDice", "CodeBrix.WebPlatform.GameEngine.CardsAndDice", "cardsanddice-crates", "codebrix-gameengine-cardsanddice", "GameEngineCardsAndDiceCrates", "gameengine-cardsanddice-crates", keepsPrivateCopies: false);
    }

    /// <summary>The repository root.</summary>
    public string Root { get; }

    /// <summary>
    /// The GameEngine package: the crate codebrix-gameengine, and a vendor folder that keeps
    /// private copies of every crate its set's lock names (each a byte-for-byte copy of its master).
    /// </summary>
    public CratePackage GameEngine { get; }

    /// <summary>
    /// The CardsAndDice package: the crate codebrix-gameengine-cardsanddice, and a vendor folder
    /// that holds only the crates no upstream package provides (none today).
    /// </summary>
    public CratePackage CardsAndDice { get; }

    /// <summary>The two crate-carrying packages, upstream first.</summary>
    public IReadOnlyList<CratePackage> Packages => new[] { GameEngine, CardsAndDice };

    /// <summary>The assets assembly's project file.</summary>
    public string AssetsProjectFile => Combine(AssetsProjectRelative);

    /// <summary>The file that holds the versions of the other CodeBrix.WebPlatform packages.</summary>
    public string FamilyVersionsFile => Combine(FamilyVersionsRelative);

    /// <summary>The root notices file, packed into both packages and written by hand.</summary>
    public string RootNoticesFile => Combine("THIRD-PARTY-NOTICES.txt");

    /// <summary>The map of the repository's documents.</summary>
    public string ReadmeIndexFile => Combine("README-INDEX.txt");

    /// <summary>The licence policy folder.</summary>
    public string Licensing => Combine("tools/licensing");

    /// <summary>The licence allowlist that only the repository owner edits.</summary>
    public string AllowlistFile => Combine(MarkerFile);

    /// <summary>The sample applications, which this tool does not check.</summary>
    public string Samples => Combine("samples");

    /// <summary>The library projects' folder.</summary>
    public string Src => Combine("src");

    /// <summary>The maintainer tool's folder.</summary>
    public string Libs => Combine("libs");

    /// <summary>
    /// True when a folder is the repository root.
    /// </summary>
    /// <param name="directory">The folder.</param>
    public static bool IsRoot(string directory)
        => !string.IsNullOrWhiteSpace(directory)
            && File.Exists(Path.Combine(directory, SolutionFile))
            && File.Exists(Path.Combine(directory, MarkerFile.Replace('/', Path.DirectorySeparatorChar)));

    /// <summary>
    /// Finds the repository root by walking up from <paramref name="start"/>.
    /// </summary>
    /// <param name="start">Where to start; a file path is reduced to its folder.</param>
    /// <returns>The layout, or <c>null</c> when no repository root was found.</returns>
    public static RepositoryLayout Find(string start)
    {
        if (string.IsNullOrWhiteSpace(start))
        {
            return null;
        }

        for (var directory = new DirectoryInfo(Path.GetFullPath(start)); directory != null; directory = directory.Parent)
        {
            if (IsRoot(directory.FullName))
            {
                return new RepositoryLayout(directory.FullName);
            }
        }

        return null;
    }

    /// <summary>A path below the root, relative to it with forward slashes.</summary>
    /// <param name="path">A full path.</param>
    public string Relative(string path) => Path.GetRelativePath(Root, path).Replace('\\', '/');

    /// <summary>A path below the root, from a path relative to it with forward slashes.</summary>
    /// <param name="relative">The relative path.</param>
    public string Combine(string relative) => Path.Combine(Root, relative.Replace('/', Path.DirectorySeparatorChar));
}
