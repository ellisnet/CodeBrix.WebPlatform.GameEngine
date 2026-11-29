using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.FrontendBuilder.SharedCrate;
using CodeBrix.WebPlatform.WebGpu.Animation;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests.Materialize;

/// <summary>
/// The platform's real MaterializeAsync with this package's bundle registered, against the real
/// platform archive (from the FrontendBuilder package), the real archives of the WebGpu, Graphics,
/// Audio and Animation packages (from their packages) and the real GameEngine and CardsAndDice
/// archives (from this repository's projects). The Materialize itself happens once, in
/// <see cref="MaterializedFrontend"/>; these tests read what it wrote and reported, and build the
/// crate with cargo OFFLINE: the test frontend (which uses the browser part) for wasm32, and the
/// crate's own unit tests on the host. The cargo tests are skipped on a machine without cargo or
/// without the wasm32 target; none needs the network, dx, a browser or a container.
/// </summary>
[Collection(MaterializeCollection.Name)]
public class CardsAndDiceCratesMaterializeTests
{
    private readonly MaterializedFrontend _frontend;

    public CardsAndDiceCratesMaterializeTests(MaterializedFrontend frontend)
    {
        _frontend = frontend;
    }

    private string Vendor => _frontend.Options.VendorDirectory;

    private FrontendBuilder.Crates.CrateBundleOutcome CardsOutcome => _frontend.First.CrateBundles.Single(b => b.Name == CardsAndDiceCrates.BundleName);

    private string CrateFolder => Path.Combine(Vendor, CardsAndDiceCrates.CrateName + "-" + _frontend.FirstPartyCrateVersion);

    private string TypesCrateFolder => Path.Combine(_frontend.FrontendDirectory, "platform", SharedRustCrate.CrateName, SharedRustCrate.TypesFolderName);

    [Fact]
    public void MaterializeAsync_reports_the_cardsanddice_bundle_with_the_packages_name_and_version()
        => CardsOutcome.Origin.Should().Be(CardsAndDiceCrates.PackageId + " " + CardsAndDiceCrates.PackageVersion);

    [Fact]
    public void MaterializeAsync_reports_the_bundles_the_cardsanddice_crate_builds_on()
        => _frontend.First.CrateBundles.Select(b => b.Name).Should().Contain(new[] { GameEngineCrates.BundleName, AnimationCrates.BundleName, CardsAndDiceCrates.BundleName });

    [Fact]
    public void codebrix_gameengine_cardsanddice_is_the_only_crate_the_bundle_adds()
        => CardsOutcome.AddedCrates.Should().Equal(CardsAndDiceCrates.CrateName + " " + _frontend.FirstPartyCrateVersion);

    [Fact]
    public void the_crate_is_in_the_vendor_folder_with_its_checksum_file_and_its_browser_part()
    {
        //Assert
        File.Exists(Path.Combine(CrateFolder, "Cargo.toml")).Should().BeTrue();
        File.Exists(Path.Combine(CrateFolder, ".cargo-checksum.json")).Should().BeTrue();
        File.Exists(Path.Combine(CrateFolder, "src", "lib.rs")).Should().BeTrue();
        File.Exists(Path.Combine(CrateFolder, "src", "browser", "mod.rs")).Should().BeTrue();
    }

    [Fact]
    public async Task cargo_metadata_resolves_the_frontend_offline_from_the_vendor_folder_with_the_engine_and_animation_crates()
    {
        //Arrange
        Assert.SkipUnless(Cargo.IsAvailable, "cargo is not installed (not on PATH): this test runs `cargo metadata --offline` on the materialized frontend.");
        var vendored = CrateFolders.InFolder(Vendor).Select(f => f.Crate).ToHashSet(StringComparer.Ordinal);

        //Act
        var run = await Cargo.RunAsync(_frontend.FrontendDirectory, Path.Combine(_frontend.Folder, "cargo-target"),
            new[] { "metadata", "--offline", "--format-version", "1", "--filter-platform", Cargo.WasmTarget }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Errors);
        using var metadata = JsonDocument.Parse(run.Output);
        var registryPackages = metadata.RootElement.GetProperty("packages").EnumerateArray()
            .Where(p => p.GetProperty("source").ValueKind == JsonValueKind.String)
            .Select(p => p.GetProperty("name").GetString() + " " + p.GetProperty("version").GetString())
            .ToList();
        registryPackages.Should().Contain(CardsAndDiceCrates.CrateName + " " + _frontend.FirstPartyCrateVersion);
        registryPackages.Should().Contain(p => p.StartsWith(GameEngineCrates.CrateName + " ", StringComparison.Ordinal));
        registryPackages.Should().Contain(p => p.StartsWith("codebrix-webgpu-animation ", StringComparison.Ordinal));
        registryPackages.Should().OnlyContain(p => vendored.Contains(p), "cargo takes every crate from the vendor folder");
        var types = metadata.RootElement.GetProperty("packages").EnumerateArray().Where(p => p.GetProperty("name").GetString() == SharedRustCrate.TypesCrateName).ToList();
        types.Should().HaveCount(1, "the crate, the engine and the platform's crate share ONE types crate (the frontend's own copy)");
    }

    [Fact]
    public async Task cargo_check_compiles_the_frontend_that_uses_the_crate_for_wasm32_offline_without_a_warning()
    {
        //Arrange
        Assert.SkipUnless(Cargo.HasWasmTarget, $"cargo or the {Cargo.WasmTarget} target is not installed: this test runs `cargo check --offline --target {Cargo.WasmTarget}` on the materialized frontend.");

        //Act
        var run = await Cargo.RunAsync(_frontend.FrontendDirectory, Path.Combine(_frontend.Folder, "cargo-target"),
            new[] { "check", "--offline", "--target", Cargo.WasmTarget }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Errors);
        run.Errors.Should().Contain(CardsAndDiceCrates.CrateName + " v" + _frontend.FirstPartyCrateVersion);
        run.Errors.Should().Contain("cardsanddice-test-frontend v0.1.0");
        run.Errors.Should().NotContain("warning: `" + CardsAndDiceCrates.CrateName + "`", "the first-party crate compiles without a warning");
        run.Errors.Should().NotContain("src/main.rs", "the frontend that uses the crate's API compiles without a warning");
    }

    [Fact]
    public async Task cargo_test_runs_the_crates_unit_tests_on_the_host_offline_from_the_vendor_folder_without_a_warning()
    {
        //Arrange
        Assert.SkipUnless(Cargo.IsAvailable, "cargo is not installed (not on PATH): this test runs `cargo test --offline` on a copy of the crate from the materialized vendor folder.");
        var crate = Path.Combine(_frontend.Folder, "cardsanddice-tests");
        foreach (var file in Directory.GetFiles(CrateFolder, "*", SearchOption.AllDirectories))
        {
            var relative = Path.GetRelativePath(CrateFolder, file);
            if (relative == ".cargo-checksum.json")
            {
                continue;
            }

            Directory.CreateDirectory(Path.GetDirectoryName(Path.Combine(crate, relative)));
            File.Copy(file, Path.Combine(crate, relative));
        }

        // The crate names the platform's browser-free types crate (for wasm32) by version; as in a frontend, it
        // resolves to the materialized frontend's own copy of it.
        var configuration = "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"" + Vendor.Replace('\\', '/') + "\"\n\n[net]\noffline = true\n"
            + "\n[patch.crates-io]\n" + SharedRustCrate.TypesCrateName + " = { path = \"" + TypesCrateFolder.Replace('\\', '/') + "\" }\n";
        Directory.CreateDirectory(Path.Combine(crate, ".cargo"));
        File.WriteAllText(Path.Combine(crate, ".cargo", "config.toml"), configuration);

        //Act
        var run = await Cargo.RunAsync(crate, Path.Combine(_frontend.Folder, "cargo-target-host"),
            new[] { "test", "--offline" }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Output + run.Errors);
        run.Output.Should().Contain("test result: ok.");
        run.Output.Should().NotContain("FAILED");
        run.Errors.Should().NotContain("warning: `" + CardsAndDiceCrates.CrateName + "`", "the first-party crate's tests compile without a warning");
    }
}
