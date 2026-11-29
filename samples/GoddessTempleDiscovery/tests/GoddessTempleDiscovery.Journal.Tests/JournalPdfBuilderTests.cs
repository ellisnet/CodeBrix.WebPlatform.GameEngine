using System;
using System.IO;
using System.Linq;
using System.Text;
using CodeBrix.PdfDocuments.Pdf.IO;
using GoddessTempleDiscovery.Assets;
using GoddessTempleDiscovery.Journal.Contracts;
using GoddessTempleDiscovery.Journal.Pdf;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Journal.Tests;

/// <summary>The Field Journal PDF, built from real records (the desktop game's journal tests, on the web record).</summary>
public class JournalPdfBuilderTests
{
    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Full = new(() => Build(Records.FullGame()));

    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Short = new(() => Build(Records.ThreeSeasons()));

    private static (FieldJournalRecord, JournalPdf) Build(FieldJournalRecord record) => (record, new JournalPdfBuilder().Build(record));

    private static string Words(string text) => string.Join(" ", text.Split((char[])null, StringSplitOptions.RemoveEmptyEntries));

    [Fact]
    public void a_short_game_builds_a_pdf()
    {
        //Arrange
        var bytes = Short.Value.Pdf.Bytes;

        //Assert
        Encoding.ASCII.GetString(bytes, 0, 5).Should().Be("%PDF-");
        Encoding.ASCII.GetString(bytes, bytes.Length - 32, 32).TrimEnd('\r', '\n', ' ').Should().EndWith("%%EOF");
    }

    [Fact]
    public void the_pdf_has_the_expected_pages()
    {
        foreach (var (record, pdf) in new[] { Short.Value, Full.Value })
        {
            //Arrange
            var seasons = record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season);
            var discoveries = record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Discovery);
            var finalEdition = record.Scores.Count > 0 ? 1 : 0;

            //Act
            using var document = PdfReader.Open(new MemoryStream(pdf.Bytes), PdfDocumentOpenMode.Import);

            //Assert - the cover, a page per season and per discovery, the papers, the final edition, the note, the sources
            document.PageCount.Should().Be(pdf.PageCount);
            pdf.PageCount.Should().BeGreaterThanOrEqualTo(1 + seasons + discoveries + finalEdition + 2);
        }

        Short.Value.Record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season).Should().Be(4);
        Full.Value.Record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season).Should().Be(12);
    }

    [Fact]
    public void the_pdf_carries_the_heritage_note_verbatim()
    {
        //Arrange
        var text = Words(string.Join(" ", Short.Value.Pdf.DrawnText));

        //Assert - every word of both paragraphs, in order, as the note's own text has them
        text.Should().Contain(HeritageNote.Title);
        text.Should().Contain(Words(HeritageNote.FirstParagraph));
        text.Should().Contain(Words(HeritageNote.SecondParagraph));
        text.Should().Contain("I wish to acknowledge the deep and ongoing pain felt by the people of Iraq");
        text.Should().Contain("No part of this creative work is intended to celebrate individuals who espoused or were aligned with Nazi ideology");
    }

    [Fact]
    public void every_journal_carries_the_heritage_note_even_one_with_no_page()
    {
        //Arrange
        var record = Records.Small();
        record.Pages.Clear();

        //Act
        var pdf = new JournalPdfBuilder().Build(record);
        var text = Words(string.Join(" ", pdf.DrawnText));

        //Assert - the cover, the note and the sources
        pdf.PageCount.Should().Be(3);
        text.Should().Contain(Words(HeritageNote.FirstParagraph));
        text.Should().Contain(Words(HeritageNote.SecondParagraph));
    }

    [Fact]
    public void the_heritage_note_is_the_desktop_games_text()
    {
        //Assert - the two paragraphs, a blank line between them, and the diacritics and dashes of the source
        HeritageNote.Text.Should().Be(HeritageNote.FirstParagraph + "\n\n" + HeritageNote.SecondParagraph);
        HeritageNote.FirstParagraph.Should().StartWith("In exploring the sacred history of ancient Mesopotamia and the important cultural heritage of the area — that, I believe,");
        HeritageNote.SecondParagraph.Should().StartWith("Also, this creative work references German archaeologists and scholars — some with documented Nazi-party ties,");
    }

    [Fact]
    public void the_pdf_names_every_entry_of_the_journal()
    {
        foreach (var (record, pdf) in new[] { Short.Value, Full.Value })
        {
            //Arrange
            var drawn = pdf.DrawnText;

            //Assert
            record.Pages.Should().NotBeEmpty();
            foreach (var page in record.Pages)
            {
                drawn.Any(line => line.Contains(page.Entry.Title, StringComparison.Ordinal)).Should().BeTrue(page.Entry.Title);
            }
        }
    }

    [Fact]
    public void a_discoverys_byline_names_the_team_that_found_it()
    {
        //Arrange
        var (record, pdf) = Full.Value;
        var found = record.Pages.Where(p => p.Entry.Kind == FieldJournalEntryKind.Discovery && p.Headline != null && p.Entry.TeamName != null).ToList();

        //Assert
        found.Should().NotBeEmpty();
        foreach (var page in found)
        {
            pdf.DrawnText.Should().Contain(page.Headline.Byline + " · with " + page.Entry.TeamName);
        }
    }

    [Fact]
    public void the_headlines_print_as_the_record_chose_them()
    {
        //Arrange
        var (record, pdf) = Full.Value;
        var text = Words(string.Join(" ", pdf.DrawnText));

        //Assert
        foreach (var page in record.Pages.Where(p => p.Headline != null))
        {
            text.Should().Contain(Words(page.Headline.Headline), page.Entry.Title);
        }
    }

    [Fact]
    public void the_final_edition_lists_every_team_with_its_total()
    {
        //Arrange
        var (record, pdf) = Full.Value;

        //Assert
        pdf.DrawnText.Should().Contain("RANK");
        foreach (var score in record.Scores)
        {
            pdf.DrawnText.Should().Contain(score.TeamName);
        }
    }

    [Fact]
    public void the_diacritics_of_the_record_are_drawn_as_they_are()
    {
        //Arrange
        var (record, pdf) = Full.Value;
        var text = string.Join(" ", pdf.DrawnText);

        //Assert - Nöldeke is named in the real content; the record carries him and the journal prints him so
        record.Pages.Any(p => p.Entry.Text.Contains("Nöldeke", StringComparison.Ordinal) || (p.Discovery?.ExcavatedBy ?? string.Empty).Contains("Nöldeke", StringComparison.Ordinal)).Should().BeTrue();
        text.Should().Contain("Nöldeke");
    }

    [Fact]
    public void the_pdf_embeds_merriweather()
        => Encoding.Latin1.GetString(Short.Value.Pdf.Bytes).Should().Contain("Merriweather");

    [Fact]
    public void the_cuneiform_signs_are_printed_with_their_reading_and_the_pdf_embeds_a_subset_of_the_cuneiform_font()
    {
        //Arrange
        var record = Records.Small();

        //Act
        var pdf = new JournalPdfBuilder().Build(record);

        //Assert - the sample carries Noto Sans Cuneiform
        JournalFonts.HasCuneiform.Should().BeTrue();
        pdf.DrawnText.Should().Contain("\U00012239");
        pdf.DrawnText.Should().Contain("inanna");
        pdf.DrawnText.Should().Contain("Fonts: Merriweather and Noto Sans Cuneiform, SIL Open Font License 1.1.");
        var bytes = Encoding.Latin1.GetString(pdf.Bytes);
        bytes.Should().MatchRegex(@"/BaseFont /[A-Z]{6}\+Noto#20Sans#20Cuneiform", "a subset of the face is embedded (subset tag + its name)");
        pdf.Bytes.Length.Should().BeLessThan(FontAssets.ReadBytes(FontAssets.NotoSansCuneiform).Length, "only a subset of the face is embedded");
    }

    [Fact]
    public void the_full_game_journal_prints_cuneiform_signs()
        => Full.Value.Pdf.DrawnText.Should().Contain(line => line.Any(c => char.IsSurrogate(c)) && line.EnumerateRunes().Any(r => r.Value >= 0x12000 && r.Value <= 0x1254F));

    [Fact]
    public void the_file_name_is_the_desktop_games_with_the_records_date()
    {
        //Assert
        Full.Value.Pdf.FileName.Should().Be("Goddess Temple Discovery - Field Journal 2026-11-28.pdf");
        JournalPdfBuilder.SuggestedFileName(new DateTime(2026, 10, 8)).Should().Be("Goddess Temple Discovery - Field Journal 2026-10-08.pdf");
    }

    [Fact]
    public void the_cover_prints_the_date_and_every_team()
    {
        //Arrange
        var (record, pdf) = Short.Value;

        //Assert
        pdf.DrawnText.Should().Contain("28 November 2026");
        foreach (var team in record.TeamNames)
        {
            pdf.DrawnText.Should().Contain(team);
        }
    }

    [Fact]
    public void a_record_that_does_not_pass_the_checks_is_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Date = "28/11/2026";
        Action act = () => new JournalPdfBuilder().Build(record);

        //Assert
        act.Should().Throw<ArgumentException>().WithMessage("*date*");
    }

    [Fact]
    public void hostile_but_valid_text_still_builds()
    {
        //Arrange - a word longer than any column, text in other scripts and emoji, an unknown art key, a headline
        //  far too long for two lines, a card page without its card
        var record = Records.Small();
        record.Pages[0].Entry.Text = new string('W', 9000);
        record.Pages[1].Entry.Text = "Ἀθῆναι · القاهرة · 東京 · 😀 \U0001F3FA";
        record.Pages[1].Entry.ArtKey = "no-such-picture";
        record.Pages[1].Headline.Headline = string.Concat(Enumerable.Repeat("WORD ", 59));
        record.Pages.Add(new FieldJournalPage { Entry = new FieldJournalEntry { Kind = FieldJournalEntryKind.Discovery, Title = "A Find", Text = string.Empty, ArtKey = string.Empty, SeasonYear = string.Empty, Sources = string.Empty } });

        //Act
        var pdf = new JournalPdfBuilder().Build(record);

        //Assert
        Encoding.ASCII.GetString(pdf.Bytes, 0, 5).Should().Be("%PDF-");
        pdf.DrawnText.Should().Contain("A FIND FOUND AT WARKA");
    }

    [Fact]
    public void writes_the_journal_when_asked()
    {
        //Only with GODDESSTEMPLE_DUMP_JOURNAL=<file>: a look at the pages by eye
        var path = Environment.GetEnvironmentVariable("GODDESSTEMPLE_DUMP_JOURNAL");
        if (!string.IsNullOrWhiteSpace(path))
        {
            File.WriteAllBytes(path, Full.Value.Pdf.Bytes);
        }
    }
}
