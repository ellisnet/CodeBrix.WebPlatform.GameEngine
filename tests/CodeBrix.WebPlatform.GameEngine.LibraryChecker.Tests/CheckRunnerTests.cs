using System;
using System.Linq;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests;

/// <summary>
/// Runs every LibraryChecker check against the real repository this test project lives in: the
/// vendored crates of both packages and their masters, the comparison with the platform's crates,
/// the family pins, the first-party crates, the dependency rules, the no-ASP.NET rule, the web-sys
/// report, the license gate, the notices, the documents, the no-Node rule and the no-workflow rule.
/// These tests need cargo (they run it offline against the vendor folder).
/// </summary>
public class CheckRunnerTests
{
    private static RepositoryLayout Layout()
    {
        var layout = RepositoryUnderTest.Find();
        layout.Should().NotBeNull("the test project sits under the repository's tests folder");
        return layout;
    }

    [Theory]
    [InlineData("no-node")]
    [InlineData("no-aspnet")]
    [InlineData("vendor")]
    [InlineData("platform")]
    [InlineData("first-party")]
    [InlineData("family")]
    [InlineData("web-sys")]
    [InlineData("licenses")]
    [InlineData("notices")]
    [InlineData("documents")]
    public async Task the_repository_passes(string group)
    {
        //Act
        var results = await CheckRunner.RunAsync(Layout(), group, cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        results.Should().NotBeEmpty();
        results.Where(r => !r.Passed).Select(r => r.ToText()).Should().BeEmpty();
    }

    [Fact]
    public void Groups_are_the_check_groups_in_run_order()
        => CheckRunner.Groups.Should().Equal("no-node", "no-aspnet", "vendor", "platform", "first-party", "family", "web-sys", "licenses", "notices", "documents");

    [Fact]
    public async Task the_first_party_group_checks_both_first_party_crates()
    {
        //Act
        var results = await CheckRunner.RunAsync(Layout(), "first-party", cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        results.Should().HaveCount(2);
        results[0].Name.Should().Contain("codebrix-gameengine is ours");
        results[1].Name.Should().Contain("codebrix-gameengine-cardsanddice is ours");
    }

    [Fact]
    public async Task the_platform_group_checks_the_strict_rule_and_the_binding_crates_of_each_package_the_core_pin_and_the_family_pins()
    {
        //Act
        var results = await CheckRunner.RunAsync(Layout(), "platform", cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        results.Select(r => r.Name).Should().HaveCount(6);
        results[0].Name.Should().StartWith("Platform: every GameEngine crate the platform also carries");
        results[1].Name.Should().StartWith("Platform: the GameEngine package's browser binding crates");
        results[2].Name.Should().StartWith("Platform: every CardsAndDice crate the platform also carries");
        results[3].Name.Should().StartWith("Platform: the CardsAndDice package's browser binding crates");
        results[4].Name.Should().StartWith("Platform: every package project pins Core");
        results[5].Name.Should().StartWith("Platform: the family packages are pinned exactly");
    }

    [Fact]
    public async Task the_vendor_group_checks_both_packages_git_and_workflows()
    {
        //Act
        var results = await CheckRunner.RunAsync(Layout(), "vendor", cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        results.Should().HaveCount(4);
        results[0].Name.Should().Contain("the GameEngine crates");
        results[1].Name.Should().Contain("the CardsAndDice crates");
    }

    [Fact]
    public async Task the_notices_and_documents_groups_check_the_header_and_the_root_notices()
    {
        //Act
        var notices = await CheckRunner.RunAsync(Layout(), "notices", cancellationToken: TestContext.Current.CancellationToken);
        var documents = await CheckRunner.RunAsync(Layout(), "documents", cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        var layout = Layout();
        notices.Select(r => r.Name).Should().Equal(
            NoticesCheck.NameFor(layout.GameEngine), PackageNoticesCheck.NameFor(layout.GameEngine),
            NoticesCheck.NameFor(layout.CardsAndDice), PackageNoticesCheck.NameFor(layout.CardsAndDice));
        documents.Select(r => r.Name).Should().Equal(DocumentsCheck.IndexName, DocumentsCheck.RootNoticesName);
    }

    [Fact]
    public async Task RunAsync_rejects_an_unknown_check()
    {
        //Arrange
        Func<Task> act = () => CheckRunner.RunAsync(Layout(), "patches", cancellationToken: TestContext.Current.CancellationToken);

        //Assert
        await act.Should().ThrowAsync<ArgumentException>();
    }
}
