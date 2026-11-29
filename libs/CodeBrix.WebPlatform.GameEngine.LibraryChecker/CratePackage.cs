using System;
using System.IO;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker;

/// <summary>
/// One crate-carrying package of this repository: its library project, its Rust folder (the
/// first-party crate, the crate set and its lock, the vendor folder, the upgrade notes and the
/// notices) and the names it is known by. The repository has two: the GameEngine package and the
/// CardsAndDice package (<see cref="RepositoryLayout.Packages"/>).
/// </summary>
public sealed class CratePackage
{
    /// <summary>
    /// Creates the description of one package below a repository root.
    /// </summary>
    /// <param name="root">The repository root.</param>
    /// <param name="label">The package as messages name it ("GameEngine").</param>
    /// <param name="projectName">The library project's name (its folder under <c>src/</c> and its assembly).</param>
    /// <param name="crateSetFolder">The crate set's folder name below <c>Rust/</c>.</param>
    /// <param name="firstPartyCrateName">The first-party crate's name (its folder below <c>Rust/</c>).</param>
    /// <param name="noticesName">The notices' name: <c>notices-header-&lt;name&gt;.txt</c> and <c>THIRD-PARTY-NOTICES-&lt;name&gt;.txt</c>.</param>
    /// <param name="archiveFolderName">The folder the package's archive and notices are packed under (<c>tools/&lt;name&gt;</c>) and copied to beside a program.</param>
    /// <param name="keepsPrivateCopies">True when the vendor folder holds every crate of the lock
    /// (the master crates as byte-for-byte private copies); false when it holds only the crates no
    /// upstream package provides.</param>
    public CratePackage(string root, string label, string projectName, string crateSetFolder, string firstPartyCrateName, string noticesName, string archiveFolderName, bool keepsPrivateCopies)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(root);
        ArgumentException.ThrowIfNullOrWhiteSpace(label);
        ArgumentException.ThrowIfNullOrWhiteSpace(projectName);
        ArgumentException.ThrowIfNullOrWhiteSpace(crateSetFolder);
        ArgumentException.ThrowIfNullOrWhiteSpace(firstPartyCrateName);
        ArgumentException.ThrowIfNullOrWhiteSpace(noticesName);
        ArgumentException.ThrowIfNullOrWhiteSpace(archiveFolderName);
        Label = label;
        ProjectName = projectName;
        ProjectFolder = Path.Combine(Path.GetFullPath(root), "src", projectName);
        CrateSetFolderName = crateSetFolder;
        FirstPartyCrateName = firstPartyCrateName;
        NoticesName = noticesName;
        ArchiveFolderName = archiveFolderName;
        KeepsPrivateCopies = keepsPrivateCopies;
    }

    /// <summary>The package as messages name it.</summary>
    public string Label { get; }

    /// <summary>The library project's name.</summary>
    public string ProjectName { get; }

    /// <summary>The library project's folder.</summary>
    public string ProjectFolder { get; }

    /// <summary>The library project file.</summary>
    public string ProjectFile => Path.Combine(ProjectFolder, ProjectName + ".csproj");

    /// <summary>The folder of the package's Rust material.</summary>
    public string Rust => Path.Combine(ProjectFolder, "Rust");

    /// <summary>The crate set's folder name below <see cref="Rust"/>.</summary>
    public string CrateSetFolderName { get; }

    /// <summary>The manifest folder that names the crate set (what is vendored).</summary>
    public string CrateSet => Path.Combine(Rust, CrateSetFolderName);

    /// <summary>The manifest of the crate set.</summary>
    public string CrateSetManifest => Path.Combine(CrateSet, "Cargo.toml");

    /// <summary>The lock file of the crate set.</summary>
    public string CrateSetLock => Path.Combine(CrateSet, "Cargo.lock");

    /// <summary>The first-party crate's name.</summary>
    public string FirstPartyCrateName { get; }

    /// <summary>
    /// The first-party crate of the package: carried in the same archive as the vendored crates, in
    /// vendored form, but ours - not third-party.
    /// </summary>
    public string FirstPartyCrate => Path.Combine(Rust, FirstPartyCrateName);

    /// <summary>The manifest of the first-party crate.</summary>
    public string FirstPartyManifest => Path.Combine(FirstPartyCrate, "Cargo.toml");

    /// <summary>The vendored crates, which the package carries in its archive (absent while the set names none).</summary>
    public string Vendor => Path.Combine(Rust, "vendor");

    /// <summary>The upgrade notes of the vendored crates.</summary>
    public string Vendoring => Path.Combine(Rust, "vendoring");

    /// <summary>The folder of the crates' notices: the hand-written header and the generated file.</summary>
    public string NoticesFolder => Path.Combine(Rust, "notices");

    /// <summary>The notices' name (<c>GameEngineCrates</c>).</summary>
    public string NoticesName { get; }

    /// <summary>The hand-written opening of the crates' notices.</summary>
    public string NoticesHeaderFile => Path.Combine(NoticesFolder, "notices-header-" + NoticesName + ".txt");

    /// <summary>The generated notices of the vendored crates, packed into the package.</summary>
    public string NoticesFile => Path.Combine(NoticesFolder, "THIRD-PARTY-NOTICES-" + NoticesName + ".txt");

    /// <summary>The generated notices' file name.</summary>
    public string NoticesFileName => Path.GetFileName(NoticesFile);

    /// <summary>The folder name the archive and the notices are packed under and copied to.</summary>
    public string ArchiveFolderName { get; }

    /// <summary>The folder inside the package that holds the archive and the notices.</summary>
    public string PackagePath => "tools/" + ArchiveFolderName;

    /// <summary>True when the vendor folder keeps byte-for-byte private copies of the master crates.</summary>
    public bool KeepsPrivateCopies { get; }

    /// <inheritdoc />
    public override string ToString() => Label;
}
