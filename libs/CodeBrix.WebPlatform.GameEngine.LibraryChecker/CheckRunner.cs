using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker;

/// <summary>
/// Runs the checks that guard what the repository holds outside <c>samples/</c>, for both
/// crate-carrying packages (GameEngine, CardsAndDice): the vendored third-party crates and their
/// masters, their agreement with the platform's crates (the strict rule, the binding crates, the
/// Core pin, the family pins and the one-Core rule), the first-party crates, the dependency rules,
/// the no-ASP.NET rule, the released web-sys features in use, the licences, the notices, the
/// documents, the no-Node rule and the no-workflow rule. Used by the LibraryChecker command line and
/// its tests.
/// </summary>
public static class CheckRunner
{
    /// <summary>The names of the check groups, in the order <c>all</c> runs them.</summary>
    public static readonly IReadOnlyList<string> Groups = new[] { "no-node", "no-aspnet", "vendor", "platform", "first-party", "family", "web-sys", "licenses", "notices", "documents" };

    /// <summary>
    /// Runs one group of checks, or all of them.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="group">One of <see cref="Groups"/>, or <c>all</c>.</param>
    /// <param name="writeNotices">For the notices group: write the generated notices files instead
    /// of comparing with them.</param>
    /// <param name="cancellationToken">Cancels the cargo runs.</param>
    /// <returns>Every check's result, in run order.</returns>
    /// <exception cref="ArgumentException"><paramref name="group"/> is not a known group.</exception>
    public static async Task<IReadOnlyList<CheckResult>> RunAsync(RepositoryLayout layout, string group = "all", bool writeNotices = false, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var all = string.Equals(group, "all", StringComparison.OrdinalIgnoreCase);
        if (!all && !Groups.Contains(group, StringComparer.OrdinalIgnoreCase))
        {
            throw new ArgumentException($"Unknown check '{group}'. Use one of: all, {string.Join(", ", Groups)}.", nameof(group));
        }

        bool Wanted(string name) => all || string.Equals(group, name, StringComparison.OrdinalIgnoreCase);
        var results = new List<CheckResult>();
        if (Wanted("no-node"))
        {
            results.Add(NoNodeCheck.Run(layout));
        }

        if (Wanted("no-aspnet"))
        {
            results.Add(NoAspNetCheck.Run(layout));
        }

        var masters = new Dictionary<CratePackage, CrateMasters>();
        CrateMasters MastersOf(CratePackage package)
        {
            if (!masters.TryGetValue(package, out var chain))
            {
                chain = VendorCommand.MastersOf(layout, package);
                masters[package] = chain;
            }

            return chain;
        }

        if (Wanted("vendor"))
        {
            foreach (var package in layout.Packages)
            {
                results.Add(VendorCheck.Crates(package, VendoredSet.Derive(package, MastersOf(package)), MastersOf(package)));
            }

            results.Add(VendorCheck.GitVisibility(layout));
            results.Add(GitHubWorkflowCheck.Run(layout));
        }

        if (Wanted("platform"))
        {
            foreach (var package in layout.Packages)
            {
                results.Add(PlatformCheck.StrictRule(layout, package));
                results.Add(PlatformCheck.BindingCrates(layout, package));
            }

            results.Add(PlatformCheck.CorePin(layout));
            results.Add(PlatformCheck.FamilyPins(layout));
        }

        if (Wanted("first-party"))
        {
            results.AddRange(FirstPartyCrateCheck.Run(layout));
        }

        if (Wanted("family"))
        {
            results.Add(FamilyCheck.Run(layout));
        }

        if (Wanted("web-sys"))
        {
            results.Add(WebSysFeaturesCheck.Run(layout));
        }

        if (Wanted("licenses") || Wanted("notices"))
        {
            var allowlist = LicenseAllowlist.Load(layout.AllowlistFile);
            foreach (var package in layout.Packages)
            {
                var set = VendoredSet.Derive(package, MastersOf(package));
                var (licenseResults, audits) = await LicenseCheck.RunAsync(package, allowlist, set, cancellationToken).ConfigureAwait(false);
                if (Wanted("licenses"))
                {
                    results.AddRange(licenseResults);
                }

                if (Wanted("notices"))
                {
                    if (writeNotices)
                    {
                        var changed = NoticesCheck.Write(layout, package, audits);
                        results.Add(new CheckResult($"Notices: {package.NoticesFileName} written", Array.Empty<string>(), new[] { changed ? "the file changed" : "the file was already up to date" }));
                    }
                    else
                    {
                        results.Add(NoticesCheck.Check(layout, package, audits));
                    }

                    results.Add(PackageNoticesCheck.Run(layout, package));
                }
            }
        }

        if (Wanted("documents"))
        {
            results.AddRange(DocumentsCheck.Run(layout));
        }

        return results;
    }
}
