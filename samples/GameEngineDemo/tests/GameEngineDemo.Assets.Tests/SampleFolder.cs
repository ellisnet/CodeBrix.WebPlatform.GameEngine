using System;
using System.IO;

namespace GameEngineDemo.Assets.Tests;

/// <summary>The sample's folder (the one with GameEngineDemo.slnx), found above the test assembly.</summary>
internal static class SampleFolder
{
    /// <summary>The folder's full path.</summary>
    public static string Path { get; } = Find();

    private static string Find()
    {
        for (var directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(System.IO.Path.Combine(directory.FullName, "GameEngineDemo.slnx")))
            {
                return directory.FullName;
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with GameEngineDemo.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
}
