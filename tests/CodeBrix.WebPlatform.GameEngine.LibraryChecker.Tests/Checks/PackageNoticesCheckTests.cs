using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class PackageNoticesCheckTests
{
    private const string Header = "The crate codebrix-gameengine is this repository's own code (Apache-2.0). js-sys and web-sys bind the browser.";

    private const string Project = """
        <Project>
          <ItemGroup>
            <None Include="Rust\notices\THIRD-PARTY-NOTICES-GameEngineCrates.txt" Pack="true" PackagePath="tools\gameengine-crates" />
          </ItemGroup>
        </Project>
        """;

    private static readonly string[] Chosen = { "js-sys", "web-sys" };

    private static readonly CratePackage Package = new RepositoryLayout(System.IO.Path.GetTempPath()).GameEngine;

    private static CheckResult Check(string header, string notices, string project)
        => PackageNoticesCheck.Check(Package, header, "header", notices, "notices", project, "project", "Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt", Chosen);

    [Fact]
    public void Check_passes_for_a_complete_header_and_notices_that_are_packed()
    {
        //Act
        var result = Check(Header, Header + "\nPART 1\n", Project);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().Be("the crates chosen by name: js-sys, web-sys");
    }

    [Fact]
    public void Check_fails_for_a_crate_chosen_by_name_that_the_header_does_not_name()
    {
        //Act
        var result = Check(Header.Replace("web-sys bind", "web-sys-x bind"), Header, Project);

        //Assert
        result.Problems.Single().Should().Be("header does not name web-sys, which the crate set chooses by name; the header says what each crate chosen by name is for");
    }

    [Fact]
    public void Check_fails_without_the_own_code_statement()
    {
        //Act
        var result = Check("js-sys web-sys", Header, Project);

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems.Should().Contain(p => p.StartsWith("header does not say \"codebrix-gameengine\""));
        result.Problems.Should().Contain(p => p.StartsWith("header does not say \"Apache-2.0\""));
    }

    [Fact]
    public void Check_fails_for_notices_packed_under_another_package_s_folder()
    {
        //Act
        var result = Check(Header, Header, Project.Replace("tools\\gameengine-crates", "tools\\audio-crates"));

        //Assert
        result.Problems.Single().Should().StartWith("project does not pack").And.Contain("tools\\gameengine-crates");
    }

    [Fact]
    public void Check_fails_for_missing_files_and_notices_that_are_not_packed()
    {
        //Act
        var result = Check(null, null, "<Project />");

        //Assert
        result.Problems.Should().HaveCount(3);
        result.Problems[0].Should().StartWith("header does not exist");
        result.Problems[1].Should().StartWith("notices does not exist").And.Contain("notices --write");
        result.Problems[2].Should().StartWith("project does not pack");
    }
}
