using System.IO;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests;

public class RepositoryLayoutTests
{
    [Fact]
    public void Find_walks_up_to_the_folder_that_holds_the_solution_and_the_allowlist()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("CodeBrix.WebPlatform.GameEngine.slnx", "<Solution />");
        folder.Write("tools/licensing/license-allowlist.json", "{}");
        var deep = Directory.CreateDirectory(Path.Combine(folder.Path, "tests", "x", "bin", "Debug")).FullName;

        //Act
        var fromInside = RepositoryLayout.Find(deep);
        var fromRoot = RepositoryLayout.Find(folder.Path);

        //Assert
        fromInside.Root.Should().Be(folder.Path);
        fromRoot.Root.Should().Be(folder.Path);
    }

    [Fact]
    public void Find_returns_null_when_there_is_no_repository_root()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("tools/licensing/license-allowlist.json", "{}");
        folder.Write("CodeBrix.WebPlatform.slnx", "<Solution />");

        //Assert
        RepositoryLayout.Find(folder.Path).Should().BeNull("the platform's solution file does not mark this repository");
        RepositoryLayout.Find(" ").Should().BeNull();
        RepositoryLayout.IsRoot(folder.Path).Should().BeFalse();
    }

    [Fact]
    public void the_paths_hang_off_the_root_and_nothing_is_under_samples()
    {
        //Arrange
        var layout = new RepositoryLayout(Path.Combine(Path.GetTempPath(), "repo"));
        var library = Path.Combine(layout.Root, "src", "CodeBrix.WebPlatform.GameEngine");
        var rust = Path.Combine(library, "Rust");
        var engine = layout.GameEngine;

        //Assert
        engine.Vendor.Should().Be(Path.Combine(rust, "vendor"));
        layout.Relative(engine.Vendor).Should().Be("src/CodeBrix.WebPlatform.GameEngine/Rust/vendor");
        engine.CrateSetManifest.Should().Be(Path.Combine(rust, "gameengine-crates", "Cargo.toml"));
        engine.CrateSetLock.Should().Be(Path.Combine(rust, "gameengine-crates", "Cargo.lock"));
        engine.FirstPartyManifest.Should().Be(Path.Combine(rust, "codebrix-gameengine", "Cargo.toml"));
        engine.NoticesFile.Should().Be(Path.Combine(rust, "notices", "THIRD-PARTY-NOTICES-GameEngineCrates.txt"));
        engine.NoticesHeaderFile.Should().Be(Path.Combine(rust, "notices", "notices-header-GameEngineCrates.txt"));
        engine.ProjectFile.Should().Be(Path.Combine(library, "CodeBrix.WebPlatform.GameEngine.csproj"));
        engine.PackagePath.Should().Be("tools/gameengine-crates");
        engine.KeepsPrivateCopies.Should().BeTrue();
        layout.AllowlistFile.Should().Be(Path.Combine(layout.Root, "tools", "licensing", "license-allowlist.json"));
        layout.RootNoticesFile.Should().Be(Path.Combine(layout.Root, "THIRD-PARTY-NOTICES.txt"));
        layout.ReadmeIndexFile.Should().Be(Path.Combine(layout.Root, "README-INDEX.txt"));
        layout.FamilyVersionsFile.Should().Be(Path.Combine(library, "FamilyVersions.props"));
        foreach (var package in layout.Packages)
        {
            foreach (var path in new[] { package.Vendor, package.CrateSet, package.NoticesFile, package.FirstPartyCrate })
            {
                path.Should().NotStartWith(layout.Samples);
            }
        }
    }

    [Fact]
    public void the_cardsanddice_package_holds_only_what_it_adds()
    {
        //Arrange
        var layout = new RepositoryLayout(Path.Combine(Path.GetTempPath(), "repo"));
        var rust = Path.Combine(layout.Root, "src", "CodeBrix.WebPlatform.GameEngine.CardsAndDice", "Rust");

        //Act
        var package = layout.CardsAndDice;

        //Assert
        package.KeepsPrivateCopies.Should().BeFalse();
        package.CrateSet.Should().Be(Path.Combine(rust, "cardsanddice-crates"));
        package.FirstPartyCrate.Should().Be(Path.Combine(rust, "codebrix-gameengine-cardsanddice"));
        package.NoticesFileName.Should().Be("THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt");
        package.PackagePath.Should().Be("tools/gameengine-cardsanddice-crates");
        layout.Packages.Should().Equal(layout.GameEngine, layout.CardsAndDice);
    }
}
