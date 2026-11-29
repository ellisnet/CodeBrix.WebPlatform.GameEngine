using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>
/// The newspaper edition a game prints for a season or a discovery (the rules crate's <c>HeadlinePair</c>, as
/// <c>editions::for_season</c> / <c>editions::for_discovery</c> give it, the byline filled). The PDF adds
/// " · with " and the team's name to a discovery's byline itself, as the desktop game does: send the byline without it.
/// </summary>
[WireRequired]
public sealed class FieldJournalHeadline
{
    /// <summary>The banner, in capitals.</summary>
    public string Headline { get; set; }

    /// <summary>One sentence under the banner (may be empty).</summary>
    public string SubHead { get; set; }

    /// <summary>The byline, such as "From our correspondent at the dig"; null for none.</summary>
    [WireOptional]
    public string Byline { get; set; }
}
