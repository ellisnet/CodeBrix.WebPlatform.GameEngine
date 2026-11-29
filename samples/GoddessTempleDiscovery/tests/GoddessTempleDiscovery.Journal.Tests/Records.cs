using System;
using System.IO;
using System.Text.Json;
using GoddessTempleDiscovery.Journal.Contracts;

namespace GoddessTempleDiscovery.Journal.Tests;

/// <summary>
/// The two real records of the fixtures, read as the backend reads a request body (camelCase JSON, enums by name),
/// and a small valid record to break in the hostile-input tests.
/// </summary>
internal static class Records
{
    /// <summary>The JSON options of a platform backend's request bodies.</summary>
    public static readonly JsonSerializerOptions Web = new JsonSerializerOptions(JsonSerializerDefaults.Web);

    /// <summary>A whole game (seed 1913, three teams, with the final scores).</summary>
    public static FieldJournalRecord FullGame() => Read("journal-record-full-game-seed-1913.json");

    /// <summary>The first three seasons of a game (seed 2718, three teams, no scores yet).</summary>
    public static FieldJournalRecord ThreeSeasons() => Read("journal-record-three-seasons-seed-2718.json");

    /// <summary>Reads JSON as the backend does.</summary>
    /// <param name="json">The JSON text.</param>
    /// <returns>The record.</returns>
    public static FieldJournalRecord Parse(string json) => JsonSerializer.Deserialize<FieldJournalRecord>(json, Web);

    /// <summary>A valid record of one Season page, one Discovery page and one Tablet page, two teams, no scores.</summary>
    public static FieldJournalRecord Small() => new FieldJournalRecord
    {
        Pages =
        [
            new FieldJournalPage
            {
                Entry = Entry(FieldJournalEntryKind.Season, "The First Campaign", "season-1912"),
                Headline = new FieldJournalHeadline { Headline = "THE DIG BEGINS AT WARKA", SubHead = "Jordan opens the first trench.", Byline = "From our correspondent at the dig" },
                Season = new FieldJournalSeason
                {
                    Index = 0, Year = "1912/13", Title = "The First Campaign", Director = "Julius Jordan", Story = "A story.",
                    LongStory = "A longer story.", Effect = FieldJournalSeasonEffect.None, EffectText = "No effect.", ArtKey = "title-ziggurat-at-dawn", Sources = "Jordan 1932",
                },
            },
            new FieldJournalPage
            {
                Entry = Entry(FieldJournalEntryKind.Discovery, "The Warka Vase (Uruk-Vase)", "object-warka-vase", "The Reed Marsh Expedition"),
                Headline = new FieldJournalHeadline { Headline = "A VASE OF ALABASTER", SubHead = "The procession to Holy Inanna.", Byline = "From a member of the expedition" },
                Discovery = new FieldJournalDiscovery
                {
                    Id = "warka-vase", Title = "The Warka Vase (Uruk-Vase)", Level = "Late Uruk", ApproximateDate = "c. 3000 BCE", IsStarred = true,
                    DigNumber = 9, Points = 7, Cuneiform = "\U00012239", CuneiformReading = "inanna", CardText = "The vase.", LongText = "Found by Nöldeke's team.",
                    ExcavatedBy = "Ernst Heinrich", SeasonFound = "1933/34", WhereNow = "Iraq Museum, Baghdad", Sources = "Heinrich 1936", ArtKey = "object-warka-vase",
                },
            },
            new FieldJournalPage { Entry = Entry(FieldJournalEntryKind.Tablet, "A Hymn to Her", "symbol-eight-pointed-star") },
        ],
        TeamNames = ["The Reed Marsh Expedition", "The Lapis Road Society"],
        Scores = [],
        Date = "2026-11-28",
        Seed = 7,
    };

    private static FieldJournalEntry Entry(FieldJournalEntryKind kind, string title, string artKey, string team = null) => new FieldJournalEntry
    {
        Kind = kind,
        Title = title,
        Text = "First paragraph.\n\nSecond paragraph.",
        ArtKey = artKey,
        SeasonYear = "1912/13",
        TeamName = team,
        Sources = "Jordan 1932; Heinrich 1936",
    };

    private static FieldJournalRecord Read(string file)
        => Parse(File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "Fixtures", file)));
}
