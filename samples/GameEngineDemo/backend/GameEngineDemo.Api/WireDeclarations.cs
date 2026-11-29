using CodeBrix.WebPlatform.Core.Mapping;
using GameEngineDemo.Assets;

//What this backend declares about itself for the generated frontend code: the value every
//state-changing request must carry in X-Requested-With (the platform's backend library reads it
//back from here, and the generated client code of the frontend application sends it), and the
//ONE line that registers the demo's files as a file source - the platform's Backend package
//serves them below /api/file-sources/game-engine-demo, and the generated client fetches them by
//file name (generated::file_sources::game_engine_demo).
[assembly: WireRequestMarker("GameEngineDemo")]
[assembly: WireFileSource(typeof(GameEngineDemoFileSource), FileSourceAccess.AllowAnonymous)]
