using CodeBrix.WebPlatform.Backend;
using Microsoft.AspNetCore.Builder;
using Microsoft.Extensions.DependencyInjection;

namespace GameEngineDemo.Api;

/// <summary>
/// The one backend of the GameEngineDemo sample: the host of its frontend application (built into frontend-built/,
/// served at the site root) and of the demo's files - pictures, the texture atlas, sounds, music, the font and the
/// maps - as ONE file source declared in WireDeclarations.cs, which the platform's Backend package serves below
/// /api/file-sources/game-engine-demo. The backend has no controller of its own and knows nothing about games.
/// </summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU, Web Audio and the Gamepad API
    /// need nothing more: the frontend reaches them from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        // The platform's backend library, first call. Whole-file answers of compressible types (the atlas XML, the
        // maps, the font) are compressed as they are sent; Ogg and PNG files are compressed already and ranges never
        // are.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, the file source of the demo's files, and the
        // frontend application (no name: it is served at the site root, every path the backend's API does not answer
        // going to its index.html).
        app.UsePlatformBackend();
        app.Run();
    }
}
