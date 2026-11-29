using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

//The one line a backend writes, on this test assembly, so that the tests can read it back as the
//platform's Backend package does (FileSourceRegistry.FromAssembly).
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
