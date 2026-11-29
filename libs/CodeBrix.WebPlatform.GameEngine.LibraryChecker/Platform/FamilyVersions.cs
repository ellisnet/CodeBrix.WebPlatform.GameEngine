using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Xml;
using System.Xml.Linq;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

/// <summary>
/// The versions of the other CodeBrix.WebPlatform packages, as the repository writes them in ONE
/// place (src/CodeBrix.WebPlatform.GameEngine/FamilyVersions.props, imported by every project that
/// references one): properties a project's references name as <c>$(Name)</c>. The checks read the
/// project files as text, so they expand those names with the values read here.
/// </summary>
public sealed class FamilyVersions
{
    /// <summary>The property that holds the platform's version (Core, FrontendBuilder, ...).</summary>
    public const string PlatformProperty = "CodeBrixWebPlatformVersion";

    /// <summary>The property that holds the WebGpu family's version (WebGpu, Graphics, Animation).</summary>
    public const string WebGpuProperty = "CodeBrixWebPlatformWebGpuVersion";

    /// <summary>The property that holds the Audio package's version.</summary>
    public const string AudioProperty = "CodeBrixWebPlatformAudioVersion";

    private static readonly Regex PropertyUse = new Regex(@"\$\((?<name>[A-Za-z_][A-Za-z0-9_]*)\)", RegexOptions.CultureInvariant);

    private FamilyVersions(IReadOnlyDictionary<string, string> properties)
    {
        Properties = properties;
    }

    /// <summary>Every property of the file, by name.</summary>
    public IReadOnlyDictionary<string, string> Properties { get; }

    /// <summary>The platform's version, or <c>null</c> when the file does not set it.</summary>
    public string Platform => Properties.TryGetValue(PlatformProperty, out var value) ? value : null;

    /// <summary>The WebGpu family's version, or <c>null</c>.</summary>
    public string WebGpu => Properties.TryGetValue(WebGpuProperty, out var value) ? value : null;

    /// <summary>The Audio package's version, or <c>null</c>.</summary>
    public string Audio => Properties.TryGetValue(AudioProperty, out var value) ? value : null;

    /// <summary>
    /// Reads the file; an absent or unreadable file gives no properties.
    /// </summary>
    /// <param name="path">FamilyVersions.props.</param>
    public static FamilyVersions Load(string path)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(path);
        if (!File.Exists(path))
        {
            return new FamilyVersions(new Dictionary<string, string>(StringComparer.Ordinal));
        }

        try
        {
            return Parse(File.ReadAllText(path));
        }
        catch (XmlException)
        {
            return new FamilyVersions(new Dictionary<string, string>(StringComparer.Ordinal));
        }
    }

    /// <summary>
    /// Reads the properties of a project file's text (every element of every PropertyGroup).
    /// </summary>
    /// <param name="text">The file's text.</param>
    /// <exception cref="XmlException">The text is not XML.</exception>
    public static FamilyVersions Parse(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        var properties = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var element in XDocument.Parse(text).Descendants().Where(e => e.Parent != null && e.Parent.Name.LocalName == "PropertyGroup"))
        {
            properties[element.Name.LocalName] = element.Value.Trim();
        }

        return new FamilyVersions(properties);
    }

    /// <summary>
    /// A project file's attribute text with every <c>$(Name)</c> of this file's properties replaced
    /// by its value (a name the file does not set is left as it is).
    /// </summary>
    /// <param name="text">The text (a Version attribute).</param>
    public string Expand(string text)
        => text == null ? null : PropertyUse.Replace(text, m => Properties.TryGetValue(m.Groups["name"].Value, out var value) ? value : m.Value);
}
