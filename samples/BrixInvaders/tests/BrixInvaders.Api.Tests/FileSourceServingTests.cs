using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Text.Json;
using System.Threading.Tasks;
using BrixInvaders.Assets;
using CodeBrix.WebPlatform.Core.FileSources;
using SilverAssertions;
using Xunit;

namespace BrixInvaders.Api.Tests;

/// <summary>
/// The running backend serves the game's files below /api/file-sources/brix-invaders, as the platform's Backend
/// package serves a declared file source: pictures whole, music by range, the atlas documents compressed.
/// </summary>
public class FileSourceServingTests : IClassFixture<RunningBackend>
{
    private const string Prefix = "/api/file-sources/brix-invaders/";
    private const string Sheet = "Kenney/space-shooter-remastered/Spritesheet/sheet.png";
    private const string SheetXml = "Kenney/space-shooter-remastered/Spritesheet/sheet.xml";
    private const string Track = "Music/out-of-the-flood.ogg";

    private readonly RunningBackend _backend;

    public FileSourceServingTests(RunningBackend backend)
    {
        _backend = backend;
    }

    [Fact]
    public async Task The_list_names_every_file_of_the_source()
    {
        //Act
        using var answer = await _backend.Client.GetAsync("/api/file-sources/brix-invaders", TestContext.Current.CancellationToken);
        using var json = JsonDocument.Parse(await answer.Content.ReadAsStringAsync(TestContext.Current.CancellationToken));

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.OK);
        json.RootElement.EnumerateArray().Select(e => e.GetProperty("name").GetString()).Should().Equal(BrixInvadersFileSource.FileNames);
    }

    [Fact]
    public async Task A_PNG_is_served_whole_with_its_content_type_length_and_strong_ETag()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Sheet));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Sheet);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("gzip"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var body = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.OK);
        answer.Content.Headers.ContentType.MediaType.Should().Be("image/png");
        answer.Content.Headers.ContentEncoding.Should().BeEmpty();
        answer.Content.Headers.ContentLength.Should().Be(bytes.Length);
        answer.Headers.ETag.IsWeak.Should().BeFalse();
        answer.Headers.ETag.Tag.Should().Be(FileSourceFile.ETagFromContent(bytes));
        answer.Headers.AcceptRanges.Should().Contain("bytes");
        body.Should().Equal(bytes);
    }

    [Fact]
    public async Task An_Ogg_track_is_served_by_range_with_its_Content_Range()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Track));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Track);
        request.Headers.Range = new RangeHeaderValue(1_000_000, 1_065_535);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var body = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.PartialContent);
        answer.Content.Headers.ContentType.MediaType.Should().Be("audio/ogg");
        answer.Content.Headers.ContentEncoding.Should().BeEmpty();
        answer.Content.Headers.ContentRange.ToString().Should().Be($"bytes 1000000-1065535/{bytes.Length}");
        answer.Headers.ETag.IsWeak.Should().BeFalse();
        body.Should().Equal(bytes.Skip(1_000_000).Take(65_536));
    }

    [Fact]
    public async Task A_range_past_the_end_of_a_track_is_refused_with_its_size()
    {
        //Arrange
        var length = new FileInfo(Path.Combine(RunningBackend.FilesFolder, Track)).Length;
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Track);
        request.Headers.Range = new RangeHeaderValue(length, null);

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.RequestedRangeNotSatisfiable);
        answer.Content.Headers.ContentRange.ToString().Should().Be($"bytes */{length}");
    }

    [Fact]
    public async Task The_atlas_XML_is_served_compressed_with_a_weak_ETag_and_decodes_to_the_file()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, SheetXml));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + SheetXml);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var sent = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);
        using var decoded = new MemoryStream();
        using (var brotli = new BrotliStream(new MemoryStream(sent), CompressionMode.Decompress))
        {
            await brotli.CopyToAsync(decoded, TestContext.Current.CancellationToken);
        }

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.OK);
        answer.Content.Headers.ContentType.MediaType.Should().Be("application/xml");
        answer.Content.Headers.ContentEncoding.Should().Equal("br");
        answer.Headers.ETag.IsWeak.Should().BeTrue();
        answer.Headers.ETag.Tag.Should().Be(FileSourceFile.ETagFromContent(bytes));
        answer.Headers.Vary.Should().Contain("Accept-Encoding");
        sent.Length.Should().BeLessThan(bytes.Length / 2);
        decoded.ToArray().Should().Equal(bytes);
    }

    [Fact]
    public async Task A_file_the_browser_holds_is_answered_not_modified()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Sheet));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Sheet);
        request.Headers.IfNoneMatch.Add(new EntityTagHeaderValue(FileSourceFile.ETagFromContent(bytes)));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.NotModified);
    }

    [Theory]
    [InlineData("Kenney/planets/Planets/planet06.png")]
    [InlineData("BrixInvaders.Assets.dll")]
    public async Task A_file_the_source_does_not_serve_is_not_found(string name)
    {
        //Act
        using var answer = await _backend.Client.GetAsync(Prefix + name, TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.NotFound);
        answer.Content.Headers.ContentType.MediaType.Should().Be("application/problem+json");
    }
}
