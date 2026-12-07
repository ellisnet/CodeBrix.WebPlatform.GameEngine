using System.IO;
using System.Linq;
using CodeBrix.PdfDocuments.Drawing;
using CodeBrix.PdfDocuments.Pdf;
using GoddessTempleDiscovery.Assets;
using GoddessTempleDiscovery.Journal.Pdf;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Journal.Tests;

/// <summary>The art drawn as vectors, and the drawn part of a picture worked out from its shapes.</summary>
public class SvgToPdfTests
{
    private const string Fixture =
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">" +
        "<defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#D9A441\"/><stop offset=\"1\" stop-color=\"#000\"/></linearGradient></defs>" +
        "<path d=\"M10,10 L30,10 L20,30 Z\" fill=\"#B8322A\"/>" +
        "<rect x=\"40\" y=\"10\" width=\"20\" height=\"10\" fill=\"url(#g)\" stroke=\"#1E1A17\" stroke-width=\"1\"/>" +
        "<circle cx=\"80\" cy=\"15\" r=\"5\" fill=\"#2A4B8D\" opacity=\"0.5\"/>" +
        "<ellipse cx=\"20\" cy=\"50\" rx=\"8\" ry=\"4\" fill=\"#C8955A\"/>" +
        "<polygon points=\"40,40 60,40 50,60\" fill=\"#7A8A3A\"/>" +
        "<polyline points=\"70,40 80,60 90,40\" fill=\"none\" stroke=\"#1E1A17\" stroke-width=\"2\"/>" +
        "<line x1=\"10\" y1=\"80\" x2=\"90\" y2=\"80\" stroke=\"#A8761F\"/>" +
        "<g transform=\"translate(50,90) scale(2) rotate(45) matrix(1 0 0 1 0 0)\" fill=\"#EDE6D6\"><rect x=\"-2\" y=\"-2\" width=\"4\" height=\"4\"/></g>" +
        "<text x=\"0\" y=\"0\">skipped</text>" +
        "</svg>";

    [Fact]
    public void every_supported_element_kind_is_drawn()
    {
        //Arrange
        using var document = new PdfDocument();
        var page = document.AddPage();
        using var gfx = XGraphics.FromPdfPage(page);

        //Act
        var drawn = SvgToPdf.Draw(gfx, Fixture, new XRect(50, 50, 300, 300));

        //Assert - path, rect, circle, ellipse, polygon, polyline, line and the rect inside the group; the text is skipped
        drawn.Should().Be(8);
        using var stream = new MemoryStream();
        document.Save(stream);
        stream.Length.Should().BeGreaterThan(500);
    }

    [Fact]
    public void transforms_compose_left_to_right_as_svg_says()
    {
        //Act
        var matrix = SvgToPdf.ParseTransform("translate(10,20) scale(2)");
        var point = matrix.Transform(new XPoint(1, 1));

        //Assert - scale first, then translate
        point.X.Should().BeApproximately(12, 1e-9);
        point.Y.Should().BeApproximately(22, 1e-9);
    }

    [Fact]
    public void a_rotation_about_a_point_keeps_that_point()
    {
        //Act
        var point = SvgToPdf.ParseTransform("rotate(90 5 5)").Transform(new XPoint(5, 5));
        var turned = SvgToPdf.ParseTransform("rotate(90)").Transform(new XPoint(1, 0));

        //Assert
        point.X.Should().BeApproximately(5, 1e-9);
        point.Y.Should().BeApproximately(5, 1e-9);
        turned.X.Should().BeApproximately(0, 1e-9);
        turned.Y.Should().BeApproximately(1, 1e-9);
    }

    [Fact]
    public void ContentBounds_is_the_box_around_what_is_painted()
    {
        //Arrange - a filled square, and a stroked line 2 wide, under a group's transform; an unpainted shape and a
        //  nearly transparent one do not count
        const string svg =
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 400\">" +
            "<rect x=\"100\" y=\"120\" width=\"50\" height=\"30\" fill=\"#B8322A\"/>" +
            "<g transform=\"translate(200,0) scale(2)\"><line x1=\"10\" y1=\"100\" x2=\"40\" y2=\"100\" stroke=\"#1E1A17\" stroke-width=\"2\"/></g>" +
            "<rect x=\"0\" y=\"0\" width=\"400\" height=\"10\" fill=\"none\"/>" +
            "<rect x=\"0\" y=\"390\" width=\"400\" height=\"10\" fill=\"#000000\" opacity=\"0.01\"/>" +
            "</svg>";

        //Act
        var bounds = SvgToPdf.ContentBounds(svg);

        //Assert - the square spans x 100..150, y 120..150; the line, widened by 1 and then scaled and moved, spans
        //  x 200 + 2 * 9 = 218 .. 200 + 2 * 41 = 282 and y 2 * 99 = 198 .. 2 * 101 = 202
        bounds.X.Should().BeApproximately(100, 1e-9);
        bounds.Y.Should().BeApproximately(120, 1e-9);
        bounds.Right.Should().BeApproximately(282, 1e-9);
        bounds.Bottom.Should().BeApproximately(202, 1e-9);
    }

    [Fact]
    public void ContentBounds_is_cut_to_the_view_box_and_is_the_view_box_when_nothing_is_drawn()
    {
        //Arrange
        const string bleeding = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"><circle cx=\"0\" cy=\"50\" r=\"80\" fill=\"#2A4B8D\"/></svg>";
        const string empty = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 60\"><rect x=\"10\" y=\"10\" width=\"5\" height=\"5\" fill=\"none\"/></svg>";

        //Act
        var cut = SvgToPdf.ContentBounds(bleeding);
        var whole = SvgToPdf.ContentBounds(empty);

        //Assert
        (cut.X, cut.Y, cut.Width, cut.Height).Should().Be((0.0, 0.0, 80.0, 100.0));
        (whole.X, whole.Y, whole.Width, whole.Height).Should().Be((0.0, 0.0, 100.0, 60.0));
    }

    [Fact]
    public void two_gradients_of_one_id_paint_as_the_first_in_Draw_and_in_ContentBounds()
    {
        //Arrange - the first gradient of id "g" has a colour, the second has no stop (so it paints nothing)
        const string svg =
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">" +
            "<defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#D9A441\"/></linearGradient>" +
            "<radialGradient id=\"g\"/></defs>" +
            "<rect x=\"10\" y=\"20\" width=\"30\" height=\"40\" fill=\"url(#g)\"/>" +
            "</svg>";
        using var document = new PdfDocument();
        var page = document.AddPage();
        using var gfx = XGraphics.FromPdfPage(page);

        //Act
        var drawn = SvgToPdf.Draw(gfx, svg, new XRect(50, 50, 300, 300));
        var bounds = SvgToPdf.ContentBounds(svg);

        //Assert
        drawn.Should().Be(1);
        (bounds.X, bounds.Y, bounds.Width, bounds.Height).Should().Be((10.0, 20.0, 30.0, 40.0));
    }

    [Fact]
    public void every_picture_of_the_game_parses_draws_and_has_drawn_bounds_inside_its_view_box()
    {
        using var document = new PdfDocument();
        foreach (var key in ArtCatalog.Keys)
        {
            //Arrange
            var svg = ArtCatalog.ReadSvg(key);
            var picture = SvgPicture.Parse(svg);
            var page = document.AddPage();
            using var gfx = XGraphics.FromPdfPage(page);

            //Act
            var bounds = SvgToPdf.ContentBounds(svg);
            var drawn = SvgToPdf.Draw(gfx, svg, new XRect(50, 50, 300, 300), bounds);

            //Assert
            drawn.Should().BeGreaterThan(0, key);
            bounds.Width.Should().BeGreaterThan(0, key);
            bounds.Height.Should().BeGreaterThan(0, key);
            bounds.X.Should().BeGreaterThanOrEqualTo(picture.MinX, key);
            bounds.Y.Should().BeGreaterThanOrEqualTo(picture.MinY, key);
            bounds.Right.Should().BeLessThanOrEqualTo(picture.MinX + picture.Width + 1e-9, key);
            bounds.Bottom.Should().BeLessThanOrEqualTo(picture.MinY + picture.Height + 1e-9, key);
        }

        ArtCatalog.Keys.Count().Should().Be(263);
    }

    [Fact]
    public void a_document_type_declaration_is_refused()
    {
        //Arrange
        const string svg = "<!DOCTYPE svg [<!ENTITY x \"y\">]><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"/>";
        System.Action act = () => SvgPicture.Parse(svg);

        //Assert
        act.Should().Throw<System.Xml.XmlException>();
    }
}
