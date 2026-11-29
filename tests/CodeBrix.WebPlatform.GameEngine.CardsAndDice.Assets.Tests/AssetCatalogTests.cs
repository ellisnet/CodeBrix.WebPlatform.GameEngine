using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests;

public class AssetCatalogTests
{
    private static readonly string[] Categories = { "backs", "dice", "playing", "sounds", "symbols", "tarot" };

    private static readonly string[] IdentifiedLicenses = { "CC0-1.0", "MIT", "Public-Domain" };

    /// <summary>The folders of the project's own artwork (the catalog's MIT entries).</summary>
    private static readonly string[] OwnArtworkFolders = { "playing/simple/", "backs/", "dice/", "symbols/values/", "symbols/original/" };

    private static byte[] ReadAll(string key)
    {
        using var stream = AssetCatalog.Open(key);
        using var copy = new MemoryStream();
        stream.CopyTo(copy);
        return copy.ToArray();
    }

    /// <summary>The embedded files that are artwork or sounds (not the catalog or a provenance record).</summary>
    private static IEnumerable<string> ArtAndSoundFileNames()
        => CardsAndDiceAssets.FileNames.Where(n => n != CardsAndDiceAssets.CatalogFileName
            && n != CardsAndDiceAssets.TarotProvenanceFileName
            && n != CardsAndDiceAssets.OriginalArtworkLicenseFileName
            && !n.StartsWith(CardsAndDiceAssets.ProvenanceFolder + "/", StringComparison.Ordinal));

    [Fact]
    public void All_lists_598_svg_files_and_5_sounds()
    {
        //Act
        var all = AssetCatalog.All;

        //Assert
        all.Count(e => e.Key.EndsWith(".svg", StringComparison.Ordinal)).Should().Be(598);
        all.Count(e => e.Key.EndsWith(".ogg", StringComparison.Ordinal)).Should().Be(5);
        all.Should().HaveCount(603);
    }

    [Fact]
    public void All_has_unique_keys_in_ordinal_order()
    {
        //Act
        var keys = AssetCatalog.All.Select(e => e.Key).ToList();

        //Assert
        keys.Should().OnlyHaveUniqueItems();
        keys.Should().Equal(keys.OrderBy(k => k, StringComparer.Ordinal));
    }

    [Fact]
    public void All_entries_have_every_field_and_a_known_category_that_is_their_first_folder()
    {
        //Act
        var all = AssetCatalog.All;

        //Assert
        foreach (var entry in all)
        {
            new[] { entry.Key, entry.Name, entry.Category, entry.Source, entry.License, entry.Sha256, entry.SourceSha256 }.Should().OnlyContain(v => !string.IsNullOrWhiteSpace(v), entry.Key);
            Categories.Should().Contain(entry.Category, entry.Key);
            entry.Key.Should().StartWith(entry.Category + "/");
            entry.Sha256.Should().MatchRegex("^[0-9a-f]{64}$");
            entry.SourceSha256.Should().MatchRegex("^[0-9a-f]{64}$");
        }
    }

    [Fact]
    public void All_entries_have_an_identified_licence()
        => AssetCatalog.All.Select(e => e.License).Distinct().Should().OnlyContain(l => IdentifiedLicenses.Contains(l));

    [Fact]
    public void every_catalog_entry_resolves_to_an_embedded_file_with_its_hash()
    {
        foreach (var entry in AssetCatalog.All)
        {
            //Act
            var bytes = ReadAll(entry.Key);

            //Assert
            bytes.Should().NotBeEmpty(entry.Key);
            Convert.ToHexStringLower(SHA256.HashData(bytes)).Should().Be(entry.Sha256, entry.Key);
        }
    }

    [Fact]
    public void the_licences_in_use_are_exactly_cc0_mit_and_public_domain_each_with_its_record()
    {
        //Arrange
        var byLicence = AssetCatalog.All.GroupBy(e => e.License).ToDictionary(g => g.Key, g => g.Select(e => e.Key).ToList());
        using var tarot = JsonDocument.Parse(ReadAll(CardsAndDiceAssets.TarotProvenanceFileName));
        var traced = tarot.RootElement.EnumerateObject().Select(p => p.Name).ToHashSet();

        //Assert - three licences, no other
        byLicence.Keys.Should().BeEquivalentTo(IdentifiedLicenses);

        //Assert - CC0: Kenney's packs with their own licence files beside them, and the traditional cards (named by their creator's address)
        foreach (var key in byLicence["CC0-1.0"])
        {
            (key.StartsWith("symbols/kenney/", StringComparison.Ordinal) || key.StartsWith("symbols/info/", StringComparison.Ordinal)
                || key.StartsWith("sounds/", StringComparison.Ordinal)
                || (key.StartsWith("playing/traditional/", StringComparison.Ordinal) && AssetCatalog.Find(key).Source.StartsWith("https://www.me.uk/cards/", StringComparison.Ordinal)))
                .Should().BeTrue(key);
        }

        CardsAndDiceAssets.FileNames.Where(n => n.StartsWith(CardsAndDiceAssets.ProvenanceFolder + "/", StringComparison.Ordinal))
            .Select(n => Encoding.UTF8.GetString(ReadAll(n))).Should().OnlyContain(t => t.Contains("Creative Commons Zero", StringComparison.Ordinal));

        //Assert - Public-Domain: the tarot (each card in its provenance record) and the Star of Ishtar (its Commons file page)
        foreach (var key in byLicence["Public-Domain"])
        {
            (traced.Contains(key) || (key == "symbols/historical/ishtar-star.svg" && AssetCatalog.Find(key).Source.StartsWith("https://commons.wikimedia.org/", StringComparison.Ordinal)))
                .Should().BeTrue(key);
        }

        //Assert - MIT: the project's own artwork only, whose licence text ships beside it (the next test)
        byLicence["MIT"].Should().OnlyContain(k => OwnArtworkFolders.Any(f => k.StartsWith(f, StringComparison.Ordinal)));
    }

    [Fact]
    public void every_entry_labelled_mit_is_covered_by_the_shipped_mit_licence_text()
    {
        //Arrange
        var mit = AssetCatalog.All.Where(e => e.License == "MIT").ToList();

        //Act
        var text = Encoding.UTF8.GetString(ReadAll(CardsAndDiceAssets.OriginalArtworkLicenseFileName));

        //Assert - the MIT licence, as the .NET repository the artwork was first released in has it
        mit.Should().NotBeEmpty();
        text.Should().StartWith("MIT License");
        text.Should().Contain("Copyright (c) 2026 Jeremy Ellis");
        text.Should().Contain("Permission is hereby granted, free of charge, to any person obtaining a copy");
        text.Should().Contain("The above copyright notice and this permission notice shall be included in all");
        AssetCatalog.Find(CardsAndDiceAssets.OriginalArtworkLicenseFileName).Should().BeNull("the licence text is a record, not artwork");
    }

    [Fact]
    public void no_playing_card_carries_a_text_element()
    {
        foreach (var name in CardsAndDiceAssets.FileNames.Where(n => n.StartsWith("playing/", StringComparison.Ordinal)))
        {
            Encoding.UTF8.GetString(ReadAll(name)).Should().NotContain("<text", name + ": every card is pure shapes");
        }
    }

    [Fact]
    public void the_ace_of_spades_names_the_creators_file_as_its_source_and_the_shipped_file_as_its_hash()
    {
        //Arrange
        var entry = AssetCatalog.Find("playing/traditional/AS.svg");

        //Act
        var svg = Encoding.UTF8.GetString(ReadAll(entry.Key));

        //Assert
        entry.SourceSha256.Should().Be("62a8737167f1e5b239fd7af93a2d5252429b4c1a39208e48f4759003593fb651", "the creator's file");
        entry.Sha256.Should().Be("919c89b989b145229a4e86de5f3bf0d00458af11e8b4311de7bad50852e8f9df", "the file as shipped");
        svg.Should().NotContain("<text");
        svg.Should().Contain("<path d=\"");
    }

    [Fact]
    public void every_embedded_art_and_sound_file_has_a_catalog_entry_and_the_reverse()
        => ArtAndSoundFileNames().Should().BeEquivalentTo(AssetCatalog.All.Select(e => e.Key));

    [Fact]
    public void the_tarot_provenance_record_covers_exactly_the_tarot_cards()
    {
        //Arrange
        using var stream = AssetCatalog.Open(CardsAndDiceAssets.TarotProvenanceFileName);

        //Act
        using var document = JsonDocument.Parse(stream);
        var keys = document.RootElement.EnumerateObject().Select(p => p.Name).ToList();

        //Assert
        keys.Should().BeEquivalentTo(AssetCatalog.All.Where(e => e.Category == "tarot").Select(e => e.Key));
    }

    [Fact]
    public void the_tarot_provenance_record_holds_each_card_s_source_hash()
    {
        //Arrange
        using var stream = AssetCatalog.Open(CardsAndDiceAssets.TarotProvenanceFileName);
        using var document = JsonDocument.Parse(stream);

        //Act
        var hashes = document.RootElement.EnumerateObject().ToDictionary(p => p.Name, p => p.Value.GetProperty("sourceSha256").GetString());

        //Assert
        foreach (var entry in AssetCatalog.All.Where(e => e.Category == "tarot"))
        {
            hashes[entry.Key].Should().Be(entry.SourceSha256, entry.Key);
        }
    }

    [Fact]
    public void Find_returns_the_entry_of_a_key()
    {
        //Act
        var entry = AssetCatalog.Find("playing/traditional/AS.svg");

        //Assert
        entry.Should().NotBeNull();
        entry.Category.Should().Be("playing");
        entry.License.Should().Be("CC0-1.0");
    }

    [Fact]
    public void Find_is_case_sensitive_and_returns_null_for_an_unknown_or_null_key()
    {
        AssetCatalog.Find("Playing/traditional/AS.svg").Should().BeNull();
        AssetCatalog.Find("nope.svg").Should().BeNull();
        AssetCatalog.Find(null).Should().BeNull();
    }

    [Fact]
    public void Search_finds_by_key_or_name_ignoring_case()
    {
        //Act
        var found = AssetCatalog.Search("SHUFFLE").Select(e => e.Key).ToList();

        //Assert
        found.Should().Contain("sounds/card-shuffle.ogg");
        found.Should().OnlyContain(k => k.Contains("shuffle", StringComparison.OrdinalIgnoreCase) || AssetCatalog.Find(k).Name.Contains("shuffle", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void Search_with_null_finds_every_entry()
        => AssetCatalog.Search(null).Should().HaveCount(AssetCatalog.All.Count);

    [Fact]
    public void Open_gives_a_seekable_read_only_stream_at_its_start()
    {
        //Act
        using var stream = AssetCatalog.Open("backs/royal.svg");

        //Assert
        stream.CanRead.Should().BeTrue();
        stream.CanSeek.Should().BeTrue();
        stream.CanWrite.Should().BeFalse();
        stream.Position.Should().Be(0);
    }

    [Fact]
    public void Open_throws_for_an_unknown_key()
    {
        //Act
        var act = () => AssetCatalog.Open("nope.svg");

        //Assert
        act.Should().Throw<KeyNotFoundException>();
    }

    [Fact]
    public void Open_throws_for_an_empty_key()
    {
        //Act
        var act = () => AssetCatalog.Open(" ");

        //Assert
        act.Should().Throw<ArgumentException>();
    }

    [Fact]
    public void ReadSvg_reads_an_svg_document()
        => AssetCatalog.ReadSvg("dice/d6.svg").Should().Contain("<svg");

    [Fact]
    public void ReadSvg_throws_for_a_key_that_is_not_svg()
    {
        //Act
        var act = () => AssetCatalog.ReadSvg("sounds/card-shuffle.ogg");

        //Assert
        act.Should().Throw<ArgumentException>();
    }
}
