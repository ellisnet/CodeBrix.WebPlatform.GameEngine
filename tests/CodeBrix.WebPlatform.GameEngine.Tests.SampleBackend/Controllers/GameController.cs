using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Mvc;

namespace CodeBrix.WebPlatform.GameEngine.Tests.SampleBackend.Controllers;

/// <summary>The one controller of the fixture backend; it is read by the frontend build, never run.</summary>
[ApiController]
[Route("api/game")]
[AllowAnonymous]
public sealed class GameController : ControllerBase
{
    /// <summary>A small answer, so that the generated client code has one function.</summary>
    [HttpGet("greeting")]
    public ActionResult<string> Greeting() => "GameEngine";
}
