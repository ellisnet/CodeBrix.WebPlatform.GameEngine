using System;
using System.IO;
using System.Linq;
using CodeBrix.RustTools.Projects;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class VendorCheckTests
{
    private const string Vendor = "src/CodeBrix.WebPlatform.GameEngine/Rust/vendor";

    private static string LockEntry(string name, string version, bool registry = true)
        => $"[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
            + (registry ? $"source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{TempFolder.Sha256(name + version)}\"\n" : string.Empty)
            + "\n";

    private static CargoLockFile Lock(params string[] entries) => CargoLockFile.Parse("version = 4\n\n" + string.Concat(entries));

    private static readonly CrateMasters NoMasters = new CrateMasters(Array.Empty<MasterSource>());

    /// <summary>The platform as the master of alpha 1.0.0, whose copy is PATCHED (its source differs from what crates.io published; its package checksum is crates.io's).</summary>
    private static CrateMasters PatchedPlatform(TempFolder folder)
    {
        folder.WriteCrate("platform", "alpha", "1.0.0", "pub fn patched() {}");
        return new CrateMasters(new[] { MasterSource.FromDirectory("the platform", folder.Full("platform")) });
    }

    [Fact]
    public void Crates_passes_for_an_untouched_folder_that_holds_exactly_the_set()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate(Vendor, "lewton", "0.10.2");
        folder.WriteCrate(Vendor, "ogg", "0.8.0");
        var set = VendoredSet.FromLock(Lock(LockEntry("codebrix-webplatform-gameengine-crates", "0.0.0", registry: false), LockEntry("lewton", "0.10.2"), LockEntry("ogg", "0.8.0")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, NoMasters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.First().Should().StartWith("2 crates, 4 files hashed");
        result.Notes.Should().Contain("2 as crates.io published them (no upstream package provides them): lewton 0.10.2, ogg 0.8.0");
        set.Packages.Should().HaveCount(2, "the crate set itself is not vendored");
    }

    [Fact]
    public void Crates_fails_for_a_missing_an_unexpected_and_an_edited_crate()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate(Vendor, "lewton", "0.10.2");
        folder.WriteCrate(Vendor, "extra", "1.0.0");
        var lewton = folder.Full(Vendor + "/lewton-0.10.2");
        File.AppendAllText(Path.Combine(lewton, "src", "lib.rs"), "// edited");
        File.WriteAllText(Path.Combine(lewton, "NOTES.txt"), "a note");
        var set = VendoredSet.FromLock(Lock(LockEntry("lewton", "0.10.2"), LockEntry("ogg", "0.8.0")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, NoMasters);

        //Assert
        result.Problems.Should().HaveCount(4);
        result.Problems.Should().Contain(p => p.StartsWith("ogg v0.8.0 is in Cargo.lock but not in the vendor folder") && p.EndsWith("run `LibraryChecker revendor`"));
        result.Problems.Should().Contain(p => p.StartsWith("extra v1.0.0 (extra-1.0.0) is in the vendor folder but not in Cargo.lock"));
        result.Problems.Should().Contain(p => p.StartsWith("lewton v0.10.2: src/lib.rs does not match its recorded checksum") && p.Contains("never edited"));
        result.Problems.Should().Contain(p => p.StartsWith("lewton v0.10.2: NOTES.txt is not recorded"));
    }

    [Fact]
    public void Crates_accepts_a_copy_identical_to_its_master_even_when_the_master_differs_from_crates_io()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "alpha", "1.0.0", "pub fn patched() {}");
        folder.WriteCrate(Vendor, "ogg", "0.8.0");
        var set = VendoredSet.FromLock(Lock(LockEntry("alpha", "1.0.0"), LockEntry("ogg", "0.8.0")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, masters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Should().Contain("1 identical to their masters in the platform");
        result.Notes.Should().Contain("1 as crates.io published them (no upstream package provides them): ogg 0.8.0");
    }

    [Fact]
    public void Crates_refuses_a_crates_io_copy_of_a_crate_whose_master_is_patched()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "alpha", "1.0.0", "pub fn as_published() {}");
        var set = VendoredSet.FromLock(Lock(LockEntry("alpha", "1.0.0")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, masters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().StartWith("alpha 1.0.0: not identical to its master in the platform");
    }

    [Fact]
    public void Crates_refuses_a_version_of_a_master_crate_that_the_master_does_not_carry()
    {
        //Arrange
        using var folder = new TempFolder();
        var masters = PatchedPlatform(folder);
        folder.WriteCrate(Vendor, "alpha", "1.1.0");
        var set = VendoredSet.FromLock(Lock(LockEntry("alpha", "1.1.0")));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, masters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().Be("alpha 1.1.0: the platform provides alpha 1.0.0, so the crate is taken from it (its master), never from crates.io; run `LibraryChecker revendor`, which takes the master's version");
    }

    [Fact]
    public void Crates_requires_the_crates_io_checksum_of_a_crate_no_master_provides()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate(Vendor, "ogg", "0.8.0");
        var set = VendoredSet.FromLock(Lock("[[package]]\nname = \"ogg\"\nversion = \"0.8.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n"));

        //Act
        var result = VendorCheck.Crates(new RepositoryLayout(folder.Path).GameEngine, set, NoMasters);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().StartWith("ogg 0.8.0: no upstream package provides it, so it must be as crates.io published it, but the lock records no crates.io checksum for it");
    }

    [Fact]
    public void Crates_passes_without_a_vendor_folder_when_the_set_needs_no_crate()
    {
        //Arrange
        using var folder = new TempFolder();
        var package = new RepositoryLayout(folder.Path).CardsAndDice;
        var set = VendoredSet.FromLock(Lock(LockEntry("codebrix-webplatform-gameengine-cardsanddice-crates", "1.0.0", registry: false)));

        //Act
        var result = VendorCheck.Crates(package, set, NoMasters);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Name.Should().Contain("the CardsAndDice crates");
        result.Notes.Single().Should().StartWith("no vendor folder, and none is needed");
    }

    [Fact]
    public void Crates_fails_without_a_vendor_folder_when_the_set_names_crates()
    {
        //Arrange
        using var folder = new TempFolder();
        var package = new RepositoryLayout(folder.Path).CardsAndDice;
        var set = VendoredSet.FromLock(Lock(LockEntry("ogg", "0.8.0")));

        //Act
        var result = VendorCheck.Crates(package, set, NoMasters);

        //Assert
        result.Problems.Single().Should().Contain("does not exist, but the set").And.Contain("names 1 crates");
    }

    [Fact]
    public void Derive_leaves_the_masters_crates_out_of_a_set_that_holds_only_what_it_adds()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.WriteCrate("master", "web-sys", "0.3.107");
        var masters = new CrateMasters(new[] { MasterSource.FromDirectory("the master", folder.Full("master")) });
        var package = new RepositoryLayout(folder.Path).CardsAndDice;
        folder.Write("src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/Rust/cardsanddice-crates/Cargo.lock", "version = 4\n\n" + LockEntry("web-sys", "0.3.107") + LockEntry("ogg", "0.8.0"));

        //Act
        var set = VendoredSet.Derive(package, masters);

        //Assert
        set.Packages.Select(p => p.Name).Should().Equal("ogg");
    }
}
