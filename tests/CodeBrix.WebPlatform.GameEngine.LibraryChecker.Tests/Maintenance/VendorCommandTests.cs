using System;
using System.IO;
using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Maintenance;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Platform;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Helpers;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Maintenance;

public class VendorCommandTests
{
    [Fact]
    public void Target_of_gameengine_is_the_engine_crate_set_with_private_copies_and_the_platform_webgpu_graphics_and_audio_as_masters()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        var target = new VendorCommand(layout, null).Target("gameengine");

        //Assert
        target.CrateSet.Should().Be(layout.GameEngine.CrateSet);
        target.Vendor.Should().Be(layout.GameEngine.Vendor);
        target.KeepsPrivateCopies.Should().BeTrue("the repository is self-contained");
        target.Masters.Sources.Select(s => s.Label).Should().Equal(PlatformRelease.MasterLabel, FamilyPackages.WebGpu.Label, FamilyPackages.Graphics.Label, FamilyPackages.Audio.Label);
        target.Masters.Sources[0].Location.Should().Be(Path.GetFullPath(PlatformRelease.ArchivePath));
    }

    [Fact]
    public void Target_of_cardsanddice_holds_only_what_it_adds_with_the_engine_and_animation_after_the_engine_s_masters()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        var target = new VendorCommand(layout, null).Target("cardsanddice");

        //Assert
        target.CrateSet.Should().Be(layout.CardsAndDice.CrateSet);
        target.KeepsPrivateCopies.Should().BeFalse();
        target.Masters.Sources.Select(s => s.Label).Should().Equal(PlatformRelease.MasterLabel, FamilyPackages.WebGpu.Label, FamilyPackages.Graphics.Label, FamilyPackages.Audio.Label, "the GameEngine package (this repository)", FamilyPackages.Animation.Label);
    }

    [Fact]
    public void Target_rejects_an_unknown_crate_set()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();

        //Act
        Action act = () => new VendorCommand(layout, null).Target("audio");

        //Assert
        act.Should().Throw<ArgumentException>();
    }

    [Fact]
    public void Plan_of_the_repository_takes_every_crate_from_a_master_but_the_packages_own_two_from_crates_io()
    {
        //Arrange
        var layout = RepositoryUnderTest.Find();
        var target = new VendorCommand(layout, null).Target("gameengine");

        //Act
        var plan = new MasterRevendor(target, null).Plan();

        //Assert
        plan.Moving.Should().BeEmpty("the lock is resolved against the releases the tool references");
        plan.FromCratesIo.Select(p => p.Name).Should().BeEquivalentTo(new[] { "ruzstd", "twox-hash" }, "no upstream package provides the Zstandard decoder and its hash");
        plan.FromMasters.Select(p => p.Name).Should().Contain(new[] { "web-sys", "wasm-bindgen", "js-sys", "flate2", "miniz_oxide" });
    }
}
