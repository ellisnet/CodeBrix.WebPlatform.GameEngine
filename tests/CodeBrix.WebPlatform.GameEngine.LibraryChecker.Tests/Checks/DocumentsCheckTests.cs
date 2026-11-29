using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class DocumentsCheckTests
{
    private const string Index = """
        README-INDEX
        ------------
          AGENT-README.txt
              The consumer guide.
          src/Lib/Rust/vendoring/lewton-ogg/UPGRADE-README.txt
              Upgrading lewton and ogg.
          README.md
        """;

    [Fact]
    public void Index_passes_when_every_listed_path_exists()
    {
        //Act
        var result = DocumentsCheck.Index(Index, _ => true);

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
        result.Notes.Single().Should().Be("3 paths listed");
    }

    [Fact]
    public void Index_fails_for_a_listed_path_that_does_not_exist()
    {
        //Act
        var result = DocumentsCheck.Index(Index, path => path != "src/Lib/Rust/vendoring/lewton-ogg/UPGRADE-README.txt");

        //Assert
        result.Problems.Single().Should().StartWith("README-INDEX.txt lists src/Lib/Rust/vendoring/lewton-ogg/UPGRADE-README.txt, which does not exist");
    }

    [Fact]
    public void Index_fails_when_there_is_no_index()
        => DocumentsCheck.Index(null, _ => true).Passed.Should().BeFalse();

    [Fact]
    public void RootNotices_passes_when_the_generated_notices_and_every_chosen_crate_are_named()
    {
        //Act
        var result = DocumentsCheck.RootNotices("js-sys and web-sys; see\nsrc/Lib/Rust/notices/\nTHIRD-PARTY-NOTICES-GameEngineCrates.txt and src/Cards/Rust/notices/THIRD-PARTY-NOTICES-Cards.txt", new[] { "src/Lib/Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt", "src/Cards/Rust/notices/THIRD-PARTY-NOTICES-Cards.txt" }, new[] { "js-sys", "web-sys" });

        //Assert
        result.Passed.Should().BeTrue(result.ToText());
    }

    [Fact]
    public void RootNotices_fails_without_a_pointer_or_a_chosen_crate()
    {
        //Act
        var result = DocumentsCheck.RootNotices("web-sys; see src/Lib/Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt", new[] { "src/Lib/Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt", "src/Cards/Rust/notices/THIRD-PARTY-NOTICES-Cards.txt" }, new[] { "web-sys", "js-sys" });

        //Assert
        result.Problems.Should().HaveCount(2);
        result.Problems[0].Should().Contain("does not point at src/Cards/Rust/notices/THIRD-PARTY-NOTICES-Cards.txt");
        result.Problems[1].Should().Contain("does not name js-sys");
    }
}
