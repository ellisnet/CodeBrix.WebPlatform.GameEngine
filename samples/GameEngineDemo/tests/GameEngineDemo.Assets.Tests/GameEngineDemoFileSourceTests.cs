using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;
using CodeBrix.WebPlatform.Core.Mapping;
using GameEngineDemo.Assets;
using SilverAssertions;
using Xunit;

namespace GameEngineDemo.Assets.Tests;

/// <summary>The demo's files beside the assembly, served by name exactly as the frontend names them.</summary>
public class GameEngineDemoFileSourceTests
{
    private static readonly GameEngineDemoFileSource Source = new GameEngineDemoFileSource();

    [Fact]
    public void The_source_name_is_what_the_platform_makes_of_the_type_name()
        => WireFileSourceAttribute.DefaultName(nameof(GameEngineDemoFileSource)).Should().Be(GameEngineDemoFileSource.SourceName);

    [Fact]
    public void FileNames_are_the_files_below_the_project_Files_folder_in_ordinal_order()
    {
        //Arrange
        var files = Path.Combine(SampleFolder.Path, "backend", "GameEngineDemo.Assets", "Files");

        //Act
        var onDisk = Directory.GetFiles(files, "*", SearchOption.AllDirectories)
            .Select(path => Path.GetRelativePath(files, path).Replace(Path.DirectorySeparatorChar, '/'))
            .ToList();

        //Assert
        GameEngineDemoFileSource.FileNames.Should().BeEquivalentTo(onDisk);
        GameEngineDemoFileSource.FileNames.Should().BeInAscendingOrder(StringComparer.Ordinal);
    }

    [Fact]
    public void Every_file_name_the_frontend_asks_for_is_served()
    {
        //Arrange: every "Kenney/...", "Fonts/...", "Music/..." and "Maps/..." string in the frontend's Rust.
        var src = Path.Combine(SampleFolder.Path, "frontend", "src");
        var asked = Directory.GetFiles(src, "*.rs", SearchOption.AllDirectories)
            .SelectMany(f => Regex.Matches(File.ReadAllText(f), "\"((?:Kenney|Fonts|Music|Maps)/[^\"]+)\"").Select(m => m.Groups[1].Value))
            .Distinct()
            .ToList();

        //Act
        var missing = asked.Where(n => Source.FindFile(n) == null).ToList();

        //Assert
        asked.Should().HaveCountGreaterThan(8);
        missing.Should().BeEmpty();
    }

    [Fact]
    public void Each_copied_pack_keeps_its_licence_file_beside_it()
    {
        //Act
        var names = GameEngineDemoFileSource.FileNames;

        //Assert
        names.Should().Contain("Kenney/space-shooter-remastered/license.txt");
        names.Should().Contain("Fonts/Roboto/OFL.txt");
        names.Should().Contain("Maps/MAPS.txt");
    }

    [Fact]
    public void ListFiles_gives_each_kind_of_file_its_content_type_and_a_strong_etag()
    {
        //Arrange
        var expected = new Dictionary<string, string>
        {
            [".png"] = "image/png",
            [".xml"] = "application/xml",
            [".tmx"] = "application/xml",
            [".tsx"] = "application/xml",
            [".ttf"] = "font/ttf",
            [".ogg"] = "audio/ogg",
            [".txt"] = "text/plain; charset=utf-8",
        };

        foreach (var file in Source.ListFiles())
        {
            //Assert
            file.ContentType.Should().Be(expected[Path.GetExtension(file.Name)], file.Name);
            file.ETag.Should().StartWith("\"").And.EndWith("\"").And.NotStartWith("W/");
            file.Length.Should().BeGreaterThan(0);
            FileSourceFile.DescribeNameProblem(file.Name).Should().BeNull();
        }
    }

    [Fact]
    public async Task OpenReadAsync_gives_a_seekable_stream_of_the_listed_length()
    {
        //Arrange
        var file = Source.FindFile("Music/a-signal-from-the-helicopter.ogg");

        //Act
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
        var start = new byte[4];
        await stream.ReadExactlyAsync(start, TestContext.Current.CancellationToken);
        stream.Seek(-16, SeekOrigin.End);

        //Assert
        stream.CanSeek.Should().BeTrue();
        stream.Length.Should().Be(file.Length);
        System.Text.Encoding.ASCII.GetString(start).Should().Be("OggS");
    }

    [Fact]
    public async Task An_unknown_name_opens_nothing_and_is_not_found()
    {
        //Act
        var stream = await Source.OpenReadAsync("Music/none.ogg", TestContext.Current.CancellationToken);

        //Assert
        stream.Should().BeNull();
        Source.FindFile("Music/none.ogg").Should().BeNull();
        Source.FindFile(null).Should().BeNull();
    }

    [Fact]
    public void A_missing_folder_is_refused_with_what_to_do()
    {
        //Act
        Action make = () => _ = new GameEngineDemoFileSource(Path.Combine(Path.GetTempPath(), "no-such-folder-" + Guid.NewGuid().ToString("N")));

        //Assert
        make.Should().Throw<InvalidOperationException>().WithMessage("*copies its files*");
    }

    [Fact]
    public void ContentTypeOf_answers_octet_stream_for_an_unknown_extension()
        => GameEngineDemoFileSource.ContentTypeOf("a.bin").Should().Be("application/octet-stream");
}
