using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.FrontendBuilder;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;
using CodeBrix.WebPlatform.FrontendBuilder.SharedCrate;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.Tests.Materialize;

/// <summary>
/// ONE frontend, materialized for real by the platform's <see cref="PlatformFrontend.MaterializeAsync"/>
/// with this package's bundle registered (<see cref="GameEngineCrates.Register"/>), in a temporary
/// folder: a Cargo.toml that names the platform's shared crate, the first-party crate
/// <c>codebrix-gameengine</c> at its version and dioxus at the version the crate names (as a
/// frontend that shows the game canvas does), and a main.rs (Materialize/frontend-main.rs) that uses the
/// crate's public API; the client is read from the fixture backend. The platform's crates archive
/// comes from the FrontendBuilder package (beside the test assembly, as beside a build program);
/// this package's archive from the GameEngine project's output, and the archives of the packages it
/// builds on from their packages (beside the test assembly). Created once for the collection
/// <see cref="MaterializeCollection"/>.
/// </summary>
public sealed class MaterializedFrontend : IAsyncLifetime
{
    /// <summary>The temporary folder that holds the frontend; deleted afterwards.</summary>
    public string Folder { get; } = Path.Combine(Path.GetTempPath(), "gameengine-materialize-tests-" + Guid.NewGuid().ToString("N"));

    /// <summary>The frontend folder.</summary>
    public string FrontendDirectory => Path.Combine(Folder, "frontend");

    /// <summary>The version of the first-party crate codebrix-gameengine (from its Cargo.toml).</summary>
    public string FirstPartyCrateVersion { get; private set; }

    /// <summary>
    /// True when codebrix-gameengine names the platform's browser-free types crate
    /// (<c>codebrix-webplatform-types</c>) among its dependencies.
    /// </summary>
    public bool NamesTypesCrate { get; private set; }

    /// <summary>The options the frontend was materialized with.</summary>
    public PlatformFrontendOptions Options { get; private set; }

    /// <summary>The builder; a test may materialize again with it.</summary>
    public PlatformFrontend Frontend { get; private set; }

    /// <summary>The result of the first Materialize.</summary>
    public MaterializeResult First { get; private set; }

    /// <summary>How long the first Materialize took.</summary>
    public TimeSpan FirstDuration { get; private set; }

    /// <summary>
    /// Why nothing was materialized: the GameEngine archive holds no vendored crate (a build without
    /// Rust/vendor), so a frontend could not resolve. <c>null</c> when the frontend was
    /// materialized.
    /// </summary>
    public string NoCratesReason { get; private set; }

    /// <summary>What the frontend build wrote to its output.</summary>
    public StringWriter Log { get; } = new StringWriter();

    /// <summary>The fixture backend, built beside the test assembly.</summary>
    public static string SampleBackendAssembly => Path.Combine(AppContext.BaseDirectory, "CodeBrix.WebPlatform.GameEngine.Tests.SampleBackend.dll");

    /// <summary>The first-party crate's Cargo.toml, copied beside the test assembly by the project file.</summary>
    public static string FirstPartyManifest => Path.Combine(AppContext.BaseDirectory, "codebrix-gameengine", "Cargo.toml");

    /// <summary>The test frontend's main.rs, copied beside the test assembly by the project file.</summary>
    public static string FrontendMain => Path.Combine(AppContext.BaseDirectory, "Materialize", "frontend-main.rs");

    /// <inheritdoc />
    public async ValueTask InitializeAsync()
    {
        var firstParty = File.ReadAllText(FirstPartyManifest);
        FirstPartyCrateVersion = Regex.Match(firstParty, @"(?m)^version\s*=\s*""([^""]+)""").Groups[1].Value;
        if (FirstPartyCrateVersion.Length == 0)
        {
            throw new InvalidOperationException($"The Cargo.toml of codebrix-gameengine ({FirstPartyManifest}) names no version on a line of its own; write it so.");
        }

        NamesTypesCrate = Regex.IsMatch(firstParty, @"(?m)^" + Regex.Escape(SharedRustCrate.TypesCrateName) + @"\s*=");
        // The test frontend uses the engine's game canvas component in its own components, so it names dioxus as a
        // frontend does, at the version the engine's crate names (the platform's), with the web renderer.
        var dioxusVersion = Regex.Match(firstParty, @"(?m)^dioxus\s*=\s*\{\s*version\s*=\s*""([^""]+)""").Groups[1].Value;
        Directory.CreateDirectory(Path.Combine(FrontendDirectory, "src"));
        File.WriteAllText(Path.Combine(FrontendDirectory, "Cargo.toml"),
            "[package]\nname = \"gameengine-test-frontend\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n"
            + "[dependencies]\ncodebrix-webplatform = { path = \"platform/codebrix-webplatform\" }\n"
            + "codebrix-gameengine = \"" + FirstPartyCrateVersion + "\"\n"
            + (dioxusVersion.Length == 0 ? string.Empty : "dioxus = { version = \"" + dioxusVersion + "\", default-features = false, features = [\"minimal\", \"web\", \"mounted\"] }\n"));
        File.Copy(FrontendMain, Path.Combine(FrontendDirectory, "src", "main.rs"));

        using (var archive = ZipFile.OpenRead(GameEngineCrates.GetArchivePath()))
        {
            if (!archive.Entries.Any(e => e.FullName.StartsWith("web-sys-", StringComparison.Ordinal)))
            {
                NoCratesReason = "The GameEngine archive holds no vendored crate: src/CodeBrix.WebPlatform.GameEngine/Rust/vendor is empty or missing, so a frontend cannot resolve.";
                return;
            }
        }

        GameEngineCrates.Register();
        Options = new PlatformFrontendOptions
        {
            FrontendDirectory = FrontendDirectory,
            BackendAssemblyPath = SampleBackendAssembly,
            CrateMode = CrateMode.PlatformCratesOnly,
            Output = Log,
        };
        Frontend = new PlatformFrontend(Options);
        var watch = Stopwatch.StartNew();
        First = await Frontend.MaterializeAsync(TestContext.Current.CancellationToken);
        FirstDuration = watch.Elapsed;
    }

    /// <inheritdoc />
    public ValueTask DisposeAsync()
    {
        if (Directory.Exists(Folder))
        {
            Directory.Delete(Folder, recursive: true);
        }

        return ValueTask.CompletedTask;
    }
}
