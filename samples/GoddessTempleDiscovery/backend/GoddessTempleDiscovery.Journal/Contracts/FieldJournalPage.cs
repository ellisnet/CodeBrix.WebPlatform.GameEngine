using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>
/// One page of the record: a journal entry with what the newspaper prints for it (the rules crate's
/// <c>JournalPage</c>). A Season entry carries its <see cref="Season"/> card and its <see cref="Headline"/>, a
/// Discovery entry its <see cref="Discovery"/> card and its <see cref="Headline"/>; every other entry carries none of
/// the three. A Season or Discovery entry whose card is not known may leave them out: the page is then made from the
/// entry alone, as the desktop game makes it.
/// </summary>
[WireRequired]
public sealed class FieldJournalPage
{
    /// <summary>The journal entry.</summary>
    public FieldJournalEntry Entry { get; set; }

    /// <summary>The edition this game prints, its byline filled; Season and Discovery entries only.</summary>
    [WireOptional]
    public FieldJournalHeadline Headline { get; set; }

    /// <summary>The card of a Discovery entry; Discovery entries only.</summary>
    [WireOptional]
    public FieldJournalDiscovery Discovery { get; set; }

    /// <summary>The card of a Season entry; Season entries only.</summary>
    [WireOptional]
    public FieldJournalSeason Season { get; set; }
}
