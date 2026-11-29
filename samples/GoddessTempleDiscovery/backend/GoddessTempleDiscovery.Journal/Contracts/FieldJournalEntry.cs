using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>One entry of the Field Journal (the rules crate's <c>JournalEntry</c>).</summary>
[WireRequired]
public sealed class FieldJournalEntry
{
    /// <summary>What the entry records.</summary>
    public FieldJournalEntryKind Kind { get; set; }

    /// <summary>The heading.</summary>
    public string Title { get; set; }

    /// <summary>The full text, paragraphs separated by blank lines (<c>\n\n</c>).</summary>
    public string Text { get; set; }

    /// <summary>The key of the card's art (may be empty; an unknown key draws no art).</summary>
    public string ArtKey { get; set; }

    /// <summary>The season it was read in, such as <c>1930/31</c>.</summary>
    public string SeasonYear { get; set; }

    /// <summary>The team that turned it up, or null for the whole table.</summary>
    [WireOptional]
    public string TeamName { get; set; }

    /// <summary>The sources the texts rest on, separated by <c>;</c> (may be empty).</summary>
    public string Sources { get; set; }
}
