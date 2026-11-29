using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Xml.Linq;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.Tests;

public class PackageContentsChecks
{
    [Theory]
    [InlineData("icon-codebrix-128.png")]
    [InlineData("README.md")]
    [InlineData("AGENT-README.txt")]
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
    [InlineData(@"$(_GameEngineCratesArchive)", "tools/gameengine-crates")]
    [InlineData(@"Rust\notices\THIRD-PARTY-NOTICES-GameEngineCrates.txt", "tools/gameengine-crates")]
    [InlineData(@"buildTransitive\CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever.targets", "buildTransitive")]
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
        var item = XDocument.Load(Path.Combine(root, "src", "CodeBrix.WebPlatform.GameEngine", "buildTransitive", "CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever.targets"))
            .Descendants("None").Single();

        //Assert
        ((string)item.Attribute("Include")).Should().Be(@"$(MSBuildThisFileDirectory)..\tools\gameengine-crates\**\*");
        ((string)item.Attribute("Link")).Should().StartWith(@"gameengine-crates\");
        ((string)item.Attribute("CopyToOutputDirectory")).Should().Be("IfDifferent", "a move to an older package must copy its older archive");
    }

    [Fact]
    public void the_library_project_pins_core_webgpu_graphics_and_audio_exactly_and_references_nothing_else()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");
        var versions = FamilyVersions.Read(RepositorySource.RootFolder());

        //Act
        var document = XDocument.Load(projectFile);
        var packages = document.Descendants("PackageReference")
            .ToDictionary(p => (string)p.Attribute("Include"), p => FamilyVersions.Expand((string)p.Attribute("Version"), versions));

        //Assert
        packages.Keys.Should().BeEquivalentTo(new[]
        {
            "CodeBrix.WebPlatform.Core.ApacheLicenseForever",
            "CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever",
            "CodeBrix.WebPlatform.WebGpu.Graphics.ApacheLicenseForever",
            "CodeBrix.WebPlatform.Audio.ApacheLicenseForever",
        });
        packages.Values.Should().OnlyContain(v => System.Text.RegularExpressions.Regex.IsMatch(v, @"^\[1\.\d+\.\d+\.\d+\]$"));
        document.Descendants("ProjectReference").Should().BeEmpty();
        document.Descendants("FrameworkReference").Should().BeEmpty("no ASP.NET in the engine's library");
        document.Root.Attribute("Sdk").Value.Should().Be("Microsoft.NET.Sdk");
    }

    [Fact]
    public void the_built_package_carries_the_crate_archive_its_notices_the_copy_targets_and_the_exact_pins()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.GameEngine/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        var entries = archive.Entries.Select(e => e.FullName).ToList();
        string nuspec;
        using (var reader = new StreamReader(archive.Entries.Single(e => e.FullName.EndsWith(".nuspec", StringComparison.Ordinal)).Open()))
        {
            nuspec = reader.ReadToEnd();
        }

        //Assert
        entries.Should().Contain(new[]
        {
            "tools/gameengine-crates/gameengine-crates.zip",
            "tools/gameengine-crates/THIRD-PARTY-NOTICES-GameEngineCrates.txt",
            "buildTransitive/CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever.targets",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.dll",
            "lib/net10.0/CodeBrix.WebPlatform.GameEngine.xml",
            "AGENT-README.txt",
            "README.md",
            "THIRD-PARTY-NOTICES.txt",
            "icon-codebrix-128.png",
        });
        foreach (var id in new[] { "Core", "WebGpu", "WebGpu\\.Graphics", "Audio" })
        {
            nuspec.Should().MatchRegex(@"<dependency id=""CodeBrix\.WebPlatform\." + id + @"\.ApacheLicenseForever"" version=""\[1\.\d+\.\d+\.\d+\]""");
        }

        System.Text.RegularExpressions.Regex.Matches(nuspec, "<dependency ").Count.Should().Be(4);
    }

    [Fact]
    public void the_built_package_declares_no_framework_reference()
    {
        //Arrange
        var package = NewestBuiltPackage();
        Assert.SkipWhen(package == null, "No .nupkg of the library has been built in the repository (src/CodeBrix.WebPlatform.GameEngine/bin/<Configuration>/).");
        using var archive = ZipFile.OpenRead(package);

        //Act
        string nuspec;
        using (var reader = new StreamReader(archive.Entries.Single(e => e.FullName.EndsWith(".nuspec", StringComparison.Ordinal)).Open()))
        {
            nuspec = reader.ReadToEnd();
        }

        //Assert
        nuspec.Should().NotContain("frameworkReference", "no ASP.NET in the engine's package");
        nuspec.Should().NotContain("Microsoft.AspNetCore");
    }

    /// <summary>The most recently written .nupkg of the library in its bin folders, or null.</summary>
    private static string NewestBuiltPackage()
    {
        var projectFile = RepositorySource.LibraryProjectFile();
        var bin = projectFile == null ? null : Path.Combine(Path.GetDirectoryName(projectFile), "bin");
        return bin == null || !Directory.Exists(bin)
            ? null
            : Directory.GetFiles(bin, "CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever.*.nupkg", SearchOption.AllDirectories)
                .Where(f => !f.EndsWith(".snupkg", StringComparison.Ordinal))
                .OrderByDescending(File.GetLastWriteTimeUtc)
                .FirstOrDefault();
    }
}
