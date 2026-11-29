using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class CargoManifestTests
{
    private const string Manifest = """
        [package]
        name = "codebrix-gameengine" # the crate
        version = "0.1.0"
        publish = false

        [dependencies]
        lewton = { version = "=0.10.2", default-features = false }
        ogg = "=0.8.0"

        [target.'cfg(target_arch = "wasm32")'.dependencies]
        web-sys = { version = "=0.3.107", features = [
            "AudioContext", # the context
            "GainNode",
        ] }
        js-sys = "=0.3.107"

        [dev-dependencies]
        renamed = { package = "lewton", version = "=0.10.2", features = ["ogg"] }

        [lints.cargo]
        unused_dependencies = "allow"
        """;

    [Fact]
    public void Parse_reads_the_package_table_with_comments_left_out()
    {
        //Act
        var manifest = CargoManifest.Parse(Manifest);

        //Assert
        manifest.Name.Should().Be("codebrix-gameengine");
        manifest.Version.Should().Be("0.1.0");
        manifest.Package["publish"].Should().Be("false");
        manifest.FormatProblems.Should().BeEmpty();
    }

    [Fact]
    public void Parse_reads_every_dependency_table_and_a_feature_list_over_several_lines()
    {
        //Act
        var dependencies = CargoManifest.Parse(Manifest).Dependencies;

        //Assert
        dependencies.Select(d => d.Name + " " + d.Requirement).Should().Equal("lewton =0.10.2", "ogg =0.8.0", "web-sys =0.3.107", "js-sys =0.3.107", "lewton =0.10.2");
        dependencies[2].Section.Should().Be("target.'cfg(target_arch = \"wasm32\")'.dependencies");
        dependencies[4].Section.Should().Be("dev-dependencies");
        dependencies.Should().OnlyContain(d => !d.IsPathGitOrWorkspace);
    }

    [Fact]
    public void Parse_marks_path_git_and_workspace_dependencies()
    {
        //Act
        var dependencies = CargoManifest.Parse("[dependencies]\na = { path = \"../a\" }\nb = { git = \"https://example.org/b\" }\nc = { workspace = true }\n").Dependencies;

        //Assert
        dependencies.Should().HaveCount(3);
        dependencies.Should().OnlyContain(d => d.IsPathGitOrWorkspace);
    }

    [Fact]
    public void Parse_reports_a_dependency_table_of_its_own_and_an_unreadable_line()
    {
        //Act
        var manifest = CargoManifest.Parse("[dependencies]\nogg = 8\n\n[target.'cfg(unix)'.dependencies.lewton]\nversion = \"=0.10.2\"\n");

        //Assert
        manifest.FormatProblems.Should().HaveCount(2);
        manifest.FormatProblems[0].Should().Contain("`ogg = 8`");
        manifest.FormatProblems[1].Should().Contain("[target.'cfg(unix)'.dependencies.lewton]").And.Contain("one line");
    }
}
