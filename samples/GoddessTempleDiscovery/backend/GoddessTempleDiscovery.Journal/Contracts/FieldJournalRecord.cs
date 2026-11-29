using System.Collections.Generic;
using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>
/// THE WIRE CONTRACT of the Field Journal: what the frontend sends the backend to have the PDF built. It is the rules
/// crate's <c>JournalRecord</c> (<c>GameEngine::journal_record(date)</c>), field for field where the journal prints the
/// field: the pages in the order they were read, the teams in seat order, the final scores (empty before the game is
/// over), the date printed on the cover and the game's seed. It comes from a browser, so it is checked on arrival
/// (<see cref="FieldJournalValidator"/>) before anything is built from it.
/// </summary>
[WireRequired]
public sealed class FieldJournalRecord
{
    /// <summary>The journal's pages, in order (the rules crate's <c>pages</c>).</summary>
    public List<FieldJournalPage> Pages { get; set; }

    /// <summary>The teams, in seat order (two to four).</summary>
    public List<string> TeamNames { get; set; }

    /// <summary>The final scores, one per team in seat order; empty when the game is not over.</summary>
    public List<FieldJournalScore> Scores { get; set; }

    /// <summary>The date printed on the cover and in the file name, as <c>yyyy-MM-dd</c>.</summary>
    public string Date { get; set; }

    /// <summary>The game's seed, which chose each headline's edition (the headlines arrive chosen).</summary>
    public int Seed { get; set; }
}
