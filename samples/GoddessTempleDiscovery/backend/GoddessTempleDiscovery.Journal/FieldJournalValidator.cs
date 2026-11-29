using System;
using System.Collections.Generic;
using System.Globalization;
using GoddessTempleDiscovery.Journal.Contracts;

namespace GoddessTempleDiscovery.Journal;

/// <summary>
/// Checks a Field Journal record that arrived from a browser before anything is built from it: every list and every
/// required text present, the counts and lengths within <see cref="FieldJournalLimits"/>, no control character (but
/// the line break) and no broken surrogate pair in any text, art keys and ids of the key form, each card on the kind
/// of page it belongs to, enum values the contract names, numbers within range, the date a real
/// <c>yyyy-MM-dd</c> date and the scores one per team. The problems come back by field, as the camelCase path of the
/// field in the record (<c>pages[3].entry.title</c>), the form the platform's validation answer uses.
/// </summary>
public static class FieldJournalValidator
{
    /// <summary>The most problems reported for one record; checking stops there.</summary>
    public const int MaximumProblems = 50;

    /// <summary>Checks a record.</summary>
    /// <param name="record">The record (may be null).</param>
    /// <returns>The problems by field; empty when the record may be built.</returns>
    public static IReadOnlyDictionary<string, string[]> Validate(FieldJournalRecord record)
    {
        var check = new Checker();
        if (record == null)
        {
            check.Add("body", "The Field Journal record is missing.");
            return check.Problems;
        }

        if (record.Pages == null)
        {
            check.Add("pages", "The pages are missing.");
        }
        else if (record.Pages.Count > FieldJournalLimits.MaximumPages)
        {
            check.Add("pages", $"A Field Journal has at most {FieldJournalLimits.MaximumPages} pages.");
        }
        else
        {
            for (var i = 0; i < record.Pages.Count && !check.Full; i++)
            {
                Page(check, record.Pages[i], $"pages[{i}]");
            }
        }

        if (record.TeamNames == null)
        {
            check.Add("teamNames", "The team names are missing.");
        }
        else if (record.TeamNames.Count < FieldJournalLimits.MinimumTeams || record.TeamNames.Count > FieldJournalLimits.MaximumTeams)
        {
            check.Add("teamNames", $"A game has {FieldJournalLimits.MinimumTeams} to {FieldJournalLimits.MaximumTeams} teams.");
        }
        else
        {
            for (var i = 0; i < record.TeamNames.Count; i++)
            {
                check.Text($"teamNames[{i}]", record.TeamNames[i], FieldJournalLimits.MaximumTeamName, required: true, nonBlank: true, oneLine: true);
            }
        }

        if (record.Scores == null)
        {
            check.Add("scores", "The scores are missing (send an empty list before the game is over).");
        }
        else if (record.Scores.Count != 0 && record.Scores.Count != (record.TeamNames?.Count ?? -1))
        {
            check.Add("scores", "The scores are one per team, or none before the game is over.");
        }
        else
        {
            for (var i = 0; i < record.Scores.Count; i++)
            {
                Score(check, record.Scores[i], $"scores[{i}]");
            }
        }

        if (!TryParseDate(record.Date, out _))
        {
            check.Add("date", "The date must be a real date written yyyy-MM-dd.");
        }

        if (check.TotalCharacters > FieldJournalLimits.MaximumTotalCharacters)
        {
            check.Add("pages", $"A Field Journal holds at most {FieldJournalLimits.MaximumTotalCharacters} characters of text.");
        }

        return check.Problems;
    }

    /// <summary>Reads a record's date: exactly <c>yyyy-MM-dd</c>, a real day, the year from 1900 to 9999.</summary>
    /// <param name="text">The date text.</param>
    /// <param name="date">The date.</param>
    /// <returns>True when it is one.</returns>
    public static bool TryParseDate(string text, out DateTime date)
    {
        date = default;
        return text != null
            && text.Length == 10
            && DateTime.TryParseExact(text, "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out date)
            && date.Year >= 1900;
    }

    private static void Page(Checker check, FieldJournalPage page, string at)
    {
        if (page == null)
        {
            check.Add(at, "A page is missing.");
            return;
        }

        var entry = page.Entry;
        if (entry == null)
        {
            check.Add(at + ".entry", "The entry is missing.");
            return;
        }

        if (!Enum.IsDefined(entry.Kind))
        {
            check.Add(at + ".entry.kind", "The kind is not one of the journal's kinds.");
        }

        check.Text(at + ".entry.title", entry.Title, FieldJournalLimits.MaximumLine, required: true, nonBlank: true, oneLine: true);
        check.Text(at + ".entry.text", entry.Text, FieldJournalLimits.MaximumLongText, required: true);
        check.Key(at + ".entry.artKey", entry.ArtKey);
        check.Text(at + ".entry.seasonYear", entry.SeasonYear, FieldJournalLimits.MaximumSeasonYear, required: true, oneLine: true);
        check.Text(at + ".entry.teamName", entry.TeamName, FieldJournalLimits.MaximumTeamName, required: false, oneLine: true);
        check.Text(at + ".entry.sources", entry.Sources, FieldJournalLimits.MaximumLongText, required: true);

        var printsHeadline = entry.Kind is FieldJournalEntryKind.Season or FieldJournalEntryKind.Discovery;
        if (page.Headline != null)
        {
            if (!printsHeadline)
            {
                check.Add(at + ".headline", "Only a Season or Discovery page carries a headline.");
            }

            check.Text(at + ".headline.headline", page.Headline.Headline, FieldJournalLimits.MaximumLine, required: true, nonBlank: true, oneLine: true);
            check.Text(at + ".headline.subHead", page.Headline.SubHead, FieldJournalLimits.MaximumShortText, required: true);
            check.Text(at + ".headline.byline", page.Headline.Byline, FieldJournalLimits.MaximumLine, required: false, oneLine: true);
        }

        if (page.Discovery != null)
        {
            if (entry.Kind != FieldJournalEntryKind.Discovery)
            {
                check.Add(at + ".discovery", "Only a Discovery page carries a Discovery card.");
            }

            Discovery(check, page.Discovery, at + ".discovery");
        }

        if (page.Season != null)
        {
            if (entry.Kind != FieldJournalEntryKind.Season)
            {
                check.Add(at + ".season", "Only a Season page carries a Season card.");
            }

            Season(check, page.Season, at + ".season");
        }
    }

    private static void Discovery(Checker check, FieldJournalDiscovery card, string at)
    {
        check.Key(at + ".id", card.Id);
        check.Text(at + ".title", card.Title, FieldJournalLimits.MaximumLine, required: true, nonBlank: true, oneLine: true);
        check.Text(at + ".level", card.Level, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Text(at + ".approximateDate", card.ApproximateDate, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Number(at + ".digNumber", card.DigNumber, 0, 100);
        check.Number(at + ".points", card.Points, 0, 100);
        check.Text(at + ".cuneiform", card.Cuneiform, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Text(at + ".cuneiformReading", card.CuneiformReading, FieldJournalLimits.MaximumShortText, required: true);
        check.Text(at + ".cardText", card.CardText, FieldJournalLimits.MaximumShortText, required: true);
        check.Text(at + ".longText", card.LongText, FieldJournalLimits.MaximumLongText, required: true);
        check.Text(at + ".excavatedBy", card.ExcavatedBy, FieldJournalLimits.MaximumShortText, required: true);
        check.Text(at + ".seasonFound", card.SeasonFound, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Text(at + ".whereNow", card.WhereNow, FieldJournalLimits.MaximumShortText, required: true);
        check.Text(at + ".sources", card.Sources, FieldJournalLimits.MaximumLongText, required: true);
        check.Key(at + ".artKey", card.ArtKey);
    }

    private static void Season(Checker check, FieldJournalSeason season, string at)
    {
        check.Number(at + ".index", season.Index, 0, 100);
        check.Text(at + ".year", season.Year, FieldJournalLimits.MaximumSeasonYear, required: true, oneLine: true);
        check.Text(at + ".title", season.Title, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Text(at + ".director", season.Director, FieldJournalLimits.MaximumLine, required: true, oneLine: true);
        check.Text(at + ".story", season.Story, FieldJournalLimits.MaximumShortText, required: true);
        check.Text(at + ".longStory", season.LongStory, FieldJournalLimits.MaximumLongText, required: true);
        if (!Enum.IsDefined(season.Effect))
        {
            check.Add(at + ".effect", "The effect is not one of the seasons' effects.");
        }

        check.Text(at + ".effectText", season.EffectText, FieldJournalLimits.MaximumShortText, required: true);
        check.Key(at + ".artKey", season.ArtKey);
        check.Text(at + ".sources", season.Sources, FieldJournalLimits.MaximumLongText, required: true);
    }

    private static void Score(Checker check, FieldJournalScore score, string at)
    {
        if (score == null)
        {
            check.Add(at, "A score is missing.");
            return;
        }

        check.Text(at + ".teamName", score.TeamName, FieldJournalLimits.MaximumTeamName, required: true, nonBlank: true, oneLine: true);
        check.Number(at + ".teamIndex", score.TeamIndex, 0, FieldJournalLimits.MaximumTeams - 1);
        check.Number(at + ".rank", score.Rank, 1, FieldJournalLimits.MaximumTeams);
        var max = FieldJournalLimits.MaximumNumber;
        check.Number(at + ".published", score.Published, -max, max);
        check.Number(at + ".unpublishedHalf", score.UnpublishedHalf, -max, max);
        check.Number(at + ".tablets", score.Tablets, -max, max);
        check.Number(at + ".setBonus", score.SetBonus, -max, max);
        check.Number(at + ".starBonus", score.StarBonus, -max, max);
        check.Number(at + ".total", score.Total, -max, max);
        check.Number(at + ".discoveryCount", score.DiscoveryCount, 0, max);
        check.Number(at + ".deepestTier", score.DeepestTier, 0, 100);
        check.Number(at + ".starCount", score.StarCount, 0, max);
    }

    private sealed class Checker
    {
        private readonly Dictionary<string, string[]> _problems = new(StringComparer.Ordinal);
        private int _count;

        public IReadOnlyDictionary<string, string[]> Problems => _problems;

        public bool Full => _count >= MaximumProblems;

        public long TotalCharacters { get; private set; }

        public void Add(string field, string message)
        {
            if (Full)
            {
                return;
            }

            _problems[field] = _problems.TryGetValue(field, out var earlier) ? [.. earlier, message] : [message];
            _count++;
        }

        public void Number(string field, int value, int minimum, int maximum)
        {
            if (value < minimum || value > maximum)
            {
                Add(field, $"Must be from {minimum} to {maximum}.");
            }
        }

        public void Key(string field, string value)
        {
            if (value == null)
            {
                Add(field, "Is missing (send an empty text for none).");
                return;
            }

            if (value.Length > FieldJournalLimits.MaximumKey)
            {
                Add(field, $"Has at most {FieldJournalLimits.MaximumKey} characters.");
                return;
            }

            foreach (var c in value)
            {
                if (c is not ((>= 'a' and <= 'z') or (>= '0' and <= '9') or '-' or '_'))
                {
                    Add(field, "Holds lower-case letters, digits, '-' and '_' only.");
                    return;
                }
            }

            TotalCharacters += value.Length;
        }

        public void Text(string field, string value, int maximum, bool required, bool nonBlank = false, bool oneLine = false)
        {
            if (value == null)
            {
                if (required)
                {
                    Add(field, "Is missing (send an empty text for none).");
                }

                return;
            }

            TotalCharacters += value.Length;
            if (value.Length > maximum)
            {
                Add(field, $"Has at most {maximum} characters.");
                return;
            }

            if (nonBlank && string.IsNullOrWhiteSpace(value))
            {
                Add(field, "Must not be blank.");
                return;
            }

            for (var i = 0; i < value.Length; i++)
            {
                var c = value[i];
                if (c == '\n' && !oneLine)
                {
                    continue;
                }

                if (char.IsControl(c) || c is '\u2028' or '\u2029' or '\uFFFE' or '\uFFFF')
                {
                    Add(field, oneLine ? "Holds no line break or control character." : "Holds no control character but the line break.");
                    return;
                }

                if (char.IsHighSurrogate(c) && i + 1 < value.Length && char.IsLowSurrogate(value[i + 1]))
                {
                    i++;
                    continue;
                }

                if (char.IsSurrogate(c))
                {
                    Add(field, "Holds a broken character (an unpaired surrogate).");
                    return;
                }
            }
        }
    }
}
