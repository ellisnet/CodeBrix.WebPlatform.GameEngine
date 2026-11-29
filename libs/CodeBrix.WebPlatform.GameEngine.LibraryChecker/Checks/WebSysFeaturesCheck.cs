using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using CodeBrix.WebPlatform.FrontendBuilder.Crates;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// THE RELEASED WEB-SYS FEATURES IN USE: the platform's master copy of web-sys releases its purely
/// additive "unstable" bindings, and the platform ships the list of the released feature names
/// (<c>PlatformCrates.ReleasedWebSysFeatures</c> of the FrontendBuilder assembly); each add-in's
/// gate reports which of them its crates use. This check reads the web-sys features each
/// first-party crate names and reports those on the platform's list. It fails only on a manifest
/// it cannot read.
/// The list is looked up by reflection: against a platform release that ships none, the check is
/// named "(NOT YET WIRED)" and only lists the features named.
/// </summary>
public static class WebSysFeaturesCheck
{
    /// <summary>The check's name.</summary>
    public const string Name = "web-sys: the released web-sys features the first-party crates use";

    /// <summary>The name of the FrontendBuilder property that lists the released feature names.</summary>
    public const string ReleasedFeaturesProperty = "ReleasedWebSysFeatures";

    private static readonly Regex WebSysStart = new Regex(@"^\s*web-sys\s*=\s*\{", RegexOptions.CultureInvariant);
    private static readonly Regex Quoted = new Regex("\"(?<name>[^\"]+)\"", RegexOptions.CultureInvariant);

    /// <summary>
    /// Runs the check on the repository's first-party crates against the referenced platform.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var named = layout.Packages
            .Where(p => File.Exists(p.FirstPartyManifest))
            .ToDictionary(p => p.FirstPartyCrateName, p => FeaturesNamed(File.ReadAllText(p.FirstPartyManifest)), StringComparer.Ordinal);
        return Check(named, ReleasedFeatures(), Platform.PlatformRelease.Version);
    }

    /// <summary>
    /// The released feature names of the referenced platform release, or <c>null</c> when it ships
    /// no list (the check is not wired yet).
    /// </summary>
    public static IReadOnlyCollection<string> ReleasedFeatures()
    {
        var property = typeof(PlatformCrates).GetProperty(ReleasedFeaturesProperty, BindingFlags.Public | BindingFlags.Static);
        return property?.GetValue(null) is IEnumerable<string> features ? features.ToHashSet(StringComparer.Ordinal) : null;
    }

    /// <summary>
    /// Reports, per crate, the web-sys features it names and which of them are released.
    /// </summary>
    /// <param name="named">The web-sys features each first-party crate names, by crate.</param>
    /// <param name="released">The released feature names, or <c>null</c> when the platform ships no list.</param>
    /// <param name="platformVersion">The platform version, for the notes.</param>
    public static CheckResult Check(IReadOnlyDictionary<string, IReadOnlyList<string>> named, IReadOnlyCollection<string> released, string platformVersion)
    {
        ArgumentNullException.ThrowIfNull(named);
        var notes = new List<string>();
        if (released == null)
        {
            notes.Add($"NOT YET WIRED: the platform release this tool references (CodeBrix.WebPlatform {platformVersion}) ships no list of released web-sys feature names (PlatformCrates.{ReleasedFeaturesProperty}); the released features in use are reported once the family versions move to a platform release that has it");
        }

        foreach (var (crate, features) in named.OrderBy(n => n.Key, StringComparer.Ordinal))
        {
            var text = features.Count == 0 ? "no web-sys feature" : $"{features.Count} web-sys features";
            if (released != null)
            {
                var inUse = features.Where(released.Contains).ToList();
                text += inUse.Count == 0 ? ", none of them released" : $", released ones in use: {string.Join(", ", inUse)}";
            }

            notes.Add($"{crate}: names {text}");
        }

        return new CheckResult(released == null ? Name + " (NOT YET WIRED)" : Name, Array.Empty<string>(), notes);
    }

    /// <summary>
    /// The web-sys features a Cargo.toml names, in every dependency table that names web-sys with
    /// an inline table (<c>web-sys = { version = ..., features = [ ... ] }</c>, over several lines).
    /// </summary>
    /// <param name="manifestText">The Cargo.toml.</param>
    public static IReadOnlyList<string> FeaturesNamed(string manifestText)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        var features = new SortedSet<string>(StringComparer.Ordinal);
        var lines = manifestText.Split('\n');
        for (var i = 0; i < lines.Length; i++)
        {
            if (!WebSysStart.IsMatch(lines[i]))
            {
                continue;
            }

            var text = lines[i];
            var depth = text.Count(c => c == '{') - text.Count(c => c == '}');
            while (depth > 0 && i + 1 < lines.Length)
            {
                var next = lines[++i];
                var comment = next.IndexOf('#');
                next = comment >= 0 ? next.Substring(0, comment) : next;
                text += "\n" + next;
                depth += next.Count(c => c == '{') - next.Count(c => c == '}');
            }

            var start = text.IndexOf("features", StringComparison.Ordinal);
            if (start < 0)
            {
                continue;
            }

            var open = text.IndexOf('[', start);
            var close = open < 0 ? -1 : text.IndexOf(']', open);
            if (open >= 0 && close > open)
            {
                foreach (Match match in Quoted.Matches(text.Substring(open, close - open)))
                {
                    features.Add(match.Groups["name"].Value);
                }
            }
        }

        return features.ToList();
    }
}
