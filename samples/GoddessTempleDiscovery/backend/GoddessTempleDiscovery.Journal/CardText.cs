using System;
using GoddessTempleDiscovery.Journal.Contracts;

namespace GoddessTempleDiscovery.Journal;

/// <summary>
/// The short labels the Field Journal prints, as the desktop game's <c>CardText</c> makes them (and the rules crate's
/// <c>editions</c> module too): the date line of a season, a season's effect line and a title without its German name.
/// </summary>
public static class CardText
{
    /// <summary>The final season's effect in the players' words, as the rules now play it (no automatic publishing).</summary>
    public const string FinalSeasonEffectText =
        "The Mask of Warka site enters the Site Row if it has not appeared yet. This is the final season: publish what you can; what stays in the crates scores half.";

    /// <summary>
    /// A season's effect as the journal prints it. The final season's text is <see cref="FinalSeasonEffectText"/>, whatever
    /// the card's own line reads.
    /// </summary>
    /// <param name="season">The season (null gives an empty line).</param>
    /// <returns>The effect line.</returns>
    public static string EffectLine(FieldJournalSeason season) =>
        season == null ? string.Empty : season.Effect == FieldJournalSeasonEffect.FinalSeason ? FinalSeasonEffectText : season.EffectText ?? string.Empty;

    /// <summary>The date line of a season, such as "WARKA, IRAQ — WINTER 1930/31".</summary>
    /// <param name="seasonYear">The season year.</param>
    /// <returns>The line.</returns>
    public static string Dateline(string seasonYear) =>
        "WARKA, IRAQ — WINTER " + (string.IsNullOrWhiteSpace(seasonYear) ? "1912/13" : seasonYear);

    /// <summary>A title without the German name in parentheses.</summary>
    /// <param name="title">The title.</param>
    /// <returns>The short title.</returns>
    public static string ShortTitle(string title)
    {
        if (string.IsNullOrWhiteSpace(title))
        {
            return string.Empty;
        }

        var open = title.IndexOf(" (", StringComparison.Ordinal);
        return open > 0 ? title.Substring(0, open) : title;
    }
}
