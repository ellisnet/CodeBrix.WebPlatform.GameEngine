using System;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Threading.Tasks;
using BrixInvaders.Api;
using Microsoft.AspNetCore.Builder;
using Xunit;

namespace BrixInvaders.Api.Tests;

/// <summary>
/// The sample's backend, made by <see cref="Program.CreateApplication"/> and started with Kestrel on a free loopback
/// port (a real server, as in a normal run), with an empty content root (no frontend built) and an HTTP client that
/// decodes nothing, so that the tests see the answers as they are sent.
/// </summary>
public sealed class RunningBackend : IAsyncLifetime
{
    private WebApplication _app;
    private DirectoryInfo _contentRoot;

    /// <summary>The client, its base address the backend's.</summary>
    public HttpClient Client { get; private set; }

    /// <summary>The folder the backend serves the game's files from (beside the test assembly).</summary>
    public static string FilesFolder => Path.Combine(AppContext.BaseDirectory, "BrixInvaders.Assets");

    /// <inheritdoc/>
    public async ValueTask InitializeAsync()
    {
        _contentRoot = Directory.CreateTempSubdirectory("brixinvaders-api-tests-");
        _app = Program.CreateApplication(new[]
        {
            "--urls", "http://127.0.0.1:0",
            "--contentRoot", _contentRoot.FullName,
            "--Logging:LogLevel:Default", "Warning",
        });
        await _app.StartAsync(TestContext.Current.CancellationToken);
        Client = new HttpClient(new HttpClientHandler { AutomaticDecompression = System.Net.DecompressionMethods.None })
        {
            BaseAddress = new Uri(_app.Urls.First()),
        };
    }

    /// <inheritdoc/>
    public async ValueTask DisposeAsync()
    {
        Client?.Dispose();
        if (_app != null)
        {
            await _app.StopAsync();
            await _app.DisposeAsync();
        }

        _contentRoot?.Delete(true);
    }
}
