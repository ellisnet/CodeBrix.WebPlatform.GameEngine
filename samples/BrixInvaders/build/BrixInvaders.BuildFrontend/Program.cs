using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Audio;
using CodeBrix.WebPlatform.FrontendBuilder;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;
using CodeBrix.WebPlatform.FrontendBuilder.Prerequisites;
using CodeBrix.WebPlatform.GameEngine;
using CodeBrix.WebPlatform.WebGpu;
using CodeBrix.WebPlatform.WebGpu.Graphics;

namespace BrixInvaders.BuildFrontend;

/// <summary>
/// The build program of the BrixInvaders sample. It registers the crate bundles of the CodeBrix.WebPlatform.GameEngine
/// package and of the packages the engine builds on (one call: GameEngineCrates.Register), tells the platform's
/// FrontendBuilder about the sample's one frontend application (served at the site root), and lets it check the
/// machine, materialize it, build it into the backend project's frontend-built folder, or serve it with hot reload.
/// </summary>
public static class Program
{
    private const string Url = "http://localhost:5250";

    private const string Usage = """
        Usage: dotnet run --project build/BrixInvaders.BuildFrontend -- <command>

          check            say what this machine has and what it lacks for a build
          generate         write the generated client code, the shared crate and the crates (the
                           platform's and the bundles': WebGpu, Graphics, Audio, GameEngine) into the
                           frontend (after this, plain cargo works there)
          build [--debug]  generate, then build the frontend into the backend project's
                           frontend-built folder
          run [--debug]    build, then start the backend (http://localhost:5250/)
          serve            generate, then run `dx serve` (hot reload)
        """;

    /// <summary>Runs one command.</summary>
    /// <param name="args">The command and its options.</param>
    /// <returns>0 when it worked.</returns>
    public static async Task<int> Main(string[] args)
    {
        using var stop = new CancellationTokenSource();
        Console.CancelKeyPress += (_, e) =>
        {
            e.Cancel = true;
            stop.Cancel();
        };

        // The crate bundles: registered BEFORE anything is materialized, or the frontend's dependency on
        // codebrix-gameengine is "no matching package". This one call registers the Graphics bundle (which registers
        // the WebGpu bundle first), the Audio bundle and then the engine's own.
        GameEngineCrates.Register();

        var root = FindSampleRoot();
        var frontend = new PlatformFrontend(CreateOptions(root, Console.Out));
        var configuration = args.Contains("--debug") ? FrontendConfiguration.Debug : FrontendConfiguration.Release;
        try
        {
            switch (args.FirstOrDefault())
            {
                case "check":
                    var report = await frontend.CheckPrerequisitesAsync(stop.Token);
                    foreach (var item in report.Items)
                    {
                        Console.WriteLine($"  {item.Kind,-12} {item.Status,-8} {item.Message}");
                    }

                    return report.Items.All(i => i.Status != PrerequisiteStatus.Missing) ? 0 : 1;

                case "generate":
                    await MaterializeAsync(frontend, stop.Token);
                    return 0;

                case "build":
                    await BuildAsync(frontend, root, configuration, stop.Token);
                    return 0;

                case "run":
                    await BuildAsync(frontend, root, configuration, stop.Token);
                    return Run("dotnet", $"run --project \"{BackendProject(root)}\" --configuration Release --no-launch-profile --urls {Url}", root);

                case "serve":
                    await MaterializeAsync(frontend, stop.Token);
                    return await frontend.ServeAsync(stop.Token);

                default:
                    Console.WriteLine(Usage);
                    return args.Length == 0 ? 0 : 2;
            }
        }
        catch (FrontendBuildException exception)
        {
            Console.Error.WriteLine();
            Console.Error.WriteLine(exception.Message);
            return 1;
        }
    }

    /// <summary>
    /// The sample's one frontend application, frontend/, without a name: it is served at the site root, and the
    /// backend answers every path its API does not with the application's page.
    /// </summary>
    /// <param name="root">The sample's folder.</param>
    /// <param name="output">Where progress is written.</param>
    /// <returns>The options for the platform's FrontendBuilder.</returns>
    public static PlatformFrontendOptions CreateOptions(string root, TextWriter output) => new PlatformFrontendOptions
    {
        FrontendDirectory = Path.Combine(root, "frontend"),
        BackendProjectPath = BackendProject(root),
        CrateMode = CrateMode.PlatformCratesOnly,
        ServeFeatures = { "devtools" },
        Output = output,
    };

    /// <summary>
    /// The notices of the built site: the platform's crates, the crates of every bundle compiled into the
    /// application's WebAssembly (WebGpu, Graphics, Audio, GameEngine), and the sample's own THIRD-PARTY-NOTICES.txt
    /// (the Kenney packs whose pictures, fonts and sounds the site serves).
    /// </summary>
    /// <param name="root">The sample's folder.</param>
    /// <returns>The text.</returns>
    public static string SiteNotices(string root)
        => string.Join(
            "\n\n\n",
            PlatformCrates.ReadNotices(),
            WebGpuCrates.ReadNotices(),
            GraphicsCrates.ReadNotices(),
            AudioCrates.ReadNotices(),
            GameEngineCrates.ReadNotices(),
            File.ReadAllText(Path.Combine(root, "THIRD-PARTY-NOTICES.txt")));

    private static async Task MaterializeAsync(PlatformFrontend frontend, CancellationToken cancellationToken)
    {
        var materialized = await frontend.MaterializeAsync(cancellationToken);
        // What each crate bundle brought: the crates it added to the vendor folder, and the ones the platform or an
        // earlier bundle already carried identically, of which one copy is kept.
        foreach (var bundle in materialized.CrateBundles)
        {
            Console.WriteLine($"  crate bundle \"{bundle.Name}\" from {bundle.Origin}: {bundle.AddedCrates.Count} crates added, {bundle.SharedCrates.Count} shared");
            Console.WriteLine("    added:  " + string.Join(", ", bundle.AddedCrates));
            Console.WriteLine("    shared: " + string.Join(", ", bundle.SharedCrates));
        }
    }

    /// <summary>
    /// Builds the application into the backend project's frontend-built folder, and writes the site's notices file
    /// beside it (PlatformFrontend.WriteBuiltFile, with its compressed copies).
    /// </summary>
    private static async Task BuildAsync(PlatformFrontend frontend, string root, FrontendConfiguration configuration, CancellationToken cancellationToken)
    {
        await MaterializeAsync(frontend, cancellationToken);
        var backendDirectory = Path.GetDirectoryName(BackendProject(root));
        var built = await frontend.BuildAsync(configuration, backendDirectory, cancellationToken);
        frontend.WriteBuiltFile(backendDirectory, "THIRD-PARTY-NOTICES.txt", SiteNotices(root), configuration, cancellationToken);
        Console.WriteLine($"  built {built.BuiltFileCount} files into {built.BuiltApplicationDirectory}");
        foreach (var warning in built.CompilerWarnings)
        {
            Console.WriteLine("  COMPILER WARNING: " + warning);
        }
    }

    private static string BackendProject(string root)
        => Path.Combine(root, "backend", "BrixInvaders.Api", "BrixInvaders.Api.csproj");

    /// <summary>
    /// The sample's folder (the one with BrixInvaders.slnx): above the program's own folder, or - when the program was
    /// built elsewhere, with --artifacts-path - the current folder or one above it.
    /// </summary>
    private static string FindSampleRoot()
    {
        foreach (var start in new[] { AppContext.BaseDirectory, Directory.GetCurrentDirectory() })
        {
            for (var directory = new DirectoryInfo(start); directory != null; directory = directory.Parent)
            {
                if (File.Exists(Path.Combine(directory.FullName, "BrixInvaders.slnx")))
                {
                    return directory.FullName;
                }
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with BrixInvaders.slnx) was not found above " + AppContext.BaseDirectory + " or the current folder. Run the build program from inside the sample's folder.");
    }

    private static int Run(string program, string arguments, string workingDirectory)
    {
        using var process = Process.Start(new ProcessStartInfo(program, arguments) { WorkingDirectory = workingDirectory, UseShellExecute = false });
        process.WaitForExit();
        return process.ExitCode;
    }
}
