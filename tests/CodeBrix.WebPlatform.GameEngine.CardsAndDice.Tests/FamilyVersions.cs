using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml.Linq;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests;

/// <summary>
/// The versions of the other CodeBrix.WebPlatform packages as src/CodeBrix.WebPlatform.GameEngine/FamilyVersions.props
/// writes them, so that a test reading a project file can expand <c>$(Name)</c> in a Version attribute.
/// </summary>
internal static class FamilyVersions
{
    /// <summary>The properties of FamilyVersions.props below a repository root (empty when it is not there).</summary>
    public static IReadOnlyDictionary<string, string> Read(string root)
    {
        var path = root == null ? null : Path.Combine(root, "src", "CodeBrix.WebPlatform.GameEngine", "FamilyVersions.props");
        return path == null || !File.Exists(path)
            ? new Dictionary<string, string>()
            : XDocument.Load(path).Descendants().Where(e => e.Parent?.Name.LocalName == "PropertyGroup").ToDictionary(e => e.Name.LocalName, e => e.Value.Trim());
    }

    /// <summary>A Version attribute with every <c>$(Name)</c> of the file's properties replaced by its value.</summary>
    public static string Expand(string text, IReadOnlyDictionary<string, string> versions)
        => text == null ? null : Regex.Replace(text, @"\$\(([A-Za-z0-9_]+)\)", m => versions.TryGetValue(m.Groups[1].Value, out var value) ? value : m.Value);
}
