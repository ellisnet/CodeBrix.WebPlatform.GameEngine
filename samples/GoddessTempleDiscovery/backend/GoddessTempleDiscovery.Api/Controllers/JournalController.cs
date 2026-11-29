using System;
using System.Linq;
using System.Threading;
using CodeBrix.WebPlatform.Backend.Problems;
using CodeBrix.WebPlatform.Core.Mapping;
using GoddessTempleDiscovery.Api.Contracts;
using GoddessTempleDiscovery.Api.Journal;
using GoddessTempleDiscovery.Journal;
using GoddessTempleDiscovery.Journal.Contracts;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;

namespace GoddessTempleDiscovery.Api.Controllers;

/// <summary>
/// THE FIELD JOURNAL. The frontend sends the game's record (the rules crate's <c>JournalRecord</c> in the form of
/// <see cref="FieldJournalRecord"/>) to <c>POST api/journal</c>; the backend checks it, builds the PDF and answers a
/// <see cref="FieldJournalTicket"/>; the frontend then hands the browser the download address,
/// <c>GET api/journal/{id}/pdf</c> (the generated <c>journal::download_url(&amp;ticket.id)</c>), which answers the
/// PDF as an attachment named "Goddess Temple Discovery - Field Journal yyyy-MM-dd.pdf". Anyone may call both: the
/// sample has no sign-in.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/journal")]
public sealed class JournalController : ControllerBase
{
    private readonly JournalShelf _shelf;

    /// <summary>Creates the controller.</summary>
    /// <param name="shelf">The built journals (one for the backend).</param>
    public JournalController(JournalShelf shelf)
    {
        _shelf = shelf;
    }

    /// <summary>Builds the Field Journal of a record.</summary>
    /// <param name="record">The record, as the frontend made it from the rules crate's.</param>
    /// <param name="cancellationToken">Cancels the request.</param>
    /// <returns>The ticket for the download, or 400 validation_failed with a message per field.</returns>
    [HttpPost]
    [RequestSizeLimit(FieldJournalLimits.MaximumRequestBytes)]
    [ProducesResponseType(typeof(FieldJournalTicket), StatusCodes.Status200OK)]
    public IActionResult Build([FromBody] FieldJournalRecord record, CancellationToken cancellationToken)
    {
        var problems = FieldJournalValidator.Validate(record);
        if (problems.Count > 0)
        {
            return new ApiProblemResult(ApiProblems.Validation(problems.ToDictionary(p => p.Key, p => p.Value, StringComparer.Ordinal)));
        }

        var (id, pdf) = _shelf.Build(record, cancellationToken);
        return Ok(new FieldJournalTicket
        {
            Id = id,
            FileName = pdf.FileName,
            PageCount = pdf.PageCount,
            Length = pdf.Bytes.LongLength,
            KeptForSeconds = (int)JournalShelf.KeptFor.TotalSeconds,
        });
    }

    /// <summary>A built Field Journal, as a download.</summary>
    /// <param name="id">The ticket's id.</param>
    /// <returns>The PDF (application/pdf, an attachment), or 404 not_found when it is not (or no longer) kept.</returns>
    [HttpGet("{id}/pdf")]
    [WireFile]
    public IActionResult Download(string id)
    {
        var pdf = _shelf.Find(id);
        if (pdf == null)
        {
            return new ApiProblemResult(ApiProblems.NotFound("There is no such Field Journal (it is kept for a short while only): export it again."));
        }

        Response.Headers.CacheControl = "no-store";
        return File(pdf.Bytes, "application/pdf", pdf.FileName);
    }
}
