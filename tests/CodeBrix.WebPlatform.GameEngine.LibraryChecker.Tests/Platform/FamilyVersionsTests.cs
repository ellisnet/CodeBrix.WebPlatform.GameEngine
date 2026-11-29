using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Platform;

public class FamilyVersionsTests
{
    private const string Props = """
        <Project>
          <PropertyGroup>
            <CodeBrixWebPlatformVersion>1.0.332.623</CodeBrixWebPlatformVersion>
            <CodeBrixWebPlatformWebGpuVersion>1.0.332.652</CodeBrixWebPlatformWebGpuVersion>
            <CodeBrixWebPlatformAudioVersion> 1.0.332.1300 </CodeBrixWebPlatformAudioVersion>
          </PropertyGroup>
        </Project>
        """;

    [Fact]
    public void Parse_reads_the_three_family_versions()
    {
        //Act
        var versions = FamilyVersions.Parse(Props);

        //Assert
        versions.Platform.Should().Be("1.0.332.623");
        versions.WebGpu.Should().Be("1.0.332.652");
        versions.Audio.Should().Be("1.0.332.1300");
    }

    [Fact]
    public void Expand_replaces_the_properties_it_knows_and_leaves_the_others()
        => FamilyVersions.Parse(Props).Expand("[$(CodeBrixWebPlatformWebGpuVersion)] $(Other)").Should().Be("[1.0.332.652] $(Other)");

    [Fact]
    public void Load_of_a_missing_file_has_no_properties()
    {
        //Arrange
        using var folder = new TempFolder();

        //Act
        var versions = FamilyVersions.Load(folder.Full("FamilyVersions.props"));

        //Assert
        versions.Properties.Should().BeEmpty();
        versions.Platform.Should().BeNull();
    }

    [Fact]
    public void the_repository_s_file_names_the_versions_of_the_packages_this_tool_references()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();
        Assert.SkipWhen(layout == null, "The repository is not beside the test assembly.");

        //Act
        var versions = FamilyVersions.Load(layout.FamilyVersionsFile);

        //Assert
        versions.Platform.Should().Be(PlatformRelease.Version);
        versions.WebGpu.Should().Be(FamilyPackages.WebGpu.Version);
        versions.WebGpu.Should().Be(FamilyPackages.Graphics.Version);
        versions.WebGpu.Should().Be(FamilyPackages.Animation.Version);
        versions.Audio.Should().Be(FamilyPackages.Audio.Version);
    }
}
