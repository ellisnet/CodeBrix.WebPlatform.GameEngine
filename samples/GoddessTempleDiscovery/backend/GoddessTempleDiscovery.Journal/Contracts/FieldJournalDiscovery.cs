using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>
/// The Discovery card of a Discovery page (the rules crate's <c>DiscoveryCard</c>): the fields the EXTRA! page prints.
/// <see cref="DigNumber"/> and <see cref="Points"/> are the card's <c>dig_number()</c> and <c>points()</c>.
/// </summary>
[WireRequired]
public sealed class FieldJournalDiscovery
{
    /// <summary>The card's id.</summary>
    public string Id { get; set; }

    /// <summary>The title, German name in parentheses where there is one.</summary>
    public string Title { get; set; }

    /// <summary>The layer it came out of.</summary>
    public string Level { get; set; }

    /// <summary>Its approximate date.</summary>
    public string ApproximateDate { get; set; }

    /// <summary>True for one of Her stars.</summary>
    public bool IsStarred { get; set; }

    /// <summary>The card's printed Dig Number (<c>dig_number()</c>).</summary>
    public int DigNumber { get; set; }

    /// <summary>The card's printed points (<c>points()</c>).</summary>
    public int Points { get; set; }

    /// <summary>The cuneiform signs (may be empty).</summary>
    public string Cuneiform { get; set; }

    /// <summary>The reading of the signs (may be empty).</summary>
    public string CuneiformReading { get; set; }

    /// <summary>The card's own text.</summary>
    public string CardText { get; set; }

    /// <summary>The long text.</summary>
    public string LongText { get; set; }

    /// <summary>Who excavated it.</summary>
    public string ExcavatedBy { get; set; }

    /// <summary>The season it was found in.</summary>
    public string SeasonFound { get; set; }

    /// <summary>Where it is now.</summary>
    public string WhereNow { get; set; }

    /// <summary>The sources.</summary>
    public string Sources { get; set; }

    /// <summary>The key of the card's art.</summary>
    public string ArtKey { get; set; }
}
