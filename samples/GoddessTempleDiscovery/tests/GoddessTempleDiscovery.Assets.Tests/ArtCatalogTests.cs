using System;
using System.Collections.Generic;
using System.Linq;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Assets.Tests;

/// <summary>The art by key and the fonts, as the Field Journal reads them.</summary>
public class ArtCatalogTests
{
    private static readonly string[] Categories = { "buildings", "chrome", "deco", "deities", "objects", "plates", "scenes", "symbols" };

    [Fact]
    public void Keys_are_the_263_pictures_each_in_one_of_the_eight_categories()
    {
        //Act
        var keys = ArtCatalog.Keys;

        //Assert
        keys.Should().HaveCount(263);
        keys.Should().OnlyHaveUniqueItems();
        keys.Select(ArtCatalog.CategoryOf).Distinct().OrderBy(c => c, StringComparer.Ordinal).Should().Equal(Categories);
    }

    [Fact]
    public void FileNameOf_is_the_category_folder_and_the_key()
        => ArtCatalog.FileNameOf("deity-inanna").Should().Be("art/deities/deity-inanna.svg");

    [Fact]
    public void The_pieces_the_field_journal_draws_are_there()
    {
        foreach (var key in new[] { "deco-masthead-warka-herald", "title-ziggurat-at-dawn", "deco-extra-badge", "deco-wordmark-learned-society", "deco-wordmark-final-edition" })
        {
            ArtCatalog.Contains(key).Should().BeTrue(key);
        }
    }

    [Fact]
    public void ReadSvg_reads_the_picture_as_svg_text()
        => ArtCatalog.ReadSvg("symbol-eight-pointed-star").Should().Contain("<svg");

    [Fact]
    public void An_unknown_key_is_not_contained_and_cannot_be_read()
    {
        //Arrange
        Action act = () => ArtCatalog.ReadSvg("no-such-picture");

        //Assert
        ArtCatalog.Contains("no-such-picture").Should().BeFalse();
        ArtCatalog.Contains(null).Should().BeFalse();
        act.Should().Throw<KeyNotFoundException>();
    }

    [Fact]
    public void The_art_licence_page_travels_with_the_art()
        => System.Text.Encoding.UTF8.GetString(AssetFiles.ReadBytes(ArtCatalog.LicenseFileName)).Should().Contain("Apache License");

    [Fact]
    public void The_three_merriweather_faces_are_truetype_fonts_with_the_licence_beside_them()
    {
        foreach (var face in new[] { FontAssets.MerriweatherRegular, FontAssets.MerriweatherBold, FontAssets.MerriweatherItalic })
        {
            FontAssets.ReadBytes(face).Take(4).Should().Equal(new byte[] { 0, 1, 0, 0 }, face);
        }

        System.Text.Encoding.UTF8.GetString(AssetFiles.ReadBytes(FontAssets.MerriweatherLicense)).Should().Contain("SIL Open Font License");
    }

    [Fact]
    public void HasCuneiformFont_is_true_exactly_when_the_cuneiform_font_is_embedded()
        => FontAssets.HasCuneiformFont.Should().Be(AssetFiles.Names.Contains(FontAssets.NotoSansCuneiform));

    [Fact]
    public void The_cuneiform_face_is_embedded_as_a_truetype_font_with_its_licence_beside_it()
    {
        //Assert - the sample carries Noto Sans Cuneiform, so the switch is on
        FontAssets.HasCuneiformFont.Should().BeTrue();
        FontAssets.ReadBytes(FontAssets.NotoSansCuneiform).Take(4).Should().Equal(new byte[] { 0, 1, 0, 0 });
        var licence = System.Text.Encoding.UTF8.GetString(AssetFiles.ReadBytes(FontAssets.NotoSansCuneiformLicense));
        licence.Should().Contain("SIL Open Font License");
        licence.Should().Contain("Noto Sans Cuneiform");
    }
}
