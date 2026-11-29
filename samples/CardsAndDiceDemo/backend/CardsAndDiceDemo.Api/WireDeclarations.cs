using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

//What this backend declares about itself for the generated frontend code: the value every
//state-changing request must carry in X-Requested-With (the platform's backend library reads it
//back from here, and the generated client code of the frontend application sends it), and the
//ONE line that serves the CardsAndDice artwork - the platform's Backend package serves its files
//below /api/file-sources/cards-and-dice, and the generated client fetches them by catalog key
//(generated::file_sources::cards_and_dice). Nothing else is needed: no line in Program.cs.
[assembly: WireRequestMarker("CardsAndDiceDemo")]
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
