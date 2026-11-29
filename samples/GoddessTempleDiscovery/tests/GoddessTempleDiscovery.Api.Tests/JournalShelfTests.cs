using System;
using System.Collections.Generic;
using System.Linq;
using GoddessTempleDiscovery.Api.Journal;
using GoddessTempleDiscovery.Journal.Contracts;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Api.Tests;

/// <summary>The backend's shelf of built Field Journals: what it keeps, for how long, and how many.</summary>
public class JournalShelfTests
{
    private DateTimeOffset _now = new DateTimeOffset(2026, 11, 28, 12, 0, 0, TimeSpan.Zero);

    private JournalShelf Shelf() => new JournalShelf(() => _now);

    private static FieldJournalRecord Record() => new FieldJournalRecord
    {
        Pages =
        [
            new FieldJournalPage
            {
                Entry = new FieldJournalEntry
                {
                    Kind = FieldJournalEntryKind.Tablet, Title = "A Hymn to Her", Text = "A paragraph.", ArtKey = "symbol-eight-pointed-star",
                    SeasonYear = "1912/13", Sources = string.Empty,
                },
            },
        ],
        TeamNames = ["The Reed Marsh Expedition", "The Lapis Road Society"],
        Scores = [],
        Date = "2026-11-28",
    };

    [Fact]
    public void Build_keeps_the_pdf_under_a_new_id_with_the_journals_file_name()
    {
        //Arrange
        var shelf = Shelf();

        //Act
        var (id, pdf) = shelf.Build(Record(), TestContext.Current.CancellationToken);

        //Assert
        id.Should().MatchRegex("^[0-9a-f]{32}$");
        shelf.Find(id).Should().BeSameAs(pdf);
        pdf.FileName.Should().Be("Goddess Temple Discovery - Field Journal 2026-11-28.pdf");
        System.Text.Encoding.ASCII.GetString(pdf.Bytes, 0, 5).Should().Be("%PDF-");
    }

    [Fact]
    public void Find_gives_nothing_for_an_unknown_id_or_after_the_journal_is_given_up()
    {
        //Arrange
        var shelf = Shelf();
        var (id, _) = shelf.Build(Record(), TestContext.Current.CancellationToken);

        //Act
        _now += JournalShelf.KeptFor;

        //Assert
        shelf.Find(id).Should().BeNull();
        shelf.Find("no-such-id").Should().BeNull();
        shelf.Find(null).Should().BeNull();
    }

    [Fact]
    public void Build_gives_up_the_oldest_journal_when_the_shelf_is_full()
    {
        //Arrange
        var shelf = Shelf();
        var ids = new List<string>();

        //Act
        for (var i = 0; i <= JournalShelf.MaximumKept; i++)
        {
            ids.Add(shelf.Build(Record(), TestContext.Current.CancellationToken).Id);
            _now += TimeSpan.FromSeconds(1);
        }

        //Assert
        shelf.Find(ids[0]).Should().BeNull();
        ids.Skip(1).Should().OnlyContain(id => shelf.Find(id) != null);
    }
}
