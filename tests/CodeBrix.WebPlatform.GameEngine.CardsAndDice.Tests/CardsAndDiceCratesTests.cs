using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Xml.Linq;
using CodeBrix.WebPlatform.Core.Crates;
using CodeBrix.WebPlatform.WebGpu;
using CodeBrix.WebPlatform.WebGpu.Animation;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests;

public class CardsAndDiceCratesTests : IDisposable
{
    private readonly string _folder = Path.Combine(Path.GetTempPath(), "gameengine-cardsanddice-crates-tests-" + Guid.NewGuid().ToString("N"));

    public void Dispose()
    {
        if (Directory.Exists(_folder))
        {
            Directory.Delete(_folder, recursive: true);
        }
    }

    [Fact]
    public void Register_registers_the_cardsanddice_bundle_of_this_package()
    {
        //Act
        CardsAndDiceCrates.Register();

        //Assert
        var bundle = CrateBundles.Registered.Single(b => b.Name == "gameengine-cardsanddice");
        bundle.PackageName.Should().Be("CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever");
        bundle.PackageVersion.Should().Be(CardsAndDiceCrates.PackageVersion);
    }

    [Fact]
    public void Register_registers_the_bundles_the_cardsanddice_crate_builds_on_before_its_own()
    {
        //Act
        CardsAndDiceCrates.Register();
        var names = CrateBundles.Registered.Select(b => b.Name).ToList();

        //Assert
        names.Should().Contain(new[] { WebGpuCrates.BundleName, GameEngineCrates.BundleName, AnimationCrates.BundleName, CardsAndDiceCrates.BundleName });
        names.IndexOf(GameEngineCrates.BundleName).Should().BeLessThan(names.IndexOf(CardsAndDiceCrates.BundleName));
        names.IndexOf(AnimationCrates.BundleName).Should().BeLessThan(names.IndexOf(CardsAndDiceCrates.BundleName));
        CrateBundles.Registered.Single(b => b.Name == GameEngineCrates.BundleName).PackageName.Should().Be(GameEngineCrates.PackageId);
        CrateBundles.Registered.Single(b => b.Name == AnimationCrates.BundleName).PackageName.Should().Be(AnimationCrates.PackageId);
    }

    [Fact]
    public void Register_changes_nothing_when_it_is_called_again()
    {
        //Act
        CardsAndDiceCrates.Register();
        CardsAndDiceCrates.Register();

        //Assert
        CrateBundles.Registered.Count(b => b.Name == CardsAndDiceCrates.BundleName).Should().Be(1);
    }

    [Fact]
    public void PackageId_is_the_package_id_of_the_library_project()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var packageId = ProjectProperty(projectFile, "PackageId");

        //Assert
        CardsAndDiceCrates.PackageId.Should().Be(packageId);
    }

    [Fact]
    public void PackageId_is_the_assembly_name_with_the_apache_licence_suffix()
        => CardsAndDiceCrates.PackageId.Should().Be(CardsAndDiceCrates.AssemblyName + ".ApacheLicenseForever");

    [Fact]
    public void AssemblyName_is_the_name_of_the_built_assembly()
        => typeof(CardsAndDiceCrates).Assembly.GetName().Name.Should().Be(CardsAndDiceCrates.AssemblyName);

    [Fact]
    public void AssemblyName_is_the_namespace_of_the_registration_class()
        => typeof(CardsAndDiceCrates).Namespace.Should().Be(CardsAndDiceCrates.AssemblyName);

    [Fact]
    public void AssemblyName_is_the_assembly_name_and_root_namespace_of_the_library_project()
    {
        //Arrange
        var projectFile = RepositorySource.LibraryProjectFile();
        Assert.SkipWhen(projectFile == null, "The repository is not beside the test source: the library project cannot be read.");

        //Act
        var assemblyName = ProjectProperty(projectFile, "AssemblyName");
        var rootNamespace = ProjectProperty(projectFile, "RootNamespace");

        //Assert
        assemblyName.Should().Be(CardsAndDiceCrates.AssemblyName);
        rootNamespace.Should().Be(CardsAndDiceCrates.AssemblyName);
    }

    [Fact]
    public void CrateName_is_the_name_of_the_first_party_crate()
    {
        //Arrange
        var rust = RepositorySource.RustFolder();
        Assert.SkipWhen(rust == null, "The repository is not beside the test source: the crate's Cargo.toml cannot be read.");

        //Act
        var name = Regex.Match(File.ReadAllText(Path.Combine(rust, "codebrix-gameengine-cardsanddice", "Cargo.toml")), @"(?m)^name\s*=\s*""([^""]+)""").Groups[1].Value;

        //Assert
        CardsAndDiceCrates.CrateName.Should().Be(name);
    }

    [Fact]
    public void PackageVersion_is_the_date_stamp_version_the_assembly_was_built_with()
    {
        //Arrange
        var assemblyVersion = typeof(CardsAndDiceCrates).Assembly.GetName().Version;

        //Assert
        CardsAndDiceCrates.PackageVersion.Should().MatchRegex(@"^1\.\d+\.\d+(\.\d+)?$");
        CardsAndDiceCrates.PackageVersion.Should().Be(CardsAndDiceCrates.NormalizeVersion(assemblyVersion.ToString()));
    }

    [Fact]
    public void PackageVersion_is_the_informational_version_without_its_build_metadata()
    {
        //Arrange
        var informational = typeof(CardsAndDiceCrates).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>();
        Assert.SkipWhen(informational == null, "The assembly carries no informational version.");

        //Act
        var version = CardsAndDiceCrates.PackageVersion;

        //Assert
        informational.InformationalVersion.Should().StartWith(version);
        version.Should().NotContain("+");
    }

    [Theory]
    [InlineData("1.0.332.79", "1.0.332.79")]
    [InlineData("1.0.332.79+3059a19c93d6b62024ad7e999bbf1292ebff9902", "1.0.332.79")]
    [InlineData("1.0.332.0", "1.0.332")]
    [InlineData("1.0.332.0+3059a19c", "1.0.332")]
    [InlineData("1.1.5.10", "1.1.5.10")]
    [InlineData("1.0.332", "1.0.332")]
    [InlineData(" 1.0.332.79 ", "1.0.332.79")]
    public void NormalizeVersion_writes_the_version_as_nuget_writes_a_package_version(string version, string expected)
        => CardsAndDiceCrates.NormalizeVersion(version).Should().Be(expected);

    [Fact]
    public void NormalizeVersion_keeps_a_zero_that_is_not_the_fourth_part()
        => CardsAndDiceCrates.NormalizeVersion("1.0.0.7").Should().Be("1.0.0.7");

    [Fact]
    public void NormalizeVersion_rejects_null()
    {
        //Act
        Action act = () => CardsAndDiceCrates.NormalizeVersion(null);

        //Assert
        act.Should().Throw<ArgumentNullException>();
    }

    [Fact]
    public void GetArchivePath_is_in_the_cardsanddice_crates_folder_of_the_given_base_folder()
        => CardsAndDiceCrates.GetArchivePath(_folder).Should().Be(Path.Combine(_folder, "gameengine-cardsanddice-crates", "gameengine-cardsanddice-crates.zip"));

    [Fact]
    public void GetNoticesPath_is_in_the_cardsanddice_crates_folder_of_the_given_base_folder()
        => CardsAndDiceCrates.GetNoticesPath(_folder).Should().Be(Path.Combine(_folder, "gameengine-cardsanddice-crates", "THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt"));

    [Fact]
    public void GetDirectory_uses_the_program_base_folder_when_none_is_given()
        => CardsAndDiceCrates.GetDirectory().Should().Be(Path.Combine(AppContext.BaseDirectory, "gameengine-cardsanddice-crates"));

    [Fact]
    public void the_bundle_says_what_to_do_when_the_archive_is_missing()
    {
        //Arrange
        var bundle = CardsAndDiceCrates.CreateBundle(_folder);

        //Act
        Action act = () => bundle.OpenArchive();

        //Assert
        act.Should().Throw<FileNotFoundException>()
            .WithMessage("*gameengine-cardsanddice-crates.zip' does not exist*CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever*reference the package from the build program*restore and build the build program again*");
    }

    [Fact]
    public void the_bundle_opens_the_archive_in_the_cardsanddice_crates_folder()
    {
        //Arrange
        Directory.CreateDirectory(CardsAndDiceCrates.GetDirectory(_folder));
        File.WriteAllBytes(CardsAndDiceCrates.GetArchivePath(_folder), new byte[] { 1, 2, 3 });
        var bundle = CardsAndDiceCrates.CreateBundle(_folder);

        //Act
        using var stream = bundle.OpenArchive();

        //Assert
        stream.Length.Should().Be(3);
    }

    [Fact]
    public void ReadNotices_says_what_to_do_when_the_notices_are_missing()
    {
        //Act
        Action act = () => CardsAndDiceCrates.ReadNotices(_folder);

        //Assert
        act.Should().Throw<FileNotFoundException>()
            .WithMessage("*THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt' does not exist*reference the package from the build program*");
    }

    [Fact]
    public void ReadNotices_reads_the_notices_file()
    {
        //Arrange
        Directory.CreateDirectory(CardsAndDiceCrates.GetDirectory(_folder));
        File.WriteAllText(CardsAndDiceCrates.GetNoticesPath(_folder), "notices\n");

        //Act
        var text = CardsAndDiceCrates.ReadNotices(_folder);

        //Assert
        text.Should().Be("notices\n");
    }

    [Fact]
    public void the_archive_is_copied_beside_the_program()
        => File.Exists(CardsAndDiceCrates.GetArchivePath()).Should().BeTrue();

    [Fact]
    public void the_notices_are_copied_beside_the_program()
        => CardsAndDiceCrates.ReadNotices().Should().Contain("codebrix-gameengine-cardsanddice");

    [Fact]
    public void the_archive_holds_only_name_version_crate_folders_at_the_top()
    {
        //Arrange
        using var archive = ZipFile.OpenRead(CardsAndDiceCrates.GetArchivePath());
        var entries = archive.Entries.Select(e => e.FullName.Replace('\\', '/')).ToList();

        //Act
        var topFiles = entries.Where(e => !e.Contains('/')).ToList();
        var folders = entries.Where(e => e.Contains('/')).Select(e => e.Substring(0, e.IndexOf('/'))).Distinct().ToList();

        //Assert
        topFiles.Should().BeEmpty();
        folders.Should().OnlyContain(f => Regex.IsMatch(f, @"^[A-Za-z0-9_-]+-\d+\.\d+\.\d+([-+][0-9A-Za-z.-]+)?$"));
        folders.Should().OnlyContain(f => entries.Contains(f + "/Cargo.toml") && entries.Contains(f + "/.cargo-checksum.json"));
    }

    [Fact]
    public void the_archive_carries_no_crate_an_upstream_package_provides()
    {
        //Arrange
        var upstream = new[] { WebGpuCrates.GetArchivePath(), GameEngineCrates.GetArchivePath(), AnimationCrates.GetArchivePath() }
            .Where(File.Exists)
            .SelectMany(p => { using var a = ZipFile.OpenRead(p); return a.Entries.Select(e => e.FullName.Replace('\\', '/')).Where(e => e.Contains('/')).Select(e => e.Substring(0, e.IndexOf('/'))).ToList(); })
            .ToHashSet(StringComparer.Ordinal);
        using var archive = ZipFile.OpenRead(CardsAndDiceCrates.GetArchivePath());

        //Act
        var folders = archive.Entries.Select(e => e.FullName.Replace('\\', '/')).Where(e => e.Contains('/')).Select(e => e.Substring(0, e.IndexOf('/'))).Distinct().ToList();

        //Assert
        upstream.Should().NotBeEmpty();
        folders.Should().NotContain(f => upstream.Contains(f), "a crate an upstream package provides reaches a frontend through that package's bundle (the master-copy rule)");
    }

    [Fact]
    public void the_archive_carries_no_crate_of_the_platform_s_own()
    {
        //Arrange
        using var archive = ZipFile.OpenRead(CardsAndDiceCrates.GetArchivePath());

        //Act
        var folders = archive.Entries.Select(e => e.FullName.Replace('\\', '/')).Where(e => e.Contains('/')).Select(e => e.Substring(0, e.IndexOf('/'))).Distinct().ToList();

        //Assert
        folders.Should().NotContain(f => f.StartsWith("codebrix-webplatform", StringComparison.Ordinal),
            "the platform's own crates reach a frontend through its patch table, never through a bundle");
    }

    private static string ProjectProperty(string projectFile, string name)
        => XDocument.Load(projectFile).Descendants(name).Select(e => e.Value.Trim()).Single();
}
