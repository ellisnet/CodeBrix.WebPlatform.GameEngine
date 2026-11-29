using System;
using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class FamilyCheckTests
{
    private const string Library = "src/CodeBrix.WebPlatform.GameEngine/CodeBrix.WebPlatform.GameEngine.csproj";

    private const string Tests = "tests/CodeBrix.WebPlatform.GameEngine.Tests/CodeBrix.WebPlatform.GameEngine.Tests.csproj";

    private static string Project(string references) => $"<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup>{references}</ItemGroup></Project>";

    private const string CardsAndDice = "src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/CodeBrix.WebPlatform.GameEngine.CardsAndDice.csproj";

    private const string Assets = "src/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.csproj";

    private static TempFolder Repository()
    {
        var folder = new TempFolder();
        folder.Write(Library, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Graphics.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.Audio.ApacheLicenseForever\" Version=\"[1.0.0.3]\" />"));
        folder.Write(CardsAndDice, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<ProjectReference Include=\"..\\CodeBrix.WebPlatform.GameEngine\\CodeBrix.WebPlatform.GameEngine.csproj\" />"
            + "<ProjectReference Include=\"..\\CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets\\CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.csproj\" PrivateAssets=\"all\" />"));
        folder.Write(Assets, Project("<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"));
        folder.Write(Tests, Project(
            "<ProjectReference Include=\"..\\..\\src\\CodeBrix.WebPlatform.GameEngine\\CodeBrix.WebPlatform.GameEngine.csproj\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever\" Version=\"1.0.0.1\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"1.0.0.2\" />"
            + "<PackageReference Include=\"SilverAssertions.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/codebrix-gameengine/Cargo.toml", "[package]\nname = \"codebrix-gameengine\"\n\n[dependencies]\ncodebrix-webplatform-types = \"=1.1.0\"\ncodebrix-webgpu-graphics = \"=0.1.0\"\ncodebrix-audio = \"=0.1.0\"\nweb-sys = \"=0.3.107\"\n");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/gameengine-crates/Cargo.toml", "[package]\nname = \"codebrix-webplatform-gameengine-crates\"\n\n[dependencies]\nweb-sys = \"=0.3.107\"\n");
        folder.WriteCrate("src/CodeBrix.WebPlatform.GameEngine/Rust/vendor", "web-sys", "0.3.107");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/Rust/codebrix-gameengine-cardsanddice/Cargo.toml", "[package]\nname = \"codebrix-gameengine-cardsanddice\"\n\n[dependencies]\ncodebrix-gameengine = \"=0.1.0\"\ncodebrix-webgpu-animation = \"=0.1.0\"\n");
        return folder;
    }

    [Fact]
    public void Run_passes_for_projects_and_crates_that_name_only_what_their_package_depends_on()
    {
        //Arrange
        using var folder = Repository();

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().StartWith("4 project files");
    }

    [Fact]
    public void Run_fails_for_a_package_of_a_family_member_the_packages_do_not_depend_on_in_any_project()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("libs/Tool/CodeBrix.WebPlatform.GameEngine.Tool.csproj", Project("<PackageReference Include=\"CodeBrix.WebPlatform.Other.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().Contain("references the package CodeBrix.WebPlatform.Other.ApacheLicenseForever, a member of the CodeBrix.WebPlatform family this repository's packages do not depend on");
    }

    [Fact]
    public void Run_fails_for_an_engine_library_that_references_the_animation_package_or_frontendbuilder()
    {
        //Arrange
        using var folder = Repository();
        folder.Write(Library, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.WebGpu.Animation.ApacheLicenseForever\" Version=\"[1.0.0.2]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().OnlyContain(p => p.Contains("this project references, of the CodeBrix.WebPlatform packages, only CodeBrix.WebPlatform.Core, CodeBrix.WebPlatform.WebGpu, CodeBrix.WebPlatform.WebGpu.Graphics, CodeBrix.WebPlatform.Audio", StringComparison.Ordinal));
    }

    [Fact]
    public void Run_fails_for_an_assets_assembly_that_references_more_than_core()
    {
        //Arrange
        using var folder = Repository();
        folder.Write(Assets, Project(
            "<PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<PackageReference Include=\"CodeBrix.WebPlatform.Backend.ApacheLicenseForever\" Version=\"[1.0.0.1]\" />"
            + "<ProjectReference Include=\"..\\CodeBrix.WebPlatform.GameEngine\\CodeBrix.WebPlatform.GameEngine.csproj\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().Contain(p => p.Contains("references CodeBrix.WebPlatform.Backend.ApacheLicenseForever; this project references, of the CodeBrix.WebPlatform packages, only CodeBrix.WebPlatform.Core", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("references the project CodeBrix.WebPlatform.GameEngine; this project references, of this repository's projects, only none", StringComparison.Ordinal));
    }

    [Fact]
    public void Run_fails_for_a_project_reference_outside_the_repository()
    {
        //Arrange
        using var folder = Repository();
        folder.Write(Tests, Project("<ProjectReference Include=\"..\\..\\..\\Elsewhere\\src\\Other\\Other.csproj\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().Contain("outside this repository's own projects");
    }

    [Fact]
    public void Run_fails_for_a_family_crate_a_crate_may_not_name_or_any_in_the_set_or_the_vendor_folder()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/codebrix-gameengine/Cargo.toml", "[package]\nname = \"codebrix-gameengine\"\n\n[dependencies]\ncodebrix-webplatform = \"=1.0.0\"\ncodebrix-webgpu-animation = \"=1.0.0\"\n");
        folder.Write("src/CodeBrix.WebPlatform.GameEngine/Rust/gameengine-crates/Cargo.toml", "[dependencies]\ncodebrix-webplatform-types = \"=1.1.0\"\n");
        folder.WriteCrate("src/CodeBrix.WebPlatform.GameEngine/Rust/vendor", "codebrix-other", "1.0.0");

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Should().HaveCount(4);
        result.Problems.Should().Contain(p => p.Contains("] codebrix-webplatform - of the CodeBrix.WebPlatform family's crates this crate names only", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("] codebrix-webgpu-animation - of the", StringComparison.Ordinal), "the engine does not depend on the Animation package");
        result.Problems.Should().Contain(p => p.Contains("a crate set names no crate of the CodeBrix.WebPlatform family", StringComparison.Ordinal));
        result.Problems.Should().Contain(p => p.Contains("codebrix-other-1.0.0: a crate of the CodeBrix.WebPlatform family is vendored", StringComparison.Ordinal));
    }

    [Fact]
    public void Run_does_not_read_the_samples()
    {
        //Arrange
        using var folder = Repository();
        folder.Write("samples/Demo/Demo.csproj", Project("<PackageReference Include=\"CodeBrix.WebPlatform.Other.ApacheLicenseForever\" Version=\"1.0.0.1\" />"));

        //Act
        var result = FamilyCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }
}
