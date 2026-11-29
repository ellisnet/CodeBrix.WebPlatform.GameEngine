using System.Collections.Generic;
using System.Linq;
using CodeBrix.WebPlatform.GameEngine.LibraryChecker.Checks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests.Checks;

public class WebSysFeaturesCheckTests
{
    private const string Manifest = """
        [package]
        name = "codebrix-gameengine"

        [target.'cfg(target_arch = "wasm32")'.dependencies]
        web-sys = { version = "=0.3.107", features = [
            "Gamepad",          # the pads
            "GamepadHapticActuator",
            "Window",
        ] }
        js-sys = "=0.3.107"
        """;

    [Fact]
    public void FeaturesNamed_reads_a_multi_line_feature_list_without_its_comments()
        => WebSysFeaturesCheck.FeaturesNamed(Manifest).Should().Equal("Gamepad", "GamepadHapticActuator", "Window");

    [Fact]
    public void FeaturesNamed_is_empty_for_a_crate_without_web_sys()
        => WebSysFeaturesCheck.FeaturesNamed("[package]\nname = \"x\"\n\n[dependencies]\n").Should().BeEmpty();

    [Fact]
    public void Check_is_marked_not_yet_wired_and_passes_when_the_platform_ships_no_list()
    {
        //Act
        var result = WebSysFeaturesCheck.Check(new Dictionary<string, IReadOnlyList<string>> { ["codebrix-gameengine"] = new[] { "Window" } }, null, "1.0.1.1");

        //Assert
        result.Passed.Should().BeTrue();
        result.Name.Should().EndWith("(NOT YET WIRED)");
        result.Notes[0].Should().StartWith("NOT YET WIRED");
        result.Notes[1].Should().Be("codebrix-gameengine: names 1 web-sys features");
    }

    [Fact]
    public void Check_reports_the_released_features_in_use_when_the_platform_ships_the_list()
    {
        //Act
        var result = WebSysFeaturesCheck.Check(
            new Dictionary<string, IReadOnlyList<string>> { ["codebrix-gameengine"] = WebSysFeaturesCheck.FeaturesNamed(Manifest) },
            new HashSet<string> { "GamepadHapticActuator", "WakeLock" },
            "1.0.1.1");

        //Assert
        result.Passed.Should().BeTrue();
        result.Name.Should().NotContain("NOT YET WIRED");
        result.Notes.Single().Should().Be("codebrix-gameengine: names 3 web-sys features, released ones in use: GamepadHapticActuator");
    }
}
