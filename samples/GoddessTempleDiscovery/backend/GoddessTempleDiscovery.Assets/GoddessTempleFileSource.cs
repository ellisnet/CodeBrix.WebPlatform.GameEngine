using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;

namespace GoddessTempleDiscovery.Assets;

/// <summary>
/// THE FILE SOURCE of the game's art and fonts: every file this assembly embeds (<see cref="AssetFiles"/>), under its
/// file name - the art as <c>art/&lt;category&gt;/&lt;key&gt;.svg</c> (<c>image/svg+xml</c>) with
/// <c>art/ART-LICENSE.md</c> (<c>text/markdown</c>), the fonts as <c>fonts/&lt;family&gt;/&lt;file&gt;.ttf</c>
/// (<c>font/ttf</c>) with each family's licence file (<c>text/plain</c>). The backend declares it with one line, and the
/// platform's Backend package serves it below <c>/api/file-sources/goddess-temple</c>:
/// <code>
/// [assembly: WireFileSource(typeof(GoddessTempleFileSource), FileSourceAccess.AllowAnonymous)]
/// </code>
/// </summary>
/// <remarks>
/// Every file's ETag is <see cref="FileSourceFile.ETagFromContent(ReadOnlySpan{byte})"/> of its bytes, worked out once
/// per process when the first instance is made, and shared by every instance; no last-change time is given (an
/// embedded file has none). <see cref="OpenReadAsync"/> opens the embedded resource itself: read-only, seekable, at its
/// start. Every member is safe to call from several threads at once.
/// </remarks>
public sealed class GoddessTempleFileSource : IFileSource
{
    /// <summary>
    /// The source's name when the line gives no <c>Name</c>: <c>goddess-temple</c>, the name the platform makes of this
    /// type's name. Its address is <c>/api/file-sources/goddess-temple</c> and its generated Rust module
    /// <c>goddess_temple</c>.
    /// </summary>
    public const string SourceName = "goddess-temple";

    private static readonly Lazy<FileIndex> SharedIndex = new(FileIndex.Build, LazyThreadSafetyMode.ExecutionAndPublication);

    private readonly FileIndex _index;

    /// <summary>Makes the source; the first instance in a process reads every embedded file once for the ETags.</summary>
    public GoddessTempleFileSource()
    {
        _index = SharedIndex.Value;
    }

    /// <summary>Every embedded file, in ordinal order of name.</summary>
    /// <returns>The files.</returns>
    public IReadOnlyList<FileSourceFile> ListFiles() => _index.Files;

    /// <summary>The file of a name (exact, ordinal), or null when there is none.</summary>
    /// <param name="name">The file's name, such as <c>art/deities/deity-inanna.svg</c>.</param>
    /// <returns>The file, or null.</returns>
    public FileSourceFile FindFile(string name)
        => name != null && _index.ByName.TryGetValue(name, out var file) ? file : null;

    /// <summary>Opens a file: a read-only, seekable stream at its start, of exactly the file's length. The caller disposes it.</summary>
    /// <param name="name">The file's name, exactly as listed.</param>
    /// <param name="cancellationToken">Cancels the opening.</param>
    /// <returns>The stream, or null when there is no such file.</returns>
    /// <exception cref="OperationCanceledException"><paramref name="cancellationToken"/> was canceled.</exception>
    public ValueTask<Stream> OpenReadAsync(string name, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        return new ValueTask<Stream>(name != null && _index.ByName.ContainsKey(name) ? AssetFiles.Open(name) : null);
    }

    /// <summary>The content type a file is served with, by its name's extension.</summary>
    /// <param name="name">The file's name.</param>
    /// <returns>The content type.</returns>
    internal static string ContentTypeOf(string name) => Path.GetExtension(name).ToLowerInvariant() switch
    {
        ".svg" => "image/svg+xml",
        ".ttf" => "font/ttf",
        ".otf" => "font/otf",
        ".md" => "text/markdown; charset=utf-8",
        ".txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    };

    private sealed class FileIndex
    {
        private FileIndex(IReadOnlyList<FileSourceFile> files, IReadOnlyDictionary<string, FileSourceFile> byName)
        {
            Files = files;
            ByName = byName;
        }

        internal IReadOnlyList<FileSourceFile> Files { get; }

        internal IReadOnlyDictionary<string, FileSourceFile> ByName { get; }

        internal static FileIndex Build()
        {
            var names = AssetFiles.Names;
            var files = new FileSourceFile[names.Count];
            var byName = new Dictionary<string, FileSourceFile>(names.Count, StringComparer.Ordinal);
            for (var i = 0; i < names.Count; i++)
            {
                var bytes = AssetFiles.ReadBytes(names[i]);
                var file = new FileSourceFile(names[i], ContentTypeOf(names[i]), bytes.Length, FileSourceFile.ETagFromContent(bytes));
                files[i] = file;
                byName.Add(names[i], file);
            }

            return new FileIndex(Array.AsReadOnly(files), byName);
        }
    }
}
