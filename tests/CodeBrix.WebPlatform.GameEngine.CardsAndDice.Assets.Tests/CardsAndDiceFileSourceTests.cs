using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;
using CodeBrix.WebPlatform.Core.Mapping;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests;

public class CardsAndDiceFileSourceTests
{
    private static readonly CardsAndDiceFileSource Source = new();

    private static async Task<byte[]> ReadAllAsync(Stream stream, CancellationToken cancellationToken)
    {
        using var copy = new MemoryStream();
        await stream.CopyToAsync(copy, cancellationToken);
        return copy.ToArray();
    }

    [Fact]
    public void ListFiles_lists_every_embedded_file_by_its_file_name_in_ordinal_order()
    {
        //Act
        var names = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        names.Should().Equal(CardsAndDiceAssets.FileNames);
        names.Should().Equal(names.OrderBy(n => n, StringComparer.Ordinal));
    }

    [Fact]
    public void ListFiles_lists_the_catalog_keys_the_catalog_and_the_provenance_files()
    {
        //Arrange
        var expected = AssetCatalog.All.Select(e => e.Key).Concat(new[]
        {
            "catalog.json",
            "tarot-provenance.json",
            "LICENSE-CardsAndDiceOriginalArtwork.txt",
            "Provenance/Board-Game-Icons-License.txt",
            "Provenance/Board-Game-Info-License.txt",
            "Provenance/Casino-Audio-License.txt",
        });

        //Act
        var names = Source.ListFiles().Select(f => f.Name);

        //Assert
        names.Should().BeEquivalentTo(expected);
    }

    [Fact]
    public void ListFiles_gives_each_file_the_content_type_of_its_extension()
    {
        foreach (var file in Source.ListFiles())
        {
            var expected = Path.GetExtension(file.Name) switch
            {
                ".svg" => "image/svg+xml",
                ".ogg" => "audio/ogg",
                ".json" => "application/json",
                ".txt" => "text/plain; charset=utf-8",
                _ => "unexpected",
            };
            file.ContentType.Should().Be(expected, file.Name);
        }
    }

    [Fact]
    public void ListFiles_gives_no_last_change_time()
        => Source.ListFiles().Should().OnlyContain(f => f.LastModified == null);

    [Fact]
    public void ListFiles_gives_each_catalogued_file_the_etag_of_its_catalogued_hash()
    {
        foreach (var entry in AssetCatalog.All)
        {
            //Act
            var file = Source.FindFile(entry.Key);

            //Assert
            file.ETag.Should().Be("\"" + entry.Sha256.Substring(0, 32) + "\"", entry.Key);
        }
    }

    [Fact]
    public async Task OpenReadAsync_opens_every_file_as_a_seekable_stream_of_its_length_at_its_start_with_its_etag()
    {
        foreach (var file in Source.ListFiles())
        {
            //Act
            await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);

            //Assert
            stream.Should().NotBeNull(file.Name);
            stream.CanRead.Should().BeTrue(file.Name);
            stream.CanSeek.Should().BeTrue(file.Name);
            stream.CanWrite.Should().BeFalse(file.Name);
            stream.Position.Should().Be(0, file.Name);
            stream.Length.Should().Be(file.Length, file.Name);
            var bytes = await ReadAllAsync(stream, TestContext.Current.CancellationToken);
            bytes.LongLength.Should().Be(file.Length, file.Name);
            FileSourceFile.ETagFromContent(bytes).Should().Be(file.ETag, file.Name);
        }
    }

    [Fact]
    public async Task OpenReadAsync_gives_a_stream_that_seeks_to_any_part()
    {
        //Arrange
        var file = Source.FindFile("sounds/card-shuffle.ogg");
        await using var whole = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
        var all = await ReadAllAsync(whole, TestContext.Current.CancellationToken);
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);

        //Act
        stream.Seek(100, SeekOrigin.Begin);
        var part = new byte[50];
        stream.ReadExactly(part);

        //Assert
        part.Should().Equal(all.Skip(100).Take(50));
    }

    [Fact]
    public async Task OpenReadAsync_returns_null_for_an_unknown_name()
        => (await Source.OpenReadAsync("playing/traditional/ZZ.svg", TestContext.Current.CancellationToken)).Should().BeNull();

    [Fact]
    public async Task OpenReadAsync_returns_null_for_a_name_of_another_case()
        => (await Source.OpenReadAsync("Playing/traditional/AS.svg", TestContext.Current.CancellationToken)).Should().BeNull();

    [Fact]
    public async Task OpenReadAsync_returns_null_for_a_null_name()
        => (await Source.OpenReadAsync(null, TestContext.Current.CancellationToken)).Should().BeNull();

    [Fact]
    public async Task OpenReadAsync_returns_null_for_a_resource_name()
        => (await Source.OpenReadAsync("cardsdice/catalog.json", TestContext.Current.CancellationToken)).Should().BeNull();

    [Fact]
    public async Task OpenReadAsync_throws_when_canceled()
    {
        //Arrange
        using var canceled = new CancellationTokenSource();
        await canceled.CancelAsync();

        //Act
        var act = async () => await Source.OpenReadAsync("catalog.json", canceled.Token);

        //Assert
        await act.Should().ThrowAsync<OperationCanceledException>();
    }

    [Fact]
    public void FindFile_returns_the_listed_file()
    {
        //Arrange
        var listed = Source.ListFiles().Single(f => f.Name == "catalog.json");

        //Act
        var found = Source.FindFile("catalog.json");

        //Assert
        found.Should().BeSameAs(listed);
    }

    [Fact]
    public void FindFile_returns_null_for_an_unknown_or_null_name()
    {
        Source.FindFile("nope.svg").Should().BeNull();
        Source.FindFile("CATALOG.JSON").Should().BeNull();
        Source.FindFile(null).Should().BeNull();
    }

    [Fact]
    public void FindFile_through_the_interface_s_default_gives_the_same_file()
    {
        //Arrange
        IFileSource source = Source;

        //Act
        var found = source.FindFile("backs/royal.svg");

        //Assert
        found.Should().BeSameAs(Source.FindFile("backs/royal.svg"));
    }

    [Fact]
    public void etags_are_the_same_in_every_instance()
    {
        //Arrange
        var other = new CardsAndDiceFileSource();

        //Act
        var tags = other.ListFiles().Select(f => (f.Name, f.ETag, f.Length));

        //Assert
        tags.Should().Equal(Source.ListFiles().Select(f => (f.Name, f.ETag, f.Length)));
    }

    [Fact]
    public void etags_differ_between_files_of_different_content()
    {
        //Arrange
        var byTag = Source.ListFiles().GroupBy(f => f.ETag).Where(g => g.Count() > 1).ToList();

        //Act
        var sharedTagHashes = byTag.Select(g => g.Select(f => AssetCatalog.Find(f.Name)?.Sha256).Distinct().Count()).ToList();

        //Assert
        sharedTagHashes.Should().OnlyContain(n => n == 1, "files share an ETag only when their bytes are the same");
    }

    [Fact]
    public void etags_are_shared_only_by_the_three_pairs_of_identical_kenney_files()
        => Source.ListFiles().GroupBy(f => f.ETag).Where(g => g.Count() > 1).Select(g => string.Join(" = ", g.Select(f => f.Name))).Should().BeEquivalentTo(new[]
        {
            "symbols/kenney/d2.svg = symbols/kenney/flip_full.svg",
            "symbols/kenney/d3.svg = symbols/kenney/d6.svg",
            "symbols/kenney/d3_outline.svg = symbols/kenney/d6_outline.svg",
        });

    [Fact]
    public async Task concurrent_opens_each_read_their_own_whole_file()
    {
        //Arrange
        var files = Source.ListFiles().Where((f, i) => i % 7 == 0).ToList();
        var expected = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var file in files)
        {
            await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
            expected[file.Name] = Convert.ToHexString(SHA256.HashData(await ReadAllAsync(stream, TestContext.Current.CancellationToken)));
        }

        //Act
        var results = await Task.WhenAll(Enumerable.Range(0, 8).SelectMany(_ => files).Select(f => Task.Run(async () =>
        {
            await using var stream = await new CardsAndDiceFileSource().OpenReadAsync(f.Name, TestContext.Current.CancellationToken);
            return (f.Name, Hash: Convert.ToHexString(SHA256.HashData(await ReadAllAsync(stream, TestContext.Current.CancellationToken))));
        }, TestContext.Current.CancellationToken)));

        //Assert
        results.Should().HaveCount(files.Count * 8);
        results.Should().OnlyContain(r => r.Hash == expected[r.Name]);
    }

    [Fact]
    public void SourceName_is_the_default_name_the_attribute_makes_of_the_type_name()
        => WireFileSourceAttribute.DefaultName(nameof(CardsAndDiceFileSource)).Should().Be(CardsAndDiceFileSource.SourceName);

    [Fact]
    public void SourceName_is_cards_and_dice_and_a_valid_source_name()
    {
        CardsAndDiceFileSource.SourceName.Should().Be("cards-and-dice");
        WireFileSourceAttribute.DescribeNameProblem(CardsAndDiceFileSource.SourceName).Should().BeNull();
    }

    [Fact]
    public void the_type_satisfies_what_the_declaration_line_demands()
        => WireFileSourceAttribute.DescribeTypeProblem(typeof(CardsAndDiceFileSource)).Should().BeNull();

    [Fact]
    public void the_declaration_line_registers_the_source_under_its_default_name()
    {
        //Act
        var registry = FileSourceRegistry.FromAssembly(typeof(CardsAndDiceFileSourceTests).Assembly);

        //Assert
        var registered = registry.Find("cards-and-dice");
        registered.Should().NotBeNull();
        registered.Source.Should().BeOfType<CardsAndDiceFileSource>();
        registered.Access.Should().Be(FileSourceAccess.AllowAnonymous);
        registered.Path.Should().Be("/api/file-sources/cards-and-dice");
        registered.Source.ListFiles().Should().HaveCount(Source.ListFiles().Count);
    }

    [Fact]
    public void every_file_name_is_one_the_platform_accepts()
        => Source.ListFiles().Should().OnlyContain(f => FileSourceFile.DescribeNameProblem(f.Name) == null);
}
