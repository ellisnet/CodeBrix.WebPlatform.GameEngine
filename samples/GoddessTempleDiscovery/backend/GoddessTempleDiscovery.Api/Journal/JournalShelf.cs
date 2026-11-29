using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using GoddessTempleDiscovery.Journal;
using GoddessTempleDiscovery.Journal.Contracts;

namespace GoddessTempleDiscovery.Api.Journal;

/// <summary>
/// Builds Field Journals and keeps each for a short while for its download. A [WireFile] action answers GET and reads
/// no body, so the record travels in a POST that builds the PDF and answers its id, and the download is a GET of that
/// id. The builds run one at a time (the PDF library's font system is shared by the whole process); at most
/// <see cref="MaximumKept"/> journals are kept, each for <see cref="KeptFor"/>, the oldest given up first.
/// </summary>
public sealed class JournalShelf
{
    /// <summary>How long a built journal is kept for its download.</summary>
    public static readonly TimeSpan KeptFor = TimeSpan.FromMinutes(15);

    /// <summary>The most journals kept at once.</summary>
    public const int MaximumKept = 32;

    private readonly Lock _gate = new Lock();
    private readonly SemaphoreSlim _building = new SemaphoreSlim(1, 1);
    private readonly Dictionary<string, Kept> _kept = new(StringComparer.Ordinal);
    private readonly Func<DateTimeOffset> _now;

    /// <summary>Makes the shelf (the clock is the system's).</summary>
    public JournalShelf()
        : this(() => DateTimeOffset.UtcNow)
    {
    }

    /// <summary>Makes the shelf with a clock of its own (for tests).</summary>
    /// <param name="now">The clock.</param>
    public JournalShelf(Func<DateTimeOffset> now)
    {
        _now = now ?? throw new ArgumentNullException(nameof(now));
    }

    /// <summary>Builds the journal of a record that <see cref="FieldJournalValidator"/> passed and keeps it.</summary>
    /// <param name="record">The record.</param>
    /// <param name="cancellationToken">Cancels the wait for an earlier build.</param>
    /// <returns>Its id and the built PDF.</returns>
    public (string Id, JournalPdf Pdf) Build(FieldJournalRecord record, CancellationToken cancellationToken)
    {
        JournalPdf pdf;
        _building.Wait(cancellationToken);
        try
        {
            pdf = new JournalPdfBuilder().Build(record);
        }
        finally
        {
            _building.Release();
        }

        var id = Guid.NewGuid().ToString("N");
        lock (_gate)
        {
            var now = _now();
            foreach (var old in _kept.Where(k => k.Value.Until <= now).Select(k => k.Key).ToArray())
            {
                _kept.Remove(old);
            }

            while (_kept.Count >= MaximumKept)
            {
                _kept.Remove(_kept.OrderBy(k => k.Value.Until).First().Key);
            }

            _kept[id] = new Kept(pdf, now + KeptFor);
        }

        return (id, pdf);
    }

    /// <summary>A kept journal by its id.</summary>
    /// <param name="id">The id.</param>
    /// <returns>The PDF, or null when there is none of that id (never built, or given up).</returns>
    public JournalPdf Find(string id)
    {
        if (id == null)
        {
            return null;
        }

        lock (_gate)
        {
            return _kept.TryGetValue(id, out var kept) && kept.Until > _now() ? kept.Pdf : null;
        }
    }

    private sealed record Kept(JournalPdf Pdf, DateTimeOffset Until);
}
