# CodeBrix.WebPlatform.GameEngine Blueprints: Backends, assets and the build

These recipes cover the game samples' side of a CodeBrix.WebPlatform
application that is not the game: the .NET solution, the build program, the
crate bundles the frontend is built from, the backend and the files it serves.
A sample keeps its .NET projects in their own solution - one web project, plain
libraries, an assets assembly, the build program and the tests - with the
frontend outside it. The build program gives every sample the same check,
generate, build, run and serve commands, registers the engine's crate bundle
(and the CardsAndDice chain) before anything is materialized, serves with the
`devtools` feature, and reports what each bundle brought; the frontend's
Cargo.toml names the engine crate and reaches WebGpu and Audio through it.
The backend starts with the two platform calls, a strict Content-Security-Policy
that still lets WebGPU, Web Audio and gamepads work, and compressed file
answers; one wire-declarations file declares the request marker and the file
sources, and the generated client fetches files by name. Game files are served
from one file source on disk or from embedded files with content ETags; large
asset folders are copied beside the output with only their file list embedded,
and optional assets become switches. The last section builds the release
frontend small and writes the built site's notices from every crate bundle
compiled in.

Reach for this file when you are setting up a game application from nothing,
adding the backend files a game needs, or getting a game ready to ship.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Keep a sample's .NET projects in their own solution with Build and Tests folders](#keep-a-samples-net-projects-in-their-own-solution-with-build-and-tests-folders)
- [Keep the backend to one web project and plain libraries in one solution](#keep-the-backend-to-one-web-project-and-plain-libraries-in-one-solution)
- [Turn off the SDK's static web assets when the platform serves the built frontend](#turn-off-the-sdks-static-web-assets-when-the-platform-serves-the-built-frontend)
- [Take an add-in's assets assembly into the backend without its build files](#take-an-add-ins-assets-assembly-into-the-backend-without-its-build-files)
- [Give the build program check, generate, build, run and serve commands](#give-the-build-program-check-generate-build-run-and-serve-commands)
- [Find the sample folder from the build program wherever it was built](#find-the-sample-folder-from-the-build-program-wherever-it-was-built)
- [Reference the host-tools package that matches the build machine](#reference-the-host-tools-package-that-matches-the-build-machine)
- [Register the game engine's crate bundle in the build program before anything is materialized](#register-the-game-engines-crate-bundle-in-the-build-program-before-anything-is-materialized)
- [Register the CardsAndDice bundle chain and serve with the devtools feature](#register-the-cardsanddice-bundle-chain-and-serve-with-the-devtools-feature)
- [Report what each crate bundle brought when the frontend is materialized](#report-what-each-crate-bundle-brought-when-the-frontend-is-materialized)
- [Know what the build writes into the frontend's .cargo folder](#know-what-the-build-writes-into-the-frontends-cargo-folder)
- [Name the engine crate in the frontend's Cargo.toml and reach WebGpu and Audio through it](#name-the-engine-crate-in-the-frontends-cargotoml-and-reach-webgpu-and-audio-through-it)
- [Name the engine, the CardsAndDice crate and the game's own crates in Cargo.toml](#name-the-engine-the-cardsanddice-crate-and-the-games-own-crates-in-cargotoml)
- [Serve a game backend with no controller, a strict CSP and compressed file answers](#serve-a-game-backend-with-no-controller-a-strict-csp-and-compressed-file-answers)
- [Start a backend that adds controllers and an application singleton after the two platform calls](#start-a-backend-that-adds-controllers-and-an-application-singleton-after-the-two-platform-calls)
- [Send a strict Content-Security-Policy that still lets WebGPU, Web Audio and gamepads work](#send-a-strict-content-security-policy-that-still-lets-webgpu-web-audio-and-gamepads-work)
- [Declare the request marker and the file sources in one wire-declarations file](#declare-the-request-marker-and-the-file-sources-in-one-wire-declarations-file)
- [Read the generated file-source client a file source gives the frontend](#read-the-generated-file-source-client-a-file-source-gives-the-frontend)
- [Answer the standard validation and not-found bodies from a controller](#answer-the-standard-validation-and-not-found-bodies-from-a-controller)
- [Declare a file source in one line and fetch its files by name](#declare-a-file-source-in-one-line-and-fetch-its-files-by-name)
- [Serve every game file from one file source on disk](#serve-every-game-file-from-one-file-source-on-disk)
- [Serve embedded files as a file source with content ETags](#serve-embedded-files-as-a-file-source-with-content-etags)
- [Copy a large asset folder beside the output and embed only its file list](#copy-a-large-asset-folder-beside-the-output-and-embed-only-its-file-list)
- [Embed art and fonts under the names the file source serves](#embed-art-and-fonts-under-the-names-the-file-source-serves)
- [Look art up by key from the embedded files](#look-art-up-by-key-from-the-embedded-files)
- [Turn an optional asset into a switch that is on exactly when the file is embedded](#turn-an-optional-asset-into-a-switch-that-is-on-exactly-when-the-file-is-embedded)
- [Keep font and licence files out of line-ending normalisation](#keep-font-and-licence-files-out-of-line-ending-normalisation)
- [Build the release frontend small and keep hot reload out of it](#build-the-release-frontend-small-and-keep-hot-reload-out-of-it)
- [Write the site's notices file from every crate bundle and the game's own art](#write-the-sites-notices-file-from-every-crate-bundle-and-the-games-own-art)
- [Write the built site's notices from every crate bundle compiled in](#write-the-built-sites-notices-from-every-crate-bundle-compiled-in)

## Related blueprints

- [BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md) - the page and the frontend's start that this build produces, and the panes over the canvas
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - loading the files these file sources serve, from the game's side
- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - hosting the game the frontend is built around
- [BLUEPRINTS-BackendGeneratedDocuments.md](BLUEPRINTS-BackendGeneratedDocuments.md) - a backend action that builds a document from a posted record
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - the tests that hold the file sources to what the frontend asks for
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - what the game samples do not show of the backend and the build

---

## Solution and project layout

### Keep a sample's .NET projects in their own solution with Build and Tests folders

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/GameEngineDemo.slnx (one assets test project); CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/CardsAndDiceDemo.slnx (the build program and the backend only)

**When you want this.** A web game has a backend, an assets library, a build
program and tests; the Rust crates are built by the build program, not by the
solution.

**The shape.** A `.slnx` at the sample's root lists the documents under
"Solution Items", the build program under "Build", the two backend projects,
and the test projects under "Tests". The frontend is a cargo crate, not a .NET
project, so it is not in the solution: the build program drives it. The build
program also uses the solution file to find the sample's folder.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/BrixInvaders.slnx -->
<Solution>
  <Folder Name="/Solution Items/">
    <File Path="README.md" />
    <File Path="MAINTAINER-README.txt" />
    <File Path="THIRD-PARTY-NOTICES.txt" />
  </Folder>
  <Folder Name="/Build/">
    <Project Path="build/BrixInvaders.BuildFrontend/BrixInvaders.BuildFrontend.csproj" />
  </Folder>
  <Project Path="backend/BrixInvaders.Api/BrixInvaders.Api.csproj" />
  <Project Path="backend/BrixInvaders.Assets/BrixInvaders.Assets.csproj" />
  <Folder Name="/Tests/">
    <Project Path="tests/BrixInvaders.Api.Tests/BrixInvaders.Api.Tests.csproj" />
    <Project Path="tests/BrixInvaders.Assets.Tests/BrixInvaders.Assets.Tests.csproj" />
  </Folder>
</Solution>
```

**Watch for.**
- The repository's root solution does NOT include the sample's projects
  (MAINTAINER-README, PURPOSE AND SCOPE): build and test it with
  `dotnet build BrixInvaders.slnx` and `dotnet test --solution BrixInvaders.slnx`.
- A sample with no .NET tests keeps no Tests folder: CardsAndDiceDemo's
  solution holds only the build program and the backend, and its checks run in
  the browser (see the walkthrough recipes in
  BLUEPRINTS-TestingGames-InPageSelfTests.md).

**See also.** "Keep the backend to one web project and plain libraries in one
solution"; "Find the sample folder from the build program wherever it was
built".

### Keep the backend to one web project and plain libraries in one solution

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite (backend/libs)

**When you want this.** The backend has real work besides answering requests - embedded art and
fonts, a document builder - and you want that work testable without a web host and reusable
without ASP.NET.

**The shape.** `backend/GoddessTempleDiscovery.Api` is the only Web SDK project.
`GoddessTempleDiscovery.Assets` references only the platform's Core package (the file-source
interface and the contract attributes); `GoddessTempleDiscovery.Journal` references the PDF
library and the assets project. Each library has its own test project. The build program sits
in its own solution folder; the sample's solution is separate from the repository's.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/GoddessTempleDiscovery.slnx -->
<Solution>
  <Folder Name="/Solution Items/">
    <File Path="README.md" />
    <File Path="MAINTAINER-README.txt" />
    <File Path="THIRD-PARTY-NOTICES.txt" />
    <File Path="backend/GoddessTempleDiscovery.Assets/Art/ART-LICENSE.md" />
  </Folder>
  <Folder Name="/Build/">
    <Project Path="build/GoddessTempleDiscovery.BuildFrontend/GoddessTempleDiscovery.BuildFrontend.csproj" />
  </Folder>
  <Project Path="backend/GoddessTempleDiscovery.Api/GoddessTempleDiscovery.Api.csproj" />
  <Project Path="backend/GoddessTempleDiscovery.Assets/GoddessTempleDiscovery.Assets.csproj" />
  <Project Path="backend/GoddessTempleDiscovery.Journal/GoddessTempleDiscovery.Journal.csproj" />
  <Folder Name="/Tests/">
    <Project Path="tests/GoddessTempleDiscovery.Api.Tests/GoddessTempleDiscovery.Api.Tests.csproj" />
    <Project Path="tests/GoddessTempleDiscovery.Assets.Tests/GoddessTempleDiscovery.Assets.Tests.csproj" />
    <Project Path="tests/GoddessTempleDiscovery.Journal.Tests/GoddessTempleDiscovery.Journal.Tests.csproj" />
  </Folder>
</Solution>
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/GoddessTempleDiscovery.Journal.csproj -->
  <!--
    THE FIELD JOURNAL: the wire contract of the record the frontend sends (Contracts/), its checks
    (FieldJournalValidator, FieldJournalLimits) and the PDF built from it (JournalPdfBuilder, with the art drawn as
    vectors by Pdf/SvgToPdf and Pdf/SvgPathToPdf and the fonts embedded as subsets through Pdf/JournalFonts). A plain
    library: no ASP.NET of any kind; the backend (GoddessTempleDiscovery.Api) calls it.
  -->
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/GoddessTempleDiscovery.Journal.csproj -->
  <ItemGroup>
    <!-- The art and the fonts (and, through it, the platform's Core: the contract attributes). -->
    <ProjectReference Include="..\GoddessTempleDiscovery.Assets\GoddessTempleDiscovery.Assets.csproj" />
  </ItemGroup>
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/GoddessTempleDiscovery.Assets.csproj -->
    <!--
      The platform's Core ONLY: the file-source interface (CodeBrix.WebPlatform.Core.FileSources) and the contract
      attributes. No ASP.NET of any kind in this assembly: the backend (GoddessTempleDiscovery.Api) is the one web
      application of the sample.
    -->
```

**Watch for.**
- The contract types of the document request live in the Journal library, not in
  the Api project, because the library and its tests need them; they only need
  the Core package's attributes (`[WireRequired]`, `[WireOptional]`), which the
  assets project brings along.
- MAINTAINER-README.txt states the rule plainly: "NO ASP.NET outside
  backend/GoddessTempleDiscovery.Api: the assets and the journal projects are
  plain libraries."
- The repository's root solution does not include the sample; build and test
  it with `dotnet build GoddessTempleDiscovery.slnx` and
  `dotnet test --solution GoddessTempleDiscovery.slnx`.

### Turn off the SDK's static web assets when the platform serves the built frontend

**When you want this.** The build program writes the built frontend into the backend project's
`frontend-built/` folder and the Backend package serves it; the Web SDK's own static-web-assets
layer would serve something else in a development or test host.

**The shape.** One property in the backend's project file, with the reason beside it.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/GoddessTempleDiscovery.Api.csproj -->
    <!--
      The built frontend application is build output in frontend-built/ (written by the build program; it ignores
      itself in git), which the Backend package serves and carries into the build and publish output. The SDK's
      static-web-assets layer is switched off so that a development or test host serves exactly that folder.
    -->
    <StaticWebAssetsEnabled>false</StaticWebAssetsEnabled>
```

### Take an add-in's assets assembly into the backend without its build files

**When you want this.** An add-in package (here CardsAndDice) carries both an assets assembly
with a file source for the backend and build files that copy crate archives beside a build
program. The backend needs only the first.

**The shape.** The same package is referenced twice in the sample: by the build program
normally, and by the backend with `ExcludeAssets="build;buildTransitive"`. The three project
files that name platform packages each declare the same version property, kept at one value.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/GoddessTempleDiscovery.Api.csproj -->
<ItemGroup>
  <!-- The platform's backend library; it brings CodeBrix.WebPlatform.Core with it. -->
  <PackageReference Include="CodeBrix.WebPlatform.Backend" Version="..." />
</ItemGroup>

<ItemGroup>
  <!-- The game's art and fonts, with their file source. -->
  <ProjectReference Include="..\GoddessTempleDiscovery.Assets\GoddessTempleDiscovery.Assets.csproj" />
  <!-- The Field Journal: the record's contract, its checks and the PDF. -->
  <ProjectReference Include="..\GoddessTempleDiscovery.Journal\GoddessTempleDiscovery.Journal.csproj" />
  <!--
    The CardsAndDice package for its ASSETS assembly (the card, dice and symbol artwork, the five sounds and the
    catalog as embedded files, and the file source that serves them - WireDeclarations.cs registers it). Its build
    files are left out: they copy crate archives beside a BUILD PROGRAM, which a backend does not need.
  -->
  <PackageReference Include="CodeBrix.WebPlatform.GameEngine.CardsAndDice" Version="..." ExcludeAssets="build;buildTransitive" />
</ItemGroup>
```

The project file is the source of truth for the package identifiers and versions.

**Watch for.**
- MAINTAINER-README.txt: the sample takes the repository's own CardsAndDice package as a
  PACKAGE, never as a project reference into `src/`, "exactly as any application takes it", and
  only versions nuget.org already serves (no local feed).

## The build program

### Give the build program check, generate, build, run and serve commands

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/build/BrixInvaders.BuildFrontend/Program.cs; CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs; CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs (the same program; only the registration call, the sample's name and the port differ); CodeBrix.WebPlatform/samples/WorkSite/build

**When you want this.** A sample or application that a developer drives from one command line:
check the machine, write the generated code and crates, build into the backend, run the
backend, or serve with hot reload.

**The shape.** A static `Program` with a usage text, a cancellation source wired to Ctrl+C
(`e.Cancel = true`, then the token passed to every step is cancelled), and a switch on the
first argument. Each command is one or two `PlatformFrontend` calls. `--debug` selects the
debug configuration (much faster to compile). `FrontendBuildException` is printed as its
message with exit code 1, so the developer sees the builder's explanation rather than a stack
trace. `run` builds and then starts the backend with `dotnet run` on a fixed URL; `serve` runs
`dx serve` with the `devtools` feature the options name in `ServeFeatures`. The sample's
folder is found by walking up to the `.slnx` file (see "Find the sample folder from the build
program wherever it was built").

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs
    private const string Url = "http://localhost:5270";

    private const string Usage = """
        Usage: dotnet run --project build/GameEngineDemo.BuildFrontend -- <command>

          check            say what this machine has and what it lacks for a build
          generate         write the generated client code, the shared crate and the crates (the
                           platform's and the engine's bundles) into the frontend (after this, plain
                           cargo works there)
          build [--debug]  generate, then build the frontend into the backend project's
                           frontend-built folder
          run [--debug]    build, then start the backend (http://localhost:5270/)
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
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs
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
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs
    private static int Run(string program, string arguments, string workingDirectory)
    {
        using var process = Process.Start(new ProcessStartInfo(program, arguments) { WorkingDirectory = workingDirectory, UseShellExecute = false });
        process.WaitForExit();
        return process.ExitCode;
    }
```

**Watch for.**
- `check` installs nothing: it reports what this machine has and what it lacks for a build
  (MAINTAINER-README, BUILDING AND RUNNING THE SAMPLE).
- On a fresh clone the frontend does not compile until `generate` (or `build`) has written
  `src/generated`, `platform/`, `.cargo/` and `assets/generated/`.
- Restart the backend after a new frontend build: it reads the manifest once, when it starts
  (MAINTAINER-README).
- `run` starts the backend in Release with `--no-launch-profile` and a fixed URL, so the
  address the README gives is the address that opens.
- The backend alone, on the last build, runs from its own folder (its content root, where
  `frontend-built/` is): `dotnet run -c Release --no-launch-profile --urls <the same URL>`
  (MAINTAINER-README, BUILDING AND RUNNING THE SAMPLE).

**See also.** "Register the game engine's crate bundle in the build program before anything
is materialized"; "Reference the host-tools package that matches the build machine".

### Find the sample folder from the build program wherever it was built

**When you want this.** The build program may run from its own `bin/` folder or be built
elsewhere with `--artifacts-path`; it needs the sample's root to find the frontend and the
backend project.

**The shape.** Walk up from `AppContext.BaseDirectory`, then from the current directory, until a
folder holds the sample's `.slnx`; otherwise explain what to do.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs
    private static string BackendProject(string root)
        => Path.Combine(root, "backend", "GoddessTempleDiscovery.Api", "GoddessTempleDiscovery.Api.csproj");

    /// <summary>
    /// The sample's folder (the one with GoddessTempleDiscovery.slnx): above the program's own folder, or - when the
    /// program was built elsewhere, with --artifacts-path - the current folder or one above it.
    /// </summary>
    private static string FindSampleRoot()
    {
        foreach (var start in new[] { AppContext.BaseDirectory, Directory.GetCurrentDirectory() })
        {
            for (var directory = new DirectoryInfo(start); directory != null; directory = directory.Parent)
            {
                if (File.Exists(Path.Combine(directory.FullName, "GoddessTempleDiscovery.slnx")))
                {
                    return directory.FullName;
                }
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with GoddessTempleDiscovery.slnx) was not found above " + AppContext.BaseDirectory + " or the current folder. Run the build program from inside the sample's folder.");
    }
```

### Reference the host-tools package that matches the build machine

**Also seen in.** every CodeBrix.WebPlatform sample build program

**When you want this.** `dx` and `wasm-bindgen` are native programs, shipped as one package per
operating system and architecture; the build program should take only the one for the machine
it runs on.

**The shape.** One conditional `ItemGroup` per platform in the build program's project file,
using `IsOSPlatform` and the process architecture; the package copies its programs beside the
build program. The FrontendBuilder and the add-in package are ordinary references.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/GoddessTempleDiscovery.BuildFrontend.csproj -->
<ItemGroup>
  <!--
    CodeBrix.WebPlatform.FrontendBuilder brings Core, BackendMapper, WasmShrink (wasm-opt), CodeBrix.LibGit2 and
    CodeBrix.RustTools with it, and copies the platform's crates beside this program (frontend-crates/).
  -->
  <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder" Version="..." />
</ItemGroup>

<ItemGroup>
  <PackageReference Include="CodeBrix.WebPlatform.GameEngine.CardsAndDice" Version="..." />
</ItemGroup>

<ItemGroup Condition="$([MSBuild]::IsOSPlatform('Linux')) And '$([System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture)' == 'X64'">
  <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.LinuxX64" Version="..." />
</ItemGroup>
<!-- ... the same for Linux Arm64, Windows X64, macOS Arm64 and macOS X64 ... -->
```

The project file is the source of truth for the package identifiers and versions; the build
program, the backend and the assets project each declare the same platform version property,
kept at one value.

## Crate bundles and the frontend's Cargo.toml

### Register the game engine's crate bundle in the build program before anything is materialized

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/build/BrixInvaders.BuildFrontend/Program.cs (the same call); AGENT-README.txt, THE BUILD PROGRAM SIDE

**When you want this.** Any frontend that uses the game engine. The engine crate
arrives as a crate bundle inside the GameEngine package, and the FrontendBuilder
puts it into the frontend's vendor folder only if the build program registered
the bundle first. Registering the engine also registers the WebGpu, Graphics and
Audio bundles it builds on, so the frontend gets every crate under the engine
with one call.

**The shape.** The build program references the FrontendBuilder, the GameEngine package and the
host-tools package of the machine. `Main` calls `GameEngineCrates.Register()` before it makes
the `PlatformFrontend`; every command (generate, build, run, serve) then materializes with the
bundles in place. After materializing, `MaterializeResult.CrateBundles` says what each bundle
added (see "Report what each crate bundle brought when the frontend is materialized").

**Code.**

The project file references the engine package from the build program, and only there. The
application's own project file is the source of truth for the exact packages and versions:

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/GameEngineDemo.BuildFrontend.csproj -->
<ItemGroup>
  <!--
    CodeBrix.WebPlatform.FrontendBuilder brings Core, BackendMapper, WasmShrink (wasm-opt), CodeBrix.LibGit2 and
    CodeBrix.RustTools with it, and copies the platform's crates beside this program (frontend-crates/).
  -->
  <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder" Version="..." />
  <!--
    The engine crate (codebrix-gameengine) as a crate bundle, and through the package's own dependencies the
    WebGpu, Graphics and Audio bundles it builds on: each package copies its archive and notices beside this program,
    and Program registers them (GameEngineCrates.Register()) before materializing.
  -->
  <PackageReference Include="CodeBrix.WebPlatform.GameEngine" Version="..." />
</ItemGroup>

<!-- dx and wasm-bindgen: the host-tools package of the machine this program is built and run on. -->
<ItemGroup Condition="$([MSBuild]::IsOSPlatform('Linux')) And '$([System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture)' == 'X64'">
  <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.LinuxX64" Version="..." />
</ItemGroup>
<!-- ... one ItemGroup each for Linux Arm64, Windows x64, macOS Arm64 and macOS x64 -->
```

The registration comes first in `Main`:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs
        // The crate bundles: registered BEFORE anything is materialized, or the frontend's dependency on
        // codebrix-gameengine is "no matching package". The engine's Register() registers the WebGpu, Graphics and
        // Audio bundles first.
        GameEngineCrates.Register();

        var root = FindSampleRoot();
        var frontend = new PlatformFrontend(CreateOptions(root, Console.Out));
        var configuration = args.Contains("--debug") ? FrontendConfiguration.Debug : FrontendConfiguration.Release;
```

The options name the one frontend and the backend project; `CrateMode.PlatformCratesOnly`
means every crate comes from the vendored folder and cargo never goes to the network:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs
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
```

**Watch for.**
- Register before `MaterializeAsync`, or the frontend's `codebrix-gameengine = "..."`
  dependency is "no matching package" (AGENT-README, COMMON PITFALLS).
- Nothing registers itself: a package that is only referenced adds no crate
  (AGENT-README, THE BUILD PROGRAM SIDE). Calling `Register()` again, or after
  the Graphics or Audio registration, changes nothing.
- Reference the engine package from the build program, not the backend: the package copies
  its crate archive beside the program that references it.
- The engine package pins the WebGpu, Graphics and Audio packages exactly, so they need no
  version of their own. Use it with the FrontendBuilder of the platform version it pins, or
  NuGet reports a version conflict at restore. The sample declares the same platform version
  property in the build program, the backend and the assets project, and takes the engine as
  a package, never as a project reference into the repository's `src/`, exactly as an
  application does (MAINTAINER-README, THE PACKAGES).
- On a fresh clone the frontend does not compile until `generate` has written
  `src/generated`, `platform/`, `.cargo/` and `assets/generated/`; after it, plain cargo works
  in the frontend folder. The `.cargo/config.toml` the builder writes points crates.io at
  `platform/vendor`, sets `offline = true` and patches the shared crate by name.
- A new engine package whose crate changed under the same crate version needs no clean-up
  by hand: `MaterializeAsync` makes cargo forget the compiled copy in the frontend's
  `target/` folder, so the next build compiles that crate again, and it names the crate in
  `MaterializeResult.RecompiledCrates` (the CodeBrix.WebPlatform AGENT-README,
  FRONTENDBUILDER API REFERENCE, STEP 2 - MaterializeAsync).

**See also.** "Register the CardsAndDice bundle chain and serve with the
devtools feature"; "Write the site's notices file from every crate bundle and
the game's own art"; AGENT-README.txt, THE BUILD PROGRAM SIDE.

### Register the CardsAndDice bundle chain and serve with the devtools feature

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs (the same registration call)

**When you want this.** The frontend depends on crates that come in NuGet packages (the game
engine, CardsAndDice, WebGpu, Graphics, Animation, Audio), and you want `serve` to run with
hot reload while every other command builds without it.

**The shape.** `CardsAndDiceCrates.Register()` FIRST - it registers the CardsAndDice bundle and
every bundle it builds on - then a `PlatformFrontend` over options naming the frontend folder,
the backend project, `CrateMode.PlatformCratesOnly` and `ServeFeatures = { "devtools" }`. The
commands around it are the ones in "Give the build program check, generate, build, run and
serve commands". This sample's `MaterializeAsync` also refuses, with a
`FrontendBuildException`, to run when the frontend's `Cargo.toml` is missing.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs
/// <summary>
/// The build program of the GoddessTempleDiscovery sample. It registers the crate bundles the game is built on -
/// <c>CardsAndDiceCrates.Register()</c>, which registers the game engine's (and through it the WebGpu, Graphics and
/// Audio bundles) and the Animation bundle first - tells the platform's FrontendBuilder about the sample's one frontend
/// application (served at the site root), and lets it check the machine, materialize it, build it into the backend
/// project's frontend-built folder, or serve it with hot reload.
/// </summary>
public static class Program
```

The first thing `Main` does, before the options and the command switch:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs
        // The crate bundles: registered BEFORE anything is materialized, or the frontend's dependencies on them are
        // "no matching package". One call registers the CardsAndDice crate and every bundle it builds on.
        CardsAndDiceCrates.Register();
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs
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

    private static async Task MaterializeAsync(PlatformFrontend frontend, string root, CancellationToken cancellationToken)
    {
        if (!File.Exists(Path.Combine(root, "frontend", "Cargo.toml")))
        {
            throw new FrontendBuildException("The sample's frontend application (frontend/Cargo.toml) is missing: there is nothing to materialize.");
        }

        var materialized = await frontend.MaterializeAsync(cancellationToken);
        // What each crate bundle brought: the crates it added to the vendor folder, and the ones already carried
        // identically, of which one copy is kept.
        foreach (var bundle in materialized.CrateBundles)
        {
            Console.WriteLine($"  crate bundle \"{bundle.Name}\" from {bundle.Origin}: {bundle.AddedCrates.Count} crates added, {bundle.SharedCrates.Count} shared");
        }
    }
```

**Watch for.**
- Registration before materializing is not optional: the comment says the frontend's
  dependencies on the bundles are otherwise "no matching package". One call covers the chain;
  calling it again changes nothing.
- `ServeFeatures` is used only by `ServeAsync`, which passes it to `dx serve` as
  `--features devtools`; the frontend's `devtools` feature turns on `dioxus/devtools`. Builds
  for `build` and `run` never enable it (see "Build the release frontend small and keep hot
  reload out of it").
- `CrateMode.PlatformCratesOnly` writes a `.cargo/config.toml` that replaces crates.io with the
  vendored folder and sets cargo offline (build output; the frontend's `.cargo/` ignores itself).

**See also.** "Register the game engine's crate bundle in the build program before anything
is materialized"; "Report what each crate bundle brought when the frontend is materialized".

### Report what each crate bundle brought when the frontend is materialized

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs; CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/build/BrixInvaders.BuildFrontend/Program.cs (also prints the shared crates); CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs (counts only)

**When you want this.** You want the generate step to say which crates each registered
bundle added to the vendored folder and which it shared with the platform or an earlier
bundle - handy when a dependency is unexpectedly missing or duplicated.

**The shape.** `MaterializeAsync` returns the materialization result; its `CrateBundles`
list carries each bundle's name, origin, added crates and shared crates.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs
    private static async Task MaterializeAsync(PlatformFrontend frontend, CancellationToken cancellationToken)
    {
        var materialized = await frontend.MaterializeAsync(cancellationToken);
        // What each crate bundle brought: the crates it added to the vendor folder, and the ones the platform (or an
        // earlier bundle) already carried identically, of which one copy is kept.
        foreach (var bundle in materialized.CrateBundles)
        {
            Console.WriteLine($"  crate bundle \"{bundle.Name}\" from {bundle.Origin}: {bundle.AddedCrates.Count} crates added, {bundle.SharedCrates.Count} shared");
            Console.WriteLine("    added:  " + string.Join(", ", bundle.AddedCrates));
        }
    }
```

### Know what the build writes into the frontend's .cargo folder

**Also seen in.** every CodeBrix.WebPlatform sample's frontend

**When you want this.** Understanding why plain `cargo` works in the frontend folder after
`generate`, and why it never reaches the network.

**The shape.** The FrontendBuilder writes `.cargo/config.toml` from the build program's
`CrateMode` every time the frontend is materialized. With `PlatformCratesOnly`, crates.io is
replaced by the vendored folder, cargo is offline, and the platform's shared crate is
patched by name so a path crate of the application's own gets the same copy. The folder's
`.gitignore` ignores everything in it, itself included. This is generated output, shown
here only so the reader knows what it holds:

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/.cargo/config.toml
[source.crates-io]
replace-with = "codebrix-webplatform-crates"

[source.codebrix-webplatform-crates]
directory = "platform/vendor"

[net]
offline = true

[patch.crates-io]
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
codebrix-webplatform-types = { path = "platform/codebrix-webplatform/types" }
```

**Watch for.** The same "written by the build, ignore everything" `.gitignore` sits in
`assets/generated/` and `src/generated/`; on a fresh clone run `generate` before `cargo`.

### Name the engine crate in the frontend's Cargo.toml and reach WebGpu and Audio through it

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/Cargo.toml (which also names its browser-free game crate and its rules crate by path, `crates/brixinvaders-game` and `crates/brixinvaders-rules`)

**When you want this.** A frontend that hosts games. The engine re-exports the crates it builds
on, so the frontend names one crate and still reaches the WebGpu and Audio APIs (to decode an
image, or to read the audio engine's state).

**The shape.** `codebrix-gameengine` at the version the package's archive carries; the shared
platform crate by path (written by the build program); dioxus with the platform's features;
web-sys only for the few browser calls the application makes itself. Elsewhere in the code,
`codebrix_gameengine::browser::codebrix_audio` and `codebrix_gameengine::browser::codebrix_webgpu`
are the re-exports. The project file is the source of truth for versions.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport), written into `platform/` by the build program;
# the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "router", "document", "mounted", "asset"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
# The game engine, from the CodeBrix.WebPlatform.GameEngine package's crate bundle (the build program registers it,
# and with it the WebGpu, Graphics and Audio bundles it builds on; their crates are reached through the engine's
# re-exports, `codebrix_gameengine::browser::{codebrix_webgpu, codebrix_webgpu_graphics, codebrix_audio}`).
codebrix-gameengine = "..."
# The browser bindings, at the versions the platform's crate set carries: the page's address (query switches), the
# title the self-test writes its result into, timers, and the gamepad page's live read-out of real pads.
web-sys = { version = "...", features = ["AudioContext", "AudioContextState", "BaseAudioContext", "CanvasRenderingContext2d", "Document", "DomRect", "Element", "Gamepad", "GamepadButton", "GamepadHapticActuator", "GamepadEffectParameters", "GamepadHapticEffectType", "GamepadMappingType", "HtmlCanvasElement", "HtmlElement", "ImageData", "Location", "Navigator", "Performance", "Window", "console"] }
js-sys = "..."
wasm-bindgen = "..."
wasm-bindgen-futures = "..."

[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]
```

The re-exports in use:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
use codebrix_gameengine::browser::codebrix_audio::browser::{AudioEngine, EngineOptions};
use codebrix_gameengine::browser::{ConsoleLogSink, GameHost, GameHostOptions, HostAudio};
use codebrix_gameengine::logging::{LogLevel, LogSink};
use codebrix_gameengine::draw::ImageRegion;
use codebrix_gameengine::music::MusicTransitionQuantize;
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;
use codebrix_gameengine::{EngineConfiguration, Game};
```

**Watch for.**
- Do not name the WebGpu, Graphics or Audio crates: reach them through the engine's
  re-exports, so the frontend keeps the one copy the bundles provide.
- With `CrateMode.PlatformCratesOnly` a crate that is not in the vendored folder is an error,
  so web-sys, js-sys and wasm-bindgen are pinned at the versions the platform's crate set
  carries.
- The web-sys feature list is only what the application calls itself; the engine's own
  browser use needs nothing here.

**See also.** "Name the engine, the CardsAndDice crate and the game's own crates in
Cargo.toml"; "Build the release frontend small and keep hot reload out of it".

### Name the engine, the CardsAndDice crate and the game's own crates in Cargo.toml

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/Cargo.toml

**When you want this.** A frontend that runs a game on the GameEngine add-in
and its CardsAndDice add-on, with the game split into a rules crate and a
browser-free game crate that the frontend names by path.

**The shape.** The platform's shared crate comes by path from the
materialized `platform/` folder (the build program writes it). The engine and
CardsAndDice crates are named by the exact version their package archives
carry; the build program registers those bundles, and with them the WebGpu,
Graphics, Audio and Animation bundles they build on, which the frontend
reaches through the crates' re-exports. The game's two crates come by path.
The browser bindings are named at the versions the platform's crate set
carries, with only the web-sys features this frontend uses. The project file
is the source of truth for the versions.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport, the browser helpers), written into `platform/` by
# the build program; the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "document", "mounted", "asset"] }
serde = { version = "...", features = ["derive"] }
serde_json = "..."
# The game engine and the cards, from the CodeBrix.WebPlatform.GameEngine and .CardsAndDice packages' crate bundles
# (the build program registers them, and with them the WebGpu, Graphics, Audio and Animation bundles they build on;
# their crates are reached through the re-exports).
codebrix-gameengine = "..."
codebrix-gameengine-cardsanddice = "..."
# The game's own crates: the rules (no dependency at all) and the browser-free game on the table.
goddesstemplediscovery-rules = { path = "crates/goddesstemplediscovery-rules" }
goddesstemplediscovery-game = { path = "crates/goddesstemplediscovery-game" }
# The browser bindings, at the versions the platform's crate set carries: local storage, the page's address, the
# clock, blob addresses for the composed pictures, and the canvas read-back of the self-test.
web-sys = { version = "...", features = ["AudioContext", "AudioContextState", "BaseAudioContext", "Blob", "BlobPropertyBag", "CanvasRenderingContext2d", "Document", "DomRect", "Element", "HtmlCanvasElement", "HtmlElement", "ImageData", "Location", "Performance", "Storage", "Url", "Window", "console"] }
js-sys = "..."
wasm-bindgen = "..."
wasm-bindgen-futures = "..."

[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]
```

The release profile is the size-first one every sample uses (see "Build the
release frontend small and keep hot reload out of it").

The browser-free game crate names the engine, the CardsAndDice crate and the
XML reader by version, and the rules crate by path - but no web-sys, no
Dioxus:

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/Cargo.toml
[dependencies]
goddesstemplediscovery-rules = { path = "../goddesstemplediscovery-rules" }
codebrix-gameengine = "..."
codebrix-gameengine-cardsanddice = "..."
# The XML reader of the platform's crate set (the master copy, brought by the engine): the SVG art is read with it.
roxmltree = "..."
```

**Watch for.**
- `.cargo/config.toml` is build output: it replaces crates.io with the
  vendored folder and sets `offline = true`, so every third-party crate named
  here must be in the platform's crate set or a registered bundle
  (`CrateMode.PlatformCratesOnly`); the game's own crates come by path.
- The same file patches `codebrix-webplatform` by name to the frontend's own
  copy, so a path crate that names it by version gets the same types.
- The game crate is host-tested with `cargo test --offline` from its folder,
  after the build program's `generate` has written `.cargo/config.toml` in
  the frontend folder above it (MAINTAINER-README, THE FRONTEND).

**See also.** "Name the engine crate in the frontend's Cargo.toml and reach
WebGpu and Audio through it"; "Know what the build writes into the frontend's
.cargo folder"; AGENT-README.txt, THE FRONTEND SIDE.

## Backend start-up and security headers

### Serve a game backend with no controller, a strict CSP and compressed file answers

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/backend/GameEngineDemo.Api/Program.cs` and `CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/Program.cs` (the same two calls, CSP and compression, started from `Main` alone); `CodeBrix.WebPlatform/samples/WorkSite/backend/WorkSite.Api/Program.cs` (the two platform calls)

**When you want this.** The backend's only jobs are to host the frontend and
serve the game's files. It keeps nothing (settings and scores live in the
browser), and tests should be able to start it in their own process.

**The shape.** `Program` has a `CreateApplication(args)` that makes the
application without starting it, and `Main` runs it. The platform's two calls
are the whole pipeline. Three options: the Content Security Policy;
`BackendAssembly` pointing at the backend's own assembly so the wire
declarations are found when another program hosts it; and compression of
whole-file answers.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Api/Program.cs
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
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Api/BrixInvaders.Api.csproj -->
    <!--
      The built frontend application is build output in frontend-built/ (written by the build program; it ignores
      itself in git), which the Backend package serves and carries into the build and publish output. The SDK's
      static-web-assets layer is switched off so that a development or test host serves exactly that folder.
    -->
    <StaticWebAssetsEnabled>false</StaticWebAssetsEnabled>
```

**Watch for.**
- `'wasm-unsafe-eval'` is the one relaxation WebAssembly needs; WebGPU, Web
  Audio and gamepads need nothing more because the frontend reaches them from
  its own WebAssembly with no script.
- Compressing file answers is safe here because the files are public and hold
  no user's data; the platform's AGENT-README names the risk otherwise.
- Restart the backend after a new frontend build: it reads the frontend
  manifest once, at start (MAINTAINER-README, BUILDING AND RUNNING).
- The backend needs no knowledge of the game: CardsAndDiceDemo's backend
  serves only the CardsAndDice add-in's file source and the frontend. It
  still calls `AddControllers` and `MapControllers` although it has no
  controller of its own; the file sources and the frontend are served by
  `UsePlatformBackend` alone, as this backend and GameEngineDemo's show.
- `img-src 'self' data:` is enough when the frontend fetches its pictures as
  bytes through the generated client (`connect-src 'self'`) rather than as
  `<img>` sources; a page that shows `blob:` addresses adds `blob:` (see
  "Start a backend that adds controllers and an application singleton after
  the two platform calls").
- The Api tests start the backend through `Program.CreateApplication` (see
  "Start the real backend on a free port in a test and check what it sends" in
  BLUEPRINTS-TestingGames-RulesAndBackendTests.md).

**See also.** "Send a strict Content-Security-Policy that still lets WebGPU,
Web Audio and gamepads work"; "Serve every game file from one file source on
disk".

### Start a backend that adds controllers and an application singleton after the two platform calls

**Also seen in.** `CodeBrix.WebPlatform/samples/WorkSite/backend/WorkSite.Api/Program.cs`

**When you want this.** A backend that serves one frontend at the site root, some file sources
and a few controller actions of its own (here the Field Journal's), with a service those
actions share.

**The shape.** `AddPlatformBackend(options => ...)` before `Build()`, `UsePlatformBackend()`
after it (security headers, the request-marker check, the file sources, the frontend
application), then routing and the controllers. The application's own singleton is registered
like any other service.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Program.cs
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
```

**Watch for.**
- `'wasm-unsafe-eval'` in `script-src` is what lets the browser compile the
  WebAssembly; the rest of the policy keeps scripts, styles and connections to
  the site itself.
- `CompressResponses = ResponseCompression.FileAnswers` compresses the answers
  of `[WireFile]` actions and file sources only (the SVG art and the fonts
  here); JSON answers are not compressed (CodeBrix.WebPlatform AGENT-README.txt,
  COMPRESSING THE BACKEND'S ANSWERS, and THE RISK there). The PDF is compressed
  already, as the comment says.
- With no built frontend the backend still serves the API and the file sources
  and says so in its log (MAINTAINER-README.txt).
- `img-src` adds `blob:` because the panes show cropped pictures as `blob:`
  addresses (see "Crop an SVG picture to its drawn part and show it in a pane as
  a blob address" in BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md).

**See also.** "Serve a game backend with no controller, a strict CSP and compressed file
answers" (the same two calls with no controller); "Keep built documents on an in-memory shelf
for their download" in BLUEPRINTS-BackendGeneratedDocuments.md (the singleton registered here).

### Send a strict Content-Security-Policy that still lets WebGPU, Web Audio and gamepads work

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Api/Program.cs; CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/Program.cs; CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Program.cs

**When you want this.** Any game site. A game needs no script of its own, so the policy can be
the strict one: scripts, styles and connections from the site only, plus `'wasm-unsafe-eval'`
so the browser may compile WebAssembly.

**The shape.** A public constant on `Program`, handed to `AddPlatformBackend`. The frontend uses
WebGPU, Web Audio and the Gamepad API from its own WebAssembly, so nothing more is allowed.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/backend/GameEngineDemo.Api/Program.cs
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come from this site only;
    /// <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly. WebGPU, Web Audio and the Gamepad API
    /// need nothing more: the frontend reaches them from its own WebAssembly, with no script of its own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
```

**Watch for.** `style-src 'self'` forbids inline style attributes: the frontend styles everything
with Tailwind classes (`ui.rs`: "Tailwind classes only: the site's policy allows no inline
styles").

## Wire declarations, the generated client and errors

### Declare the request marker and the file sources in one wire-declarations file

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo; CodeBrix.WebPlatform/samples/WorkSite

**When you want this.** Every backend has assembly-level facts the generated frontend code needs:
the value state-changing requests must carry, and which file sources exist and who may read
them.

**The shape.** One file of `[assembly: ...]` attributes. The platform reads the request marker
back from here and the generated client sends it; each `[WireFileSource]` line serves an
`IFileSource` below `/api/file-sources/<name>` and generates a Rust module
`file_sources::<name>`. A source can come from your own library or from an add-in package.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/WireDeclarations.cs
using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;
using GoddessTempleDiscovery.Assets;

//What this backend declares about itself for the generated frontend code. The request marker: the value every
//state-changing request (the Field Journal's POST) must carry in X-Requested-With; the platform's backend library
//reads it back from here, and the generated client code sends it.
[assembly: WireRequestMarker("GoddessTempleDiscovery")]

//The game's art and fonts (GoddessTempleDiscovery.Assets), served by the platform below
//api/file-sources/goddess-temple, open to everyone; the generated module is file_sources::goddess_temple.
[assembly: WireFileSource(typeof(GoddessTempleFileSource), FileSourceAccess.AllowAnonymous)]

//The CardsAndDice artwork (the card backs, the dice, the sounds), served below api/file-sources/cards-and-dice,
//open to everyone; the generated module is file_sources::cards_and_dice.
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
```

**Watch for.**
- With no `Name` on the line, the platform makes the source's name from the type's name
  (`GoddessTempleFileSource` -> `goddess-temple`); the assets tests pin that with
  `WireFileSourceAttribute.DefaultName`.
- Both sources here are `FileSourceAccess.AllowAnonymous`: the sample has no sign-in.

**See also.** "Read the generated file-source client a file source gives the frontend";
"Test a file source the way the platform will use it" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Read the generated file-source client a file source gives the frontend

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo (its generated file_sources.rs); CodeBrix.WebPlatform/AGENT-README.txt (FILE SOURCES)

**When you want this.** You have declared a file source on the backend and
want to know what the frontend gets to call, so the loader and the stream
helper can be written against it.

**The shape.** When the frontend is built, the BackendMapper reads the
backend's `[assembly: WireFileSource(...)]` line and writes one Rust module
per source into `src/generated/file_sources.rs` (generated code, never
edited): its name, its path, and `url`, `list`, `bytes`, `stream`, `range`
and `stream_from`, each by the file's name in the source. It also writes
`configure_platform()` into `src/generated/mod.rs` with the backend's request
marker. The sample wraps the module in its own `files.rs` so the rest of the
frontend never names it directly.

**Code.** What the generator produces for this backend (generated output,
shown for understanding):

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/generated/file_sources.rs
/// The file source `brix-invaders` (`BrixInvaders.Assets.BrixInvadersFileSource`, open to everyone).
pub mod brix_invaders {
    use super::*;

    /// The source's name, as the backend declares it.
    pub const NAME: &str = "brix-invaders";

    /// The source's address: its list of files, and each file below it.
    pub const PATH: &str = "/api/file-sources/brix-invaders";

    /// The address of a file of the source (open to everyone), for the browser to fetch or show.
    pub fn url(name: &str) -> String {
        // ...
    }

    /// `GET /api/file-sources/brix-invaders` (open to everyone), the files of the source.
    pub async fn list() -> ApiResult<Vec<FileSourceEntry>> {
        // ...
    }

    /// `GET /api/file-sources/brix-invaders/<name>` (open to everyone), the file read as bytes.
    pub async fn bytes(name: &str) -> ApiResult<Vec<u8>> {
        // ...
    }

    /// `GET /api/file-sources/brix-invaders/<name>` (open to everyone), the file's body in pieces as they arrive.
    pub async fn stream(name: &str) -> ApiResult<client::ByteStream> {
        // ...
    }

    /// `GET /api/file-sources/brix-invaders/<name>` (open to everyone), a part of the file, with where it sits and the size of the whole file.
    pub async fn range(name: &str, range: client::ByteRange) -> ApiResult<client::FilePart> {
        // ...
    }

    /// `GET /api/file-sources/brix-invaders/<name>` (open to everyone), the file's body in pieces from a byte offset to its end.
    pub async fn stream_from(name: &str, offset: u64) -> ApiResult<client::ByteStream> {
        // ...
    }
}
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/generated/mod.rs
/// The value the backend demands in `X-Requested-With` on every request that changes state
/// (its `[assembly: WireRequestMarker]`).
pub const REQUEST_MARKER: &str = "BrixInvaders";

/// Sets up the platform's REST and SignalR clients for this backend, in one call. Nothing of the
/// backend needs sign-in, so there is no session to renew. Call it once, on the application's
/// first render (for example in `use_hook`), before any request.
pub fn configure_platform() {
    codebrix_webplatform::configure(PlatformConfig {
        request_marker: Some(REQUEST_MARKER.to_string()),
        ..PlatformConfig::default()
    });
}
```

The sample's own wrapper turns errors into messages that name the file:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/files.rs
/// A file's bytes, or the error's message.
pub async fn bytes(path: &str) -> Result<Vec<u8>, String> {
    brix_invaders::bytes(path).await.map_err(|e| format!("{path}: {}", e.message()))
}

/// The sizes of the source's files, by path (from the source's list).
pub async fn sizes() -> Result<HashMap<String, u64>, String> {
    let list = brix_invaders::list().await.map_err(|e| format!("the list of the game's files: {}", e.message()))?;
    Ok(list.into_iter().map(|f| (f.name, f.length)).collect())
}
```

**Watch for.**
- The module name is the source's name in snake case (`brix-invaders` ->
  `brix_invaders`), and the source's name comes from the type's name unless
  the attribute gives one.
- Each segment of a file name is encoded on its own, so names with `/` work as
  paths.
- An error answer arrives as an `ApiError` carrying the standard problem body;
  `e.message()` gives its text.
- `src/generated/` ignores itself in git; it is rewritten on every build.

**See also.** "Declare the request marker and the file sources in one wire-declarations
file" for the backend line that produces this module.

### Answer the standard validation and not-found bodies from a controller

**When you want this.** Your own check found problems (or the thing asked for is gone), and the
frontend should get the same JSON problem body the platform gives everywhere else, so the
generated client turns it into an `ApiError` with a message.

**The shape.** `new ApiProblemResult(ApiProblems.Validation(dictionary))` for 400
`validation_failed` with errors by field; `ApiProblems.NotFound(title)` for 404 `not_found`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Controllers/JournalController.cs
        var problems = FieldJournalValidator.Validate(record);
        if (problems.Count > 0)
        {
            return new ApiProblemResult(ApiProblems.Validation(problems.ToDictionary(p => p.Key, p => p.Value, StringComparer.Ordinal)));
        }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Controllers/JournalController.cs
        var pdf = _shelf.Find(id);
        if (pdf == null)
        {
            return new ApiProblemResult(ApiProblems.NotFound("There is no such Field Journal (it is kept for a short while only): export it again."));
        }
```

**Watch for.**
- `ApiProblems.Validation` takes a `Dictionary`; the validator returns a read-only dictionary, so
  the controller copies it with an ordinal comparer.
- The not-found title is written for the user ("export it again"), because the frontend shows it.

**See also.** "Check an untrusted record against explicit limits and report
problems by field path" in BLUEPRINTS-BackendGeneratedDocuments.md and "Generate
a PDF on the backend from a record the frontend sends (the whole path)" in
BLUEPRINTS-BackendGeneratedDocuments.md.

## Serving game files through file sources

### Declare a file source in one line and fetch its files by name

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Api/WireDeclarations.cs`, `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/backend/GameEngineDemo.Api/WireDeclarations.cs`, `CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/WireDeclarations.cs` (one source each)

**When you want this.** A named set of files (a game's art and fonts, an
add-in's artwork) served with no controller of your own, fetched by file name.

**The shape.** A class implementing `IFileSource` (a public constructor
without parameters; a list of `FileSourceFile`s with name, content type,
length and strong ETag; a readable, seekable stream per file) and ONE
assembly line on the backend naming it and who may call it. The type may come
from any assembly the backend references: CardsAndDiceFileSource comes from
the CardsAndDice add-in's assets package, so a backend can serve an add-in's
files while knowing nothing about them. The Backend package serves each
source below `/api/file-sources/<name>` (the list as JSON, each file with
ETag, conditional requests and ranges); when the frontend is built, the
generator writes `file_sources.rs` with one module per source: `NAME`,
`PATH`, `url`, `list`, `bytes`, `stream`, `range`, `stream_from`. The
source class itself is in "Serve embedded files as a file source with
content ETags".

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/WireDeclarations.cs
using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;
using GoddessTempleDiscovery.Assets;

//What this backend declares about itself for the generated frontend code. The request marker: the value every
//state-changing request (the Field Journal's POST) must carry in X-Requested-With; the platform's backend library
//reads it back from here, and the generated client code sends it.
[assembly: WireRequestMarker("GoddessTempleDiscovery")]

//The game's art and fonts (GoddessTempleDiscovery.Assets), served by the platform below
//api/file-sources/goddess-temple, open to everyone; the generated module is file_sources::goddess_temple.
[assembly: WireFileSource(typeof(GoddessTempleFileSource), FileSourceAccess.AllowAnonymous)]

//The CardsAndDice artwork (the card backs, the dice, the sounds), served below api/file-sources/cards-and-dice,
//open to everyone; the generated module is file_sources::cards_and_dice.
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
```

What the generator writes into the frontend's `src/generated/` folder (build
output, never edited; one module shown, after the shared entry type and the
address helper the file starts with):

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/generated/file_sources.rs
/// One file of a file source, as the source's `list()` gives it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSourceEntry {
    /// The file's name in its source (`cards/ace-of-spades.svg`): what the functions take.
    pub name: String,
    /// The content type it is served with.
    pub content_type: String,
    /// Its size in bytes.
    pub length: u64,
    /// Its strong ETag, with its double quotes, as the file's answers carry it.
    pub etag: String,
    /// When it last changed (an ISO 8601 instant), when the source knows it.
    #[serde(default)]
    pub last_modified: Option<String>,
}

/// The address of a file of a source: the source's address, then each `/`-separated segment of
/// the file's name, encoded on its own.
fn file_address(source_path: &str, name: &str) -> String {
    let mut address = String::from(source_path);
    for segment in name.split('/') {
        address.push('/');
        address.push_str(&encode(segment));
    }
    address
}

/// The file source `cards-and-dice` (`CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.CardsAndDiceFileSource`, open to everyone).
pub mod cards_and_dice {
    use super::*;

    /// The source's name, as the backend declares it.
    pub const NAME: &str = "cards-and-dice";

    /// The source's address: its list of files, and each file below it.
    pub const PATH: &str = "/api/file-sources/cards-and-dice";

    /// The address of a file of the source (open to everyone), for the browser to fetch or show.
    pub fn url(name: &str) -> String {
        file_address(PATH, name)
    }

    /// `GET /api/file-sources/cards-and-dice` (open to everyone), the files of the source.
    pub async fn list() -> ApiResult<Vec<FileSourceEntry>> {
        client::send_json(Method::GET, PATH, None, Auth::Public).await
    }

    /// `GET /api/file-sources/cards-and-dice/<name>` (open to everyone), the file read as bytes.
    pub async fn bytes(name: &str) -> ApiResult<Vec<u8>> {
        client::send_bytes(Method::GET, &url(name), None, Auth::Public).await
    }

    /// `GET /api/file-sources/cards-and-dice/<name>` (open to everyone), the file's body in pieces as they arrive.
    pub async fn stream(name: &str) -> ApiResult<client::ByteStream> {
        client::send_stream(Method::GET, &url(name), None, Auth::Public).await
    }

    /// `GET /api/file-sources/cards-and-dice/<name>` (open to everyone), a part of the file, with where it sits and the size of the whole file.
    pub async fn range(name: &str, range: client::ByteRange) -> ApiResult<client::FilePart> {
        client::send_range(Method::GET, &url(name), None, Auth::Public, range).await
    }

    /// `GET /api/file-sources/cards-and-dice/<name>` (open to everyone), the file's body in pieces from a byte offset to its end.
    pub async fn stream_from(name: &str, offset: u64) -> ApiResult<client::ByteStream> {
        client::send_stream_from(Method::GET, &url(name), None, Auth::Public, offset).await
    }
}
```

The frontend wraps the generated functions in a small `files.rs` of its own
(see "Fetch every game file through the generated file-source client" in
BLUEPRINTS-SavesSettingsAndAssets.md); its `game_url` is the generated
`goddess_temple::url`, so an art picture goes straight into an `img`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
                            img { class: "h-[110px] w-[110px] object-contain", src: "{crate::files::game_url(&art.file)}", alt: "{art.title}" }
```

**Watch for.**
- The name is made from the type's name when the line gives none
  (GoddessTempleFileSource is `goddess-temple`, module `goddess_temple`).
- Names are compared exactly, and each `/`-separated segment is URL-encoded
  on its own: use the generated `url(name)` rather than building the address.
- No controller may use an address below /api/file-sources while sources are
  declared.

**See also.** "Read the generated file-source client a file source gives the
frontend"; "Declare the request marker and the file sources in one
wire-declarations file"; the platform's AGENT-README, FILE SOURCES and CORE
API REFERENCE: FILE SOURCES.

### Serve every game file from one file source on disk

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/backend/GameEngineDemo.Assets/GameEngineDemoFileSource.cs` (the same source over the demo's files, with a `.tmx`, `.tsx` and `.json` content type added); `CodeBrix.WebPlatform.Audio/samples/AudioDemo` (serves its sounds from disk)

**When you want this.** A game's files - large, most of
them music - should be served publicly, with ranges for streamed music,
conditional requests and ETags, without embedding them in an assembly and
without writing a controller. The backend has no other job and knows nothing
about the game.

**The shape.** A plain class library (the platform's Core only, no ASP.NET)
holds the files as loose files and a class implementing the platform's
`IFileSource`: list, find, open. One assembly-level line in the backend
declares it; the Backend package makes one instance at start-up, serves it
below `/api/file-sources/<name>`, and BackendMapper generates the Rust module
the frontend calls.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Api/WireDeclarations.cs
using BrixInvaders.Assets;
using CodeBrix.WebPlatform.Core.Mapping;

//What this backend declares about itself for the generated frontend code. The platform's backend
//library reads both lines back from here at start-up, and BackendMapper reads them when the
//frontend is built.

//The value every state-changing request must carry in X-Requested-With (the Backend package's
//check is on; this backend has no such request of its own, but the generated client sends it).
[assembly: WireRequestMarker("BrixInvaders")]

//THE GAME'S FILES: every file of the game's asset manifest, served to anyone below the address
//api/file-sources/brix-invaders (the game asks for its pictures, fonts and sounds before anyone
//could sign in, and nothing in them is private). The generated Rust module is brix_invaders.
[assembly: WireFileSource(typeof(BrixInvadersFileSource), FileSourceAccess.AllowAnonymous)]
```

The source works out each file's length, last-change time and a strong ETag
once, when it is made, reading the files in parallel, and refuses to start
when a listed file is missing:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvadersFileSource.cs
    public BrixInvadersFileSource(string folder)
    {
        ArgumentNullException.ThrowIfNull(folder);
        if (!Directory.Exists(folder))
        {
            throw new InvalidOperationException($"The BrixInvaders files folder '{folder}' is missing. The BrixInvaders.Assets project copies its files into '{FolderName}/' in the output folder of every project that references it.");
        }

        Folder = Path.GetFullPath(folder);
        var names = FileNames;
        var files = new FileSourceFile[names.Count];
        _pathByName = new Dictionary<string, string>(names.Count, StringComparer.Ordinal);
        _fileByName = new Dictionary<string, FileSourceFile>(names.Count, StringComparer.Ordinal);
        foreach (var name in names)
        {
            var path = PathOf(Folder, name);
            if (!File.Exists(path))
            {
                throw new InvalidOperationException($"The BrixInvaders file '{name}' is missing from '{path}'. Build the BrixInvaders.Assets project again: it copies every file it lists.");
            }

            _pathByName.Add(name, path);
        }
```

Every file is then read through once for its tag, several at a time:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvadersFileSource.cs
        Parallel.For(0, names.Count, i => files[i] = Describe(names[i], _pathByName[names[i]]));
        for (var i = 0; i < names.Count; i++)
        {
            _fileByName.Add(names[i], files[i]);
        }

        _files = Array.AsReadOnly(files);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvadersFileSource.cs
    /// <summary>Every file, in ordinal order of name.</summary>
    /// <returns>The files.</returns>
    public IReadOnlyList<FileSourceFile> ListFiles() => _files;

    /// <summary>The file of a name (exact, ordinal), or null when there is none.</summary>
    /// <param name="name">The file's name, such as <c>Music/out-of-the-flood.ogg</c>.</param>
    /// <returns>The file, or null.</returns>
    public FileSourceFile FindFile(string name)
        => name != null && _fileByName.TryGetValue(name, out var file) ? file : null;

    /// <summary>
    /// Opens a file: a read-only, seekable stream at its start, of exactly the file's
    /// <see cref="FileSourceFile.Length"/>. The caller disposes it.
    /// </summary>
    /// <param name="name">The file's name, exactly as listed.</param>
    /// <param name="cancellationToken">Cancels the opening.</param>
    /// <returns>The stream, or null when there is no such file.</returns>
    /// <exception cref="OperationCanceledException"><paramref name="cancellationToken"/> was canceled.</exception>
    public ValueTask<Stream> OpenReadAsync(string name, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        if (name == null || !_pathByName.TryGetValue(name, out var path))
        {
            return new ValueTask<Stream>((Stream)null);
        }

        Stream stream = new FileStream(path, new FileStreamOptions
        {
            Mode = FileMode.Open,
            Access = FileAccess.Read,
            Share = FileShare.Read,
            Options = FileOptions.Asynchronous,
            BufferSize = 0,
        });
        return new ValueTask<Stream>(stream);
    }

    /// <summary>The content type a file is served with, by its name's extension.</summary>
    /// <param name="name">The file's name.</param>
    /// <returns>The content type.</returns>
    internal static string ContentTypeOf(string name)
        => Path.GetExtension(name).ToLowerInvariant() switch
        {
            ".png" => "image/png",
            ".xml" => "application/xml",
            ".ttf" => "font/ttf",
            ".ogg" => "audio/ogg",
            ".txt" => "text/plain; charset=utf-8",
            _ => "application/octet-stream",
        };

    private static FileSourceFile Describe(string name, string path)
    {
        using var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 16, FileOptions.SequentialScan);
        Span<byte> hash = stackalloc byte[32];
        SHA256.HashData(stream, hash);
        var etag = "\"" + Convert.ToHexStringLower(hash.Slice(0, 16)) + "\"";
        var lastModified = new DateTimeOffset(File.GetLastWriteTimeUtc(path), TimeSpan.Zero);
        return new FileSourceFile(name, ContentTypeOf(name), stream.Length, etag, lastModified);
    }
```

The source's name, its address and its generated module all come from the
type's name:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvadersFileSource.cs
    /// <summary>
    /// The source's name when the line gives no <c>Name</c>: <c>brix-invaders</c>, the name the platform makes of this
    /// type's name. Its address is <c>/api/file-sources/brix-invaders</c> and its generated Rust module
    /// <c>brix_invaders</c>.
    /// </summary>
    public const string SourceName = "brix-invaders";
```

**Watch for.**
- `OpenReadAsync` must return a seekable stream at the file's start of exactly
  the listed length (the file-source contract); a `FileStream` with
  `BufferSize = 0` makes a range of a music track one seek.
- Names are exact and ordinal: `kenney/...` is not `Kenney/...`.
- The files must not change while the backend runs; the ETags were computed at
  start-up.
- The ETag is the first 128 bits of the SHA-256, the form of
  `FileSourceFile.ETagFromContent` (MAINTAINER-README, THE ASSETS, which also
  gives the measurements behind choosing disk over embedding).
- `FileSourceAccess.AllowAnonymous`: game art is loaded before anyone could sign
  in, and nothing in it is private.
- A test pins `SourceName` to the name the platform derives
  (`WireFileSourceAttribute.DefaultName(nameof(BrixInvadersFileSource))`), so
  renaming the class cannot silently move the address the frontend calls.
- A name not in the list opens nothing (`null`), which the Backend library
  answers as not found.
- With `CompressResponses = ResponseCompression.FileAnswers`, a WHOLE-file
  answer of a compressible type (the atlas XML, the fonts, the licence texts) is
  compressed and carries a weak ETag; Ogg and PNG are compressed already, and a
  range is never compressed, so the generated `range` and `stream_from` always
  count the file's own bytes (the platform's AGENT-README, FILE SOURCES).
- The engine never fetches: the frontend fetches with the generated client and
  hands the engine bytes (and, for music, a stream source built on the ranged
  functions; see "Stream music from the backend in parts as it plays" in
  BLUEPRINTS-GameSoundAndMusic.md).

**See also.** "Copy a large asset folder beside the output and embed only its
file list"; "Serve a game backend with no controller, a strict CSP and
compressed file answers"; "Serve embedded files as a file source with content
ETags" (the same interface over embedded files).

### Serve embedded files as a file source with content ETags

**When you want this.** The frontend downloads the files through the generated file-source
client (with caching by ETag), and you want the backend's part to be one class with no
controller.

**The shape.** `GoddessTempleFileSource : IFileSource` lists every embedded file as a
`FileSourceFile` (name, content type, length, ETag), finds one by exact name and opens it as a
seekable stream. The index is built once per process in a thread-safe `Lazy` and shared by
every instance the platform makes.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/GoddessTempleFileSource.cs
public sealed class GoddessTempleFileSource : IFileSource
{
    /// <summary>
    /// The source's name when the line gives no <c>Name</c>: <c>goddess-temple</c>, the name the platform makes of this
    /// type's name. Its address is <c>/api/file-sources/goddess-temple</c> and its generated Rust module
    /// <c>goddess_temple</c>.
    /// </summary>
    public const string SourceName = "goddess-temple";

    private static readonly Lazy<FileIndex> SharedIndex = new(FileIndex.Build, LazyThreadSafetyMode.ExecutionAndPublication);

    private readonly FileIndex _index;

    /// <summary>Makes the source; the first instance in a process reads every embedded file once for the ETags.</summary>
    public GoddessTempleFileSource()
    {
        _index = SharedIndex.Value;
    }

    /// <summary>Every embedded file, in ordinal order of name.</summary>
    /// <returns>The files.</returns>
    public IReadOnlyList<FileSourceFile> ListFiles() => _index.Files;

    /// <summary>The file of a name (exact, ordinal), or null when there is none.</summary>
    /// <param name="name">The file's name, such as <c>art/deities/deity-inanna.svg</c>.</param>
    /// <returns>The file, or null.</returns>
    public FileSourceFile FindFile(string name)
        => name != null && _index.ByName.TryGetValue(name, out var file) ? file : null;

    /// <summary>Opens a file: a read-only, seekable stream at its start, of exactly the file's length. The caller disposes it.</summary>
    /// <param name="name">The file's name, exactly as listed.</param>
    /// <param name="cancellationToken">Cancels the opening.</param>
    /// <returns>The stream, or null when there is no such file.</returns>
    /// <exception cref="OperationCanceledException"><paramref name="cancellationToken"/> was canceled.</exception>
    public ValueTask<Stream> OpenReadAsync(string name, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        return new ValueTask<Stream>(name != null && _index.ByName.ContainsKey(name) ? AssetFiles.Open(name) : null);
    }

    /// <summary>The content type a file is served with, by its name's extension.</summary>
    /// <param name="name">The file's name.</param>
    /// <returns>The content type.</returns>
    internal static string ContentTypeOf(string name) => Path.GetExtension(name).ToLowerInvariant() switch
    {
        ".svg" => "image/svg+xml",
        ".ttf" => "font/ttf",
        ".otf" => "font/otf",
        ".md" => "text/markdown; charset=utf-8",
        ".txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };

    private sealed class FileIndex
    {
        private FileIndex(IReadOnlyList<FileSourceFile> files, IReadOnlyDictionary<string, FileSourceFile> byName)
        {
            Files = files;
            ByName = byName;
        }

        internal IReadOnlyList<FileSourceFile> Files { get; }

        internal IReadOnlyDictionary<string, FileSourceFile> ByName { get; }

        internal static FileIndex Build()
        {
            var names = AssetFiles.Names;
            var files = new FileSourceFile[names.Count];
            var byName = new Dictionary<string, FileSourceFile>(names.Count, StringComparer.Ordinal);
            for (var i = 0; i < names.Count; i++)
            {
                var bytes = AssetFiles.ReadBytes(names[i]);
                var file = new FileSourceFile(names[i], ContentTypeOf(names[i]), bytes.Length, FileSourceFile.ETagFromContent(bytes));
                files[i] = file;
                byName.Add(names[i], file);
            }

            return new FileIndex(Array.AsReadOnly(files), byName);
        }
    }
}
```

**Watch for.**
- `FileSourceFile.ETagFromContent(bytes)` gives a strong ETag from the content itself; an
  embedded file has no last-change time, so none is given.
- `OpenReadAsync` returns null for an unknown name and honours the cancellation token before
  opening. The lookup is exact and ordinal: `ART/...` and `../art/...` find nothing (tested).
- `ContentTypeOf` is `internal`; `InternalsVisibleTo.cs` lets the tests reach it.

**See also.** "Declare a file source in one line and fetch its files by name" (the one line
that declares it, and the generated module); "Serve every game file from one file source on
disk" (the same interface over files on disk); "Test a file source the way the platform will
use it" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

## Embedding and copying assets

### Copy a large asset folder beside the output and embed only its file list

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/backend/GameEngineDemo.Assets/GameEngineDemo.Assets.csproj` (one `Files/` folder instead of two, the same target)

**When you want this.** The asset files are too large to embed (every compile
would rewrite a huge assembly), but the source should still serve exactly the
files the project was built with - not a stale file an earlier build left in
the output folder.

**The shape.** The assets project turns its `Kenney/` and `Music/` folders
into a custom item with a `ServedName` (the forward-slash path), copies each
to `BrixInvaders.Assets/<ServedName>` in the output and publish folders of
every referencing project, and a target before the build writes the list of
served names to a text file that is embedded as a resource. The file source
reads that resource as its list.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvaders.Assets.csproj -->
  <ItemGroup>
    <None Remove="Kenney\**\*;Music\**\*" />
    <BrixInvadersAsset Include="Kenney\**\*" ServedName="Kenney/$([System.String]::Copy('%(RecursiveDir)').Replace('\', '/'))%(Filename)%(Extension)" />
    <BrixInvadersAsset Include="Music\**\*" ServedName="Music/$([System.String]::Copy('%(RecursiveDir)').Replace('\', '/'))%(Filename)%(Extension)" />
    <None Include="@(BrixInvadersAsset)" Link="$(BrixInvadersAssetFolder)/%(ServedName)" CopyToOutputDirectory="PreserveNewest" CopyToPublishDirectory="PreserveNewest" />
  </ItemGroup>

  <PropertyGroup>
    <!-- The folder below the output folder that holds the copies (BrixInvadersFileSource.FolderName). -->
    <BrixInvadersAssetFolder>BrixInvaders.Assets</BrixInvadersAssetFolder>
  </PropertyGroup>

  <!--
    THE LIST OF FILES, embedded as the resource "brixinvaders-files.txt": one file name per line, exactly the files
    copied above. The source serves exactly these names (a file left behind in an output folder by an earlier build
    is not served), and refuses to start when one of them is missing from the folder.
  -->
  <Target Name="_WriteBrixInvadersFileList" BeforeTargets="BeforeBuild">
    <PropertyGroup>
      <_BrixInvadersFileList>$(IntermediateOutputPath)brixinvaders-files.txt</_BrixInvadersFileList>
    </PropertyGroup>
    <WriteLinesToFile File="$(_BrixInvadersFileList)" Lines="@(BrixInvadersAsset->'%(ServedName)')" Overwrite="true" WriteOnlyWhenDifferent="true" />
    <ItemGroup>
      <EmbeddedResource Include="$(_BrixInvadersFileList)" LogicalName="brixinvaders-files.txt" />
      <FileWrites Include="$(_BrixInvadersFileList)" />
    </ItemGroup>
  </Target>
```

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvaders.Assets.csproj -->
  <ItemGroup>
    <!--
      The platform's Core ONLY: the file-source interface (CodeBrix.WebPlatform.Core.FileSources). No ASP.NET of any
      kind in this assembly: the backend (BrixInvaders.Api) is the one web application of the sample.
    -->
    <PackageReference Include="..." Version="..." />
  </ItemGroup>
```

(The reference is to the platform's Core library; the application's own
project file is the source of truth for the exact package.)

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/backend/BrixInvaders.Assets/BrixInvadersFileSource.cs
    private static string DefaultFolder()
    {
        var location = typeof(BrixInvadersFileSource).Assembly.Location;
        var baseFolder = string.IsNullOrEmpty(location) ? AppContext.BaseDirectory : Path.GetDirectoryName(location);
        return Path.Combine(baseFolder, FolderName);
    }

    private static IReadOnlyList<string> ReadFileNames()
    {
        using var stream = typeof(BrixInvadersFileSource).Assembly.GetManifestResourceStream(FileListResourceName)
            ?? throw new InvalidOperationException($"The embedded list '{FileListResourceName}' is missing from {typeof(BrixInvadersFileSource).Assembly.GetName().Name}.");
        using var reader = new StreamReader(stream);
        var names = new List<string>();
        for (var line = reader.ReadLine(); line != null; line = reader.ReadLine())
        {
            if (line.Length > 0)
            {
                names.Add(line);
            }
        }

        names.Sort(StringComparer.Ordinal);
        return names.AsReadOnly();
    }
```

**Watch for.**
- `WriteOnlyWhenDifferent="true"` keeps the list's timestamp stable, so an
  unchanged list does not force a recompile; the `FileWrites` item lets
  `dotnet clean` remove the generated list.
- The copies travel into the output of every referencing project, the test
  projects included, so the tests read the same files the backend serves.
- `<None Remove=...>` takes the two folders out of the SDK's default `None`
  items before they are added back with a `Link` below the assets folder name.
- The second constructor takes any folder, for a backend that keeps the files
  elsewhere.
- The repository's `.gitattributes` keeps the third-party folder out of
  line-ending normalisation (`-text`), so licence files keep their original
  line endings (MAINTAINER-README, HOW THE KENNEY FILES WERE TAKEN). Each
  copied pack keeps its licence file beside it.

**See also.** "Serve every game file from one file source on disk"; "Keep font
and licence files out of line-ending normalisation".

### Embed art and fonts under the names the file source serves

**Also seen in.** CodeBrix.WebPlatform.GameEngine/src/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets (the add-in's assets assembly)

**When you want this.** A folder tree of files (SVG art, fonts with their licence files) that the
backend serves to the frontend AND reads itself (the PDF draws the art and embeds the fonts),
with no copy step and no files on disk at run time.

**The shape.** `EmbeddedResource` items with a `LogicalName` built from `%(RecursiveDir)`, so the
manifest resource name IS the served file name (`art/deities/deity-inanna.svg`). `AssetFiles`
indexes the manifest once, normalising a Windows backslash, and offers `Contains`, `Open`,
`ReadBytes` and `ResourceNameOf` (for readers that open resources themselves, such as the PDF
library's font resolver).

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/GoddessTempleDiscovery.Assets.csproj -->
    <!--
      The game's art and fonts, embedded in the assembly. The resource name is the file's name in the file source:
      the path below Art/ or Fonts/, with the folder in lower case ("art/deities/deity-inanna.svg",
      "fonts/merriweather/Merriweather-Regular.ttf"); GoddessTempleFileSource serves them under exactly those names,
      ArtCatalog and FontAssets read them for the Field Journal. Art/ holds the SVG files, copied byte for byte from the
      desktop game (publicly available in the CodeBrix.Samples repository, https://github.com/ellisnet/CodeBrix.Samples),
      and ART-LICENSE.md (the desktop game's page, naming this repository as the one whose license applies);
      Fonts/merriweather/ holds Merriweather Regular, Bold and Italic and the
      font repository's OFL.txt, copied byte for byte from CodeBrix.Platform.Fonts.Merriweather (SIL Open Font
      License 1.1 - in the sample only, never in a package); Fonts/noto-sans-cuneiform/ holds Noto Sans Cuneiform and its
      licence file, the application's own font (see MAINTAINER-README.txt). Every file below Fonts/ is embedded and
      served by the same rule.
    -->
    <None Remove="Art\**\*" />
    <None Remove="Fonts\**\*" />
    <EmbeddedResource Include="Art\**\*" LogicalName="art/%(RecursiveDir)%(Filename)%(Extension)" />
    <EmbeddedResource Include="Fonts\**\*" LogicalName="fonts/%(RecursiveDir)%(Filename)%(Extension)" />
  </ItemGroup>
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/AssetFiles.cs
/// <summary>
/// Every file this assembly embeds - the art below <c>art/</c> and the fonts below <c>fonts/</c> - by its FILE NAME,
/// which is the name the file source serves it under: the path below the project's <c>Art/</c> or <c>Fonts/</c> folder
/// with that folder in lower case and <c>/</c> between the parts (<c>art/deities/deity-inanna.svg</c>,
/// <c>fonts/merriweather/Merriweather-Regular.ttf</c>).
/// </summary>
public static class AssetFiles
{
    /// <summary>The first part of the name of every art file.</summary>
    public const string ArtFolder = "art/";

    /// <summary>The first part of the name of every font file and font licence file.</summary>
    public const string FontsFolder = "fonts/";

    private static readonly Lazy<IReadOnlyDictionary<string, string>> Index = new(BuildIndex);

    /// <summary>The assembly the files are embedded in.</summary>
    public static Assembly Assembly => typeof(AssetFiles).Assembly;

    /// <summary>Every file name, in ordinal order.</summary>
    public static IReadOnlyList<string> Names => SortedNames.Value;

    private static readonly Lazy<IReadOnlyList<string>> SortedNames =
        new(() => Index.Value.Keys.OrderBy(n => n, StringComparer.Ordinal).ToArray());

    /// <summary>Whether a file of exactly that name is embedded.</summary>
    /// <param name="name">The file name, such as <c>art/ART-LICENSE.md</c>.</param>
    /// <returns>True when it is.</returns>
    public static bool Contains(string name) => name != null && Index.Value.ContainsKey(name);

    /// <summary>The name of the embedded resource that holds a file (for a reader that opens resources itself).</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The resource name, or null when no file of that name is embedded.</returns>
    public static string ResourceNameOf(string name) =>
        name != null && Index.Value.TryGetValue(name, out var resource) ? resource : null;

    /// <summary>Opens an embedded file as a read-only, seekable stream at its start; the caller disposes it.</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The stream, or null when no file of that name is embedded.</returns>
    public static Stream Open(string name) =>
        name != null && Index.Value.TryGetValue(name, out var resource) ? Assembly.GetManifestResourceStream(resource) : null;

    /// <summary>Reads an embedded file's bytes.</summary>
    /// <param name="name">The file name.</param>
    /// <returns>The bytes.</returns>
    /// <exception cref="KeyNotFoundException">No file of that name is embedded.</exception>
    public static byte[] ReadBytes(string name)
    {
        using var stream = Open(name) ?? throw new KeyNotFoundException($"No file is embedded under the name '{name}'.");
        using var memory = new MemoryStream();
        stream.CopyTo(memory);
        return memory.ToArray();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/AssetFiles.cs
    //The resource names are the file names already (LogicalName in the project file); a resource made on Windows has
    //  a backslash between the folders of its path, which is turned into the "/" the file names use
    private static IReadOnlyDictionary<string, string> BuildIndex()
    {
        var index = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var resource in Assembly.GetManifestResourceNames())
        {
            var name = resource.Replace('\\', '/');
            if (name.StartsWith(ArtFolder, StringComparison.Ordinal) || name.StartsWith(FontsFolder, StringComparison.Ordinal))
            {
                index[name] = resource;
            }
        }

        return index;
    }
```

**Watch for.**
- `None Remove` first, or the SDK also lists the files as `None` items.
- A resource name built on Windows has `\` between folders; the index turns it into `/`, and a
  test asserts no listed name contains a backslash.
- One switch everything else reads - "is this file embedded" - lets an optional asset (the
  cuneiform font) be added or removed by adding or removing a folder.
- The fonts here are the application's own choice, and an application may supply and use
  fonts of its own - that is intended and supported; the libraries use only fonts that ship
  in a CodeBrix.* NuGet package. Merriweather is the font of a CodeBrix font package, taken
  byte for byte from its font repository; Noto Sans Cuneiform is the application's own font,
  which no CodeBrix font package carries. Each keeps its licence file beside it.

**See also.** "Serve embedded files as a file source with content ETags"; "Look art up by key
from the embedded files"; "Turn an optional asset into a switch that is on exactly when the
file is embedded"; "Register embedded fonts with the PDF library so no system font is ever
used" in BLUEPRINTS-BackendGeneratedDocuments.md (the reader that uses `ResourceNameOf`).

### Look art up by key from the embedded files

**When you want this.** Game content names pictures by a short key (`building-limestone-temple`),
while files live in category folders. Both the backend (the PDF) and the frontend (via the file
list) need key -> file name.

**The shape.** `ArtCatalog` builds a key -> file-name index from `AssetFiles.Names` once;
`Contains`, `FileNameOf`, `CategoryOf`, `Open`, `ReadSvg` and the licence notice that travels
with the art.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/ArtCatalog.cs
public static class ArtCatalog
{
    /// <summary>The file name of the art's licence page.</summary>
    public const string LicenseFileName = AssetFiles.ArtFolder + "ART-LICENSE.md";

    private static readonly Lazy<IReadOnlyDictionary<string, string>> Index = new(BuildIndex);

    /// <summary>Every art key, sorted (ordinal).</summary>
    public static IReadOnlyList<string> Keys => Index.Value.Keys.OrderBy(k => k, StringComparer.Ordinal).ToArray();

    /// <summary>Whether <paramref name="key"/> names an embedded picture.</summary>
    /// <param name="key">The key, such as <c>symbol-eight-pointed-star</c>.</param>
    /// <returns>True when it does.</returns>
    public static bool Contains(string key) => key != null && Index.Value.ContainsKey(key);

    /// <summary>The file name of a picture in the file source, such as <c>art/deities/deity-inanna.svg</c>.</summary>
    /// <param name="key">The key.</param>
    /// <returns>The file name.</returns>
    /// <exception cref="KeyNotFoundException">No picture has that key.</exception>
    public static string FileNameOf(string key) => Index.Value[Check(key)];
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/ArtCatalog.cs
    //art/<category>/<key>.svg; a file directly in art/ (the licence page) is no picture
    private static IReadOnlyDictionary<string, string> BuildIndex()
    {
        var index = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var name in AssetFiles.Names)
        {
            if (!name.StartsWith(AssetFiles.ArtFolder, StringComparison.Ordinal) || !name.EndsWith(".svg", StringComparison.Ordinal))
            {
                continue;
            }

            var inner = name.Substring(AssetFiles.ArtFolder.Length, name.Length - AssetFiles.ArtFolder.Length - 4);
            var slash = inner.LastIndexOf('/');
            if (slash <= 0)
            {
                continue;
            }

            index[inner.Substring(slash + 1)] = name;
        }

        return index;
    }
```

**Watch for.**
- A file directly in `art/` (the licence page) is skipped as "no picture".
- Callers check `Contains` first where a key comes from outside (the PDF builder draws nothing
  for an unknown key; `ReadSvg` would throw `KeyNotFoundException`).

### Turn an optional asset into a switch that is on exactly when the file is embedded

**When you want this.** An asset is optional - a large font for one script, here Noto Sans
Cuneiform - and every feature that uses it should degrade on its own when it is absent, with
no configuration to keep in step.

**The shape.** `FontAssets.HasCuneiformFont` is `AssetFiles.Contains(NotoSansCuneiform)`. The
PDF's font registration registers the face only when it is true and records that it did; the
builder sets the signs only then and still prints their reading; the sources page names the font
only then. (The frontend reads the file source's list for the same decision.)

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/FontAssets.cs
/// <remarks>
/// THE CUNEIFORM SWITCH. The Noto Sans Cuneiform folder (<c>Fonts/noto-sans-cuneiform/</c>: the font and its licence
/// file; the application's own font, which no CodeBrix font package carries) is in the sample, so
/// <see cref="HasCuneiformFont"/> is true and the Field Journal here and the card faces in the frontend set the
/// cuneiform lines. Should the folder be missing, the
/// switch turns false by itself and everything that would set a cuneiform line leaves it out (the readings are still
/// printed): the project embeds every file below <c>Fonts/</c>, and the frontend reads the source's list.
/// </remarks>
public static class FontAssets
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/FontAssets.cs
    /// <summary>
    /// THE CUNEIFORM SWITCH: true when Noto Sans Cuneiform (<see cref="NotoSansCuneiform"/>) is embedded. While it is
    /// false, the cuneiform lines are left out.
    /// </summary>
    public static bool HasCuneiformFont => AssetFiles.Contains(NotoSansCuneiform);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
            if (!string.IsNullOrWhiteSpace(card.Cuneiform))
            {
                //Without the cuneiform font the signs are left out; their reading is still printed
                ry = JournalFonts.HasCuneiform ? Cuneiform(card.Cuneiform, record.X + 8, ry + 2, 14) : ry + 2;
                Paragraph(card.CuneiformReading, Font(7.5, XFontStyle.Italic), record.X + 8, ry, record.Width - 16, record.Bottom - 4);
            }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
        var all = entries
            .SelectMany(e => (e.Sources ?? string.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
            .Concat(new[]
            {
                "Art: original vector art of Goddess Temple Discovery, Apache License 2.0.",
                JournalFonts.HasCuneiform ? "Fonts: Merriweather and Noto Sans Cuneiform, SIL Open Font License 1.1." : "Fonts: Merriweather, SIL Open Font License 1.1.",
            })
```

**Watch for.**
- A test pins the switch to the embedded set
  (`FontAssets.HasCuneiformFont.Should().Be(AssetFiles.Names.Contains(...))`), and another
  asserts the sample really carries the font, so a missing folder fails loudly in the tests
  even though the application would run.

### Keep font and licence files out of line-ending normalisation

**When you want this.** Fonts and their licence files must stay byte for byte as they were
supplied - a CodeBrix font package's font as its font repository holds it, the application's
own font as the sample carries it - and one licence file is committed with CRLF endings. A
repository-wide `* text=auto eol=lf` rule would rewrite it.

**The shape.** A `.gitattributes` in the sample folder marks the fonts folder `-text`.

**Code.**

```gitattributes
# From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/.gitattributes
# The fonts and their licence files are kept byte for byte: Merriweather as the
# CodeBrix.Platform.Fonts.Merriweather repository holds it (its licence file is committed with CRLF
# line endings there), and Noto Sans Cuneiform, the application's own font, as this sample carries
# it. No line-ending normalisation for them (the repository's own rule, LF everywhere, covers
# everything else in this sample).
backend/GoddessTempleDiscovery.Assets/Fonts/** -text
```

**Watch for.**
- MAINTAINER-README.txt: OFL fonts live in this sample only, never in a package, and the licence
  file stays beside the font wherever it goes.
- The repository's root `.gitattributes` does the same for the Kenney files of BrixInvaders and
  GameEngineDemo, whose licence files also keep their CRLF endings.

**See also.** "Embed art and fonts under the names the file source serves"; "Copy a large asset
folder beside the output and embed only its file list".

## Release builds and notices

### Build the release frontend small and keep hot reload out of it

**Also seen in.** every CodeBrix.WebPlatform sample's frontend Cargo.toml

**When you want this.** Any frontend crate: a size-first release profile, and Dioxus
devtools only when `dx serve` asks for them.

**The shape.** A `devtools` feature that turns on `dioxus/devtools`, never enabled in a
shipped build, and a release profile with `opt-level = "z"`, LTO, one codegen unit and
`panic = "abort"`, without `strip`.

**Code.**

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/Cargo.toml
[features]
# Hot reload for `dx serve`; never enabled for a build that ships.
devtools = ["dioxus/devtools"]

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# No `strip`: wasm-bindgen needs the custom sections the linker writes; wasm-opt shrinks the file afterwards.
```

**Watch for.**
- No `strip`: wasm-bindgen needs the custom sections the linker writes, and wasm-opt shrinks
  the file afterwards.
- The build program is what switches `devtools` on: its options set
  `ServeFeatures = { "devtools" }`, which `ServeAsync` passes to `dx serve` as
  `--features devtools`; `build` and `run` never pass it.
- Play in a release build (the build program's `build` without `--debug`): a
  debug build is far slower in the browser (AGENT-README, PERFORMANCE TIPS).

**See also.** "Register the CardsAndDice bundle chain and serve with the devtools feature".

### Write the site's notices file from every crate bundle and the game's own art

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs` and `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/build/GameEngineDemo.BuildFrontend/Program.cs` (the bundles' notices only, written in `BuildAsync`)

**When you want this.** The crates compiled into the WebAssembly, and the
third-party art the site serves, each need their notices served with the
site.

**The shape.** The build program joins the platform's crate notices, each
bundle's notices (WebGpu, Graphics, Audio, GameEngine) and the sample's own
THIRD-PARTY-NOTICES.txt, and after building writes the result into the built
site with `PlatformFrontend.WriteBuiltFile`, which also writes its compressed
copies.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/build/BrixInvaders.BuildFrontend/Program.cs
    public static string SiteNotices(string root)
        => string.Join(
            "\n\n\n",
            PlatformCrates.ReadNotices(),
            WebGpuCrates.ReadNotices(),
            GraphicsCrates.ReadNotices(),
            AudioCrates.ReadNotices(),
            GameEngineCrates.ReadNotices(),
            File.ReadAllText(Path.Combine(root, "THIRD-PARTY-NOTICES.txt")));
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/build/BrixInvaders.BuildFrontend/Program.cs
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
```

**Watch for.**
- Fonts and art a game ships are the game's to credit (AGENT-README, NOTICES
  FOR A BUILT SITE): the sample's own notices file lists the art packs whose
  files the site serves.
- List a `ReadNotices()` for every bundle the frontend compiles in, including
  those it reaches only through another bundle (GoddessTempleDiscovery's
  build program adds Animation and CardsAndDice to the list above).
- Compiler warnings come back in `built.CompilerWarnings`; the build programs
  print them rather than failing, so the samples' rule of 0 warnings can be
  kept (GameEngineDemo's MAINTAINER-README, THE RULES).

**See also.** "Write the built site's notices from every crate bundle compiled
in".

### Write the built site's notices from every crate bundle compiled in

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build/GoddessTempleDiscovery.BuildFrontend/Program.cs` (the same seven bundles)

**When you want this.** The built WebAssembly file contains the platform's crates and every
add-in bundle's crates; the site should serve one notices file that names them all.

**The shape.** After `BuildAsync`, the build program joins each bundle's `ReadNotices()`
(platform, WebGpu, Graphics, Audio, GameEngine, Animation, CardsAndDice) and hands the text
to `PlatformFrontend.WriteBuiltFile`, which writes it into the backend's built-frontend
folder with its compressed copies. Unlike the BrixInvaders build program, it does not add
the sample's own THIRD-PARTY-NOTICES.txt to the joined text. It also prints the build's
compiler warnings.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs
    /// <summary>
    /// Builds the application into the backend project's frontend-built folder, and writes the site's notices file
    /// beside it (PlatformFrontend.WriteBuiltFile, with its compressed copies): the platform's crates and those of the
    /// WebGpu, Graphics, Audio, engine, Animation and CardsAndDice bundles are compiled into the application's
    /// WebAssembly. The artwork the site serves is the CardsAndDice package's (its notices name it); the Roboto font
    /// compiled into the frontend is listed in the sample's THIRD-PARTY-NOTICES.txt.
    /// </summary>
    private static async Task BuildAsync(PlatformFrontend frontend, string root, FrontendConfiguration configuration, CancellationToken cancellationToken)
    {
        await MaterializeAsync(frontend, cancellationToken);
        var backendDirectory = Path.GetDirectoryName(BackendProject(root));
        var built = await frontend.BuildAsync(configuration, backendDirectory, cancellationToken);
        var notices = string.Join(
            "\n\n\n",
            PlatformCrates.ReadNotices(),
            WebGpuCrates.ReadNotices(),
            GraphicsCrates.ReadNotices(),
            AudioCrates.ReadNotices(),
            GameEngineCrates.ReadNotices(),
            AnimationCrates.ReadNotices(),
            CardsAndDiceCrates.ReadNotices());
        frontend.WriteBuiltFile(backendDirectory, "THIRD-PARTY-NOTICES.txt", notices, configuration, cancellationToken);
        Console.WriteLine($"  built {built.BuiltFileCount} files into {built.BuiltApplicationDirectory}");
        foreach (var warning in built.CompilerWarnings)
        {
            Console.WriteLine("  COMPILER WARNING: " + warning);
        }
    }
```

**Watch for.**
- The artwork is not compiled into the WebAssembly: it is served from the package's assets
  assembly, and the package's own THIRD-PARTY-NOTICES.txt credits the outside sets
  (`catalog.json`, served with the art, is the per-file manifest with each file's licence).
- A font compiled into the frontend (here Roboto, through `include_bytes!`) is not in any
  bundle's notices: the sample lists it in its own `THIRD-PARTY-NOTICES.txt`, with the OFL
  text in `frontend/assets/fonts/Roboto/OFL.txt` beside the font.

**See also.** "Write the site's notices file from every crate bundle and the
game's own art"; the CardsAndDice AGENT-README, NOTICES FOR A BUILT SITE.
