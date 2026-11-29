using System;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;
using CodeBrix.WebPlatform.Core.Mapping;
using SilverAssertions;
using Xunit;

namespace GoddessTempleDiscovery.Assets.Tests;

/// <summary>The file source of the art and the fonts: what it lists, how it names and opens each file.</summary>
public class GoddessTempleFileSourceTests
{
    private static readonly GoddessTempleFileSource Source = new GoddessTempleFileSource();

    [Fact]
    public void SourceName_is_the_name_the_platform_makes_of_the_type()
        => WireFileSourceAttribute.DefaultName(nameof(GoddessTempleFileSource)).Should().Be(GoddessTempleFileSource.SourceName);

    [Fact]
    public void The_type_is_one_the_platform_can_make_and_serve()
        => WireFileSourceAttribute.DescribeTypeProblem(typeof(GoddessTempleFileSource)).Should().BeNull();

    [Fact]
    public void ListFiles_lists_every_embedded_file_once_in_ordinal_order()
    {
        //Act
        var names = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        names.Should().Equal(AssetFiles.Names);
        names.Should().Equal(names.OrderBy(n => n, StringComparer.Ordinal));
        names.Should().OnlyHaveUniqueItems();
        names.Should().OnlyContain(n => n.StartsWith("art/", StringComparison.Ordinal) || n.StartsWith("fonts/", StringComparison.Ordinal));
        names.Should().OnlyContain(n => !n.Contains('\\'));
    }

    [Fact]
    public void ListFiles_holds_the_263_pictures_the_art_licence_and_the_three_merriweather_faces_with_their_licence()
    {
        //Act
        var names = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        names.Count(n => n.EndsWith(".svg", StringComparison.Ordinal)).Should().Be(263);
        names.Should().Contain(ArtCatalog.LicenseFileName);
        names.Should().Contain(new[] { FontAssets.MerriweatherRegular, FontAssets.MerriweatherBold, FontAssets.MerriweatherItalic, FontAssets.MerriweatherLicense });
    }

    [Fact]
    public void Every_file_has_its_content_type_its_length_and_a_strong_etag_of_its_bytes()
    {
        foreach (var file in Source.ListFiles())
        {
            //Arrange
            var bytes = AssetFiles.ReadBytes(file.Name);

            //Assert
            file.Length.Should().Be(bytes.Length, file.Name);
            file.ETag.Should().Be(FileSourceFile.ETagFromContent(bytes), file.Name);
            file.ContentType.Should().Be(Path.GetExtension(file.Name) switch
            {
                ".svg" => "image/svg+xml",
                ".ttf" => "font/ttf",
                ".md" => "text/markdown; charset=utf-8",
                ".txt" => "text/plain; charset=utf-8",
                _ => "unexpected",
            }, file.Name);
        }
    }

    [Fact]
    public async Task OpenReadAsync_gives_a_seekable_stream_of_the_file_at_its_start()
    {
        //Arrange
        var file = Source.FindFile("art/deities/deity-inanna.svg");

        //Act
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);

        //Assert
        stream.CanSeek.Should().BeTrue();
        stream.Position.Should().Be(0);
        stream.Length.Should().Be(file.Length);
        using var reader = new StreamReader(stream);
        (await reader.ReadToEndAsync(TestContext.Current.CancellationToken)).Should().Contain("<svg");
    }

    [Theory]
    [InlineData(null)]
    [InlineData("")]
    [InlineData("art/deities/no-such-picture.svg")]
    [InlineData("ART/deities/deity-inanna.svg")]
    [InlineData("../art/deities/deity-inanna.svg")]
    public async Task An_unknown_name_finds_and_opens_nothing(string name)
    {
        //Act
        var stream = await Source.OpenReadAsync(name, TestContext.Current.CancellationToken);

        //Assert
        Source.FindFile(name).Should().BeNull();
        stream.Should().BeNull();
    }
}
