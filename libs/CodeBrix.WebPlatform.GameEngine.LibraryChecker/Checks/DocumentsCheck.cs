using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// The repository's documents, where they must agree with its files: every path README-INDEX.txt
/// lists exists (the family's document collector reads it), and the root THIRD-PARTY-NOTICES.txt -
/// packed into both packages and written by hand - points at the generated notices of both
/// packages' crates and names every crate either crate set chooses by name.
/// </summary>
public static class DocumentsCheck
{
    /// <summary>The name of the index check.</summary>
    public const string IndexName = "Documents: every path README-INDEX.txt lists exists";

    /// <summary>The name of the root notices check.</summary>
    public const string RootNoticesName = "Documents: THIRD-PARTY-NOTICES.txt points at both packages' generated notices and names the crates chosen by name";

    private static readonly Regex ListedPath = new Regex(@"^[A-Za-z0-9_.\-]+(/[A-Za-z0-9_.\-]+)*\.(txt|md)$", RegexOptions.CultureInvariant);

    /// <summary>
    /// Runs both checks on the repository's files.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static IReadOnlyList<CheckResult> Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var index = File.Exists(layout.ReadmeIndexFile) ? File.ReadAllText(layout.ReadmeIndexFile, Encoding.UTF8) : null;
        var notices = File.Exists(layout.RootNoticesFile) ? File.ReadAllText(layout.RootNoticesFile, Encoding.UTF8) : null;
        return new[]
        {
            Index(index, relative => File.Exists(layout.Combine(relative))),
            RootNotices(notices, layout.Packages.Select(p => layout.Relative(p.NoticesFile)).ToList(), layout.Packages.SelectMany(PackageNoticesCheck.ChosenCrates).Distinct(StringComparer.Ordinal).OrderBy(c => c, StringComparer.Ordinal).ToList()),
        };
    }

    /// <summary>
    /// Checks README-INDEX.txt: every line that is a path (a file name ending in .txt or .md, with
    /// its folders) names a file that exists.
    /// </summary>
    /// <param name="indexText">README-INDEX.txt, or <c>null</c> when it does not exist.</param>
    /// <param name="exists">Whether a path relative to the repository root exists.</param>
    public static CheckResult Index(string indexText, Func<string, bool> exists)
    {
        ArgumentNullException.ThrowIfNull(exists);
        if (indexText == null)
        {
            return new CheckResult(IndexName, new[] { "README-INDEX.txt does not exist; it is the map of the repository's documents" });
        }

        var listed = indexText.Split('\n').Select(l => l.Trim()).Where(l => ListedPath.IsMatch(l)).Distinct(StringComparer.Ordinal).ToList();
        var problems = listed.Where(p => !exists(p)).Select(p => $"README-INDEX.txt lists {p}, which does not exist; correct the path or remove the entry").ToList();
        return new CheckResult(IndexName, problems, new[] { $"{listed.Count} paths listed" });
    }

    /// <summary>
    /// Checks the root THIRD-PARTY-NOTICES.txt: it names each generated notices file (by its path in
    /// the repository) and every crate chosen by name.
    /// </summary>
    /// <param name="noticesText">THIRD-PARTY-NOTICES.txt, or <c>null</c> when it does not exist.</param>
    /// <param name="generatedFiles">The generated notices files, relative to the repository root.</param>
    /// <param name="chosenCrates">The crates the crate sets choose by name.</param>
    public static CheckResult RootNotices(string noticesText, IReadOnlyList<string> generatedFiles, IReadOnlyList<string> chosenCrates)
    {
        ArgumentNullException.ThrowIfNull(generatedFiles);
        ArgumentNullException.ThrowIfNull(chosenCrates);
        if (noticesText == null)
        {
            return new CheckResult(RootNoticesName, new[] { "THIRD-PARTY-NOTICES.txt does not exist; it is packed into both packages" });
        }

        var flat = Regex.Replace(noticesText, @"\s+", string.Empty);
        var words = Regex.Replace(noticesText, @"\s+", " ");
        var problems = new List<string>();
        foreach (var generatedShown in generatedFiles.Where(g => !flat.Contains(g, StringComparison.Ordinal)))
        {
            problems.Add($"THIRD-PARTY-NOTICES.txt does not point at {generatedShown}, the generated notices that travel with the crates");
        }

        foreach (var crate in chosenCrates.Where(c => !Regex.IsMatch(words, @"(?<![A-Za-z0-9_-])" + Regex.Escape(c) + @"(?![A-Za-z0-9_-])")))
        {
            problems.Add($"THIRD-PARTY-NOTICES.txt does not name {crate}, which a crate set chooses by name; its entry for the vendored crates names each one");
        }

        return new CheckResult(RootNoticesName, problems);
    }
}
