using Xunit;

namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests.Materialize;

/// <summary>
/// The tests that share one really materialized frontend (<see cref="MaterializedFrontend"/>).
/// They run one after another; the fixture is created once for all of them. The crate-bundle
/// registry is process-wide, and the only bundles any test of this assembly registers are this
/// package's own and those it builds on (CardsAndDiceCrates.Register() registers them all), so the
/// other test classes may run beside these.
/// </summary>
[CollectionDefinition(Name)]
public sealed class MaterializeCollection : ICollectionFixture<MaterializedFrontend>
{
    /// <summary>The collection's name.</summary>
    public const string Name = "Materialize";
}
