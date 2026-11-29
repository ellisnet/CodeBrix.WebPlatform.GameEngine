using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The first-party crates of this repository: codebrix-gameengine (the GameEngine package's) and
/// codebrix-gameengine-cardsanddice (the CardsAndDice package's), each carried in its package's
/// crate archive beside the vendored crates. They are OURS: covered by the repository's Apache-2.0
/// LICENSE, never published, and therefore exempt from the licence audit and absent from the
/// generated third-party notices. What can still go wrong is checked here: the manifest declares
/// the crate as ours; its name is no third-party crate's; and every dependency is at an EXACT
/// version that the package's vendored crates or its MASTERS carry (the platform's crates and the
/// archives of the packages it depends on, which hold their own first-party crates, such as
/// codebrix-webgpu, in vendored form), so that a consumer's offline build resolves it from the one
/// vendor folder. The CardsAndDice crate may also name codebrix-gameengine, at exactly the version
/// of its manifest. The platform's own shared crates (codebrix-webplatform-types and
/// codebrix-webplatform) are not vendored: every frontend's cargo configuration patches them to the
/// frontend's own copy, so a crate may name them by EXACT version, the version the referenced
/// FrontendBuilder carries (<see cref="PlatformRelease.SharedCrateVersions"/>) - never by path.
/// </summary>
public static class FirstPartyCrateCheck
{
    /// <summary>The licence the first-party crate declares: the repository's.</summary>
    public const string License = "Apache-2.0";


    private static readonly Regex Section = new Regex(@"^\[(?<name>[^\[\]]+)\]\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex KeyString = new Regex(@"^(?<key>[A-Za-z0-9_-]+)\s*=\s*""(?<value>[^""]*)""\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex ExactVersion = new Regex(@"^=\s*(?<version>\d+\.\d+\.\d+([-+][0-9A-Za-z.+-]+)?)$", RegexOptions.CultureInvariant);

    /// <summary>
    /// Runs the check on the repository's two first-party crates, each against its package's
    /// vendored crates and masters.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <returns>One result per crate.</returns>
    public static IReadOnlyList<CheckResult> Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var results = new List<CheckResult>();
        var engineVersion = File.Exists(layout.GameEngine.FirstPartyManifest) ? ReadPackageVersion(File.ReadAllText(layout.GameEngine.FirstPartyManifest)) : null;
        foreach (var package in layout.Packages)
        {
            if (!File.Exists(package.FirstPartyManifest))
            {
                results.Add(new CheckResult(NameFor(package.FirstPartyCrateName), new[] { $"{layout.Relative(package.FirstPartyManifest)} does not exist; the {package.Label} package's archive carries the first-party crate from {layout.Relative(package.FirstPartyCrate)}" }));
                continue;
            }

            var vendored = Directory.Exists(package.Vendor) ? CrateSnapshot.FromDirectory(package.Vendor) : CrateSnapshot.Empty(package.Vendor);
            var masters = VendorCommand.MastersOf(layout, package);
            var carried = CrateSnapshot.Combine(masters.Sources.Select(s => s.Crates).ToArray());
            var firstParty = package == layout.CardsAndDice && engineVersion != null
                ? new Dictionary<string, string>(StringComparer.Ordinal) { [layout.GameEngine.FirstPartyCrateName] = engineVersion }
                : null;
            results.Add(Check(File.ReadAllText(package.FirstPartyManifest), layout.Relative(package.FirstPartyManifest), vendored, carried, firstParty, PlatformRelease.SharedCrateVersions));
        }

        return results;
    }

    /// <summary>The check's name for one crate.</summary>
    /// <param name="crateName">The crate's name (or how the manifest is shown, when it names none).</param>
    public static string NameFor(string crateName)
        => $"First-party crate: {crateName} is ours, and every dependency is at an exact version the vendored crates or the masters carry";

    /// <summary>
    /// Checks a first-party crate's manifest.
    /// </summary>
    /// <param name="manifestText">The crate's Cargo.toml.</param>
    /// <param name="manifestShown">Its path as the messages show it.</param>
    /// <param name="vendored">This repository's vendored crates.</param>
    /// <param name="platform">The crates the package's masters carry (the platform's first).</param>
    /// <param name="firstPartyCrates">Other first-party crates this crate may name, by name, each
    /// with its version (the crate must name exactly that version); <c>null</c> for none.</param>
    /// <param name="platformSharedCrates">The platform's own shared crates this crate may name, by
    /// name, each with the version the referenced FrontendBuilder carries (the crate must name
    /// exactly that version); <c>null</c> for none.</param>
    public static CheckResult Check(string manifestText, string manifestShown, CrateSnapshot vendored, CrateSnapshot platform, IReadOnlyDictionary<string, string> firstPartyCrates = null, IReadOnlyDictionary<string, string> platformSharedCrates = null)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        ArgumentNullException.ThrowIfNull(vendored);
        ArgumentNullException.ThrowIfNull(platform);
        firstPartyCrates ??= new Dictionary<string, string>(StringComparer.Ordinal);
        platformSharedCrates ??= new Dictionary<string, string>(StringComparer.Ordinal);
        var manifest = CargoManifest.Parse(manifestText);
        var problems = manifest.FormatProblems.Select(p => $"{manifestShown}: {p}").ToList();
        var crateName = manifest.Name;
        var crateVersion = manifest.Version;
        if (string.IsNullOrEmpty(crateName) || string.IsNullOrEmpty(crateVersion))
        {
            problems.Add($"{manifestShown}: the [package] table names no name and version on lines of their own; the archive folder is named <name>-<version> from them");
        }

        if (!manifest.Package.TryGetValue("license", out var license) || license != License)
        {
            problems.Add($"{manifestShown}: the crate declares license = \"{license}\"; a crate of this repository declares license = \"{License}\" (the repository's LICENSE)");
        }

        if (!manifest.Package.TryGetValue("publish", out var publish) || publish != "false")
        {
            problems.Add($"{manifestShown}: the crate does not say publish = false; crates of this repository are never published on crates.io (they travel in the package's archive)");
        }

        if (!string.IsNullOrEmpty(crateName) && (vendored.Find(crateName).Count > 0 || platform.Find(crateName).Count > 0))
        {
            problems.Add($"{manifestShown}: the name {crateName} is a third-party crate's (vendored or the platform's); give the first-party crate a name no other crate uses");
        }

        if (!string.IsNullOrEmpty(crateName) && (firstPartyCrates.ContainsKey(crateName) || platformSharedCrates.ContainsKey(crateName)))
        {
            problems.Add($"{manifestShown}: the name {crateName} is another first-party crate's; give each first-party crate a name of its own");
        }

        foreach (var dependency in manifest.Dependencies)
        {
            var where = dependency.Section;
            var name = dependency.Name;
            if (dependency.IsPathGitOrWorkspace)
            {
                problems.Add($"{manifestShown}: [{where}] {name} is a path, git or workspace dependency; a crate in the archive can name only crates of the vendor folder (or the platform's shared crates), by exact version");
                continue;
            }

            var requirement = dependency.Requirement;
            var exact = requirement == null ? Match.Empty : ExactVersion.Match(requirement.Trim());
            if (!exact.Success)
            {
                problems.Add($"{manifestShown}: [{where}] {name} = \"{requirement}\" - name an EXACT version (\"=x.y.z\") of a crate the vendored or the platform's crates carry");
                continue;
            }

            var version = exact.Groups["version"].Value;
            if (firstPartyCrates.TryGetValue(name, out var firstPartyVersion))
            {
                if (version != firstPartyVersion)
                {
                    problems.Add($"{manifestShown}: [{where}] {name} {version} - the first-party crate {name} of this repository is at {firstPartyVersion}; name that version");
                }

                continue;
            }

            if (platformSharedCrates.TryGetValue(name, out var sharedVersion))
            {
                if (version != sharedVersion)
                {
                    problems.Add($"{manifestShown}: [{where}] {name} {version} - the platform's shared crate {name} of the FrontendBuilder this repository references is at {sharedVersion}; name that version");
                }

                continue;
            }

            var carried = vendored.Find(name).Concat(platform.Find(name)).Select(c => c.Version).Distinct(StringComparer.Ordinal).ToList();
            if (!carried.Contains(version, StringComparer.Ordinal))
            {
                problems.Add(carried.Count == 0
                    ? $"{manifestShown}: [{where}] {name} {version} - neither the vendored crates nor the platform's carry {name}; add it to the crate set (the owner approves a new crate first) or drop the dependency"
                    : $"{manifestShown}: [{where}] {name} {version} - the vendored or the platform's crates carry {name} {string.Join(", ", carried)}; name that version");
            }
        }

        var notes = new List<string>
        {
            $"{crateName} {crateVersion}: first-party (license {License}, the repository's LICENSE), exempt from the licence audit and not in the generated third-party notices; {manifest.Dependencies.Count} dependencies, each at an exact carried version",
        };
        var shared = manifest.Dependencies.Where(d => platformSharedCrates.ContainsKey(d.Name)).Select(d => d.Name).Distinct(StringComparer.Ordinal).ToList();
        if (shared.Count > 0)
        {
            notes.Add($"the platform's shared crates it names (patched to each frontend's own copy, never vendored): {string.Join(", ", shared.Select(n => n + " " + platformSharedCrates[n]))}");
        }

        return new CheckResult(NameFor(string.IsNullOrEmpty(crateName) ? manifestShown : crateName), problems, notes);
    }

    /// <summary>The version of the [package] table of a Cargo.toml (on a line of its own), or null.</summary>
    /// <param name="manifestText">The Cargo.toml.</param>
    public static string ReadPackageVersion(string manifestText)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        string section = null;
        foreach (var raw in manifestText.Split('\n'))
        {
            var line = raw.Trim();
            var header = Section.Match(line);
            if (header.Success)
            {
                section = header.Groups["name"].Value.Trim();
                continue;
            }

            var text = KeyString.Match(line);
            if (section == "package" && text.Success && text.Groups["key"].Value == "version")
            {
                return text.Groups["value"].Value;
            }
        }

        return null;
    }
}
