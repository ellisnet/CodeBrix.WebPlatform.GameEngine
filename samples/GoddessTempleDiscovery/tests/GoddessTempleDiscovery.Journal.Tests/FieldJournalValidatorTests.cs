using System;
using System.Linq;
using System.Text.Json;
using GoddessTempleDiscovery.Journal.Contracts;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Journal.Tests;

/// <summary>The checks a record from a browser passes before a PDF is built from it: real records pass, hostile ones do not.</summary>
public class FieldJournalValidatorTests
{
    private static string[] Fields(FieldJournalRecord record) => FieldJournalValidator.Validate(record).Keys.ToArray();

    [Fact]
    public void the_records_of_real_games_pass()
    {
        //Assert
        FieldJournalValidator.Validate(Records.FullGame()).Should().BeEmpty();
        FieldJournalValidator.Validate(Records.ThreeSeasons()).Should().BeEmpty();
        FieldJournalValidator.Validate(Records.Small()).Should().BeEmpty();
    }

    [Fact]
    public void the_wire_form_names_its_fields_in_camel_case_and_its_kinds_by_name()
    {
        //Act
        var json = JsonSerializer.Serialize(Records.Small(), Records.Web);

        //Assert
        json.Should().Contain("\"teamNames\":");
        json.Should().Contain("\"kind\":\"Season\"");
        json.Should().Contain("\"effect\":\"None\"");
        json.Should().Contain("\"subHead\":");
        Records.Parse(json).Pages[1].Discovery.Cuneiform.Should().Be("\U00012239");
    }

    [Fact]
    public void a_missing_record_and_missing_lists_are_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Pages = null;
        record.TeamNames = null;
        record.Scores = null;

        //Assert
        Fields(null).Should().Equal("body");
        Fields(record).Should().BeEquivalentTo("pages", "teamNames", "scores");
    }

    [Fact]
    public void too_many_pages_are_refused()
    {
        //Arrange
        var record = Records.Small();
        var tablet = record.Pages[2];
        record.Pages = Enumerable.Repeat(tablet, FieldJournalLimits.MaximumPages + 1).ToList();

        //Assert
        Fields(record).Should().Equal("pages");
    }

    [Theory]
    [InlineData(1)]
    [InlineData(5)]
    public void a_table_of_other_than_two_to_four_teams_is_refused(int teams)
    {
        //Arrange
        var record = Records.Small();
        record.TeamNames = Enumerable.Range(1, teams).Select(i => "Team " + i).ToList();

        //Assert
        Fields(record).Should().Equal("teamNames");
    }

    [Theory]
    [InlineData(null)]
    [InlineData("")]
    [InlineData("28/11/2026")]
    [InlineData("2026-13-01")]
    [InlineData("2026-02-30")]
    [InlineData("1899-12-31")]
    [InlineData("2026-11-28T00:00")]
    [InlineData(" 2026-11-28")]
    public void a_date_that_is_not_a_real_yyyy_mm_dd_date_is_refused(string date)
    {
        //Arrange
        var record = Records.Small();
        record.Date = date;

        //Assert
        Fields(record).Should().Equal("date");
    }

    [Fact]
    public void text_over_its_length_is_refused_with_the_path_of_the_field()
    {
        //Arrange
        var record = Records.Small();
        record.Pages[1].Entry.Title = new string('x', FieldJournalLimits.MaximumLine + 1);
        record.Pages[1].Discovery.LongText = new string('x', FieldJournalLimits.MaximumLongText + 1);
        record.TeamNames[0] = new string('x', FieldJournalLimits.MaximumTeamName + 1);

        //Assert
        Fields(record).Should().BeEquivalentTo("pages[1].entry.title", "pages[1].discovery.longText", "teamNames[0]");
    }

    [Theory]
    [InlineData("A\u0000B")]
    [InlineData("A\u0001B")]
    [InlineData("A\rB")]
    [InlineData("A\tB")]
    [InlineData("A\u001bB")]
    [InlineData("A\u2028B")]
    public void control_characters_are_refused(string text)
    {
        //Arrange
        var record = Records.Small();
        record.Pages[0].Entry.Text = text;

        //Assert
        Fields(record).Should().Equal("pages[0].entry.text");
    }

    [Fact]
    public void broken_surrogates_are_refused_and_whole_pairs_allowed()
    {
        //Arrange - made here, not as theory data: a lone surrogate does not survive the trip through the test runner
        var lone = Records.Small();
        lone.Pages[0].Entry.Text = "A" + '\uD800' + "B";
        lone.Pages[1].Entry.Text = "A" + '\uDC00';
        var paired = Records.Small();
        paired.Pages[0].Entry.Text = "A" + '\uD83D' + '\uDE00' + "B";

        //Assert
        Fields(lone).Should().BeEquivalentTo("pages[0].entry.text", "pages[1].entry.text");
        Fields(paired).Should().BeEmpty();
    }

    [Fact]
    public void a_line_break_is_allowed_in_a_text_but_not_in_a_title()
    {
        //Arrange
        var record = Records.Small();
        record.Pages[0].Entry.Text = "One.\n\nTwo.";
        record.Pages[0].Entry.Title = "One\nTwo";

        //Assert
        Fields(record).Should().Equal("pages[0].entry.title");
    }

    [Theory]
    [InlineData("../secret")]
    [InlineData("Deity-Inanna")]
    [InlineData("deity inanna")]
    [InlineData("art/deities/deity-inanna.svg")]
    public void an_art_key_that_is_not_of_the_key_form_is_refused(string key)
    {
        //Arrange
        var record = Records.Small();
        record.Pages[2].Entry.ArtKey = key;

        //Assert
        Fields(record).Should().Equal("pages[2].entry.artKey");
    }

    [Fact]
    public void enum_values_the_contract_does_not_name_are_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Pages[2].Entry.Kind = (FieldJournalEntryKind)99;
        record.Pages[0].Season.Effect = (FieldJournalSeasonEffect)(-1);

        //Assert
        Fields(record).Should().BeEquivalentTo("pages[2].entry.kind", "pages[0].season.effect");
    }

    [Fact]
    public void an_unknown_kind_name_on_the_wire_is_not_read_at_all()
    {
        //Arrange
        var json = JsonSerializer.Serialize(Records.Small(), Records.Web).Replace("\"kind\":\"Tablet\"", "\"kind\":\"Treasure\"");
        Action act = () => Records.Parse(json);

        //Assert
        act.Should().Throw<JsonException>();
    }

    [Fact]
    public void a_card_on_a_page_of_another_kind_is_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Pages[2].Discovery = record.Pages[1].Discovery;
        record.Pages[2].Headline = record.Pages[1].Headline;
        record.Pages[1].Season = record.Pages[0].Season;

        //Assert
        Fields(record).Should().BeEquivalentTo("pages[2].discovery", "pages[2].headline", "pages[1].season");
    }

    [Fact]
    public void missing_pages_entries_and_required_texts_are_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Pages[0].Entry.Sources = null;
        record.Pages[1].Discovery.WhereNow = null;
        record.Pages[2].Entry = null;
        record.Pages.Add(null);

        //Assert
        Fields(record).Should().BeEquivalentTo("pages[0].entry.sources", "pages[1].discovery.whereNow", "pages[2].entry", "pages[3]");
    }

    [Fact]
    public void scores_are_one_per_team_or_none()
    {
        //Arrange
        var record = Records.Small();
        record.Scores = [new FieldJournalScore { TeamName = "The Reed Marsh Expedition", Rank = 1 }];

        //Assert
        Fields(record).Should().Equal("scores");
    }

    [Fact]
    public void score_figures_out_of_range_are_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Scores =
        [
            new FieldJournalScore { TeamName = "The Reed Marsh Expedition", TeamIndex = 0, Rank = 0, Total = int.MaxValue },
            new FieldJournalScore { TeamName = "The Lapis Road Society", TeamIndex = 7, Rank = 2, Published = int.MinValue },
        ];

        //Assert
        Fields(record).Should().BeEquivalentTo("scores[0].rank", "scores[0].total", "scores[1].teamIndex", "scores[1].published");
    }

    [Fact]
    public void more_text_in_all_than_a_journal_holds_is_refused()
    {
        //Arrange - every text within its own limit, the whole over the total
        var record = Records.Small();
        var tablet = record.Pages[2];
        tablet.Entry.Text = new string('x', FieldJournalLimits.MaximumLongText);
        record.Pages = Enumerable.Repeat(tablet, (FieldJournalLimits.MaximumTotalCharacters / FieldJournalLimits.MaximumLongText) + 1).ToList();

        //Assert
        Fields(record).Should().Equal("pages");
    }

    [Fact]
    public void the_problems_reported_stop_at_the_maximum()
    {
        //Arrange
        var record = Records.Small();
        var tablet = record.Pages[2];
        tablet.Entry.Title = "\u0001";
        record.Pages = Enumerable.Repeat(tablet, 200).ToList();

        //Act
        var problems = FieldJournalValidator.Validate(record);

        //Assert
        problems.Values.Sum(v => v.Length).Should().Be(FieldJournalValidator.MaximumProblems);
    }
}
