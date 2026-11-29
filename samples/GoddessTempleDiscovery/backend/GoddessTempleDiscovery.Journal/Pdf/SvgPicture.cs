using System;
using System.Globalization;
using System.Linq;
using System.Xml;
using System.Xml.Linq;

namespace GoddessTempleDiscovery.Journal.Pdf;

/// <summary>A parsed picture: its root element and its view box (the desktop game's <c>SvgInliner.Parse</c>).</summary>
/// <param name="Root">The root &lt;svg&gt; element.</param>
/// <param name="MinX">The view box's left.</param>
/// <param name="MinY">The view box's top.</param>
/// <param name="Width">The view box's width.</param>
/// <param name="Height">The view box's height.</param>
public sealed record SvgPicture(XElement Root, double MinX, double MinY, double Width, double Height)
{
    /// <summary>Parses SVG text (comments are dropped; a document type declaration is refused).</summary>
    /// <param name="svg">The SVG text.</param>
    /// <returns>The picture.</returns>
    /// <exception cref="FormatException">When the text is not an SVG document with a usable size.</exception>
    /// <exception cref="XmlException">When the text is not well-formed XML.</exception>
    public static SvgPicture Parse(string svg)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(svg);
        var settings = new XmlReaderSettings { DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null };
        using var text = new System.IO.StringReader(svg);
        using var reader = XmlReader.Create(text, settings);
        var document = XDocument.Load(reader, LoadOptions.None);
        var root = document.Root;
        if (root == null || root.Name.LocalName != "svg")
        {
            throw new FormatException("Not an SVG document.");
        }

        foreach (var comment in document.DescendantNodes().OfType<XComment>().ToArray())
        {
            comment.Remove();
        }

        double minX = 0, minY = 0, width = 0, height = 0;
        var viewBox = (string)root.Attribute("viewBox");
        if (!string.IsNullOrWhiteSpace(viewBox))
        {
            var parts = viewBox.Split(new[] { ' ', ',' }, StringSplitOptions.RemoveEmptyEntries)
                .Select(p => double.Parse(p, CultureInfo.InvariantCulture)).ToArray();
            if (parts.Length == 4)
            {
                (minX, minY, width, height) = (parts[0], parts[1], parts[2], parts[3]);
            }
        }

        if (width <= 0 || height <= 0)
        {
            width = Length((string)root.Attribute("width"));
            height = Length((string)root.Attribute("height"));
        }

        if (width <= 0 || height <= 0)
        {
            throw new FormatException("The SVG document has no usable size.");
        }

        return new SvgPicture(root, minX, minY, width, height);
    }

    private static double Length(string value)
    {
        if (string.IsNullOrWhiteSpace(value))
        {
            return 0;
        }

        var digits = new string(value.TakeWhile(c => char.IsDigit(c) || c == '.' || c == '-').ToArray());
        return double.TryParse(digits, NumberStyles.Float, CultureInfo.InvariantCulture, out var number) ? number : 0;
    }
}
