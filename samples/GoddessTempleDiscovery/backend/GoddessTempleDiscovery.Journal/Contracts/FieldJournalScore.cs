using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>One team's final score (the rules crate's <c>FinalScore</c>), for the Final Edition.</summary>
[WireRequired]
public sealed class FieldJournalScore
{
    /// <summary>The team.</summary>
    public string TeamName { get; set; }

    /// <summary>The team's seat-order index, from 0.</summary>
    public int TeamIndex { get; set; }

    /// <summary>Points of every published report plus points scored by Favors.</summary>
    public int Published { get; set; }

    /// <summary>Half the printed points of the unpublished Discoveries, rounded down.</summary>
    public int UnpublishedHalf { get; set; }

    /// <summary>Two points per Tablet in hand.</summary>
    public int Tablets { get; set; }

    /// <summary>Three points per complete set of the four Tablet kinds.</summary>
    public int SetBonus { get; set; }

    /// <summary>The Star of Holy Inanna bonus.</summary>
    public int StarBonus { get; set; }

    /// <summary>The sum.</summary>
    public int Total { get; set; }

    /// <summary>Discoveries held, published and unpublished.</summary>
    public int DiscoveryCount { get; set; }

    /// <summary>The deepest tier among them, 0 for none.</summary>
    public int DeepestTier { get; set; }

    /// <summary>Star-marked Discoveries held.</summary>
    public int StarCount { get; set; }

    /// <summary>1 for the winner; tied teams share a rank.</summary>
    public int Rank { get; set; }
}
