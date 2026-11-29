using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using CodeBrix.RustTools.Licensing;
using CodeBrix.RustTools.Notices;
using CodeBrix.RustTools.Projects;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// Writes, or checks, the generated notices of a package's vendored crates
/// (<c>Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt</c>, packed into the GameEngine package;
/// <c>THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt</c>, the CardsAndDice package's): the
/// hand-written header beside it, then Part 1, the crates compiled into a platform application that
/// uses the package's first-party crate, and Part 2, the rest of the vendored crates, each with its
/// license texts.
/// </summary>
public static class NoticesCheck
{
    /// <summary>The check's name when a package's file is compared.</summary>
    /// <param name="package">The package.</param>
    public static string NameFor(CratePackage package) => $"Notices: {package.NoticesFileName} is up to date";

    /// <summary>
    /// Builds the notices text from the license audits.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    /// <param name="audits">The license audits.</param>
    /// <exception cref="FileNotFoundException">The notices header file is missing.</exception>
    public static string Generate(RepositoryLayout layout, CratePackage package, LicenseAudits audits)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        ArgumentNullException.ThrowIfNull(audits);
        var lockFile = CargoLockFile.Load(package.CrateSetLock);
        var linkedIds = new HashSet<string>(audits.Application.Findings.Select(f => f.PackageId), StringComparer.Ordinal);
        var vendoredOnly = audits.Vendored.Findings.Where(f => !linkedIds.Contains(f.PackageId)).ToList();
        var sections = new[]
        {
            new ThirdPartyNoticesSection
            {
                Title = $"PART 1 - the crates compiled into a platform application that uses {package.FirstPartyCrateName}",
                Introduction = Wrap("These crates are linked into the WebAssembly file of a platform application whose frontend uses "
                    + $"the crate {package.FirstPartyCrateName} this package brings (an application compiles in those it uses). "
                    + "Each is a byte-for-byte copy of its master - the platform's copy, or the copy of the package of the family it "
                    + "comes from - or, where no package this one depends on provides it, as crates.io published it. "
                    + $"Their source is in the crate archive of the {package.ProjectName} package and in the repository at "
                    + $"{layout.Relative(package.Vendor)}, unmodified."),
                Report = audits.Application,
                LockFile = lockFile,
            },
            new ThirdPartyNoticesSection
            {
                Title = "PART 2 - the crates that are carried but not compiled into an application",
                Introduction = "These crates are named by the crate set's Cargo.lock - for build scripts and procedural macros,\n"
                    + "which run while an application is compiled, and for other targets - and cargo needs them to\n"
                    + "resolve a frontend offline, so the package carries them, unmodified. None of their code is in an\n"
                    + "application's WebAssembly file.",
                Report = new LicenseAuditReport { Findings = vendoredOnly, Policy = audits.Vendored.Policy, Scope = audits.Vendored.Scope },
                LockFile = lockFile,
            },
        };
        return ThirdPartyNoticesGenerator.Generate(sections, new ThirdPartyNoticesOptions { Header = ReadHeader(package.NoticesHeaderFile) });
    }

    /// <summary>
    /// Compares the generated text with the committed notices file.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    /// <param name="audits">The license audits.</param>
    public static CheckResult Check(RepositoryLayout layout, CratePackage package, LicenseAudits audits)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        var problems = new List<string>();
        var expected = Generate(layout, package, audits);
        var shown = layout.Relative(package.NoticesFile);
        if (!File.Exists(package.NoticesFile))
        {
            problems.Add($"{shown} does not exist; run `LibraryChecker notices --write`");
        }
        else
        {
            var actual = File.ReadAllText(package.NoticesFile, Encoding.UTF8).Replace("\r\n", "\n", StringComparison.Ordinal);
            if (!string.Equals(actual, expected, StringComparison.Ordinal))
            {
                problems.Add($"{shown} differs from what the header and the vendored crates produce; run `LibraryChecker notices --write` and review the change");
            }
        }

        return new CheckResult(NameFor(package), problems);
    }

    /// <summary>
    /// Writes the notices file (line feeds, UTF-8 without a byte-order mark).
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    /// <param name="audits">The license audits.</param>
    /// <returns>True when the file's content changed.</returns>
    public static bool Write(RepositoryLayout layout, CratePackage package, LicenseAudits audits)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        var text = Generate(layout, package, audits);
        var existing = File.Exists(package.NoticesFile) ? File.ReadAllText(package.NoticesFile, Encoding.UTF8) : null;
        if (string.Equals(existing, text, StringComparison.Ordinal))
        {
            return false;
        }

        Directory.CreateDirectory(package.NoticesFolder);
        File.WriteAllText(package.NoticesFile, text, new UTF8Encoding(false));
        return true;
    }

    /// <summary>Wraps a paragraph at 100 columns (the width of the generated text).</summary>
    /// <param name="text">The paragraph, on one line.</param>
    internal static string Wrap(string text)
    {
        var lines = new List<string>();
        var line = new StringBuilder();
        foreach (var word in text.Split(' ', StringSplitOptions.RemoveEmptyEntries))
        {
            if (line.Length > 0 && line.Length + 1 + word.Length > 100)
            {
                lines.Add(line.ToString());
                line.Clear();
            }

            line.Append(line.Length == 0 ? word : " " + word);
        }

        if (line.Length > 0)
        {
            lines.Add(line.ToString());
        }

        return string.Join("\n", lines);
    }

    private static string ReadHeader(string path)
    {
        if (!File.Exists(path))
        {
            throw new FileNotFoundException($"The notices header '{path}' does not exist. It is hand-written; create it before generating the notices.", path);
        }

        return File.ReadAllText(path, Encoding.UTF8);
    }
}
