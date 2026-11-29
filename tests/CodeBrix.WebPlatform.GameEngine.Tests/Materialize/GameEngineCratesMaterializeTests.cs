using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Audio;
using CodeBrix.WebPlatform.Core.Crates;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;
using CodeBrix.WebPlatform.FrontendBuilder.SharedCrate;
using CodeBrix.WebPlatform.WebGpu;
using CodeBrix.WebPlatform.WebGpu.Graphics;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.Tests.Materialize;

/// <summary>
/// The platform's real MaterializeAsync with this package's bundle registered, against the real
/// platform archive (from the FrontendBuilder package), the real archives of the WebGpu, Graphics and
/// Audio packages (from their packages) and the real GameEngine archive. The
/// Materialize itself happens once, in <see cref="MaterializedFrontend"/>; these tests read what
/// it wrote and reported. The cargo tests are skipped on a machine without cargo or without the
/// wasm32 target; none needs the network, dx, a browser or a container.
/// </summary>
[Collection(MaterializeCollection.Name)]
public class GameEngineCratesMaterializeTests
{
    /// <summary>The browser binding crates the crate shares with the platform (one copy in a frontend).</summary>
    private static readonly string[] BindingCrates = { "wasm-bindgen", "js-sys", "web-sys", "wasm-bindgen-futures" };

    private readonly MaterializedFrontend _frontend;

    public GameEngineCratesMaterializeTests(MaterializedFrontend frontend)
    {
        _frontend = frontend;
        Assert.SkipWhen(frontend.NoCratesReason != null, frontend.NoCratesReason ?? string.Empty);
    }

    private string Vendor => _frontend.Options.VendorDirectory;

    private CrateBundleOutcome EngineOutcome => _frontend.First.CrateBundles.Single(b => b.Name == GameEngineCrates.BundleName);

    private string TypesCrateFolder => Path.Combine(_frontend.FrontendDirectory, "platform", SharedRustCrate.CrateName, SharedRustCrate.TypesFolderName);

    [Fact]
    public void MaterializeAsync_reports_the_gameengine_bundle_with_the_packages_name_and_version()
        => EngineOutcome.Origin.Should().Be(GameEngineCrates.PackageId + " " + GameEngineCrates.PackageVersion);

    [Fact]
    public void MaterializeAsync_reports_every_registered_bundle_and_no_other()
        => _frontend.First.CrateBundles.Select(b => b.Name).Should().BeEquivalentTo(CrateBundles.Registered.Select(b => b.Name));

    [Fact]
    public void the_added_and_the_shared_crates_partition_the_crates_of_the_gameengine_archive()
    {
        //Arrange
        var archive = CrateFolders.InArchive(GameEngineCrates.GetArchivePath());

        //Act
        var added = EngineOutcome.AddedCrates;
        var shared = EngineOutcome.SharedCrates;

        //Assert
        added.Intersect(shared, StringComparer.Ordinal).Should().BeEmpty();
        added.Concat(shared).Should().OnlyHaveUniqueItems();
        added.Concat(shared).OrderBy(c => c, StringComparer.Ordinal).Should().Equal(archive);
    }

    [Fact]
    public void codebrix_gameengine_ruzstd_and_twox_hash_are_the_only_added_crates_and_every_other_vendored_crate_is_shared()
    {
        //Arrange
        var own = CrateFolders.InArchive(GameEngineCrates.GetArchivePath())
            .Where(c => c.StartsWith("ruzstd ", StringComparison.Ordinal) || c.StartsWith("twox-hash ", StringComparison.Ordinal))
            .ToList();

        //Act
        var added = EngineOutcome.AddedCrates;

        //Assert
        own.Should().HaveCount(2, "the package's own crates, which no upstream package provides");
        added.Should().BeEquivalentTo(own.Append(GameEngineCrates.CrateName + " " + _frontend.FirstPartyCrateVersion));
    }

    [Fact]
    public void MaterializeAsync_reports_the_bundles_the_engine_builds_on()
        => _frontend.First.CrateBundles.Select(b => b.Name).Should().Contain(new[] { WebGpuCrates.BundleName, GraphicsCrates.BundleName, AudioCrates.BundleName, GameEngineCrates.BundleName });

    [Fact]
    public void every_shared_crate_is_one_the_platforms_archive_holds_and_no_added_crate_is_a_platform_crate()
    {
        //Arrange
        var platform = CrateFolders.InArchive(PlatformCrates.GetArchivePath());
        var platformNames = platform.Select(c => c.Substring(0, c.IndexOf(' '))).ToHashSet(StringComparer.Ordinal);

        //Act
        var shared = EngineOutcome.SharedCrates;
        var added = EngineOutcome.AddedCrates;

        //Assert
        platform.Should().NotBeEmpty();
        shared.Should().OnlyContain(c => platform.Contains(c));
        added.Should().NotContain(c => platformNames.Contains(c.Substring(0, c.IndexOf(' '))),
            "the strict rule lets a bundle add only crates whose name the platform does not carry in any version");
    }

    [Fact]
    public void the_binding_crates_the_archive_carries_are_shared_with_the_platform()
    {
        //Arrange
        var archive = CrateFolders.InArchive(GameEngineCrates.GetArchivePath());
        var carried = archive.Where(c => BindingCrates.Contains(c.Substring(0, c.IndexOf(' ')))).ToList();
        Assert.SkipWhen(carried.Count == 0, "The GameEngine archive carries no browser binding crate (wasm-bindgen, js-sys, web-sys, wasm-bindgen-futures).");

        //Act
        var shared = EngineOutcome.SharedCrates;

        //Assert
        carried.Should().OnlyContain(c => shared.Contains(c), "the binding crates are the platform's, at its version and with its content: one copy in a frontend");
    }

    [Fact]
    public void the_vendor_folder_holds_exactly_one_folder_per_crate_name_and_version_of_every_archive()
    {
        //Arrange
        var expected = new[] { PlatformCrates.GetArchivePath(), WebGpuCrates.GetArchivePath(), GraphicsCrates.GetArchivePath(), AudioCrates.GetArchivePath(), GameEngineCrates.GetArchivePath() }
            .SelectMany(CrateFolders.InArchive).Distinct(StringComparer.Ordinal)
            .OrderBy(c => c, StringComparer.Ordinal).ToList();

        //Act
        var folders = CrateFolders.InFolder(Vendor);

        //Assert
        folders.Should().OnlyContain(f => f.Crate != null && f.Folder == f.Crate.Replace(' ', '-'));
        folders.Should().OnlyContain(f => File.Exists(Path.Combine(Vendor, f.Folder, ".cargo-checksum.json")));
        folders.Select(f => f.Crate).Should().OnlyHaveUniqueItems();
        folders.Select(f => f.Crate).OrderBy(c => c, StringComparer.Ordinal).Should().Equal(expected);
    }

    [Fact]
    public void codebrix_gameengine_is_in_the_vendor_folder_with_its_checksum_file()
    {
        //Arrange
        var folder = Path.Combine(Vendor, GameEngineCrates.CrateName + "-" + _frontend.FirstPartyCrateVersion);

        //Assert
        File.Exists(Path.Combine(folder, "Cargo.toml")).Should().BeTrue();
        File.Exists(Path.Combine(folder, ".cargo-checksum.json")).Should().BeTrue();
        File.Exists(Path.Combine(folder, "src", "lib.rs")).Should().BeTrue();
    }

    [Fact]
    public void the_cargo_configuration_points_at_the_vendor_folder_keeps_cargo_offline_and_patches_the_types_crate()
    {
        //Arrange
        var configuration = File.ReadAllText(_frontend.Options.CargoConfigurationFile);

        //Act
        var source = Regex.Match(configuration, @"replace-with\s*=\s*""([^""]+)""").Groups[1].Value;
        var directory = Regex.Match(configuration, @"\[source\." + Regex.Escape(source) + @"\]\s*\ndirectory\s*=\s*""([^""]+)""").Groups[1].Value;

        //Assert
        configuration.Should().Contain("[source.crates-io]");
        source.Should().NotBeEmpty();
        directory.Should().NotBeEmpty();
        Path.GetFullPath(Path.Combine(_frontend.FrontendDirectory, directory)).Should().Be(Vendor);
        configuration.Should().MatchRegex(@"\[net\]\s*\noffline\s*=\s*true");
        configuration.Should().Contain("[patch.crates-io]");
        configuration.Should().MatchRegex(Regex.Escape(SharedRustCrate.TypesCrateName) + @"\s*=\s*\{\s*path\s*=");
    }

    [Fact]
    public void Register_again_changes_nothing()
    {
        //Arrange
        var before = CrateBundles.Registered.Single(b => b.Name == GameEngineCrates.BundleName);

        //Act
        GameEngineCrates.Register();
        GameEngineCrates.Register();

        //Assert
        CrateBundles.Registered.Single(b => b.Name == GameEngineCrates.BundleName).Should().BeSameAs(before);
    }

    [Fact]
    public async Task a_second_MaterializeAsync_of_an_unchanged_set_does_not_rewrite_the_vendor_folder()
    {
        //Arrange
        var stamp = Path.Combine(Vendor, PlatformCrates.StampFileName);
        var stampText = File.ReadAllText(stamp);
        var stampWritten = File.GetLastWriteTimeUtc(stamp);
        var vendorWritten = Directory.GetLastWriteTimeUtc(Vendor);
        GameEngineCrates.Register();

        //Act
        var second = await _frontend.Frontend.MaterializeAsync(TestContext.Current.CancellationToken);

        //Assert
        second.VendorChanged.Should().BeFalse();
        second.WasUpToDate.Should().BeTrue();
        File.ReadAllText(stamp).Should().Be(stampText);
        stampText.Should().StartWith("bundles-");
        File.GetLastWriteTimeUtc(stamp).Should().Be(stampWritten);
        Directory.GetLastWriteTimeUtc(Vendor).Should().Be(vendorWritten);
        var outcome = second.CrateBundles.Single(b => b.Name == GameEngineCrates.BundleName);
        outcome.Origin.Should().Be(EngineOutcome.Origin);
        outcome.AddedCrates.Should().Equal(EngineOutcome.AddedCrates);
        outcome.SharedCrates.Should().Equal(EngineOutcome.SharedCrates);
    }

    [Fact]
    public async Task cargo_metadata_resolves_the_materialized_frontend_offline_from_the_vendor_folder()
    {
        //Arrange
        Assert.SkipUnless(Cargo.IsAvailable, "cargo is not installed (not on PATH): this test runs `cargo metadata --offline` on the materialized frontend.");
        var vendored = CrateFolders.InFolder(Vendor).Select(f => f.Crate).ToHashSet(StringComparer.Ordinal);

        //Act
        var run = await Cargo.RunAsync(_frontend.FrontendDirectory, Path.Combine(_frontend.Folder, "cargo-target"),
            new[] { "metadata", "--offline", "--format-version", "1" }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Errors);
        using var metadata = JsonDocument.Parse(run.Output);
        var registryPackages = metadata.RootElement.GetProperty("packages").EnumerateArray()
            .Where(p => p.GetProperty("source").ValueKind == JsonValueKind.String)
            .Select(p => p.GetProperty("name").GetString() + " " + p.GetProperty("version").GetString())
            .ToList();
        registryPackages.Should().Contain(GameEngineCrates.CrateName + " " + _frontend.FirstPartyCrateVersion);
        registryPackages.Should().OnlyContain(p => vendored.Contains(p), "cargo takes every crate from the vendor folder");
        foreach (var binding in BindingCrates)
        {
            registryPackages.Count(p => p.StartsWith(binding + " ", StringComparison.Ordinal)).Should().BeLessThanOrEqualTo(1,
                $"{binding} resolves to ONE version, shared by the platform's crate and every bundle");
        }
    }

    [Fact]
    public async Task cargo_metadata_resolves_one_copy_of_the_platforms_types_crate_the_frontends_own_for_codebrix_gameengine()
    {
        //Arrange
        Assert.SkipUnless(Cargo.IsAvailable, "cargo is not installed (not on PATH): this test runs `cargo metadata --offline` on the materialized frontend.");
        Assert.SkipUnless(_frontend.NamesTypesCrate, $"codebrix-gameengine does not name {SharedRustCrate.TypesCrateName} (yet): nothing to check.");
        var ownCopy = Path.Combine(Path.GetFileName(_frontend.Folder), "frontend", "platform", SharedRustCrate.CrateName, SharedRustCrate.TypesFolderName, "Cargo.toml");

        //Act
        var run = await Cargo.RunAsync(_frontend.FrontendDirectory, Path.Combine(_frontend.Folder, "cargo-target"),
            new[] { "metadata", "--offline", "--format-version", "1" }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Errors);
        using var metadata = JsonDocument.Parse(run.Output);
        var packages = metadata.RootElement.GetProperty("packages").EnumerateArray().ToList();
        var types = packages.Where(p => p.GetProperty("name").GetString() == SharedRustCrate.TypesCrateName).ToList();
        types.Should().HaveCount(1, "codebrix-gameengine and the platform's crate share ONE types crate (one timeline registry)");
        types[0].GetProperty("source").ValueKind.Should().Be(JsonValueKind.Null, "it is a path package, never a vendored crate");
        types[0].GetProperty("manifest_path").GetString().Should().EndWith(ownCopy, "it is the frontend's own copy");
        var engine = packages.Single(p => p.GetProperty("name").GetString() == GameEngineCrates.CrateName);
        engine.GetProperty("dependencies").EnumerateArray().Select(d => d.GetProperty("name").GetString()).Should().Contain(SharedRustCrate.TypesCrateName);
        var engineNode = metadata.RootElement.GetProperty("resolve").GetProperty("nodes").EnumerateArray()
            .Single(n => n.GetProperty("id").GetString().Contains("#" + GameEngineCrates.CrateName + "@", StringComparison.Ordinal));
        engineNode.GetProperty("deps").EnumerateArray().Select(d => d.GetProperty("pkg").GetString()).Should().Contain(types[0].GetProperty("id").GetString());
    }

    [Fact]
    public async Task cargo_check_compiles_the_frontend_that_uses_codebrix_gameengine_for_wasm32_offline()
    {
        //Arrange
        Assert.SkipUnless(Cargo.HasWasmTarget, $"cargo or the {Cargo.WasmTarget} target is not installed: this test runs `cargo check --offline --target {Cargo.WasmTarget}` on the materialized frontend.");

        //Act
        var run = await Cargo.RunAsync(_frontend.FrontendDirectory, Path.Combine(_frontend.Folder, "cargo-target"),
            new[] { "check", "--offline", "--target", Cargo.WasmTarget }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Errors);
        run.Errors.Should().Contain(GameEngineCrates.CrateName + " v" + _frontend.FirstPartyCrateVersion);
        run.Errors.Should().Contain("gameengine-test-frontend v0.1.0");
        run.Errors.Should().NotContain("warning: `" + GameEngineCrates.CrateName + "`", "the first-party crate compiles without a warning");
        run.Errors.Should().NotContain("src/main.rs", "the frontend that uses the crate's API compiles without a warning");
    }

    [Fact]
    public async Task cargo_test_runs_the_unit_tests_of_codebrix_gameengine_offline_from_the_vendor_folder()
    {
        //Arrange
        Assert.SkipUnless(Cargo.IsAvailable, "cargo is not installed (not on PATH): this test runs `cargo test --offline` on a copy of the codebrix-gameengine crate from the materialized vendor folder.");
        var source = Path.Combine(Vendor, GameEngineCrates.CrateName + "-" + _frontend.FirstPartyCrateVersion);
        var crate = Path.Combine(_frontend.Folder, "codebrix-gameengine-tests");
        foreach (var file in Directory.GetFiles(source, "*", SearchOption.AllDirectories))
        {
            var relative = Path.GetRelativePath(source, file);
            if (relative == ".cargo-checksum.json")
            {
                continue;
            }

            Directory.CreateDirectory(Path.GetDirectoryName(Path.Combine(crate, relative)));
            File.Copy(file, Path.Combine(crate, relative));
        }

        var configuration = "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"" + Vendor.Replace('\\', '/') + "\"\n\n[net]\noffline = true\n";
        if (_frontend.NamesTypesCrate)
        {
            // codebrix-gameengine names the platform's browser-free crate by version; as in a frontend, it resolves to the
            // materialized frontend's own copy of it. (Only when it is named: an unused patch line makes cargo warn.)
            configuration += "\n[patch.crates-io]\n" + SharedRustCrate.TypesCrateName + " = { path = \"" + TypesCrateFolder.Replace('\\', '/') + "\" }\n";
        }

        Directory.CreateDirectory(Path.Combine(crate, ".cargo"));
        File.WriteAllText(Path.Combine(crate, ".cargo", "config.toml"), configuration);

        //Act
        var run = await Cargo.RunAsync(crate, Path.Combine(_frontend.Folder, "cargo-target-host"),
            new[] { "test", "--offline" }, TestContext.Current.CancellationToken);

        //Assert
        run.ExitCode.Should().Be(0, run.Output + run.Errors);
        run.Output.Should().Contain("test result: ok.");
        run.Output.Should().NotContain("FAILED");
        run.Errors.Should().NotContain("warning: `" + GameEngineCrates.CrateName + "`", "the first-party crate's tests compile without a warning");
    }
}
