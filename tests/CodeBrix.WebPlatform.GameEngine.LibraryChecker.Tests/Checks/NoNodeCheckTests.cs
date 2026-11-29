using System.IO;
using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class NoNodeCheckTests
{
    [Fact]
    public void Scan_passes_for_a_tree_of_rust_and_dotnet_sources()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("src/Lib/Rust/audio-crates/src/lib.rs", "");
        folder.Write("src/Lib/Rust/audio-crates/Cargo.toml", "[package]");
        folder.Write("src/Lib/Crates.cs", "class Crates {}");

        //Act
        var result = NoNodeCheck.Scan(folder.Path, null);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().Be("3 files scanned");
    }

    [Theory]
    [InlineData("frontend/package.json")]
    [InlineData("package-lock.json")]
    [InlineData("frontend/yarn.lock")]
    [InlineData("pnpm-lock.yaml")]
    [InlineData("frontend/tailwind.config.js")]
    [InlineData("frontend/src/helper.js")]
    [InlineData("frontend/src/app.ts")]
    [InlineData("src/Lib/Scripts/site.mjs")]
    [InlineData(".npmrc")]
    public void Scan_fails_for_node_tooling_files_and_script_sources(string relativePath)
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write(relativePath, "x");

        //Act
        var result = NoNodeCheck.Scan(folder.Path, null);

        //Assert
        result.Passed.Should().BeFalse();
        result.Problems.Single().Should().StartWith(relativePath);
    }

    [Fact]
    public void Scan_fails_for_a_node_modules_folder_without_walking_into_it()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("frontend/node_modules/left-pad/index.js", "x");

        //Act
        var result = NoNodeCheck.Scan(folder.Path, null);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().Be("frontend/node_modules/ is a Node.js folder");
    }

    [Fact]
    public void Scan_leaves_out_upstream_snapshots_and_build_output()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("vendor/some-crate/package.json", "{}");
        folder.Write("crates/target/wasm32-unknown-unknown/debug/app.js", "x");
        folder.Write("src/Lib/bin/Debug/thing.js", "x");
        folder.Write("src/Lib/obj/thing.js", "x");
        var skipped = new[] { Path.Combine(folder.Path, "vendor") };

        //Act
        var result = NoNodeCheck.Scan(folder.Path, skipped);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }

    [Fact]
    public void Run_checks_the_repository_but_not_the_samples_or_the_vendored_crates()
    {
        //Arrange
        using var folder = new TempFolder();
        var layout = new RepositoryLayout(folder.Path);
        folder.Write("samples/GameEngineDemo/frontend/package.json", "{}");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/vendor/a-crate-1.0.0/package.json", "{}");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/vendor/web-sys-0.3.0/src/snippet.js", "x");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/helper.js", "x");

        //Act
        var result = NoNodeCheck.Run(layout);

        //Assert
        result.Problems.Should().ContainSingle().Which.Should().StartWith("src/CodeBrix.WebPlatform.GameEngine/helper.js");
    }
}
