using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

/// <summary>
/// THE FILE SOURCE of the CardsAndDice artwork: every file this assembly embeds - each card, back,
/// die and symbol (<c>image/svg+xml</c>), each sound (<c>audio/ogg</c>), <c>catalog.json</c> and
/// <c>tarot-provenance.json</c> (<c>application/json</c>), the MIT licence text of the project's own
/// artwork (<c>LICENSE-CardsAndDiceOriginalArtwork.txt</c>) and the licence files below
/// <c>Provenance/</c> (<c>text/plain; charset=utf-8</c>) - under its file name, which for the
/// artwork and the sounds is the catalog KEY (<c>playing/traditional/AS.svg</c>). The backend
/// declares it with ONE line, and the platform's Backend package then serves it below
/// <c>/api/file-sources/cards-and-dice</c>:
/// <code>
/// [assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
/// </code>
/// </summary>
/// <remarks>
/// <para>Every file's length is the embedded resource's, and its ETag is
/// <see cref="FileSourceFile.ETagFromContent(ReadOnlySpan{byte})"/> of its bytes, worked out ONCE
/// per process, when the first instance is made (the backend makes its one instance at start-up),
/// and shared by every instance. No last-change time is given (an embedded file has none).</para>
/// <para><see cref="OpenReadAsync"/> opens the embedded resource itself: a read-only, seekable
/// stream at its start, over the assembly's own memory, nothing copied. Every member is safe to
/// call from several threads at once.</para>
/// </remarks>
public sealed class CardsAndDiceFileSource : IFileSource
{
    /// <summary>
    /// The source's name when the line gives no <c>Name</c>: <c>cards-and-dice</c>, the name
    /// <c>WireFileSourceAttribute.DefaultName</c> makes of this type's name. Its address is
    /// <c>/api/file-sources/cards-and-dice</c> and its generated Rust module <c>cards_and_dice</c>.
    /// </summary>
    public const string SourceName = "cards-and-dice";

    private static readonly Lazy<FileIndex> SharedIndex = new(FileIndex.Build, LazyThreadSafetyMode.ExecutionAndPublication);

    private readonly FileIndex _index;

    /// <summary>Makes the source; the first instance in a process reads every embedded file once to work out the ETags.</summary>
    public CardsAndDiceFileSource()
    {
        _index = SharedIndex.Value;
    }

    /// <summary>Every embedded file, in ordinal order of name.</summary>
    /// <returns>The files.</returns>
    public IReadOnlyList<FileSourceFile> ListFiles() => _index.Files;

    /// <summary>The file of a name (exact, ordinal), or null when there is none.</summary>
    /// <param name="name">The file's name, such as <c>playing/traditional/AS.svg</c> or <c>catalog.json</c>.</param>
    /// <returns>The file, or null.</returns>
    public FileSourceFile FindFile(string name)
        => name != null && _index.ByName.TryGetValue(name, out var file) ? file : null;

    /// <summary>
    /// Opens a file: a read-only, seekable stream at its start, of exactly the file's
    /// <see cref="FileSourceFile.Length"/>. The caller disposes it.
    /// </summary>
    /// <param name="name">The file's name, exactly as listed.</param>
    /// <param name="cancellationToken">Cancels the opening.</param>
    /// <returns>The stream, or null when there is no such file.</returns>
    /// <exception cref="OperationCanceledException"><paramref name="cancellationToken"/> was canceled.</exception>
    public ValueTask<Stream> OpenReadAsync(string name, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        if (name == null || !_index.ByName.ContainsKey(name))
        {
            return new ValueTask<Stream>((Stream)null);
        }

        return new ValueTask<Stream>(FileIndex.Assembly.GetManifestResourceStream(CardsAndDiceAssets.ResourceNameOf(name)));
    }

    /// <summary>The content type a file is served with, by its name's extension.</summary>
    /// <param name="name">The file's name.</param>
    /// <returns>The content type.</returns>
    internal static string ContentTypeOf(string name)
    {
        var extension = Path.GetExtension(name);
        return extension.ToLowerInvariant() switch
        {
            ".svg" => "image/svg+xml",
            ".ogg" => "audio/ogg",
            ".json" => "application/json",
            ".txt" => "text/plain; charset=utf-8",
            _ => "application/octet-stream",
        };
    }

    private sealed class FileIndex
    {
        internal static readonly Assembly Assembly = typeof(CardsAndDiceFileSource).Assembly;

        private FileIndex(IReadOnlyList<FileSourceFile> files, IReadOnlyDictionary<string, FileSourceFile> byName)
        {
            Files = files;
            ByName = byName;
        }

        internal IReadOnlyList<FileSourceFile> Files { get; }

        internal IReadOnlyDictionary<string, FileSourceFile> ByName { get; }

        internal static FileIndex Build()
        {
            var names = CardsAndDiceAssets.FileNames;
            var files = new FileSourceFile[names.Count];
            var byName = new Dictionary<string, FileSourceFile>(names.Count, StringComparer.Ordinal);
            var buffer = Array.Empty<byte>();
            for (var i = 0; i < names.Count; i++)
            {
                var name = names[i];
                using var stream = Assembly.GetManifestResourceStream(CardsAndDiceAssets.ResourceNameOf(name))
                    ?? throw new InvalidOperationException($"The embedded file '{name}' cannot be opened.");
                var length = checked((int)stream.Length);
                if (buffer.Length < length)
                {
                    buffer = new byte[length];
                }

                stream.ReadExactly(buffer, 0, length);
                var file = new FileSourceFile(name, ContentTypeOf(name), length, FileSourceFile.ETagFromContent(buffer.AsSpan(0, length)));
                files[i] = file;
                byName.Add(name, file);
            }

            return new FileIndex(Array.AsReadOnly(files), byName);
        }
    }
}
