using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>The Season card of a Season page (the rules crate's <c>SeasonCard</c>): the fields the front page prints.</summary>
[WireRequired]
public sealed class FieldJournalSeason
{
    /// <summary>The season's position, from 0.</summary>
    public int Index { get; set; }

    /// <summary>The season, such as <c>1930/31</c>.</summary>
    public string Year { get; set; }

    /// <summary>The title.</summary>
    public string Title { get; set; }

    /// <summary>Who directed the season.</summary>
    public string Director { get; set; }

    /// <summary>The story.</summary>
    public string Story { get; set; }

    /// <summary>The long story.</summary>
    public string LongStory { get; set; }

    /// <summary>The season's effect (the final season prints its own effect line).</summary>
    public FieldJournalSeasonEffect Effect { get; set; }

    /// <summary>The effect in the players' words.</summary>
    public string EffectText { get; set; }

    /// <summary>The key of the card's art.</summary>
    public string ArtKey { get; set; }

    /// <summary>The sources.</summary>
    public string Sources { get; set; }
}
