using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml;
using System.Xml.Linq;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;

/// <summary>
/// THE NO-ASP.NET RULE: nothing in the GameEngine
/// repository's libraries, packages or maintainer tool - nothing under <c>src/</c> or <c>libs/</c> -
/// references ASP.NET: no <c>Microsoft.AspNetCore.App</c> (or any <c>Microsoft.AspNetCore.*</c>)
/// framework reference, no Web SDK (<c>Microsoft.NET.Sdk.Web</c>, in the Project element's Sdk
/// attribute, an Sdk element or an Import of it) and no <c>Microsoft.AspNetCore.*</c> package
/// reference. Every MSBuild file there is read (<c>*.csproj</c>, <c>*.props</c>, <c>*.targets</c>,
/// build output and vendored crates skipped). The tests and the samples may use ASP.NET (a test
/// backend, a sample's backend), and are not read.
/// </summary>
public static class NoAspNetCheck
{
    /// <summary>The check's name.</summary>
    public const string Name = "No ASP.NET: nothing under src/ or libs/ references ASP.NET (no framework reference, no Web SDK, no Microsoft.AspNetCore package)";

    private const string AspNetPrefix = "Microsoft.AspNetCore";
    private const string WebSdk = "Microsoft.NET.Sdk.Web";

    private static readonly HashSet<string> SkippedDirectoryNames = new(StringComparer.OrdinalIgnoreCase) { "bin", "obj", "target", "artifacts", "TestResults", "vendor", ".git" };

    /// <summary>
    /// Runs the check on the repository's src/ and libs/ folders.
    /// </summary>
    /// <param name="layout">The repository's folders.</param>
    public static CheckResult Run(RepositoryLayout layout)
    {
        ArgumentNullException.ThrowIfNull(layout);
        var files = new[] { layout.Src, layout.Libs }.Where(Directory.Exists).SelectMany(MsBuildFiles).ToList();
        var problems = files.SelectMany(f => CheckFile(File.ReadAllText(f), layout.Relative(f))).ToList();
        return new CheckResult(Name, problems, new[] { $"{files.Count} MSBuild files read under src/ and libs/" });
    }

    /// <summary>
    /// Checks one MSBuild file's text.
    /// </summary>
    /// <param name="text">The file's text.</param>
    /// <param name="shown">Its path as the messages show it.</param>
    public static IEnumerable<string> CheckFile(string text, string shown)
    {
        ArgumentNullException.ThrowIfNull(text);
        XDocument document;
        try
        {
            document = XDocument.Parse(text);
        }
        catch (XmlException exception)
        {
            return new[] { $"{shown} is not a readable MSBuild file: {exception.Message}" };
        }

        var problems = new List<string>();
        var root = document.Root;
        if (root != null && SdkNames((string)root.Attribute("Sdk")).Any(IsWebSdk))
        {
            problems.Add($"{shown}: the project uses the Web SDK ({(string)root.Attribute("Sdk")}); use Microsoft.NET.Sdk - nothing in this repository's libraries is ASP.NET");
        }

        foreach (var element in document.Descendants())
        {
            var local = element.Name.LocalName;
            if (local == "Sdk" && IsWebSdk((string)element.Attribute("Name")))
            {
                problems.Add($"{shown}: <Sdk Name=\"{(string)element.Attribute("Name")}\"> brings in the Web SDK; nothing in this repository's libraries is ASP.NET");
            }
            else if (local == "Import" && SdkNames((string)element.Attribute("Sdk")).Any(IsWebSdk))
            {
                problems.Add($"{shown}: <Import Sdk=\"{(string)element.Attribute("Sdk")}\"> brings in the Web SDK; nothing in this repository's libraries is ASP.NET");
            }
            else if (local == "FrameworkReference" && IsAspNet((string)element.Attribute("Include") ?? (string)element.Attribute("Update")))
            {
                problems.Add($"{shown}: <FrameworkReference Include=\"{(string)element.Attribute("Include") ?? (string)element.Attribute("Update")}\"> references ASP.NET; remove it (no ASP.NET anywhere in this repository's libraries and packages)");
            }
            else if ((local == "PackageReference" || local == "PackageVersion") && IsAspNet((string)element.Attribute("Include") ?? (string)element.Attribute("Update")))
            {
                problems.Add($"{shown}: <{local} Include=\"{(string)element.Attribute("Include") ?? (string)element.Attribute("Update")}\"> is an ASP.NET package; remove it (no ASP.NET anywhere in this repository's libraries and packages)");
            }
        }

        return problems;
    }

    private static bool IsWebSdk(string sdk)
        => !string.IsNullOrWhiteSpace(sdk) && sdk.Trim().Split('/')[0].Trim().StartsWith(WebSdk, StringComparison.OrdinalIgnoreCase);

    private static bool IsAspNet(string id)
        => !string.IsNullOrWhiteSpace(id) && id.Trim().StartsWith(AspNetPrefix, StringComparison.OrdinalIgnoreCase);

    private static IEnumerable<string> SdkNames(string sdkAttribute)
        => string.IsNullOrWhiteSpace(sdkAttribute) ? Array.Empty<string>() : sdkAttribute.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);

    private static IEnumerable<string> MsBuildFiles(string folder)
    {
        var pending = new Stack<string>();
        pending.Push(folder);
        while (pending.Count > 0)
        {
            var directory = pending.Pop();
            foreach (var file in Directory.EnumerateFiles(directory).Where(f => f.EndsWith(".csproj", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".props", StringComparison.OrdinalIgnoreCase) || f.EndsWith(".targets", StringComparison.OrdinalIgnoreCase)).OrderBy(f => f, StringComparer.Ordinal))
            {
                yield return file;
            }

            foreach (var subdirectory in Directory.EnumerateDirectories(directory).Where(d => !SkippedDirectoryNames.Contains(Path.GetFileName(d))))
            {
                pending.Push(subdirectory);
            }
        }
    }
}
