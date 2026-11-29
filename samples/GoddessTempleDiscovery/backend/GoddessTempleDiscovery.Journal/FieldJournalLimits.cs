namespace GoddessTempleDiscovery.Journal;

/// <summary>
/// The limits a Field Journal record is held to on arrival (<see cref="FieldJournalValidator"/>). It comes from a
/// browser, so nothing in it is trusted: each limit is several times what a real game produces (a full game of four
/// teams at three turns a season writes a few hundred pages, its longest text under two thousand characters), and
/// together they bound the work and the memory one PDF can cost.
/// </summary>
public static class FieldJournalLimits
{
    /// <summary>The largest request body the backend reads for a record, in bytes.</summary>
    public const int MaximumRequestBytes = 4 * 1024 * 1024;

    /// <summary>The most pages a record may have.</summary>
    public const int MaximumPages = 1000;

    /// <summary>The fewest teams (the rules' smallest table).</summary>
    public const int MinimumTeams = 2;

    /// <summary>The most teams (the rules' largest table).</summary>
    public const int MaximumTeams = 4;

    /// <summary>The most characters in all the record's text together.</summary>
    public const int MaximumTotalCharacters = 2_000_000;

    /// <summary>The longest team name.</summary>
    public const int MaximumTeamName = 80;

    /// <summary>The longest title, headline, byline, level, date line, director or similar one-line field.</summary>
    public const int MaximumLine = 300;

    /// <summary>The longest short text: a sub-head, a card's own text, a story, an effect, a place.</summary>
    public const int MaximumShortText = 5_000;

    /// <summary>The longest long text: an entry's text, a long text or long story, the sources.</summary>
    public const int MaximumLongText = 10_000;

    /// <summary>The longest art key or card id.</summary>
    public const int MaximumKey = 100;

    /// <summary>The longest season year (such as <c>1930/31</c>).</summary>
    public const int MaximumSeasonYear = 20;

    /// <summary>The largest Dig Number, points value or score figure accepted (in either direction for a score).</summary>
    public const int MaximumNumber = 10_000;
}
