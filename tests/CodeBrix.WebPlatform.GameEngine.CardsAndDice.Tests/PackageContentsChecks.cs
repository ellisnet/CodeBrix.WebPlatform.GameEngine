using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml.Linq;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests;

public class PackageContentsChecks
{
    [Theory]
    [InlineData("icon-codebrix-128.png")]
    [InlineData("README.md")]
    [InlineData("THIRD-PARTY-NOTICES.txt")]
    public void the_library_project_packs_the_root_document_at_the_package_root(string fileName)
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true" && (string)e.Attribute("PackagePath") == string.Empty)
            .Select(e => Path.GetFileName(((string)e.Attribute("Include")).Replace('\\', '/')))
            .ToList();

        //Assert
        packed.Should().Contain(fileName);
        File.Exists(Path.Combine(RepositorySource.RootFolder(), fileName)).Should().BeTrue();
    }

    [Fact]
    public void the_declared_licence_is_the_licence_in_the_repository()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var expression = XDocument.Load(projectFile).Descendants("PackageLicenseExpression").Single().Value.Trim();
        var licence = File.ReadAllText(Path.Combine(RepositorySource.RootFolder(), "LICENSE"));

        //Assert
        expression.Should().Be("Apache-2.0");
        licence.Should().Contain("Apache License");
        licence.Should().Contain("Version 2.0, January 2004");
    }

    [Fact]
    public void the_package_id_carries_the_suffix_of_its_licence()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packageId = XDocument.Load(projectFile).Descendants("PackageId").Single().Value.Trim();

        //Assert
        packageId.Should().EndWith(".ApacheLicenseForever");
    }

    [Theory]
    [InlineData(@"$(_CardsAndDiceCratesArchive)", "tools/gameengine-cardsanddice-crates")]
    [InlineData(@"Rust\notices\THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt", "tools/gameengine-cardsanddice-crates")]
    [InlineData(@"buildTransitive\CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever.targets", "buildTransitive")]
    public void the_library_project_packs_the_crates_their_notices_and_the_copy_targets(string include, string packagePath)
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true")
            .Select(e => ((string)e.Attribute("Include"), ((string)e.Attribute("PackagePath")).Replace('\\', '/')))
            .ToList();

        //Assert
        packed.Should().Contain((include, packagePath));
    }

    [Fact]
    public void the_buildTransitive_targets_copy_the_packed_crates_beside_the_consuming_program_as_gameengine_crates()
    {
        //Arrange
        var root = RepositorySource.RootFolder();
        Assert.SkipWhen(root == null, "The repository is not beside the test source: the targets file cannot be read.");

        //Act
        var item = XDocument.Load(Path.Combine(root, "src", "CodeBrix.WebPlatform.GameEngine.CardsAndDice", "buildTransitive", "CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever.targets"))
            .Descendants("None").Single();

        //Assert
        ((string)item.Attribute("Include")).Should().Be(@"$(MSBuildThisFileDirectory)..\tools\gameengine-cardsanddice-crates\**\*");
        ((string)item.Attribute("Link")).Should().StartWith(@"gameengine-cardsanddice-crates\");
        ((string)item.Attribute("CopyToOutputDirectory")).Should().Be("IfDifferent", "a move to an older package must copy its older archive");
    }

    [Fact]
    public void the_library_project_packs_the_mit_licence_text_of_the_projects_own_artwork_at_the_package_root()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");
        const string include = @"..\CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets\LICENSE-CardsAndDiceOriginalArtwork.txt";

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true" && (string)e.Attribute("PackagePath") == string.Empty)
            .Select(e => (string)e.Attribute("Include"))
            .ToList();
        var file = Path.Combine(Path.GetDirectoryName(projectFile), include.Replace('\\', Path.DirectorySeparatorChar));

        //Assert - the licence the catalog's "MIT" label names travels with the package
        packed.Should().Contain(include);
        File.ReadAllText(file).Should().StartWith("MIT License");
    }

    [Fact]
    public void the_library_project_packs_its_own_agent_readme_at_the_package_root()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packed = XDocument.Load(projectFile).Descendants("None")
            .Where(e => (string)e.Attribute("Pack") == "true" && (string)e.Attribute("PackagePath") == string.Empty)
            .Select(e => (string)e.Attribute("Include"))
            .ToList();

        //Assert
        packed.Should().Contain("AGENT-README.txt", "the CardsAndDice package carries its own guide, from its project folder");
        File.Exists(Path.Combine(Path.GetDirectoryName(projectFile), "AGENT-README.txt")).Should().BeTrue();
    }

    [Fact]
    public void the_library_project_pins_core_and_animation_exactly_and_references_the_engine_and_the_assets_projects()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");
        var versions = FamilyVersions.Read(RepositorySource.RootFolder());

        //Act
        var document = XDocument.Load(projectFile);
        var packages = document.Descendants("PackageReference")
            .ToDictionary(p => (string)p.Attribute("Include"), p => FamilyVersions.Expand((string)p.Attribute("Version"), versions));
        var projects = document.Descendants("ProjectReference").ToDictionary(p => Path.GetFileName(((string)p.Attribute("Include")).Replace('\\', '/')), p => (string)p.Attribute("PrivateAssets"));

        //Assert
        packages.Keys.Should().BeEquivalentTo(new[] { "CodeBrix.WebPlatform.Core.ApacheLicenseForever", "CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever" });
        packages.Values.Should().OnlyContain(v => Regex.IsMatch(v, @"^\[1\.\d+\.\d+\.\d+\]$"));
        projects.Keys.Should().BeEquivalentTo(new[] { "CodeBrix.WebPlatform.GameEngine.csproj", "CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.csproj" });
        projects["CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.csproj"].Should().Be("all", "the assets assembly is packed INTO this package, not a dependency");
        document.Descendants("FrameworkReference").Should().BeEmpty("no ASP.NET in the CardsAndDice library");
        document.Root.Attribute("Sdk").Value.Should().Be("Microsoft.NET.Sdk");
    }

    [Fact]
    public void the_built_package_carries_the_crate_archive_its_notices_the_assets_assembly_and_the_exact_pins()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        var entries = archive.Entries.Select(e => e.FullName).ToList();
        var nuspec = Nuspec(archive);

        //Assert
        entries.Should().Contain(new[]
        {
            "tools/gameengine-cardsanddice-crates/gameengine-cardsanddice-crates.zip",
            "tools/gameengine-cardsanddice-crates/THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt",
            "buildTransitive/CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever.targets",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.CardsAndDice.dll",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.CardsAndDice.xml",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.dll",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.xml",
            "AGENT-README.txt",
            "README.md",
            "THIRD-PARTY-NOTICES.txt",
            "LICENSE-CardsAndDiceOriginalArtwork.txt",
            "icon-codebrix-128.png",
        });
        entries.Should().NotContain("lib/net10.0/CodeBrix.WebPlatform.GameEngine.dll", "the engine is a package dependency, not packed in");
        foreach (var id in new[] { "Core", "WebGpu\\.Animation", "GameEngine" })
        {
            nuspec.Should().MatchRegex(@"<dependency id=""CodeBrix\.WebPlatform\." + id + @"\.ApacheLicenseForever"" version=""\[1\.\d+\.\d+\.\d+\]""");
        }

        Regex.Matches(nuspec, "<dependency ").Count.Should().Be(3, "no dependency on the assets assembly: it is packed in");
    }

    [Fact]
    public void the_built_package_pins_the_engine_package_of_the_same_build()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);
        var nuspec = Nuspec(archive);

        //Act
        var pinned = Regex.Match(nuspec, @"<dependency id=""CodeBrix\.WebPlatform\.GameEngine\.ApacheLicenseForever"" version=""\[([^\]]+)\]""").Groups[1].Value;

        //Assert
        pinned.Should().Be(typeof(GameEngineCrates).Assembly.GetName().Version.ToString(), "the two packages ship from one build and the second pins the first exactly");
    }

    [Fact]
    public void the_built_package_declares_no_framework_reference()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        var nuspec = Nuspec(archive);

        //Assert
        nuspec.Should().NotContain("frameworkReference", "no ASP.NET in the CardsAndDice package");
        nuspec.Should().NotContain("Microsoft.AspNetCore");
    }

    private static string Nuspec(ZipArchive archive)
    {
        using var reader = new StreamReader(archive.Entries.Single(e => e.FullName.EndsWith(".nuspec", StringComparison.Ordinal)).Open());
        return reader.ReadToEnd();
    }

    /// <summary>The most recently written .nupkg of the library in its bin folders, or null.</summary>
    private static string NewestBuiltPackage()
    {
        var projectFile = RepositorySource.LibraryProjectFile();
        var bin = projectFile == null ? null : Path.Combine(Path.GetDirectoryName(projectFile), "bin");
        return bin == null || !Directory.Exists(bin)
            ? null
            : Directory.GetFiles(bin, "CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever.*.nupkg", SearchOption.AllDirectories)
                .Where(f => !f.EndsWith(".snupkg", StringComparison.Ordinal))
                .OrderByDescending(File.GetLastWriteTimeUtc)
                .FirstOrDefault();
    }
}
