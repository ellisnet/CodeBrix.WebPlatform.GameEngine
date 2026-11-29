using System;
using System.Collections.Generic;
using System.IO;
using System.Security.Cryptography;
using System.Threading;
using System.Threading.Tasks;
using CodeBrix.WebPlatform.Core.FileSources;

namespace GameEngineDemo.Assets;

/// <summary>
/// THE FILE SOURCE of the demo's files: every file below the project's <c>Files/</c> folder, under its path there -
/// Kenney's atlas, pictures and sounds with Kenney's licence file (<c>Kenney/space-shooter-remastered/...</c>), the
/// Roboto font with its licence file (<c>Fonts/Roboto/...</c>), the music tracks (<c>Music/...</c>) and the sample's
/// own maps (<c>Maps/...</c>). The backend declares it with one line, and the platform's Backend package then serves
/// it below <c>/api/file-sources/game-engine-demo</c>:
/// <code>
/// [assembly: WireFileSource(typeof(GameEngineDemoFileSource), FileSourceAccess.AllowAnonymous)]
/// </code>
/// </summary>
/// <remarks>
/// <para>The files are read FROM DISK, from the <see cref="FolderName"/> folder beside this assembly (the project copies
/// them there, into every referencing project's output and publish folder). The source serves exactly the names the
/// project embedded in its list when it was built, nothing else in the folder.</para>
/// <para>Each file's length, last-change time and strong ETag (the first 128 bits of the SHA-256 of its bytes) are found
/// when the source is made: the backend makes its one instance at start-up. <see cref="OpenReadAsync"/> opens the file
/// itself, read-only and shared: a seekable <see cref="FileStream"/> at its start, so a range of a music track costs one
/// seek. The files must not change while the backend runs. Every member is safe to call from several threads at
/// once.</para>
/// </remarks>
public sealed class GameEngineDemoFileSource : IFileSource
{
    /// <summary>
    /// The source's name when the line gives no <c>Name</c>: <c>game-engine-demo</c>, the name the platform makes of
    /// this type's name. Its address is <c>/api/file-sources/game-engine-demo</c> and its generated Rust module
    /// <c>game_engine_demo</c>.
    /// </summary>
    public const string SourceName = "game-engine-demo";

    /// <summary>The folder beside this assembly that holds the files (the project's copies).</summary>
    public const string FolderName = "GameEngineDemo.Assets";

    /// <summary>The embedded resource that lists the files, one name per line (written by the project).</summary>
    internal const string FileListResourceName = "gameenginedemo-files.txt";

    private readonly IReadOnlyList<FileSourceFile> _files;
    private readonly Dictionary<string, string> _pathByName;
    private readonly Dictionary<string, FileSourceFile> _fileByName;

    /// <summary>Makes the source over the <see cref="FolderName"/> folder beside this assembly.</summary>
    /// <exception cref="InvalidOperationException">The folder, or a listed file, is missing.</exception>
    public GameEngineDemoFileSource()
        : this(DefaultFolder())
    {
    }

    /// <summary>Makes the source over a folder that holds the files under their names.</summary>
    /// <param name="folder">The folder; the file <c>Music/out-of-the-flood.ogg</c> is read from
    /// <c>&lt;folder&gt;/Music/out-of-the-flood.ogg</c>.</param>
    /// <exception cref="ArgumentNullException"><paramref name="folder"/> is null.</exception>
    /// <exception cref="InvalidOperationException">The folder, or a listed file, is missing.</exception>
    public GameEngineDemoFileSource(string folder)
    {
        ArgumentNullException.ThrowIfNull(folder);
        if (!Directory.Exists(folder))
        {
            throw new InvalidOperationException($"The GameEngineDemo files folder '{folder}' is missing. The GameEngineDemo.Assets project copies its files into '{FolderName}/' in the output folder of every project that references it.");
        }

        Folder = Path.GetFullPath(folder);
        var names = FileNames;
        var files = new FileSourceFile[names.Count];
        _pathByName = new Dictionary<string, string>(names.Count, StringComparer.Ordinal);
        _fileByName = new Dictionary<string, FileSourceFile>(names.Count, StringComparer.Ordinal);
        Parallel.For(0, names.Count, i => files[i] = Describe(names[i], PathOf(Folder, names[i])));
        for (var i = 0; i < names.Count; i++)
        {
            _pathByName.Add(names[i], PathOf(Folder, names[i]));
            _fileByName.Add(names[i], files[i]);
        }

        _files = Array.AsReadOnly(files);
    }

    /// <summary>
    /// The names of the files this assembly was built with, in ordinal order: the list the project embedded (every file
    /// below the project's <c>Files/</c> folder).
    /// </summary>
    public static IReadOnlyList<string> FileNames { get; } = ReadFileNames();

    /// <summary>The full path of the folder the files are read from.</summary>
    public string Folder { get; }

    /// <summary>Every file, in ordinal order of name.</summary>
    /// <returns>The files.</returns>
    public IReadOnlyList<FileSourceFile> ListFiles() => _files;

    /// <summary>The file of a name (exact, ordinal), or null when there is none.</summary>
    /// <param name="name">The file's name, such as <c>Music/out-of-the-flood.ogg</c>.</param>
    /// <returns>The file, or null.</returns>
    public FileSourceFile FindFile(string name)
        => name != null && _fileByName.TryGetValue(name, out var file) ? file : null;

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
        if (name == null || !_pathByName.TryGetValue(name, out var path))
        {
            return new ValueTask<Stream>((Stream)null);
        }

        Stream stream = new FileStream(path, new FileStreamOptions
        {
            Mode = FileMode.Open,
            Access = FileAccess.Read,
            Share = FileShare.Read,
            Options = FileOptions.Asynchronous,
            BufferSize = 0,
        });
        return new ValueTask<Stream>(stream);
    }

    /// <summary>The content type a file is served with, by its name's extension.</summary>
    /// <param name="name">The file's name.</param>
    /// <returns>The content type.</returns>
    internal static string ContentTypeOf(string name)
        => Path.GetExtension(name).ToLowerInvariant() switch
        {
            ".png" => "image/png",
            ".xml" => "application/xml",
            ".tmx" => "application/xml",
            ".tsx" => "application/xml",
            ".ttf" => "font/ttf",
            ".ogg" => "audio/ogg",
            ".json" => "application/json",
            ".txt" => "text/plain; charset=utf-8",
            _ => "application/octet-stream",
        };

    private static FileSourceFile Describe(string name, string path)
    {
        if (!File.Exists(path))
        {
            throw new InvalidOperationException($"The GameEngineDemo file '{name}' is missing from '{path}'. Build the GameEngineDemo.Assets project again: it copies every file it lists.");
        }

        using var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 16, FileOptions.SequentialScan);
        Span<byte> hash = stackalloc byte[32];
        SHA256.HashData(stream, hash);
        var etag = "\"" + Convert.ToHexStringLower(hash.Slice(0, 16)) + "\"";
        var lastModified = new DateTimeOffset(File.GetLastWriteTimeUtc(path), TimeSpan.Zero);
        return new FileSourceFile(name, ContentTypeOf(name), stream.Length, etag, lastModified);
    }

    private static string PathOf(string folder, string name)
        => Path.Combine(folder, name.Replace('/', Path.DirectorySeparatorChar));

    private static string DefaultFolder()
    {
        var location = typeof(GameEngineDemoFileSource).Assembly.Location;
        var baseFolder = string.IsNullOrEmpty(location) ? AppContext.BaseDirectory : Path.GetDirectoryName(location);
        return Path.Combine(baseFolder, FolderName);
    }

    private static IReadOnlyList<string> ReadFileNames()
    {
        using var stream = typeof(GameEngineDemoFileSource).Assembly.GetManifestResourceStream(FileListResourceName)
            ?? throw new InvalidOperationException($"The embedded list '{FileListResourceName}' is missing from {typeof(GameEngineDemoFileSource).Assembly.GetName().Name}.");
        using var reader = new StreamReader(stream);
        var names = new List<string>();
        for (var line = reader.ReadLine(); line != null; line = reader.ReadLine())
        {
            if (line.Length > 0)
            {
                names.Add(line);
            }
        }

        names.Sort(StringComparer.Ordinal);
        return names.AsReadOnly();
    }
}
