using System;
using System.Collections.Generic;
using System.Linq;
using CodeBrix.RustTools;
using CodeBrix.RustTools.Projects;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The crates a package's vendor folder must hold, derived from its crate set
/// (<c>Rust/gameengine-crates</c>, <c>Rust/cardsanddice-crates</c>) and its Cargo.lock, and - for a
/// package that holds only what it adds - its masters.
/// </summary>
public sealed class VendoredSet
{
    private VendoredSet(string shortName, string description, IReadOnlyList<CargoLockPackage> packages)
    {
        ShortName = shortName;
        Description = description;
        Packages = packages;
    }

    /// <summary>What the set is, in a few words (for check names).</summary>
    public string ShortName { get; }

    /// <summary>How the set is derived (for notes and messages).</summary>
    public string Description { get; }

    /// <summary>The crates of the set, as the lock file records them (name, version, checksum).</summary>
    public IReadOnlyList<CargoLockPackage> Packages { get; }

    /// <summary>
    /// The whole lock file: every crates.io package it names (what plain <c>cargo vendor</c> takes).
    /// </summary>
    /// <param name="lockFile">The crate set's lock file.</param>
    public static VendoredSet FromLock(CargoLockFile lockFile)
    {
        ArgumentNullException.ThrowIfNull(lockFile);
        return new VendoredSet(
            "Cargo.lock",
            "every crate the crate set's Cargo.lock names (what `cargo vendor --locked --versioned-dirs` writes)",
            lockFile.Packages.Where(p => !p.IsLocal).ToList());
    }

    /// <summary>
    /// A set of given crates (for a check of a hand-made set).
    /// </summary>
    /// <param name="shortName">What the set is, in a few words.</param>
    /// <param name="description">How the set is derived.</param>
    /// <param name="packages">The crates, as the lock file records them.</param>
    public static VendoredSet FromPackages(string shortName, string description, IReadOnlyList<CargoLockPackage> packages)
    {
        ArgumentNullException.ThrowIfNull(packages);
        return new VendoredSet(shortName, description, packages);
    }

    /// <summary>
    /// Derives the set the way the package's vendor folder is produced (`LibraryChecker revendor`):
    /// for a package that keeps private copies of its masters (GameEngine), every package the
    /// crate set's Cargo.lock names - it is not reduced to what a browser build compiles, because a
    /// consumer's offline resolve needs the whole lock; for a package that holds only what it adds
    /// (CardsAndDice), the packages of the lock that no upstream package provides.
    /// </summary>
    /// <param name="package">The package.</param>
    /// <param name="masters">The package's masters; needed only for a package that holds only what it adds.</param>
    /// <exception cref="System.IO.FileNotFoundException">The crate set has no Cargo.lock.</exception>
    /// <exception cref="RustToolsException">The lock file is not valid.</exception>
    public static VendoredSet Derive(CratePackage package, CrateMasters masters = null)
    {
        ArgumentNullException.ThrowIfNull(package);
        var all = FromLock(CargoLockFile.Load(package.CrateSetLock));
        if (package.KeepsPrivateCopies)
        {
            return all;
        }

        ArgumentNullException.ThrowIfNull(masters);
        return new VendoredSet(
            "lock minus its masters' crates",
            "every crate the crate set's Cargo.lock names that no upstream package provides (the package holds only what it adds)",
            all.Packages.Where(p => !masters.Provides(p.Name)).ToList());
    }
}
