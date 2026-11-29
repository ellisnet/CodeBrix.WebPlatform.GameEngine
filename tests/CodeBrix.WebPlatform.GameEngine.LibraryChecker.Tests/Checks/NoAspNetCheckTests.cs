using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class NoAspNetCheckTests
{
    [Fact]
    public void Run_passes_for_libraries_without_asp_net_and_does_not_read_the_tests_or_samples()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("src/Lib/Lib.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup><PackageReference Include=\"CodeBrix.WebPlatform.Core.ApacheLicenseForever\" Version=\"[1.0.0.1]\" /></ItemGroup></Project>");
        folder.Write("libs/Tool/Tool.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\" />");
        folder.Write("tests/Backend/Backend.csproj", "<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup><FrameworkReference Include=\"Microsoft.AspNetCore.App\" /></ItemGroup></Project>");
        folder.Write("samples/Demo/backend/Backend.csproj", "<Project Sdk=\"Microsoft.NET.Sdk.Web\" />");

        //Act
        var result = NoAspNetCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().Be("2 MSBuild files read under src/ and libs/");
    }

    [Fact]
    public void CheckFile_fails_for_the_framework_reference()
        => NoAspNetCheck.CheckFile("<Project Sdk=\"Microsoft.NET.Sdk\"><ItemGroup><FrameworkReference Include=\"Microsoft.AspNetCore.App\" /></ItemGroup></Project>", "x.csproj")
            .Single().Should().Contain("<FrameworkReference Include=\"Microsoft.AspNetCore.App\"> references ASP.NET");

    [Theory]
    [InlineData("<Project Sdk=\"Microsoft.NET.Sdk.Web\" />")]
    [InlineData("<Project Sdk=\"Microsoft.NET.Sdk.Web/10.0.0\" />")]
    [InlineData("<Project><Sdk Name=\"Microsoft.NET.Sdk.Web\" /></Project>")]
    [InlineData("<Project><Import Project=\"Sdk.props\" Sdk=\"Microsoft.NET.Sdk.Web\" /></Project>")]
    public void CheckFile_fails_for_the_web_sdk_in_any_form(string text)
        => NoAspNetCheck.CheckFile(text, "x.csproj").Should().ContainSingle().Which.Should().Contain("Web SDK");

    [Theory]
    [InlineData("PackageReference", "Microsoft.AspNetCore.Mvc.Core")]
    [InlineData("PackageReference", "microsoft.aspnetcore.authentication.jwtbearer")]
    [InlineData("PackageVersion", "Microsoft.AspNetCore.OpenApi")]
    public void CheckFile_fails_for_an_asp_net_package(string element, string id)
        => NoAspNetCheck.CheckFile($"<Project><ItemGroup><{element} Include=\"{id}\" Version=\"1.0.0\" /></ItemGroup></Project>", "x.props")
            .Single().Should().Contain("is an ASP.NET package");

    [Fact]
    public void Run_fails_for_asp_net_in_a_props_or_targets_file_under_src()
    {
        //Arrange
        using var folder = new TempFolder();
        folder.Write("src/Lib/Shared.targets", "<Project><ItemGroup><FrameworkReference Include=\"Microsoft.AspNetCore.App\" /></ItemGroup></Project>");

        //Act
        var result = NoAspNetCheck.Run(new RepositoryLayout(folder.Path));

        //Assert
        result.Problems.Single().Should().StartWith("src/Lib/Shared.targets:");
    }

    [Fact]
    public void Run_passes_for_the_repository()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();
        Assert.SkipWhen(layout == null, "The repository is not beside the test assembly.");

        //Act
        var result = NoAspNetCheck.Run(layout);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }
}
