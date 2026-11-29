using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// What the checks read from a Cargo.toml of this repository (the first-party crate's, the crate
/// set's): the string and boolean keys of its [package] table, and every dependency of its
/// dependency tables ([dependencies], [dev-dependencies], [build-dependencies] and their
/// <c>[target.'cfg(...)'.*]</c> forms) with its version requirement. A dependency is written on
/// one line, as <c>name = "=x.y.z"</c> or <c>name = { version = "=x.y.z", ... }</c>; an inline
/// table may continue over several lines only inside a value that allows it (a feature list), as
/// TOML allows. A dependency written as a table of its own (<c>[dependencies.name]</c>) or in any
/// other form is reported in <see cref="FormatProblems"/>.
/// </summary>
public sealed class CargoManifest
{
    private static readonly Regex Section = new Regex(@"^\[(?<name>[^\[\]]+)\]\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex KeyString = new Regex(@"^(?<key>[A-Za-z0-9_-]+)\s*=\s*""(?<value>[^""]*)""\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex KeyBool = new Regex(@"^(?<key>[A-Za-z0-9_-]+)\s*=\s*(?<value>true|false)\s*(#.*)?$", RegexOptions.CultureInvariant);
    private static readonly Regex KeyTable = new Regex(@"^(?<key>[A-Za-z0-9_-]+)\s*=\s*\{(?<body>.*)\}\s*(#.*)?$", RegexOptions.CultureInvariant | RegexOptions.Singleline);
    private static readonly Regex TableString = new Regex(@"(?<key>[A-Za-z0-9_-]+)\s*=\s*""(?<value>[^""]*)""", RegexOptions.CultureInvariant);

    private CargoManifest(IReadOnlyDictionary<string, string> package, IReadOnlyList<CargoDependency> dependencies, IReadOnlyList<string> formatProblems)
    {
        Package = package;
        Dependencies = dependencies;
        FormatProblems = formatProblems;
    }

    /// <summary>The string and boolean keys of the [package] table (booleans as <c>true</c> / <c>false</c>).</summary>
    public IReadOnlyDictionary<string, string> Package { get; }

    /// <summary>The dependencies of every dependency table, in the order of the file.</summary>
    public IReadOnlyList<CargoDependency> Dependencies { get; }

    /// <summary>What could not be read, one line each, without the file's name.</summary>
    public IReadOnlyList<string> FormatProblems { get; }

    /// <summary>The [package] name, or <c>null</c>.</summary>
    public string Name => Package.TryGetValue("name", out var name) ? name : null;

    /// <summary>The [package] version, or <c>null</c>.</summary>
    public string Version => Package.TryGetValue("version", out var version) ? version : null;

    /// <summary>
    /// Reads a Cargo.toml.
    /// </summary>
    /// <param name="manifestText">The file's text.</param>
    public static CargoManifest Parse(string manifestText)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        var problems = new List<string>();
        var package = new Dictionary<string, string>(StringComparer.Ordinal);
        var dependencies = new List<CargoDependency>();
        string section = null;
        var lines = manifestText.Replace("\r\n", "\n", StringComparison.Ordinal).Split('\n');
        for (var i = 0; i < lines.Length; i++)
        {
            var line = StripComment(lines[i]).Trim();
            if (line.Length == 0)
            {
                continue;
            }

            var header = Section.Match(line);
            if (header.Success && line.StartsWith('['))
            {
                section = header.Groups["name"].Value.Trim();
                if (IsDependencySubTable(section))
                {
                    problems.Add($"[{section}] - write each dependency on one line of its [dependencies] table (`name = {{ version = \"=x.y.z\", ... }}`), so that the check can read it");
                }

                continue;
            }

            // A value that opens a bracket or a brace continues until it is closed (a feature list
            // over several lines inside an inline table).
            var statement = new StringBuilder(line);
            while (Depth(statement.ToString()) > 0 && i + 1 < lines.Length)
            {
                statement.Append(' ').Append(StripComment(lines[++i]).Trim());
            }

            line = statement.ToString();
            if (section == "package")
            {
                var text = KeyString.Match(line);
                var flag = KeyBool.Match(line);
                if (text.Success)
                {
                    package[text.Groups["key"].Value] = text.Groups["value"].Value;
                }
                else if (flag.Success)
                {
                    package[flag.Groups["key"].Value] = flag.Groups["value"].Value;
                }

                continue;
            }

            if (section == null || !IsDependencyTable(section))
            {
                continue;
            }

            var simple = KeyString.Match(line);
            var table = KeyTable.Match(line);
            if (simple.Success)
            {
                dependencies.Add(new CargoDependency(section, simple.Groups["key"].Value, simple.Groups["value"].Value, false));
            }
            else if (table.Success)
            {
                var body = table.Groups["body"].Value;
                var keys = TableString.Matches(body).GroupBy(m => m.Groups["key"].Value, StringComparer.Ordinal)
                    .ToDictionary(g => g.Key, g => g.First().Groups["value"].Value, StringComparer.Ordinal);
                var name = table.Groups["key"].Value;
                var notByVersion = keys.ContainsKey("path") || keys.ContainsKey("git") || Regex.IsMatch(body, @"(^|[\s,{])workspace\s*=");
                if (keys.TryGetValue("package", out var renamed))
                {
                    name = renamed;
                }

                dependencies.Add(new CargoDependency(section, name, keys.TryGetValue("version", out var version) ? version : null, notByVersion));
            }
            else
            {
                problems.Add($"[{section}] `{line}` - write each dependency on one line, as `name = \"=x.y.z\"` or `name = {{ version = \"=x.y.z\", ... }}`");
            }
        }

        return new CargoManifest(package, dependencies, problems);
    }

    /// <summary>True for a table that lists dependencies.</summary>
    /// <param name="section">The table's name, without brackets.</param>
    public static bool IsDependencyTable(string section)
        => section is "dependencies" or "dev-dependencies" or "build-dependencies"
            || (section.StartsWith("target.", StringComparison.Ordinal) && (section.EndsWith(".dependencies", StringComparison.Ordinal) || section.EndsWith(".dev-dependencies", StringComparison.Ordinal) || section.EndsWith(".build-dependencies", StringComparison.Ordinal)));

    private static bool IsDependencySubTable(string section)
    {
        foreach (var table in new[] { "dependencies.", "dev-dependencies.", "build-dependencies." })
        {
            if (section.StartsWith(table, StringComparison.Ordinal) || (section.StartsWith("target.", StringComparison.Ordinal) && section.Contains("." + table, StringComparison.Ordinal)))
            {
                return true;
            }
        }

        return false;
    }

    /// <summary>How many brackets and braces are open at the end of the text (outside strings).</summary>
    private static int Depth(string text)
    {
        var depth = 0;
        var inString = false;
        foreach (var c in text)
        {
            if (c == '"')
            {
                inString = !inString;
            }
            else if (!inString && (c == '[' || c == '{'))
            {
                depth++;
            }
            else if (!inString && (c == ']' || c == '}'))
            {
                depth--;
            }
        }

        return depth;
    }

    /// <summary>The line without a comment (a <c>#</c> outside a string).</summary>
    private static string StripComment(string line)
    {
        var inString = false;
        for (var i = 0; i < line.Length; i++)
        {
            if (line[i] == '"')
            {
                inString = !inString;
            }
            else if (line[i] == '#' && !inString)
            {
                return line.Substring(0, i);
            }
        }

        return line;
    }
}

/// <summary>One dependency of a <see cref="CargoManifest"/>.</summary>
/// <param name="Section">The table it is in (<c>dependencies</c>, <c>target.'cfg(...)'.dependencies</c>, ...).</param>
/// <param name="Name">The crate's name (the <c>package</c> key's value for a renamed dependency).</param>
/// <param name="Requirement">The version requirement as written, or <c>null</c> when it names none.</param>
/// <param name="IsPathGitOrWorkspace">True for a path, git or workspace dependency.</param>
public sealed record CargoDependency(string Section, string Name, string Requirement, bool IsPathGitOrWorkspace);
