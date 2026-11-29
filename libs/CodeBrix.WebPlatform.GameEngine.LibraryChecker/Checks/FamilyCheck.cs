using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml;
using System.Xml.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// THE DEPENDENCY RULES of the CodeBrix.WebPlatform family as they apply to this repository: the GameEngine package depends on the platform's Core and on the WebGpu,
/// Graphics and Audio packages - NOT on the Animation package; the CardsAndDice package on Core, on
/// the GameEngine package of this repository and on the Animation package; the assets assembly it
/// carries on Core ONLY. Checked: every project file outside <c>samples/</c> references, of the
/// <c>CodeBrix.WebPlatform.*</c> packages, only those its role allows (the libraries exactly their
/// dependencies; the maintainer tool and the tests also the platform's other packages and the
/// family packages above); every project reference stays inside the repository; the first-party
/// crates name, of the <c>codebrix-*</c> crates, only the crates of the packages their package
/// depends on and the platform's browser-free types crate (never the platform's main crate); the
/// crate sets name none; and the vendor folders hold none.
/// </summary>
public static class FamilyCheck
{
    /// <summary>The check's name.</summary>
    public const string Name = "Family: every project and crate names only the CodeBrix.WebPlatform packages and crates its package depends on";

    /// <summary>The prefix of the family's package ids.</summary>
    public const string FamilyPackagePrefix = "CodeBrix.WebPlatform.";

    /// <summary>The prefix of the family's crate names.</summary>
    public const string FamilyCratePrefix = "codebrix-";

    /// <summary>The licence suffix of the family's package ids.</summary>
    public const string LicenceSuffix = ".ApacheLicenseForever";

    /// <summary>This repository's own projects (by name prefix).</summary>
    public const string OwnPrefix = "CodeBrix.WebPlatform.GameEngine";

    /// <summary>The platform's own packages (by id without the licence suffix), which the tool and the tests may reference.</summary>
    public static readonly IReadOnlyList<string> PlatformPackages = new[]
    {
        "CodeBrix.WebPlatform.Core", "CodeBrix.WebPlatform.Backend", "CodeBrix.WebPlatform.BackendMapper", "CodeBrix.WebPlatform.FrontendBuilder",
    };

    /// <summary>The family packages this repository's packages depend on (by id without the licence suffix).</summary>
    public static readonly IReadOnlyList<string> DependedOnPackages = new[]
    {
        "CodeBrix.WebPlatform.WebGpu", "CodeBrix.WebPlatform.WebGpu.Graphics", "CodeBrix.WebPlatform.Audio", "CodeBrix.WebPlatform.WebGpu.Animation",
    };

    /// <summary>
    /// The family packages each project whose assembly ships in a package may reference (by id
    /// without the licence suffix), by its path relative to the root; and the projects of this
    /// repository it may reference.
    /// </summary>
    public static readonly IReadOnlyDictionary<string, (string[] Packages, string[] Projects)> LibraryRules = new Dictionary<string, (string[], string[])>(StringComparer.Ordinal)
    {
        [RepositoryLayout.PackageProjectFiles[0]] = (new[] { "CodeBrix.WebPlatform.Core", "CodeBrix.WebPlatform.WebGpu", "CodeBrix.WebPlatform.WebGpu.Graphics", "CodeBrix.WebPlatform.Audio" }, Array.Empty<string>()),
        [RepositoryLayout.PackageProjectFiles[1]] = (new[] { "CodeBrix.WebPlatform.Core", "CodeBrix.WebPlatform.WebGpu.Animation" }, new[] { "CodeBrix.WebPlatform.GameEngine", "CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets" }),
        [RepositoryLayout.PackageProjectFiles[2]] = (new[] { "CodeBrix.WebPlatform.Core" }, Array.Empty<string>()),
    };

    /// <summary>The family crates the GameEngine crate may name: the first-party crates of the packages it depends on, and the platform's types crate.</summary>
    public static readonly IReadOnlyList<string> GameEngineCrates = new[] { "codebrix-webgpu", "codebrix-webgpu-graphics", "codebrix-audio", "codebrix-webplatform-types" };

    /// <summary>The family crates the CardsAndDice crate may name: the engine's, the engine itself and the Animation package's.</summary>
    public static readonly IReadOnlyList<string> CardsAndDiceCrates = GameEngineCrates.Concat(new[] { "codebrix-gameengine", "codebrix-webgpu-animation" }).ToArray();

    private static readonly HashSet<string> BuildOutputDirectoryNames = new(StringComparer.OrdinalIgnoreCase) { "bin", "obj", "target", "artifacts", "TestResults", ".git", ".vs", ".idea", "vendor" };

    /// <summary>
    /// Runs the check on the repository.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var problems = new List<string>();
        var projects = 0;
        foreach (var project in ProjectFiles(layout.Root, layout.Samples))
        {
            projects++;
            problems.AddRange(CheckProject(layout, project));
        }

        foreach (var package in layout.Packages)
        {
            var allowed = package == layout.GameEngine ? GameEngineCrates : CardsAndDiceCrates;
            if (File.Exists(package.FirstPartyManifest))
            {
                problems.AddRange(CheckCrateManifest(File.ReadAllText(package.FirstPartyManifest), layout.Relative(package.FirstPartyManifest), allowed.ToArray()));
            }

            if (File.Exists(package.CrateSetManifest))
            {
                problems.AddRange(CheckCrateManifest(File.ReadAllText(package.CrateSetManifest), layout.Relative(package.CrateSetManifest), Array.Empty<string>()));
            }

            if (Directory.Exists(package.Vendor))
            {
                foreach (var crate in CrateSnapshot.FromDirectory(package.Vendor).Crates.Where(c => c.Name.StartsWith(FamilyCratePrefix, StringComparison.Ordinal)))
                {
                    problems.Add($"{layout.Relative(package.Vendor)}/{crate.Folder}: a crate of the CodeBrix.WebPlatform family is vendored; the platform's crates reach a frontend through its patch table and another member's crates through its own package - remove it");
                }
            }
        }

        return new CheckResult(Name, problems, new[] { $"{projects} project files, both first-party crates, both crate sets and the vendor folders read" });
    }

    /// <summary>
    /// Checks a crate manifest's dependencies: of the <c>codebrix-*</c> crates it may name only those
    /// in <paramref name="allowed"/>.
    /// </summary>
    /// <param name="manifestText">The Cargo.toml.</param>
    /// <param name="manifestShown">Its path as the messages show it.</param>
    /// <param name="allowed">The family crates it may name (none, for a crate set).</param>
    public static IEnumerable<string> CheckCrateManifest(string manifestText, string manifestShown, IReadOnlyCollection<string> allowed)
    {
        ArgumentNullException.ThrowIfNull(manifestText);
        ArgumentNullException.ThrowIfNull(allowed);
        foreach (var dependency in CargoManifest.Parse(manifestText).Dependencies)
        {
            if (dependency.Name.StartsWith(FamilyCratePrefix, StringComparison.Ordinal) && !allowed.Contains(dependency.Name))
            {
                yield return allowed.Count == 0
                    ? $"{manifestShown}: [{dependency.Section}] {dependency.Name} - a crate set names no crate of the CodeBrix.WebPlatform family (first-party crates are named by the first-party crate's own manifest)"
                    : $"{manifestShown}: [{dependency.Section}] {dependency.Name} - of the CodeBrix.WebPlatform family's crates this crate names only {string.Join(", ", allowed)} (the crates of the packages its package depends on, and the platform's browser-free crate), never the platform's main crate or a crate of a package it does not depend on";
            }
        }
    }

    /// <summary>
    /// Checks one project file's package and project references.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    /// <param name="projectFile">The project file.</param>
    public static IEnumerable<string> CheckProject(RepositoryLayout layout, string projectFile)
    {
        ArgumentNullException.ThrowIfNull(layout);
        ArgumentNullException.ThrowIfNull(projectFile);
        var shown = layout.Relative(projectFile);
        XDocument document;
        try
        {
            document = XDocument.Load(projectFile);
        }
        catch (XmlException exception)
        {
            return new[] { $"{shown} is not a readable project file: {exception.Message}" };
        }

        var problems = new List<string>();
        var isLibrary = LibraryRules.TryGetValue(shown, out var rule);
        foreach (var reference in document.Descendants().Where(e => e.Name.LocalName == "PackageReference"))
        {
            var id = (string)reference.Attribute("Include") ?? (string)reference.Attribute("Update") ?? string.Empty;
            if (!id.StartsWith(FamilyPackagePrefix, StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            var bare = id.EndsWith(LicenceSuffix, StringComparison.OrdinalIgnoreCase) ? id.Substring(0, id.Length - LicenceSuffix.Length) : id;
            if (isLibrary)
            {
                if (!rule.Packages.Contains(bare, StringComparer.OrdinalIgnoreCase))
                {
                    problems.Add($"{shown} references {id}; this project references, of the CodeBrix.WebPlatform packages, only {string.Join(", ", rule.Packages)}");
                }

                continue;
            }

            var platform = PlatformPackages.Any(p => string.Equals(bare, p, StringComparison.OrdinalIgnoreCase))
                || bare.StartsWith("CodeBrix.WebPlatform.FrontendBuilder.", StringComparison.OrdinalIgnoreCase);
            var dependedOn = DependedOnPackages.Any(p => string.Equals(bare, p, StringComparison.OrdinalIgnoreCase));
            var own = bare.Equals(OwnPrefix, StringComparison.OrdinalIgnoreCase) || bare.StartsWith(OwnPrefix + ".", StringComparison.OrdinalIgnoreCase);
            if (!platform && !dependedOn && !own)
            {
                problems.Add($"{shown} references the package {id}, a member of the CodeBrix.WebPlatform family this repository's packages do not depend on");
            }
        }

        foreach (var reference in document.Descendants().Where(e => e.Name.LocalName == "ProjectReference"))
        {
            var include = ((string)reference.Attribute("Include") ?? string.Empty).Replace('\\', Path.DirectorySeparatorChar);
            var target = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(projectFile), include));
            var targetName = Path.GetFileNameWithoutExtension(target);
            if (!(target + Path.DirectorySeparatorChar).StartsWith(layout.Root + Path.DirectorySeparatorChar, StringComparison.Ordinal) || target.StartsWith(layout.Samples + Path.DirectorySeparatorChar, StringComparison.Ordinal))
            {
                problems.Add($"{shown} references the project {include.Replace('\\', '/')}, outside this repository's own projects; reference a package instead");
            }
            else if (!targetName.StartsWith(OwnPrefix, StringComparison.Ordinal))
            {
                problems.Add($"{shown} references the project {include.Replace('\\', '/')}, which is not one of this repository's projects ({OwnPrefix}*)");
            }
            else if (isLibrary && !rule.Projects.Contains(targetName, StringComparer.Ordinal))
            {
                problems.Add($"{shown} references the project {targetName}; this project references, of this repository's projects, only {(rule.Projects.Length == 0 ? "none" : string.Join(", ", rule.Projects))}");
            }
        }

        return problems;
    }

    /// <summary>The project files outside <c>samples/</c> and the build output folders.</summary>
    /// <param name="root">The repository root.</param>
    /// <param name="samples">The samples folder, which is skipped.</param>
    public static IEnumerable<string> ProjectFiles(string root, string samples)
    {
        var pending = new Stack<string>();
        pending.Push(root);
        while (pending.Count > 0)
        {
            var directory = pending.Pop();
            foreach (var file in Directory.EnumerateFiles(directory, "*.csproj").OrderBy(f => f, StringComparer.Ordinal))
            {
                yield return file;
            }

            foreach (var subdirectory in Directory.EnumerateDirectories(directory))
            {
                if (!BuildOutputDirectoryNames.Contains(Path.GetFileName(subdirectory)) && !string.Equals(subdirectory, samples, StringComparison.Ordinal))
                {
                    pending.Push(subdirectory);
                }
            }
        }
    }
}
