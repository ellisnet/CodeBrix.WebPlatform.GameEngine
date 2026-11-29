using CodeBrix.WebPlatform.Core.Mapping;

namespace GoddessTempleDiscovery.Api.Contracts;

/// <summary>
/// The answer to a Field Journal record (POST api/journal): the built PDF is kept for a short while under
/// <see cref="Id"/>, and the frontend downloads it from <c>GET api/journal/{id}/pdf</c> (the generated
/// <c>journal::download_url(&amp;id)</c>, handed to the browser).
/// </summary>
[WireRequired]
public sealed class FieldJournalTicket
{
    /// <summary>The built journal's id, for the download.</summary>
    public string Id { get; set; }

    /// <summary>The file name the download is offered under: "Goddess Temple Discovery - Field Journal yyyy-MM-dd.pdf".</summary>
    public string FileName { get; set; }

    /// <summary>The PDF's pages.</summary>
    public int PageCount { get; set; }

    /// <summary>The PDF's size in bytes.</summary>
    public long Length { get; set; }

    /// <summary>How long, in seconds, the PDF is kept for its download.</summary>
    public int KeptForSeconds { get; set; }
}
