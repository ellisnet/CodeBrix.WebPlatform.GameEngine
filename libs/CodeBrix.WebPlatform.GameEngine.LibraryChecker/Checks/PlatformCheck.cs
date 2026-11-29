using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The agreement with the platform and the family. THE STRICT RULE for crate bundles, checked here
/// so that a consumer never meets it: every vendored crate (of either package) whose name the
/// platform's crates also hold must be there at the same version with the same
/// <c>.cargo-checksum.json</c>, and none may be at a version the platform does not carry. THE
/// BINDING CRATES (wasm-bindgen, js-sys, web-sys, wasm-bindgen-futures): a first-party crate names
/// each at exactly the platform's version, and - for a package that keeps private copies (the
/// GameEngine package) - its crate set names and its vendor folder holds it at that version, so
/// that the repository is self-contained and a frontend has one copy of each. THE CORE PIN: the
/// platform release the comparison uses is the one every package project pins Core to. And THE
/// FAMILY PINS (the one-Core rule): the family packages the libraries depend on are pinned
/// exactly, at the versions this tool compares against, and each was built against that same Core.
/// </summary>
public static class PlatformCheck
{
    /// <summary>The package id of the platform's Core library, which every crate-bearing package pins exactly.</summary>
    public const string CorePackageId = "CodeBrix.WebPlatform.Core.ApacheLicenseForever";

    /// <summary>The package id of the FrontendBuilder library this tool compares against.</summary>
    public const string FrontendBuilderPackageId = "CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever";

    /// <summary>The browser binding crates the first-party crate shares with the platform.</summary>
    public static readonly IReadOnlyList<string> BindingCrateNames = new[] { "wasm-bindgen", "js-sys", "web-sys", "wasm-bindgen-futures" };

    private static readonly Regex ExactVersion = new Regex(@"^=\s*(?<version>\d+\.\d+\.\d+([-+][0-9A-Za-z.+-]+)?)$", RegexOptions.CultureInvariant);

    /// <summary>
    /// Runs the strict-rule check on one package's vendor folder against the platform release this
    /// tool references.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    public static CheckResult StrictRule(RepositoryLayout layout, CratePackage package)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        var vendored = Directory.Exists(package.Vendor) ? CrateSnapshot.FromDirectory(package.Vendor) : CrateSnapshot.Empty(package.Vendor);
        var result = StrictRule(vendored, PlatformRelease.LoadCrates(), PlatformRelease.Version, layout.Relative(package.CrateSet));
        return new CheckResult(result.Name.Replace("Platform: every crate", $"Platform: every {package.Label} crate", StringComparison.Ordinal), result.Problems, result.Notes);
    }

    /// <summary>
    /// Compares a vendor folder with the platform's crates under the strict rule.
    /// </summary>
    /// <param name="ours">This repository's vendored crates.</param>
    /// <param name="platform">The platform's crates.</param>
    /// <param name="platformVersion">The platform version, for the messages.</param>
    /// <param name="crateSetShown">The crate set's folder as the messages show it.</param>
    public static CheckResult StrictRule(CrateSnapshot ours, CrateSnapshot platform, string platformVersion, string crateSetShown = "the crate set")
    {
        ArgumentNullException.ThrowIfNull(ours);
        ArgumentNullException.ThrowIfNull(platform);
        var name = $"Platform: every crate the platform also carries is at the platform's version, with the same content (CodeBrix.WebPlatform {platformVersion})";
        var problems = new List<string>();
        var shared = 0;
        var ownOnly = 0;
        foreach (var crate in ours.Crates)
        {
            var platformVersions = platform.Find(crate.Name);
            if (platformVersions.Count == 0)
            {
                ownOnly++;
                continue;
            }

            var same = platformVersions.FirstOrDefault(p => string.Equals(p.Version, crate.Version, StringComparison.Ordinal));
            if (same == null)
            {
                problems.Add($"{crate.Name}: this repository vendors version {crate.Version}, but the platform's crates carry version {string.Join(" and ", platformVersions.Select(p => p.Version))}");
            }
            else if (!same.HasSameContentAs(crate))
            {
                problems.Add($"{crate.Name} {crate.Version}: this repository and the platform's crates both carry it, with different content (.cargo-checksum.json differs)");
            }
            else
            {
                shared++;
            }
        }

        if (problems.Count > 0)
        {
            problems.Add($"A consumer's build would stop on these. Re-resolve the crate set ({crateSetShown}) against the platform's Cargo.lock (the one CodeBrix.WebPlatform {platformVersion} carries) and re-vendor (`LibraryChecker revendor`); the Core pin of the package must name that same platform version.");
        }

        return new CheckResult(name, problems, new[]
        {
            $"{ours.Crates.Count} vendored crates: {shared} shared with the platform's {platform.Crates.Count} at identical content, {ownOnly} that the platform does not carry",
        });
    }

    /// <summary>
    /// Runs the binding-crate check on one package's first-party crate, crate set and vendor
    /// folder, against the platform release this tool references.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    public static CheckResult BindingCrates(RepositoryLayout layout, CratePackage package)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        var crate = File.Exists(package.FirstPartyManifest) ? File.ReadAllText(package.FirstPartyManifest) : string.Empty;
        var set = File.Exists(package.CrateSetManifest) ? File.ReadAllText(package.CrateSetManifest) : string.Empty;
        var vendored = Directory.Exists(package.Vendor) ? CrateSnapshot.FromDirectory(package.Vendor) : CrateSnapshot.Empty(package.Vendor);
        var result = BindingCrates(crate, layout.Relative(package.FirstPartyManifest), set, layout.Relative(package.CrateSetManifest), vendored, PlatformRelease.LoadCrates(), PlatformRelease.Version, package.KeepsPrivateCopies);
        return new CheckResult(result.Name.Replace("Platform: the browser binding crates", $"Platform: the {package.Label} package's browser binding crates", StringComparison.Ordinal), result.Problems, result.Notes);
    }

    /// <summary>
    /// Checks the browser binding crates: every one the first-party crate names is named at EXACTLY
    /// the version the platform carries, the crate set names it at the same version, and the vendor
    /// folder holds it at that version (this repository is self-contained; the strict rule then
    /// keeps its content the platform's). A binding crate the vendor folder holds but the
    /// first-party crate does not name is listed as a note.
    /// </summary>
    /// <param name="crateManifest">The first-party crate's Cargo.toml.</param>
    /// <param name="crateShown">Its path as the messages show it.</param>
    /// <param name="setManifest">The crate set's Cargo.toml.</param>
    /// <param name="setShown">Its path as the messages show it.</param>
    /// <param name="vendored">This repository's vendored crates.</param>
    /// <param name="platform">The platform's crates.</param>
    /// <param name="platformVersion">The platform version, for the messages.</param>
    /// <param name="keepsPrivateCopies">True when the package's crate set and vendor folder must
    /// carry the binding crates too (a package that keeps private copies of its masters); false
    /// when they come from the bundles the package builds on.</param>
    public static CheckResult BindingCrates(string crateManifest, string crateShown, string setManifest, string setShown, CrateSnapshot vendored, CrateSnapshot platform, string platformVersion, bool keepsPrivateCopies = true)
    {
        ArgumentNullException.ThrowIfNull(crateManifest);
        ArgumentNullException.ThrowIfNull(setManifest);
        ArgumentNullException.ThrowIfNull(vendored);
        ArgumentNullException.ThrowIfNull(platform);
        var name = $"Platform: the browser binding crates are named at the platform's versions and vendored at them (CodeBrix.WebPlatform {platformVersion})";
        var crate = CargoManifest.Parse(crateManifest);
        var set = CargoManifest.Parse(setManifest);
        var problems = new List<string>();
        var notes = new List<string>();
        var named = new List<string>();
        foreach (var binding in BindingCrateNames)
        {
            var platformVersions = platform.Find(binding).Select(c => c.Version).Distinct(StringComparer.Ordinal).ToList();
            var uses = crate.Dependencies.Where(d => d.Name == binding).ToList();
            if (uses.Count == 0)
            {
                if (vendored.Find(binding).Count > 0)
                {
                    notes.Add($"{binding} is vendored but {crateShown} does not name it");
                }

                continue;
            }

            if (platformVersions.Count == 0)
            {
                problems.Add($"{crateShown}: {binding} - the platform's crates carry no {binding}; a binding crate must be the platform's");
                continue;
            }

            foreach (var use in uses)
            {
                var exact = use.Requirement == null ? Match.Empty : ExactVersion.Match(use.Requirement.Trim());
                if (!exact.Success || !platformVersions.Contains(exact.Groups["version"].Value, StringComparer.Ordinal))
                {
                    problems.Add($"{crateShown}: [{use.Section}] {binding} = \"{use.Requirement}\" - name exactly the platform's version (\"={string.Join("\" or \"=", platformVersions)}\")");
                    continue;
                }

                var version = exact.Groups["version"].Value;
                named.Add(binding + " " + version);
                if (!keepsPrivateCopies)
                {
                    continue;
                }

                var inSet = set.Dependencies.Where(d => d.Name == binding).ToList();
                if (inSet.Count == 0)
                {
                    problems.Add($"{setShown}: names no {binding}; the crate set names every binding crate the first-party crate uses, at the same version, so that the vendor folder holds it");
                }
                else if (!inSet.Any(d => d.Requirement != null && ExactVersion.Match(d.Requirement.Trim()) is var m && m.Success && m.Groups["version"].Value == version))
                {
                    problems.Add($"{setShown}: {binding} is named as \"{string.Join("\", \"", inSet.Select(d => d.Requirement))}\"; name it as \"={version}\", the version the first-party crate and the platform use");
                }

                if (!vendored.Find(binding).Any(c => c.Version == version))
                {
                    problems.Add($"{binding} {version} is not in the vendor folder; re-vendor the crate set (`LibraryChecker revendor`), so that the repository is self-contained");
                }
            }
        }

        notes.Insert(0, named.Count == 0
            ? "the first-party crate names no browser binding crate"
            : $"named at the platform's versions and vendored: {string.Join(", ", named.Distinct(StringComparer.Ordinal))}");
        return new CheckResult(name, problems, notes);
    }

    /// <summary>
    /// Confirms that every package project of this repository references the platform's Core
    /// pinned to exactly the platform version this tool compares against.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult CorePin(RepositoryLayout layout) => CorePin(layout, PlatformRelease.Version);

    /// <summary>
    /// Confirms the Core pins against a given platform version. A version written as a property of
    /// the family versions file (<c>$(CodeBrixWebPlatformVersion)</c>) is read through that file.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="platformVersion">The platform version the crates are compared against.</param>
    public static CheckResult CorePin(RepositoryLayout layout, string platformVersion)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var name = $"Platform: every package project pins Core to the platform version the crates are checked against ({platformVersion})";
        var problems = new List<string>();
        var expected = "[" + platformVersion + "]";
        var versions = FamilyVersions.Load(layout.FamilyVersionsFile);
        var pinned = 0;
        foreach (var relative in RepositoryLayout.PackageProjectFiles)
        {
            var references = ReadPackageReferences(layout, relative, versions, problems);
            if (references == null)
            {
                continue;
            }

            var core = references.Where(r => string.Equals(r.Id, CorePackageId, StringComparison.OrdinalIgnoreCase)).ToList();
            pinned += core.Count;
            if (core.Count == 0)
            {
                problems.Add($"{relative} does not reference {CorePackageId}; a project whose assembly ships in a package that registers a crate bundle pins Core exactly (Version=\"{expected}\")");
            }

            foreach (var reference in core.Where(r => !string.Equals(r.Version, expected, StringComparison.Ordinal)))
            {
                problems.Add($"{relative} references {CorePackageId} as '{reference.Written}' ('{reference.Version}'), but the crates are checked against CodeBrix.WebPlatform {platformVersion}; pin it exactly as Version=\"[$({FamilyVersions.PlatformProperty})]\" with {FamilyVersions.PlatformProperty} {platformVersion} in {RepositoryLayout.FamilyVersionsRelative}, or move this tool's FrontendBuilder reference to the pinned version and re-resolve the crate sets");
            }
        }

        return new CheckResult(name, problems, new[]
        {
            $"{pinned} Core references in the package projects, each to be pinned to {expected}",
            "the platform's packages are referenced as NuGet packages, never as projects",
        });
    }

    /// <summary>
    /// THE FAMILY PINS: the GameEngine library pins the WebGpu, Graphics and Audio packages and the
    /// CardsAndDice library the Animation package, each EXACTLY and at the version of the package
    /// this tool references (the masters it compares against); and THE ONE-CORE RULE: every one
    /// of those packages was built against exactly the Core the libraries pin.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult FamilyPins(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var expected = new Dictionary<string, (string Project, FamilyPackages.Package Package)>(StringComparer.OrdinalIgnoreCase)
        {
            [FamilyPackages.WebGpu.PackageId] = (RepositoryLayout.PackageProjectFiles[0], FamilyPackages.WebGpu),
            [FamilyPackages.Graphics.PackageId] = (RepositoryLayout.PackageProjectFiles[0], FamilyPackages.Graphics),
            [FamilyPackages.Audio.PackageId] = (RepositoryLayout.PackageProjectFiles[0], FamilyPackages.Audio),
            [FamilyPackages.Animation.PackageId] = (RepositoryLayout.PackageProjectFiles[1], FamilyPackages.Animation),
        };
        var cores = FamilyPackages.All.ToDictionary(p => p.PackageId, FamilyPackages.CoreVersionOf, StringComparer.OrdinalIgnoreCase);
        return FamilyPins(layout, expected.ToDictionary(e => e.Key, e => (e.Value.Project, e.Value.Package.Version), StringComparer.OrdinalIgnoreCase), cores, PlatformRelease.Version);
    }

    /// <summary>
    /// Checks the family pins against given versions (for tests).
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="expected">Each family package id with the project that must pin it and the version it must pin.</param>
    /// <param name="coreVersions">Each family package id with the Core version its assembly was built against (<c>null</c> when unknown).</param>
    /// <param name="platformVersion">The platform version the libraries pin Core to.</param>
    public static CheckResult FamilyPins(RepositoryLayout layout, IReadOnlyDictionary<string, (string Project, string Version)> expected, IReadOnlyDictionary<string, string> coreVersions, string platformVersion)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(expected);
        ArgumentNullException.ThrowIfNull(coreVersions);
        var name = $"Platform: the family packages are pinned exactly, and every one was built against the same Core (CodeBrix.WebPlatform {platformVersion})";
        var problems = new List<string>();
        var notes = new List<string>();
        var versions = FamilyVersions.Load(layout.FamilyVersionsFile);
        foreach (var group in expected.GroupBy(e => e.Value.Project))
        {
            var references = ReadPackageReferences(layout, group.Key, versions, problems);
            if (references == null)
            {
                continue;
            }

            foreach (var (id, (_, version)) in group)
            {
                var found = references.Where(r => string.Equals(r.Id, id, StringComparison.OrdinalIgnoreCase)).ToList();
                if (found.Count == 0)
                {
                    problems.Add($"{group.Key} does not reference {id}; it is a hard dependency of that package");
                }

                foreach (var reference in found.Where(r => !string.Equals(r.Version, "[" + version + "]", StringComparison.Ordinal)))
                {
                    problems.Add($"{group.Key} references {id} as '{reference.Written}' ('{reference.Version}'); pin it exactly, at the version this tool's masters come from: [{version}] (both are set in {RepositoryLayout.FamilyVersionsRelative})");
                }

                if (found.Count > 0)
                {
                    notes.Add($"{id} [{version}]");
                }
            }
        }

        foreach (var (id, core) in coreVersions.OrderBy(c => c.Key, StringComparer.Ordinal))
        {
            if (core == null)
            {
                problems.Add($"{id}: its assembly references no CodeBrix.WebPlatform.Core; it cannot be shown to pin the same Core");
            }
            else if (!string.Equals(core, platformVersion, StringComparison.Ordinal))
            {
                problems.Add($"{id} was built against CodeBrix.WebPlatform.Core {core}, but this repository pins Core {platformVersion}: the family releases used together must pin the SAME Core (the one-Core rule) - take releases of the family packages rebuilt against {platformVersion}, or move the platform version");
            }
        }

        notes.Insert(0, $"every family package was built against Core {platformVersion}: {string.Join(", ", coreVersions.Where(c => c.Value == platformVersion).Select(c => c.Key))}");
        return new CheckResult(name, problems, notes);
    }

    /// <summary>One package reference of a project file, its version as written and as read through the family versions file.</summary>
    /// <param name="Id">The package id.</param>
    /// <param name="Written">The Version attribute as written.</param>
    /// <param name="Version">The version with the family versions' properties expanded.</param>
    public sealed record PackageReferenceVersion(string Id, string Written, string Version);

    /// <summary>
    /// Reads the package references of a project file, with their versions expanded through the
    /// family versions file; <c>null</c> (and a problem) when the file is missing or unreadable.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="relative">The project file, relative to the root.</param>
    /// <param name="versions">The family versions.</param>
    /// <param name="problems">Where a problem is added.</param>
    public static IReadOnlyList<PackageReferenceVersion> ReadPackageReferences(RepositoryLayout layout, string relative, FamilyVersions versions, List<string> problems)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(versions);
        ArgumentNullException.ThrowIfNull(problems);
        var path = layout.Combine(relative);
        if (!File.Exists(path))
        {
            problems.Add($"{relative} does not exist");
            return null;
        }

        XDocument project;
        try
        {
            project = XDocument.Load(path);
        }
        catch (System.Xml.XmlException exception)
        {
            problems.Add($"{relative} is not a readable project file: {exception.Message}");
            return null;
        }

        return project.Descendants().Where(e => e.Name.LocalName == "PackageReference").Select(reference =>
        {
            var include = (string)reference.Attribute("Include") ?? (string)reference.Attribute("Update") ?? string.Empty;
            var written = ((string)reference.Attribute("Version") ?? reference.Elements().FirstOrDefault(e => e.Name.LocalName == "Version")?.Value ?? string.Empty).Trim();
            return new PackageReferenceVersion(include, written, versions.Expand(written));
        }).ToList();
    }
}
