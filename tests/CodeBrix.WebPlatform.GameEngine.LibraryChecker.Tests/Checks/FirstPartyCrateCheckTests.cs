using System.Collections.Generic;
using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class FirstPartyCrateCheckTests
{
    private const string Good = """
        # a comment
        [package]
        name = "codebrix-gameengine"
        version = "0.1.0"
        edition = "2021"
        publish = false
        license = "Apache-2.0"

        [dependencies]
        lewton = { version = "=0.10.2", default-features = false }
        ogg = "=0.8.0"

        [target.'cfg(target_arch = "wasm32")'.dependencies]
        web-sys = { version = "=0.3.107", features = [
            "AudioContext",
            "GainNode",
        ] }
        wasm-bindgen = "=0.2.130"

        [dev-dependencies]
        lewton = { version = "=0.10.2", default-features = false, features = ["ogg"] }
        """;

    private static readonly IReadOnlyDictionary<string, string> SharedCrates = new Dictionary<string, string> { ["codebrix-webplatform"] = "1.0.0", ["codebrix-webplatform-types"] = "1.1.0" };

    private static (CrateSnapshot Vendored, CrateSnapshot Platform) Snapshots(TempFolder folder)
    {
        folder.WriteCrate("vendor", "lewton", "0.10.2");
        folder.WriteCrate("vendor", "ogg", "0.8.0");
        folder.WriteCrate("vendor", "web-sys", "0.3.107");
        folder.WriteCrate("platform", "web-sys", "0.3.107");
        folder.WriteCrate("platform", "wasm-bindgen", "0.2.130");
        return (CrateSnapshot.FromDirectory(folder.Full("vendor")), CrateSnapshot.FromDirectory(folder.Full("platform")));
    }

    [Fact]
    public void Check_passes_for_a_crate_of_ours_whose_dependencies_are_carried_at_exact_versions()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good, "Cargo.toml", vendored, platform);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().StartWith("codebrix-gameengine 0.1.0: first-party").And.Contain("5 dependencies");
    }

    [Fact]
    public void Check_fails_for_a_range_requirement_and_says_to_name_an_exact_version()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good.Replace("wasm-bindgen = \"=0.2.130\"", "wasm-bindgen = \"0.2\""), "Cargo.toml", vendored, platform);

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems.Single().Should().Contain("wasm-bindgen = \"0.2\"").And.Contain("EXACT version");
    }

    [Fact]
    public void Check_fails_for_a_version_no_carried_crate_has_and_names_the_carried_one()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good.Replace("ogg = \"=0.8.0\"", "ogg = \"=0.9.0\""), "Cargo.toml", vendored, platform);

        //Assert
        result.Problems.Single().Should().Contain("ogg 0.9.0").And.Contain("carry ogg 0.8.0");
    }

    [Fact]
    public void Check_fails_for_a_crate_nobody_carries()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good.Replace("[dev-dependencies]", "symphonia = \"=0.5.4\"\n\n[dev-dependencies]"), "Cargo.toml", vendored, platform);

        //Assert
        result.Problems.Single().Should().Contain("neither the vendored crates nor the platform's carry symphonia");
    }

    [Fact]
    public void Check_fails_for_a_path_dependency()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good + "\nhelper = { path = \"../helper\" }\n", "Cargo.toml", vendored, platform);

        //Assert
        result.Problems.Single().Should().Contain("helper is a path, git or workspace dependency");
    }

    [Fact]
    public void Check_fails_for_another_licence_a_missing_publish_false_and_a_third_party_name()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);
        var manifest = Good.Replace("license = \"Apache-2.0\"", "license = \"MIT\"").Replace("publish = false\n", string.Empty).Replace("name = \"codebrix-gameengine\"", "name = \"lewton\"");

        //Act
        var result = FirstPartyCrateCheck.Check(manifest, "Cargo.toml", vendored, platform);

        //Assert
        result.Problems.Should().HaveCount(3);
        result.Problems.Should().Contain(p => p.Contains("license = \"Apache-2.0\""));
        result.Problems.Should().Contain(p => p.Contains("publish = false"));
        result.Problems.Should().Contain(p => p.Contains("the name lewton is a third-party crate's"));
    }

    [Fact]
    public void Check_fails_for_a_dependency_written_as_its_own_table()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good + "\n[dependencies.byteorder]\nversion = \"=1.5.0\"\n", "Cargo.toml", vendored, platform);

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems.First().Should().Contain("[dependencies.byteorder]").And.Contain("one line");
    }

    [Fact]
    public void Check_passes_for_the_platforms_types_crate_at_the_version_the_FrontendBuilder_carries()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good.Replace("[dependencies]", "[dependencies]\ncodebrix-webplatform-types = \"=1.1.0\""), "Cargo.toml", vendored, platform, null, SharedCrates);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes[0].Should().Contain("6 dependencies");
        result.Notes[1].Should().Contain("codebrix-webplatform-types 1.1.0");
    }

    [Fact]
    public void Check_fails_for_the_platforms_types_crate_at_another_version_and_names_its_version()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good + "\ncodebrix-webplatform-types = \"=1.0.0\"\n", "Cargo.toml", vendored, platform, null, SharedCrates);

        //Assert
        result.Problems.Single().Should().Contain("codebrix-webplatform-types 1.0.0").And.Contain("of the FrontendBuilder this repository references is at 1.1.0");
    }

    [Fact]
    public void Check_fails_for_the_platforms_types_crate_by_path()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good + "\ncodebrix-webplatform-types = { path = \"../types\" }\n", "Cargo.toml", vendored, platform, null, SharedCrates);

        //Assert
        result.Problems.Single().Should().Contain("codebrix-webplatform-types is a path, git or workspace dependency");
    }

    [Fact]
    public void Check_fails_for_the_platforms_types_crate_when_the_platforms_shared_crates_are_not_given()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good + "\ncodebrix-webplatform-types = \"=1.1.0\"\n", "Cargo.toml", vendored, platform);

        //Assert
        result.Problems.Single().Should().Contain("neither the vendored crates nor the platform's carry codebrix-webplatform-types");
    }

    [Fact]
    public void Check_fails_for_a_crate_named_as_one_of_the_platforms_shared_crates()
    {
        //Arrange
        using var folder = new TempFolder();
        var (vendored, platform) = Snapshots(folder);

        //Act
        var result = FirstPartyCrateCheck.Check(Good.Replace("name = \"codebrix-gameengine\"", "name = \"codebrix-webplatform-types\""), "Cargo.toml", vendored, platform, null, SharedCrates);

        //Assert
        result.Problems.Single().Should().Contain("is another first-party crate's");
    }

    [Fact]
    public void ReadPackageVersion_reads_the_version_of_the_package_table_only()
        => FirstPartyCrateCheck.ReadPackageVersion("[dependencies]\nversion = \"9.9.9\"\n[package]\nname = \"x\"\nversion = \"1.2.3\"\n").Should().Be("1.2.3");
}
