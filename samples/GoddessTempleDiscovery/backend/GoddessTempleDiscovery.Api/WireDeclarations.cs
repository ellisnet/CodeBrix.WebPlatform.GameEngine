using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;
using GoddessTempleDiscovery.Assets;

//What this backend declares about itself for the generated frontend code. The request marker: the value every
//state-changing request (the Field Journal's POST) must carry in X-Requested-With; the platform's backend library
//reads it back from here, and the generated client code sends it.
[assembly: WireRequestMarker("GoddessTempleDiscovery")]

//The game's art and fonts (GoddessTempleDiscovery.Assets), served by the platform below
//api/file-sources/goddess-temple, open to everyone; the generated module is file_sources::goddess_temple.
[assembly: WireFileSource(typeof(GoddessTempleFileSource), FileSourceAccess.AllowAnonymous)]

//The CardsAndDice artwork (the card backs, the dice, the sounds), served below api/file-sources/cards-and-dice,
//open to everyone; the generated module is file_sources::cards_and_dice.
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
