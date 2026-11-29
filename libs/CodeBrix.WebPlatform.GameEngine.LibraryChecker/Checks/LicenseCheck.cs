using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.RustTools;
using CodeBrix.RustTools.Licensing;
using CodeBrix.RustTools.Projects;
using CodeBrix.RustTools.Vendoring;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The license gate, per package: audits the crates of its crate set that are compiled into a
/// platform application that uses its first-party crate (the wasm32 build of the crate set) against
/// the strictest tier, and every crate of the set against the vendored tier - each time also scanning the crate folders for license
/// files the crates do not declare. It also confirms that every vendored crate was audited.
/// </summary>
public static class LicenseCheck
{
    /// <summary>The platform a platform application is compiled for.</summary>
    public const string ApplicationTarget = "wasm32-unknown-unknown";

    /// <summary>
    /// Runs the audits. cargo is run offline against the vendor folder (cargo metadata only: it
    /// builds nothing and writes no target folder).
    /// </summary>
    /// <param name="package">The package.</param>
    /// <param name="allowlist">The approved licenses.</param>
    /// <param name="set">The vendored set; the vendored audit must cover it.</param>
    /// <param name="cancellationToken">Cancels the cargo runs.</param>
    /// <returns>One result per audit, a coverage result, and the audit reports.</returns>
    public static async Task<(IReadOnlyList<CheckResult> Results, LicenseAudits Audits)> RunAsync(CratePackage package, LicenseAllowlist allowlist, VendoredSet set, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(package);
        ArgumentNullException.ThrowIfNull(allowlist);
        ArgumentNullException.ThrowIfNull(set);
        var workbench = new RustWorkbench();
        var crateSet = workbench.OpenProject(package.CrateSet);

        var application = await workbench.AuditLicensesAsync(
            crateSet,
            allowlist.BuildApplicationPolicy(),
            new CargoMetadataOptions { Frozen = true, FilterPlatform = ApplicationTarget },
            LicenseAuditScope.LinkedClosure,
            cancellationToken).ConfigureAwait(false);
        var vendored = await workbench.AuditLicensesAsync(
            crateSet,
            allowlist.BuildVendoredPolicy(),
            new CargoMetadataOptions { Frozen = true },
            LicenseAuditScope.AllPackages,
            cancellationToken).ConfigureAwait(false);

        var results = new List<CheckResult>
        {
            ToResult($"Licenses: the crates compiled into a platform application that uses {package.FirstPartyCrateName} (strictest tier)", application),
            ToResult($"Licenses: the crates of the {package.Label} crate set (the vendored tier)", vendored),
            Directory.Exists(package.Vendor)
                ? Coverage($"Licenses: every vendored {package.Label} crate was audited", VendorFolder.Load(package.Vendor), vendored)
                : new CheckResult($"Licenses: every vendored {package.Label} crate was audited", Array.Empty<string>(), new[] { "no vendor folder: the package vendors no crate" }),
        };
        return (results, new LicenseAudits { Application = application, Vendored = vendored });
    }

    /// <summary>
    /// Turns an audit report into a check result: one problem per blocking crate.
    /// </summary>
    /// <param name="name">The check's name.</param>
    /// <param name="report">The audit report.</param>
    public static CheckResult ToResult(string name, LicenseAuditReport report)
    {
        ArgumentNullException.ThrowIfNull(report);
        var problems = report.BlockingFindings
            .Select(f => $"{f.CrateName} {f.Version} ({f.DeclaredExpression ?? "no license declared"}): {f.Reason}; only the owner adds a licence to tools/licensing/license-allowlist.json - drop the crate or ask him")
            .ToList();
        var scanned = report.Findings.Count(f => f.BundledLicensesScanned);
        var notes = new[]
        {
            $"{report.Findings.Count} crates: {report.ApprovedCount} approved, {report.ExemptCount} exempt (our own), {report.RejectedCount} rejected, {report.UnresolvedCount} unresolved; {scanned} crate folders scanned for license files",
        };
        return new CheckResult(name, problems, notes);
    }

    /// <summary>
    /// Confirms that every crate in a vendor folder has a finding in at least one of the audits,
    /// so nothing sits in the repository without having been judged.
    /// </summary>
    /// <param name="name">The check's name.</param>
    /// <param name="vendor">The vendor folder.</param>
    /// <param name="reports">The audits that should cover it.</param>
    public static CheckResult Coverage(string name, VendorFolder vendor, params LicenseAuditReport[] reports)
    {
        ArgumentNullException.ThrowIfNull(vendor);
        ArgumentNullException.ThrowIfNull(reports);
        var audited = new HashSet<string>(reports.SelectMany(r => r.Findings).Select(f => f.CrateName + "\n" + f.Version), StringComparer.Ordinal);
        var problems = vendor.Crates
            .Where(c => !audited.Contains(c.Name + "\n" + c.Version))
            .Select(c => $"{c.Name} {c.Version} is vendored ({c.DirectoryName}) but no license audit covered it; it is not part of the crate set's derivation - run `LibraryChecker revendor`")
            .ToList();
        return new CheckResult(name, problems, new[] { $"{vendor.Crates.Count} vendored crates" });
    }
}
