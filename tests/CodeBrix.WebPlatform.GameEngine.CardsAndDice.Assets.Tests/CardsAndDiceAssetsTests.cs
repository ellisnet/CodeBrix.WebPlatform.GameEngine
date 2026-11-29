using System;
using System.Linq;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests;

public class CardsAndDiceAssetsTests
{
    [Fact]
    public void AssemblyName_is_the_name_of_the_built_assembly()
        => typeof(CardsAndDiceAssets).Assembly.GetName().Name.Should().Be(CardsAndDiceAssets.AssemblyName);

    [Fact]
    public void AssemblyName_is_the_namespace_of_the_assets_class()
        => typeof(CardsAndDiceAssets).Namespace.Should().Be(CardsAndDiceAssets.AssemblyName);

    [Fact]
    public void ResourceNames_are_the_embedded_resources_of_the_assembly_in_ordinal_order()
    {
        //Arrange
        var expected = typeof(CardsAndDiceAssets).Assembly.GetManifestResourceNames().OrderBy(n => n, StringComparer.Ordinal).ToList();

        //Act
        var names = CardsAndDiceAssets.ResourceNames;

        //Assert
        names.Should().Equal(expected);
    }

    [Fact]
    public void ResourceNames_all_start_with_the_prefix_and_use_forward_slashes()
        => CardsAndDiceAssets.ResourceNames.Should().OnlyContain(n => n.StartsWith(CardsAndDiceAssets.ResourcePrefix, StringComparison.Ordinal) && !n.Contains('\\'));

    [Fact]
    public void FileNames_are_the_resource_names_without_the_prefix()
    {
        //Act
        var names = CardsAndDiceAssets.FileNames;

        //Assert
        names.Select(CardsAndDiceAssets.ResourceNameOf).Should().Equal(CardsAndDiceAssets.ResourceNames);
        names.Should().Contain(new[] { CardsAndDiceAssets.CatalogFileName, CardsAndDiceAssets.TarotProvenanceFileName, CardsAndDiceAssets.OriginalArtworkLicenseFileName });
    }

    [Fact]
    public void FileNames_hold_the_three_provenance_licence_files()
        => CardsAndDiceAssets.FileNames.Where(n => n.StartsWith(CardsAndDiceAssets.ProvenanceFolder + "/", StringComparison.Ordinal)).Should().BeEquivalentTo(new[]
        {
            "Provenance/Board-Game-Icons-License.txt",
            "Provenance/Board-Game-Info-License.txt",
            "Provenance/Casino-Audio-License.txt",
        });

    [Fact]
    public void ResourceNameOf_throws_on_null()
    {
        //Act
        var act = () => CardsAndDiceAssets.ResourceNameOf(null);

        //Assert
        act.Should().Throw<ArgumentNullException>();
    }

    [Fact]
    public void the_assembly_references_the_platform_s_core_and_the_base_class_library_only()
    {
        //Act
        var references = typeof(CardsAndDiceAssets).Assembly.GetReferencedAssemblies().Select(a => a.Name).ToList();

        //Assert
        references.Should().OnlyContain(n => n == "CodeBrix.WebPlatform.Core" || n == "System" || n == "netstandard" || n == "mscorlib" || n.StartsWith("System.", StringComparison.Ordinal),
            "the assets assembly references Core only, never ASP.NET");
        references.Should().NotContain(n => n.StartsWith("Microsoft.AspNetCore", StringComparison.Ordinal));
    }
}
