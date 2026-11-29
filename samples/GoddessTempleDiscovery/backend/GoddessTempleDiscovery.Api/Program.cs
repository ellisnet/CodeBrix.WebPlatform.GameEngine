using CodeBrix.WebPlatform.Backend;
using GoddessTempleDiscovery.Api.Journal;
using Microsoft.AspNetCore.Builder;
using Microsoft.Extensions.DependencyInjection;

namespace GoddessTempleDiscovery.Api;

/// <summary>
/// The one backend of the GoddessTempleDiscovery sample: the host of its frontend application (built into
/// frontend-built/, served at the site root), of the game's art and fonts and of the CardsAndDice artwork (two file
/// sources, declared in WireDeclarations.cs and served by the platform below api/file-sources), and of the Field
/// Journal (api/journal: the record in, the PDF out as a download).
/// </summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries: the platform samples' strict one. Scripts, styles and
    /// connections come from this site only; <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        builder.Services.AddControllers();
        // The built Field Journals, kept for their downloads (one for the backend).
        builder.Services.AddSingleton<JournalShelf>();
        // The platform's backend library, first call. The answers of the file sources and of [WireFile] actions of a
        // compressible type (the SVG art, the fonts) are compressed as they are sent; the PDF is compressed already.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, the file sources and the frontend application
        // (no name: it is served at the site root).
        app.UsePlatformBackend();

        // The controllers: JournalController (api/journal).
        app.UseRouting();
        app.MapControllers();
        app.Run();
    }
}
