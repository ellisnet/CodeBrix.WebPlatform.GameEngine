using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Xml;
using System.Xml.Linq;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The HAND-WRITTEN header of a package's notices (<c>Rust/notices/notices-header-&lt;name&gt;.txt</c>,
/// the opening of the GENERATED <c>THIRD-PARTY-NOTICES-&lt;name&gt;.txt</c>) and its packing.
/// Checked, for each package: the header exists; it states that the package's first-party crate is
/// this repository's own code under Apache-2.0; it names every crate the crate set chooses by name
/// (the names of the crate set's dependencies; the generated parts list the rest); the generated
/// file carries the same; and the library project packs the generated file beside its archive
/// (<c>tools/&lt;archive folder&gt;</c>).
/// </summary>
public static class PackageNoticesCheck
{
    /// <summary>The check's name for one package.</summary>
    /// <param name="package">The package.</param>
    public static string NameFor(CratePackage package)
        => $"Notices: {package.NoticesFileName} is packed, and it and its header state the crate is ours and name the crates chosen by name";

    /// <summary>Runs the check on one package's files.</summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="package">The package.</param>
    public static CheckResult Run(RepositoryLayout layout, CratePackage package)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(package);
        var header = File.Exists(package.NoticesHeaderFile) ? File.ReadAllText(package.NoticesHeaderFile, Encoding.UTF8) : null;
        var notices = File.Exists(package.NoticesFile) ? File.ReadAllText(package.NoticesFile, Encoding.UTF8) : null;
        var project = File.Exists(package.ProjectFile) ? File.ReadAllText(package.ProjectFile) : null;
        var noticesFromProject = Path.GetRelativePath(package.ProjectFolder, package.NoticesFile);
        return Check(package, header, layout.Relative(package.NoticesHeaderFile), notices, layout.Relative(package.NoticesFile), project, layout.Relative(package.ProjectFile), noticesFromProject, ChosenCrates(package));
    }

    /// <summary>The crates a package's crate set chooses by name: the names of its dependencies, sorted.</summary>
    /// <param name="package">The package.</param>
    public static IReadOnlyList<string> ChosenCrates(CratePackage package)
    {
        ArgumentNullException.ThrowIfNull(package);
        return File.Exists(package.CrateSetManifest)
            ? CargoManifest.Parse(File.ReadAllText(package.CrateSetManifest)).Dependencies.Select(d => d.Name).Distinct(StringComparer.Ordinal).OrderBy(n => n, StringComparer.Ordinal).ToList()
            : Array.Empty<string>();
    }

    /// <summary>
    /// Checks the header text, the generated notices text and the project file that packs the
    /// generated notices.
    /// </summary>
    /// <param name="package">The package.</param>
    /// <param name="headerText">The hand-written header, or <c>null</c> when it does not exist.</param>
    /// <param name="headerShown">Its path as the messages show it.</param>
    /// <param name="noticesText">The generated notices file, or <c>null</c> when it does not exist.</param>
    /// <param name="noticesShown">Its path as the messages show it.</param>
    /// <param name="projectText">The library project file, or <c>null</c> when it does not exist.</param>
    /// <param name="projectShown">Its path as the messages show it.</param>
    /// <param name="noticesFromProject">The generated notices file's path relative to the project's folder.</param>
    /// <param name="chosenCrates">The crates the crate set chooses by name.</param>
    public static CheckResult Check(CratePackage package, string headerText, string headerShown, string noticesText, string noticesShown, string projectText, string projectShown, string noticesFromProject, IReadOnlyList<string> chosenCrates)
    {
        ArgumentNullException.ThrowIfNull(package);
        ArgumentNullException.ThrowIfNull(noticesFromProject);
        ArgumentNullException.ThrowIfNull(chosenCrates);
        var problems = new List<string>();
        if (headerText == null)
        {
            problems.Add($"{headerShown} does not exist; it is hand-written - write it with the crate's own-code statement and the credits of the crates chosen by name");
        }
        else
        {
            problems.AddRange(CheckText(package, headerText, headerShown, chosenCrates));
        }

        if (noticesText == null)
        {
            problems.Add($"{noticesShown} does not exist; it is generated from the header - run `LibraryChecker notices --write`");
        }
        else
        {
            problems.AddRange(CheckText(package, noticesText, noticesShown, chosenCrates));
        }

        if (projectText == null)
        {
            problems.Add($"{projectShown} does not exist");
        }
        else if (!PacksNotices(projectText, noticesFromProject, package.PackagePath))
        {
            problems.Add($"{projectShown} does not pack {noticesFromProject.Replace('/', '\\')}: add <None Include=\"{noticesFromProject.Replace('/', '\\')}\" Pack=\"true\" PackagePath=\"{package.PackagePath.Replace('/', '\\')}\" ... /> so that the notices travel beside the archive");
        }

        return new CheckResult(NameFor(package), problems, new[] { $"the crates chosen by name: {(chosenCrates.Count == 0 ? "none" : string.Join(", ", chosenCrates))}" });
    }

    private static IEnumerable<string> CheckText(CratePackage package, string text, string shown, IReadOnlyList<string> chosenCrates)
    {
        var flat = Regex.Replace(text, @"\s+", " ");
        foreach (var required in new[] { package.FirstPartyCrateName, "Apache-2.0" })
        {
            if (!flat.Contains(required, StringComparison.Ordinal))
            {
                yield return $"{shown} does not say \"{required}\"; it states that the crate {package.FirstPartyCrateName} is this repository's own code under its Apache-2.0 LICENSE";
            }
        }

        foreach (var crate in chosenCrates.Where(c => !Regex.IsMatch(flat, @"(?<![A-Za-z0-9_-])" + Regex.Escape(c) + @"(?![A-Za-z0-9_-])")))
        {
            yield return $"{shown} does not name {crate}, which the crate set chooses by name; the header says what each crate chosen by name is for";
        }
    }

    private static bool PacksNotices(string projectText, string noticesFromProject, string packagePath)
    {
        XDocument document;
        try
        {
            document = XDocument.Parse(projectText);
        }
        catch (XmlException)
        {
            return false;
        }

        static string Normal(string path) => (path ?? string.Empty).Trim().Replace('\\', '/').TrimEnd('/');
        return document.Descendants().Where(e => e.Name.LocalName == "None").Any(e =>
            string.Equals(Normal((string)e.Attribute("Include")), Normal(noticesFromProject), StringComparison.Ordinal)
            && string.Equals((string)e.Attribute("Pack"), "true", StringComparison.OrdinalIgnoreCase)
            && string.Equals(Normal((string)e.Attribute("PackagePath")), packagePath, StringComparison.Ordinal));
    }
}
