using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using BrixInvaders.Assets;
using CodeBrix.WebPlatform.Core.FileSources;
using CodeBrix.WebPlatform.Core.Mapping;
using SilverAssertions;
using Xunit;

namespace BrixInvaders.Assets.Tests;

/// <summary>The game's files beside the assembly, served by name exactly as the game crate's asset manifest names them.</summary>
public class BrixInvadersFileSourceTests
{
    private static readonly BrixInvadersFileSource Source = new BrixInvadersFileSource();

    [Fact]
    public void ListFiles_serves_exactly_the_paths_of_the_game_crate_asset_manifest()
    {
        //Arrange
        var manifest = AssetManifest.Paths();

        //Act
        var served = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        manifest.Should().OnlyHaveUniqueItems();
        served.Should().BeEquivalentTo(manifest);
    }

    [Fact]
    public void The_manifest_reading_finds_as_many_paths_as_the_manifest_arrays_declare()
        => AssetManifest.Paths().Count.Should().Be(AssetManifest.DeclaredPathCount());

    [Fact]
    public void FileNames_are_the_files_below_Kenney_and_Music_of_the_project_folder()
    {
        //Arrange
        var projectFolder = Path.Combine(SampleFolder.Path, "backend", "BrixInvaders.Assets");

        //Act
        var onDisk = new[] { "Kenney", "Music" }
            .SelectMany(top => Directory.GetFiles(Path.Combine(projectFolder, top), "*", SearchOption.AllDirectories))
            .Select(path => Path.GetRelativePath(projectFolder, path).Replace(Path.DirectorySeparatorChar, '/'))
            .ToList();

        //Assert
        BrixInvadersFileSource.FileNames.Should().BeEquivalentTo(onDisk);
        BrixInvadersFileSource.FileNames.Should().BeInAscendingOrder(StringComparer.Ordinal);
    }

    [Fact]
    public void ListFiles_lists_every_name_once_in_ordinal_order()
    {
        //Act
        var names = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        names.Should().Equal(BrixInvadersFileSource.FileNames);
        names.Should().OnlyHaveUniqueItems();
    }

    [Fact]
    public void ListFiles_gives_each_kind_of_file_its_content_type()
    {
        //Arrange
        var expected = new Dictionary<string, string>
        {
            [".png"] = "image/png",
            [".xml"] = "application/xml",
            [".ttf"] = "font/ttf",
            [".ogg"] = "audio/ogg",
            [".txt"] = "text/plain; charset=utf-8",
        };

        foreach (var file in Source.ListFiles())
        {
            //Act
            var extension = Path.GetExtension(file.Name).ToLowerInvariant();

            //Assert
            expected.Should().ContainKey(extension, file.Name);
            file.ContentType.Should().Be(expected[extension], file.Name);
        }
    }

    [Fact]
    public void ListFiles_gives_every_file_the_length_and_last_change_of_its_copy_and_the_tag_of_its_bytes()
    {
        foreach (var file in Source.ListFiles())
        {
            //Arrange
            var path = Path.Combine(Source.Folder, file.Name);

            //Act
            var bytes = File.ReadAllBytes(path);

            //Assert
            file.Length.Should().Be(bytes.LongLength, file.Name);
            file.ETag.Should().Be(FileSourceFile.ETagFromContent(bytes), file.Name);
            file.LastModified.Should().Be(new DateTimeOffset(File.GetLastWriteTimeUtc(path), TimeSpan.Zero), file.Name);
        }
    }

    [Fact]
    public async Task OpenReadAsync_opens_every_file_as_a_seekable_stream_of_its_listed_length_at_its_start()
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
    public async Task OpenReadAsync_gives_a_music_track_stream_that_seeks_to_any_part()
    {
        //Arrange
        var file = Source.FindFile("Music/out-of-the-flood.ogg");
        var all = File.ReadAllBytes(Path.Combine(Source.Folder, file.Name));
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);

        //Act
        stream.Seek(7_000_000, SeekOrigin.Begin);
        var part = new byte[65_536];
        await stream.ReadExactlyAsync(part, TestContext.Current.CancellationToken);

        //Assert
        part.Should().Equal(all.Skip(7_000_000).Take(65_536));
    }

    [Fact]
    public void FindFile_gives_the_listed_file_object()
    {
        foreach (var file in Source.ListFiles())
        {
            Source.FindFile(file.Name).Should().BeSameAs(file);
        }
    }

    [Theory]
    [InlineData("Kenney/planets/Planets/planet06.png")]
    [InlineData("kenney/planets/Planets/planet00.png")]
    [InlineData("Music/OUT-OF-THE-FLOOD.ogg")]
    [InlineData("BrixInvaders.Assets.dll")]
    [InlineData("Kenney/../Music/out-of-the-flood.ogg")]
    [InlineData("Kenney_asset_bundle.png")]
    [InlineData("Kenney/kenney_asset_bundle.png")]
    public async Task OpenReadAsync_and_FindFile_give_null_for_a_name_the_source_does_not_serve(string name)
    {
        //Act
        var stream = await Source.OpenReadAsync(name, TestContext.Current.CancellationToken);

        //Assert
        stream.Should().BeNull();
        Source.FindFile(name).Should().BeNull();
    }

    [Fact]
    public async Task OpenReadAsync_and_FindFile_give_null_for_a_null_name()
    {
        (await Source.OpenReadAsync(null, TestContext.Current.CancellationToken)).Should().BeNull();
        Source.FindFile(null).Should().BeNull();
    }

    [Fact]
    public async Task OpenReadAsync_throws_when_canceled()
    {
        //Arrange
        using var canceled = new CancellationTokenSource();
        await canceled.CancelAsync();

        //Act
        var act = async () => await Source.OpenReadAsync("Music/out-of-the-flood.ogg", canceled.Token);

        //Assert
        await act.Should().ThrowAsync<OperationCanceledException>();
    }

    [Fact]
    public async Task OpenReadAsync_reads_the_right_bytes_when_many_files_are_opened_at_once()
    {
        //Arrange
        var files = Source.ListFiles().Where(f => !f.Name.StartsWith("Music/", StringComparison.Ordinal)).ToList();

        //Act
        var tags = await Task.WhenAll(Enumerable.Range(0, 8).SelectMany(_ => files).Select(async file =>
        {
            await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
            return (file, tag: FileSourceFile.ETagFromContent(await ReadAllAsync(stream, TestContext.Current.CancellationToken)));
        }));

        //Assert
        foreach (var (file, tag) in tags)
        {
            tag.Should().Be(file.ETag, file.Name);
        }
    }

    [Fact]
    public void The_type_can_be_declared_and_its_default_name_is_SourceName()
    {
        WireFileSourceAttribute.DescribeTypeProblem(typeof(BrixInvadersFileSource)).Should().BeNull();
        WireFileSourceAttribute.DefaultName(nameof(BrixInvadersFileSource)).Should().Be(BrixInvadersFileSource.SourceName);
    }

    [Fact]
    public void Two_sources_over_the_same_folder_give_the_same_tags()
    {
        //Act
        var other = new BrixInvadersFileSource(Source.Folder);

        //Assert
        other.ListFiles().Select(f => f.ETag).Should().Equal(Source.ListFiles().Select(f => f.ETag));
    }

    [Fact]
    public void The_constructor_refuses_a_missing_folder()
    {
        //Act
        var act = () => new BrixInvadersFileSource(Path.Combine(Source.Folder, "no-such-folder"));

        //Assert
        act.Should().Throw<InvalidOperationException>().WithMessage("*no-such-folder*");
    }

    [Fact]
    public void The_constructor_refuses_a_folder_that_lacks_a_listed_file()
    {
        //Arrange
        var folder = Directory.CreateTempSubdirectory("brixinvaders-assets-tests-");
        try
        {
            //Act
            var act = () => new BrixInvadersFileSource(folder.FullName);

            //Assert
            act.Should().Throw<InvalidOperationException>().WithMessage("*is missing*");
        }
        finally
        {
            folder.Delete(true);
        }
    }

    private static async Task<byte[]> ReadAllAsync(Stream stream, CancellationToken cancellationToken)
    {
        using var copy = new MemoryStream();
        await stream.CopyToAsync(copy, cancellationToken);
        return copy.ToArray();
    }
}
