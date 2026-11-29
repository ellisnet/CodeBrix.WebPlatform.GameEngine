using BrixInvaders.Assets;
using CodeBrix.WebPlatform.Core.Mapping;

//What this backend declares about itself for the generated frontend code. The platform's backend
//library reads both lines back from here at start-up, and BackendMapper reads them when the
//frontend is built.

//The value every state-changing request must carry in X-Requested-With (the Backend package's
//check is on; this backend has no such request of its own, but the generated client sends it).
[assembly: WireRequestMarker("BrixInvaders")]

//THE GAME'S FILES: every file of the game's asset manifest, served to anyone below the address
//api/file-sources/brix-invaders (the game asks for its pictures, fonts and sounds before anyone
//could sign in, and nothing in them is private). The generated Rust module is brix_invaders.
[assembly: WireFileSource(typeof(BrixInvadersFileSource), FileSourceAccess.AllowAnonymous)]
