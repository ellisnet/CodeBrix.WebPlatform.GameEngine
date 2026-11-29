using CodeBrix.WebPlatform.Backend;
using Microsoft.AspNetCore.Builder;

namespace BrixInvaders.Api;

/// <summary>
/// The one backend of the BrixInvaders sample: the host of its frontend application (built into frontend-built/,
/// served at the site root) and of the game's files - the Kenney pictures, atlases, fonts and sounds and the music -
/// through the file source declared in WireDeclarations.cs (below /api/file-sources/brix-invaders). It has no
/// controller and keeps nothing: the game's settings and high scores live in the browser's local storage.
/// </summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU, Web Audio and gamepads need
    /// nothing more: the frontend reaches them from its own WebAssembly, with no script of its own. The Kenney link
    /// opens in a new browser tab, which the policy does not govern.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args) => CreateApplication(args).Run();

    /// <summary>
    /// Makes the backend, ready to start: the platform's two calls with this sample's options. The tests start it
    /// the same way.
    /// </summary>
    /// <param name="args">Command-line arguments (for example <c>--urls http://localhost:5250</c>).</param>
    /// <returns>The application, not yet started.</returns>
    public static WebApplication CreateApplication(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        // The platform's backend library, first call.
        //   BackendAssembly: the two declarations of WireDeclarations.cs are read from THIS assembly, also when the
        //   host is started from another program (the tests).
        //   CompressResponses: the game's files are public and hold no user's data, so a whole-file answer of a
        //   compressible type (the atlas XML, the fonts, the licence texts) is compressed as it is sent. PNG and Ogg
        //   are compressed already and go as they are; a range of a music track is never compressed.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.BackendAssembly = typeof(Program).Assembly;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, the file source (made once here: it finds
        // every file and works out its ETag) and the frontend application (no name: it is served at the site root,
        // every path the backend's API does not answer going to its index.html). Nothing else follows: the backend
        // has no API of its own.
        app.UsePlatformBackend();
        return app;
    }
}
