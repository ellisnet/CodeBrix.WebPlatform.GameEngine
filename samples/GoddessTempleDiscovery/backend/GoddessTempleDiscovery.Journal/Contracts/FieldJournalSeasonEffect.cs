using System.Text.Json.Serialization;

namespace GoddessTempleDiscovery.Journal.Contracts;

/// <summary>A season's effect (the rules crate's <c>SeasonEffect</c>); on the wire by its name.</summary>
[JsonConverter(typeof(JsonStringEnumConverter))]
public enum FieldJournalSeasonEffect
{
    /// <summary>No effect.</summary>
    None,

    /// <summary>A free survey.</summary>
    FreeSurvey,

    /// <summary>A worker gained.</summary>
    GainWorker,

    /// <summary>Kassite digs cheaper.</summary>
    KassiteCheaper,

    /// <summary>Deep digs cheaper.</summary>
    DeepCheaper,

    /// <summary>One re-roll.</summary>
    RerollOnce,

    /// <summary>Study draws two.</summary>
    StudyDrawsTwo,

    /// <summary>Recruiting cheaper.</summary>
    RecruitCheaper,

    /// <summary>Workers capped per dig.</summary>
    WorkersCapped,

    /// <summary>A publishing bonus.</summary>
    PublishBonus,

    /// <summary>The final season.</summary>
    FinalSeason,
}
