using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using CodeBrix.WebPlatform.Audio;
using CodeBrix.WebPlatform.WebGpu;
using CodeBrix.WebPlatform.WebGpu.Animation;
using CodeBrix.WebPlatform.WebGpu.Graphics;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;

/// <summary>
/// The other CodeBrix.WebPlatform packages the two packages of this repository depend on - the
/// WebGpu, Graphics and Audio packages (the GameEngine package's) and the Animation package (the
/// CardsAndDice package's) - as this tool references them: their crate archives, which their
/// buildTransitive targets copy beside the tool, are the MASTER copies of the crates they provide
/// (THE MASTER-COPY RULE, <see cref="CrateMasters"/>), and their assemblies say which Core each was
/// built against.
/// </summary>
public static class FamilyPackages
{
    /// <summary>One referenced family package.</summary>
    /// <param name="Label">The package as messages name it ("the WebGpu package (CodeBrix.WebPlatform.WebGpu 1.0.332.652)").</param>
    /// <param name="PackageId">The package id.</param>
    /// <param name="Version">The package version (its assembly's version).</param>
    /// <param name="ArchivePath">Its crate archive beside this tool.</param>
    /// <param name="Assembly">Its assembly.</param>
    public sealed record Package(string Label, string PackageId, string Version, string ArchivePath, Assembly Assembly);

    /// <summary>The WebGpu package.</summary>
    public static Package WebGpu => Describe("WebGpu", WebGpuCrates.PackageId, typeof(WebGpuCrates), WebGpuCrates.GetArchivePath(AppContext.BaseDirectory));

    /// <summary>The Graphics package.</summary>
    public static Package Graphics => Describe("Graphics", GraphicsCrates.PackageId, typeof(GraphicsCrates), GraphicsCrates.GetArchivePath(AppContext.BaseDirectory));

    /// <summary>The Audio package.</summary>
    public static Package Audio => Describe("Audio", AudioCrates.PackageId, typeof(AudioCrates), AudioCrates.GetArchivePath(AppContext.BaseDirectory));

    /// <summary>The Animation package.</summary>
    public static Package Animation => Describe("Animation", AnimationCrates.PackageId, typeof(AnimationCrates), AnimationCrates.GetArchivePath(AppContext.BaseDirectory));

    /// <summary>Every referenced family package.</summary>
    public static IReadOnlyList<Package> All => new[] { WebGpu, Graphics, Audio, Animation };

    /// <summary>
    /// A family package's crates as MASTER copies.
    /// </summary>
    /// <param name="package">The package.</param>
    /// <exception cref="FileNotFoundException">Its archive is not beside the tool.</exception>
    /// <exception cref="InvalidDataException">The archive cannot be read.</exception>
    public static MasterSource LoadMaster(Package package)
    {
        ArgumentNullException.ThrowIfNull(package);
        if (!File.Exists(package.ArchivePath))
        {
            throw new FileNotFoundException($"The crate archive '{package.ArchivePath}' of {package.Label} does not exist. The {package.PackageId} package copies it beside LibraryChecker when the tool is built; restore and build the tool again.", package.ArchivePath);
        }

        return MasterSource.FromArchive(package.Label, package.ArchivePath);
    }

    /// <summary>
    /// The version of the platform's Core assembly a family package's assembly was built against
    /// (its reference), or <c>null</c> when it references none.
    /// </summary>
    /// <param name="package">The package.</param>
    public static string CoreVersionOf(Package package)
    {
        ArgumentNullException.ThrowIfNull(package);
        var core = package.Assembly.GetReferencedAssemblies().FirstOrDefault(a => string.Equals(a.Name, "CodeBrix.WebPlatform.Core", StringComparison.Ordinal));
        return core?.Version?.ToString();
    }

    private static Package Describe(string shortName, string packageId, Type type, string archivePath)
    {
        var assembly = type.GetTypeInfo().Assembly;
        var version = assembly.GetName().Version?.ToString() ?? string.Empty;
        var bare = packageId.EndsWith(".ApacheLicenseForever", StringComparison.Ordinal) ? packageId.Substring(0, packageId.Length - ".ApacheLicenseForever".Length) : packageId;
        return new Package($"the {shortName} package ({bare} {version})", packageId, version, archivePath, assembly);
    }
}
