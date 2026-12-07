# CodeBrix.WebPlatform.GameEngine Blueprints: Documents built on the backend

These recipes follow one document from the page to the reader's disk: the
Field Journal of GoddessTempleDiscovery, a PDF the backend builds from a
finished game. The game lives only in the browser, so the frontend sends a
self-sufficient record of it; the record is declared as a wire contract with
required and optional members, filled from the rules crate's own record and
posted through the generated client; the backend checks it against explicit
limits and caps the size of the body, reporting every problem by its field
path; the built file waits on an in-memory shelf until the page hands the
browser its download address. The middle of the file is the document itself,
drawn by hand with the CodeBrix.PdfDocuments library: pages, embedded fonts
registered so no system font is ever used, text wrapped by measuring words and
flowed onto new pages, a story set in two balanced columns, a line left out
when its font refuses it, and SVG art drawn onto the page as vector shapes,
cropped to the part that is drawn, from path data parsed once for several
sinks. The last section shows how the sample tests all of this: a recording
of every drawn line, checks of the PDF's header, pages, text and fonts, a dump
a developer can open, and a fixture of every SVG element.

Reach for this file when your application has to produce a file - a report, a
printable summary, an export - from data the user built in the page, and you
want it built where the fonts and the libraries are, validated like any other
request, and handed back as an ordinary download.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Generate a PDF on the backend from a record the frontend sends (the whole path)](#generate-a-pdf-on-the-backend-from-a-record-the-frontend-sends-the-whole-path)
- [Keep built documents on an in-memory shelf for their download](#keep-built-documents-on-an-in-memory-shelf-for-their-download)
- [Make a self-sufficient record for a document the backend builds](#make-a-self-sufficient-record-for-a-document-the-backend-builds)
- [Declare a document request as a wire contract with required and optional members](#declare-a-document-request-as-a-wire-contract-with-required-and-optional-members)
- [Convert a rules crate's record into the generated contract types](#convert-a-rules-crates-record-into-the-generated-contract-types)
- [Check an untrusted record against explicit limits and report problems by field path](#check-an-untrusted-record-against-explicit-limits-and-report-problems-by-field-path)
- [Cap the size of a request body for one action](#cap-the-size-of-a-request-body-for-one-action)
- [Build a multi-page PDF by hand with CodeBrix.PdfDocuments](#build-a-multi-page-pdf-by-hand-with-codebrixpdfdocuments)
- [Register embedded fonts with the PDF library so no system font is ever used](#register-embedded-fonts-with-the-pdf-library-so-no-system-font-is-ever-used)
- [Wrap text by measuring words and flow it onto new pages](#wrap-text-by-measuring-words-and-flow-it-onto-new-pages)
- [Set a story in two balanced columns that continue on the next page](#set-a-story-in-two-balanced-columns-that-continue-on-the-next-page)
- [Set a line in a font that may refuse it, and leave it out if it does](#set-a-line-in-a-font-that-may-refuse-it-and-leave-it-out-if-it-does)
- [Draw SVG art onto a PDF page as vector shapes](#draw-svg-art-onto-a-pdf-page-as-vector-shapes)
- [Crop a picture to the part that is drawn, worked out from its shapes](#crop-a-picture-to-the-part-that-is-drawn-worked-out-from-its-shapes)
- [Parse SVG path data once and send it to several sinks](#parse-svg-path-data-once-and-send-it-to-several-sinks)
- [Record every drawn line so tests can read the document back](#record-every-drawn-line-so-tests-can-read-the-document-back)
- [Test a generated PDF: header, page count, drawn text, embedded fonts](#test-a-generated-pdf-header-page-count-drawn-text-embedded-fonts)
- [Let a developer dump the generated document from a test run](#let-a-developer-dump-the-generated-document-from-a-test-run)
- [Test SVG-to-PDF drawing with a fixture of every element, transform arithmetic and real art](#test-svg-to-pdf-drawing-with-a-fixture-of-every-element-transform-arithmetic-and-real-art)

## Related blueprints

- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the wire declarations, the generated client, the standard error bodies and the backend's start-up these recipes rely on
- [BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md) - the journal pane whose EXPORT PDF button starts the whole path
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - the validator's tests and the backend test projects the document tests live beside
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - checking the exported PDF end to end from the page
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the document kinds and flows no game sample shows

---

## The whole path from page to PDF

### Generate a PDF on the backend from a record the frontend sends (the whole path)

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite (CSV export through ReportsController)

**When you want this.** The browser holds the data (a finished game, a filled form) and the user
wants a document of it - a PDF built on the server with fonts and vector art, downloaded by the
browser as a file. This recipe is the map; the recipes after it take each step in depth.

**The shape.** Two requests, because a `[WireFile]` action answers GET and reads no body:

1. The frontend turns the rules crate's `JournalRecord` into the generated contract type
   `FieldJournalRecord` and calls the generated `journal::build(&record)` (POST `/api/journal`,
   with the request marker).
2. `JournalController.Build` checks the record with `FieldJournalValidator` (400
   `validation_failed`, one message per camelCase field path), has `JournalShelf` build the PDF
   with `JournalPdfBuilder` (CodeBrix.PdfDocuments) and keep it, and answers a
   `FieldJournalTicket` (id, file name, pages, length, how long it is kept).
3. The frontend hands the browser `journal::download_url(&ticket.id)`; GET
   `/api/journal/{id}/pdf` is a `[WireFile]` action that answers the bytes as an attachment
   with `Cache-Control: no-store`, or 404 `not_found` once the journal is no longer kept.

**Code.**

The controller, whole:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Controllers/JournalController.cs
/// <summary>
/// THE FIELD JOURNAL. The frontend sends the game's record (the rules crate's <c>JournalRecord</c> in the form of
/// <see cref="FieldJournalRecord"/>) to <c>POST api/journal</c>; the backend checks it, builds the PDF and answers a
/// <see cref="FieldJournalTicket"/>; the frontend then hands the browser the download address,
/// <c>GET api/journal/{id}/pdf</c> (the generated <c>journal::download_url(&amp;ticket.id)</c>), which answers the
/// PDF as an attachment named "Goddess Temple Discovery - Field Journal yyyy-MM-dd.pdf". Anyone may call both: the
/// sample has no sign-in.
/// </summary>
[ApiController]
[AllowAnonymous]
[Route("api/journal")]
public sealed class JournalController : ControllerBase
{
    private readonly JournalShelf _shelf;

    /// <summary>Creates the controller.</summary>
    /// <param name="shelf">The built journals (one for the backend).</param>
    public JournalController(JournalShelf shelf)
    {
        _shelf = shelf;
    }

    /// <summary>Builds the Field Journal of a record.</summary>
    /// <param name="record">The record, as the frontend made it from the rules crate's.</param>
    /// <param name="cancellationToken">Cancels the request.</param>
    /// <returns>The ticket for the download, or 400 validation_failed with a message per field.</returns>
    [HttpPost]
    [RequestSizeLimit(FieldJournalLimits.MaximumRequestBytes)]
    [ProducesResponseType(typeof(FieldJournalTicket), StatusCodes.Status200OK)]
    public IActionResult Build([FromBody] FieldJournalRecord record, CancellationToken cancellationToken)
    {
        var problems = FieldJournalValidator.Validate(record);
        if (problems.Count > 0)
        {
            return new ApiProblemResult(ApiProblems.Validation(problems.ToDictionary(p => p.Key, p => p.Value, StringComparer.Ordinal)));
        }

        var (id, pdf) = _shelf.Build(record, cancellationToken);
        return Ok(new FieldJournalTicket
        {
            Id = id,
            FileName = pdf.FileName,
            PageCount = pdf.PageCount,
            Length = pdf.Bytes.LongLength,
            KeptForSeconds = (int)JournalShelf.KeptFor.TotalSeconds,
        });
    }

    /// <summary>A built Field Journal, as a download.</summary>
    /// <param name="id">The ticket's id.</param>
    /// <returns>The PDF (application/pdf, an attachment), or 404 not_found when it is not (or no longer) kept.</returns>
    [HttpGet("{id}/pdf")]
    [WireFile]
    public IActionResult Download(string id)
    {
        var pdf = _shelf.Find(id);
        if (pdf == null)
        {
            return new ApiProblemResult(ApiProblems.NotFound("There is no such Field Journal (it is kept for a short while only): export it again."));
        }

        Response.Headers.CacheControl = "no-store";
        return File(pdf.Bytes, "application/pdf", pdf.FileName);
    }
}
```

The ticket the POST answers:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Contracts/FieldJournalTicket.cs
/// <summary>
/// The answer to a Field Journal record (POST api/journal): the built PDF is kept for a short while under
/// <see cref="Id"/>, and the frontend downloads it from <c>GET api/journal/{id}/pdf</c> (the generated
/// <c>journal::download_url(&amp;id)</c>, handed to the browser).
/// </summary>
[WireRequired]
public sealed class FieldJournalTicket
{
    /// <summary>The built journal's id, for the download.</summary>
    public string Id { get; set; }

    /// <summary>The file name the download is offered under: "Goddess Temple Discovery - Field Journal yyyy-MM-dd.pdf".</summary>
    public string FileName { get; set; }

    /// <summary>The PDF's pages.</summary>
    public int PageCount { get; set; }

    /// <summary>The PDF's size in bytes.</summary>
    public long Length { get; set; }

    /// <summary>How long, in seconds, the PDF is kept for its download.</summary>
    public int KeptForSeconds { get; set; }
}
```

The frontend's side (EXPORT PDF): build on the backend, then let the browser download the
attachment while the page stays where it is:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/journal.rs
/// Today's date as the cover prints it (yyyy-MM-dd, the browser's local calendar).
pub fn today() -> String {
    let d = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

/// Builds the PDF of a game's journal on the backend: the ticket (its id, file name and page count), or the error's
/// message.
pub async fn build(engine_record: FieldJournalRecord) -> Result<FieldJournalTicket, String> {
    journal::build(&engine_record).await.map_err(|e| e.message())
}

/// The record of a game as it stands, dated today.
pub fn record_of(engine: &GameEngine) -> FieldJournalRecord {
    to_wire(&engine.journal_record(&today()))
}

/// Downloads a built journal (the browser saves the attachment; the page stays).
pub fn download(ticket: &FieldJournalTicket) {
    codebrix_webplatform::browser::navigate(&journal::download_url(&ticket.id));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
/// EXPORT PDF: the record to the backend, the PDF it made downloaded.
pub fn export_journal(page: Page, ui: Ui) {
    if *ui.exporting.peek() || ui.journal.peek().is_empty() {
        return;
    }
    let Some(record) = page.game(|g, _| g.driver.session().map(|s| journal::record_of(s.engine()))).flatten() else { return };
    let (mut exporting, mut status, mut ticket_signal) = (ui.exporting, ui.journal_status, ui.last_ticket);
    exporting.set(true);
    spawn(async move {
        match journal::build(record).await {
            Ok(ticket) => {
                status.set(format!("Downloading {} ({} pages).", ticket.file_name, ticket.page_count));
                journal::download(&ticket);
                ticket_signal.set(Some(ticket));
            }
            Err(e) => status.set(format!("The journal could not be made: {e}")),
        }
        exporting.set(false);
    });
}
```

The generated client the frontend calls (written by the build program from the controller; shown
to say what the generator produces - never edit it):

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/generated/api.rs
pub mod journal {
    /// `POST /api/journal` (open to everyone).
    pub async fn build(record: &FieldJournalRecord) -> ApiResult<FieldJournalTicket> { /* ... */ }

    /// The address of `GET /api/journal/{id}/pdf` (open to everyone), a file for the browser to fetch.
    pub fn download_url(id: &str) -> String { /* ... */ }

    /// `GET /api/journal/{id}/pdf` (open to everyone), the file read as bytes.
    pub async fn download_bytes(id: &str) -> ApiResult<Vec<u8>> { /* ... */ }

    /// `GET /api/journal/{id}/pdf` (open to everyone), the file's body in pieces as they arrive.
    pub async fn download_stream(id: &str) -> ApiResult<client::ByteStream> { /* ... */ }
}
```

**Watch for.**
- The `File(bytes, "application/pdf", fileName)` overload with a file name is what makes the
  answer an attachment, so `browser::navigate` to the URL downloads instead of leaving the page.
- `Cache-Control: no-store` because the PDF is one user's data; the CodeBrix.WebPlatform
  AGENT-README ([WireFile]) recommends exactly that for private answers.
- `_bytes` is there too: the sample's in-page self-test reads the PDF back with
  `journal::download_bytes` to check it is a real PDF.
- The frontend sets an "exporting" signal so a second click does nothing while a build runs, and
  shows the error's message (`e.message()`) on failure.
- A body over `FieldJournalLimits.MaximumRequestBytes` is refused before it is read: 413
  `validation_failed` ("The request is too large."), the standard problem body the platform
  writes for a request the server refuses while reading it below `/api` (MAINTAINER-README.txt,
  THE FIELD JOURNAL). The status line shows its message like any other error.

**See also.** "Make a self-sufficient record for a document the backend builds", "Convert a
rules crate's record into the generated contract types", "Check an untrusted record against
explicit limits and report problems by field path", "Keep built documents on an in-memory
shelf for their download" and "Build a multi-page PDF by hand with CodeBrix.PdfDocuments" take
each step in depth; "Check the exported PDF end to end from the page" in
BLUEPRINTS-TestingGames-InPageSelfTests.md reads the PDF back in the page.

### Keep built documents on an in-memory shelf for their download

**When you want this.** A document is built by one request and downloaded by the next, it is
expensive to build, and it should not live forever or pile up in memory.

**The shape.** `JournalShelf`, a DI singleton: `Build` runs one build at a time (a
`SemaphoreSlim`, because the PDF library's font system is shared by the whole process), stores
the result under a new GUID with an expiry, drops expired entries and the oldest when full;
`Find` returns null for an unknown or expired id. The clock is a constructor parameter, so tests
move time by hand.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Journal/JournalShelf.cs
/// <summary>
/// Builds Field Journals and keeps each for a short while for its download. A [WireFile] action answers GET and reads
/// no body, so the record travels in a POST that builds the PDF and answers its id, and the download is a GET of that
/// id. The builds run one at a time (the PDF library's font system is shared by the whole process); at most
/// <see cref="MaximumKept"/> journals are kept, each for <see cref="KeptFor"/>, the oldest given up first.
/// </summary>
public sealed class JournalShelf
{
    /// <summary>How long a built journal is kept for its download.</summary>
    public static readonly TimeSpan KeptFor = TimeSpan.FromMinutes(15);

    /// <summary>The most journals kept at once.</summary>
    public const int MaximumKept = 32;

    private readonly Lock _gate = new Lock();
    private readonly SemaphoreSlim _building = new SemaphoreSlim(1, 1);
    private readonly Dictionary<string, Kept> _kept = new(StringComparer.Ordinal);
    private readonly Func<DateTimeOffset> _now;

    /// <summary>Makes the shelf (the clock is the system's).</summary>
    public JournalShelf()
        : this(() => DateTimeOffset.UtcNow)
    {
    }

    /// <summary>Makes the shelf with a clock of its own (for tests).</summary>
    /// <param name="now">The clock.</param>
    public JournalShelf(Func<DateTimeOffset> now)
    {
        _now = now ?? throw new ArgumentNullException(nameof(now));
    }

    /// <summary>Builds the journal of a record that <see cref="FieldJournalValidator"/> passed and keeps it.</summary>
    /// <param name="record">The record.</param>
    /// <param name="cancellationToken">Cancels the wait for an earlier build.</param>
    /// <returns>Its id and the built PDF.</returns>
    public (string Id, JournalPdf Pdf) Build(FieldJournalRecord record, CancellationToken cancellationToken)
    {
        JournalPdf pdf;
        _building.Wait(cancellationToken);
        try
        {
            pdf = new JournalPdfBuilder().Build(record);
        }
        finally
        {
            _building.Release();
        }

        var id = Guid.NewGuid().ToString("N");
        lock (_gate)
        {
            var now = _now();
            foreach (var old in _kept.Where(k => k.Value.Until <= now).Select(k => k.Key).ToArray())
            {
                _kept.Remove(old);
            }

            while (_kept.Count >= MaximumKept)
            {
                _kept.Remove(_kept.OrderBy(k => k.Value.Until).First().Key);
            }

            _kept[id] = new Kept(pdf, now + KeptFor);
        }

        return (id, pdf);
    }

    /// <summary>A kept journal by its id.</summary>
    /// <param name="id">The id.</param>
    /// <returns>The PDF, or null when there is none of that id (never built, or given up).</returns>
    public JournalPdf Find(string id)
    {
        if (id == null)
        {
            return null;
        }

        lock (_gate)
        {
            return _kept.TryGetValue(id, out var kept) && kept.Until > _now() ? kept.Pdf : null;
        }
    }

    private sealed record Kept(JournalPdf Pdf, DateTimeOffset Until);
}
```

**Watch for.**
- The build waits with the request's cancellation token, so a client that gives up stops
  waiting for an earlier build.
- Memory only: a restart (or a second backend instance) loses every kept journal, and the
  frontend sees 404 and the "export it again" message.
- `KeptFor` is also reported to the frontend in the ticket (`KeptForSeconds`).

**See also.** "Test a stateful service by handing it a clock you move by hand" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

## The record and its contract

### Make a self-sufficient record for a document the backend builds

**When you want this.** The backend builds a document (here a PDF) of a game that lives only in
the browser. The backend should not need its own copy of the game's content or rules: the
frontend sends everything that is printed.

**The shape.** `GameEngine::journal_record(date)` returns a `JournalRecord`: every journal entry
in order, each Season and Discovery entry with its card and the headline edition this game
printed, the team names, the final scores once the game is over, the seed and the date the
caller gives. The frontend converts it into the generated contract types and posts it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/journal/journal_record.rs
/// What the Field Journal PDF is made from: plain data, for a frontend to send to the backend that
/// builds the PDF, self-sufficient. Make one with
/// [`crate::engine::GameEngine::journal_record`].
///
/// The PDF is the bound run of the game's editions of the Warka Herald: a cover; then, in the
/// order of [`pages`](Self::pages), a front page for each season and an EXTRA! page for each
/// discovery, with the Tablets, Favors, Specialists and reports as notices between them; the Final
/// Edition when [`scores`](Self::scores) is not empty; the Note on Cultural Heritage and History;
/// and the sources.
///
/// Each page carries its season's or discovery's headline edition and record lines, so the
/// backend needs no copy of the
/// content: only the art (by [`JournalEntry::art_key`]) and the fonts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRecord {
    /// The engine's journal, in order, each entry with what the newspaper prints for it.
    pub pages: Vec<JournalPage>,
    /// The teams, in seat order.
    pub team_names: Vec<String>,
    /// The final scores, in seat order (empty when the game is not over).
    pub scores: Vec<FinalScore>,
    /// The date printed on the cover, as the frontend gives it (`yyyy-MM-dd`).
    pub date: String,
    /// The game's seed, which chose each headline's edition.
    pub seed: i32,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/game_engine.rs
    /// What the Field Journal PDF is made from, as it stands now: every journal entry in order
    /// (each Season and Discovery entry with its card and the headline edition this game prints),
    /// the teams in seat order, the scores once the game is over (empty before), the seed (which
    /// chooses each headline's edition) and the date to print on the cover, as the caller gives it
    /// (`yyyy-MM-dd`; there is no clock here).
    pub fn journal_record(&self, date: &str) -> JournalRecord {
        JournalRecord {
            pages: self
                .state
                .journal
                .iter()
                .map(|entry| self.journal_page(entry))
                .collect(),
            team_names: self.state.teams.iter().map(|t| t.name.clone()).collect(),
            scores: if self.state.is_game_over() {
                self.final_scores()
            } else {
                Vec::new()
            },
            date: date.to_owned(),
            seed: self.state.seed,
        }
    }
```

A determinism test pins what the record carries for a whole seeded game:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/game_engine_determinism_tests.rs
#[test]
fn the_journal_record_carries_the_journal_the_teams_and_the_final_scores() {
    let (engine, _) = golden_game(2718);

    let record = engine.journal_record("2026-11-28");

    assert_eq!(
        record.entries().cloned().collect::<Vec<_>>(),
        engine.state().journal()
    );
    for page in &record.pages {
        match page.entry.kind {
            JournalEntryKind::Season => {
                let season = page.season.as_ref().unwrap();
                assert_eq!(season.year, page.entry.season_year);
                assert_eq!(
                    page.headline.as_ref(),
                    Some(&crate::editions::for_season(2718, season))
                );
                assert!(page.discovery.is_none());
            }
            JournalEntryKind::Discovery => {
                let card = page.discovery.as_ref().unwrap();
                assert_eq!(card.title, page.entry.title);
                assert!(!page
                    .headline
                    .as_ref()
                    .unwrap()
                    .byline
                    .as_deref()
                    .unwrap()
                    .is_empty());
                assert!(page.season.is_none());
            }
            _ => assert!(
                page.headline.is_none() && page.discovery.is_none() && page.season.is_none()
            ),
        }
    }

    assert_eq!(
        record.team_names,
        engine
            .state()
            .teams()
            .iter()
            .map(|t| t.name().to_owned())
            .collect::<Vec<_>>()
    );
    assert_eq!(record.scores, engine.final_scores());
    assert_eq!(record.seed, 2718);
    assert_eq!(
        record.suggested_file_name(),
        "Goddess Temple Discovery - Field Journal 2026-11-28.pdf"
    );
    assert!(fixtures::engine().journal_record("x").scores.is_empty());
}
```

**Watch for.**
- The date is a parameter because the rules crate has no clock; the frontend passes the
  browser's local date as `yyyy-MM-dd` (`journal::today()`).
- Scores are empty before the game is over, and the backend contract says so too ("send an
  empty list"), so an export in mid-game is valid.
- A discovery's byline is sent without " · with <team>": the PDF adds it (MAINTAINER-README.txt,
  THE RECORD). Decide once which side adds a decoration, and write it in both places.

**See also.** "Convert a rules crate's record into the generated contract types" and
"Declare a document request as a wire contract with required and optional members".

### Declare a document request as a wire contract with required and optional members

**When you want this.** The frontend sends a large nested structure the backend must read
exactly, and the Rust types should be generated, not hand-written.

**The shape.** Plain C# classes with `[WireRequired]` on each class and `[WireOptional]` on the
members that may be null; enums on the wire by name through `JsonStringEnumConverter`. The
generator writes matching Rust models (`Option<T>` only for the optional members). Each class
names the rules-crate type it carries in its documentation.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Contracts/FieldJournalRecord.cs
/// <summary>
/// THE WIRE CONTRACT of the Field Journal: what the frontend sends the backend to have the PDF built. It is the rules
/// crate's <c>JournalRecord</c> (<c>GameEngine::journal_record(date)</c>), field for field where the journal prints the
/// field: the pages in the order they were read, the teams in seat order, the final scores (empty before the game is
/// over), the date printed on the cover and the game's seed. It comes from a browser, so it is checked on arrival
/// (<see cref="FieldJournalValidator"/>) before anything is built from it.
/// </summary>
[WireRequired]
public sealed class FieldJournalRecord
{
    /// <summary>The journal's pages, in order (the rules crate's <c>pages</c>).</summary>
    public List<FieldJournalPage> Pages { get; set; }

    /// <summary>The teams, in seat order (two to four).</summary>
    public List<string> TeamNames { get; set; }

    /// <summary>The final scores, one per team in seat order; empty when the game is not over.</summary>
    public List<FieldJournalScore> Scores { get; set; }

    /// <summary>The date printed on the cover and in the file name, as <c>yyyy-MM-dd</c>.</summary>
    public string Date { get; set; }

    /// <summary>The game's seed, which chose each headline's edition (the headlines arrive chosen).</summary>
    public int Seed { get; set; }
}
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Contracts/FieldJournalPage.cs
/// <summary>
/// One page of the record: a journal entry with what the newspaper prints for it (the rules crate's
/// <c>JournalPage</c>). A Season entry carries its <see cref="Season"/> card and its <see cref="Headline"/>, a
/// Discovery entry its <see cref="Discovery"/> card and its <see cref="Headline"/>; every other entry carries none of
/// the three. A Season or Discovery entry whose card is not known may leave them out: the page is then made from the
/// entry alone.
/// </summary>
[WireRequired]
public sealed class FieldJournalPage
{
    /// <summary>The journal entry.</summary>
    public FieldJournalEntry Entry { get; set; }

    /// <summary>The edition this game prints, its byline filled; Season and Discovery entries only.</summary>
    [WireOptional]
    public FieldJournalHeadline Headline { get; set; }

    /// <summary>The card of a Discovery entry; Discovery entries only.</summary>
    [WireOptional]
    public FieldJournalDiscovery Discovery { get; set; }

    /// <summary>The card of a Season entry; Season entries only.</summary>
    [WireOptional]
    public FieldJournalSeason Season { get; set; }
}
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Contracts/FieldJournalEntry.cs
    /// <summary>The team that turned it up, or null for the whole table.</summary>
    [WireOptional]
    public string TeamName { get; set; }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Contracts/FieldJournalEntryKind.cs
/// <summary>What a Field Journal entry records (the rules crate's <c>JournalEntryKind</c>); on the wire by its name.</summary>
[JsonConverter(typeof(JsonStringEnumConverter))]
public enum FieldJournalEntryKind
{
    /// <summary>A Season card.</summary>
    Season,

    /// <summary>An excavated Discovery.</summary>
    Discovery,
```

The frontend fills the generated models field for field, with `Option` where the contract is
optional (see "Convert a rules crate's record into the generated contract types").

**Watch for.**
- An enum name the contract does not know is not read at all: deserialisation throws a
  `JsonException` (tested), so it never reaches the validator. An integer cast to an undefined
  value in C# is caught by the validator's `Enum.IsDefined` check.
- "Send an empty text for none": required text members are required on the wire even when
  empty, which keeps "absent" and "empty" from meaning two things.
- The contract lives in the plain Journal library; the Api project only references it.

### Convert a rules crate's record into the generated contract types

**When you want this.** The rules crate (no dependencies) produces a record of
the game; the backend's contract types are generated into the frontend from
the C# models. The two must meet without the rules crate depending on the
generated code.

**The shape.** `journal.rs` maps the rules crate's `JournalRecord` field by
field into the generated `FieldJournalRecord`. The generated enums carry
`ALL` and `as_str()`, so a rules enum is matched by its name; an unknown name
falls back to a safe member. The date is the browser's local calendar date.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/journal.rs
//! THE FIELD JOURNAL, EXPORT PDF: the rules crate's `JournalRecord` (every entry read this game, each Season and
//! Discovery with its card and the headline edition this game printed, the teams, the scores, the seed and the date)
//! converted into the backend's wire contract (the GENERATED types), sent with the generated `journal::build`, and
//! the PDF the backend made downloaded from `journal::download_url` (the backend answers it as an attachment, so the
//! page stays where it is). The byline goes WITHOUT " · with <team>": the backend adds it.

use goddesstemplediscovery_rules::engine::GameEngine;
use goddesstemplediscovery_rules::journal::JournalRecord;

use crate::generated::api::journal;
use crate::generated::models::{
    FieldJournalDiscovery, FieldJournalEntry, FieldJournalEntryKind, FieldJournalHeadline, FieldJournalPage, FieldJournalRecord, FieldJournalScore, FieldJournalSeason, FieldJournalSeasonEffect,
    FieldJournalTicket,
};

fn entry_kind(name: &str) -> FieldJournalEntryKind {
    FieldJournalEntryKind::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalEntryKind::Note)
}

fn season_effect(name: &str) -> FieldJournalSeasonEffect {
    FieldJournalSeasonEffect::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalSeasonEffect::None)
}

/// The record in the backend's contract.
pub fn to_wire(record: &JournalRecord) -> FieldJournalRecord {
    FieldJournalRecord {
        pages: record
            .pages
            .iter()
            .map(|p| FieldJournalPage {
                entry: FieldJournalEntry {
                    kind: entry_kind(p.entry.kind.name()),
                    title: p.entry.title.clone(),
                    text: p.entry.text.clone(),
                    art_key: p.entry.art_key.clone(),
                    season_year: p.entry.season_year.clone(),
                    team_name: p.entry.team_name.clone(),
                    sources: p.entry.sources.clone(),
                },
                headline: p.headline.as_ref().map(|h| FieldJournalHeadline { headline: h.headline.clone(), sub_head: h.sub_head.clone(), byline: h.byline.clone() }),
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/journal.rs
/// Today's date as the cover prints it (yyyy-MM-dd, the browser's local calendar).
pub fn today() -> String {
    let d = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}
```

**Watch for.**
- The generated `models.rs` is build output; the C# contract in the backend
  is the source (MAINTAINER-README, THE FIELD JOURNAL).
- Send the byline WITHOUT " · with <team>": the backend's PDF adds it.
- The platform's browser module also has `today()`; this sample formats the
  date itself.

**See also.** "Declare a document request as a wire contract with required and
optional members" for the C# side of these types; "Make a self-sufficient
record for a document the backend builds" for the rules crate's side.

## Validating the request

### Check an untrusted record against explicit limits and report problems by field path

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite/backend/WorkSite.Api/Validation

**When you want this.** The body comes from a browser and will drive real work (a PDF build):
nothing in it is trusted, and the work and memory one request can cost must be bounded.

**The shape.** `FieldJournalLimits` names every limit (each "several times what a real game
produces"). `FieldJournalValidator.Validate` walks the record and returns
`IReadOnlyDictionary<string, string[]>` keyed by the camelCase path of the field
(`pages[3].entry.title`), the form the platform's validation answer uses. A private `Checker`
counts problems, stops at a maximum, and sums the characters of all text.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/FieldJournalLimits.cs
/// <summary>
/// The limits a Field Journal record is held to on arrival (<see cref="FieldJournalValidator"/>). It comes from a
/// browser, so nothing in it is trusted: each limit is several times what a real game produces (a full game of four
/// teams at three turns a season writes a few hundred pages, its longest text under two thousand characters), and
/// together they bound the work and the memory one PDF can cost.
/// </summary>
public static class FieldJournalLimits
{
    /// <summary>The largest request body the backend reads for a record, in bytes.</summary>
    public const int MaximumRequestBytes = 4 * 1024 * 1024;

    /// <summary>The most pages a record may have.</summary>
    public const int MaximumPages = 1000;
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/FieldJournalValidator.cs
/// <summary>
/// Checks a Field Journal record that arrived from a browser before anything is built from it: every list and every
/// required text present, the counts and lengths within <see cref="FieldJournalLimits"/>, no control character (but
/// the line break) and no broken surrogate pair in any text, art keys and ids of the key form, each card on the kind
/// of page it belongs to, enum values the contract names, numbers within range, the date a real
/// <c>yyyy-MM-dd</c> date and the scores one per team. The problems come back by field, as the camelCase path of the
/// field in the record (<c>pages[3].entry.title</c>), the form the platform's validation answer uses.
/// </summary>
public static class FieldJournalValidator
{
    /// <summary>The most problems reported for one record; checking stops there.</summary>
    public const int MaximumProblems = 50;

    /// <summary>Checks a record.</summary>
    /// <param name="record">The record (may be null).</param>
    /// <returns>The problems by field; empty when the record may be built.</returns>
    public static IReadOnlyDictionary<string, string[]> Validate(FieldJournalRecord record)
    {
        var check = new Checker();
        if (record == null)
        {
            check.Add("body", "The Field Journal record is missing.");
            return check.Problems;
        }

        if (record.Pages == null)
        {
            check.Add("pages", "The pages are missing.");
        }
        else if (record.Pages.Count > FieldJournalLimits.MaximumPages)
        {
            check.Add("pages", $"A Field Journal has at most {FieldJournalLimits.MaximumPages} pages.");
        }
        else
        {
            for (var i = 0; i < record.Pages.Count && !check.Full; i++)
            {
                Page(check, record.Pages[i], $"pages[{i}]");
            }
        }

        if (record.TeamNames == null)
        {
            check.Add("teamNames", "The team names are missing.");
        }
        else if (record.TeamNames.Count < FieldJournalLimits.MinimumTeams || record.TeamNames.Count > FieldJournalLimits.MaximumTeams)
        {
            check.Add("teamNames", $"A game has {FieldJournalLimits.MinimumTeams} to {FieldJournalLimits.MaximumTeams} teams.");
        }
        else
        {
            for (var i = 0; i < record.TeamNames.Count; i++)
            {
                check.Text($"teamNames[{i}]", record.TeamNames[i], FieldJournalLimits.MaximumTeamName, required: true, nonBlank: true, oneLine: true);
            }
        }

        if (record.Scores == null)
        {
            check.Add("scores", "The scores are missing (send an empty list before the game is over).");
        }
        else if (record.Scores.Count != 0 && record.Scores.Count != (record.TeamNames?.Count ?? -1))
        {
            check.Add("scores", "The scores are one per team, or none before the game is over.");
        }
        else
        {
            for (var i = 0; i < record.Scores.Count; i++)
            {
                Score(check, record.Scores[i], $"scores[{i}]");
            }
        }

        if (!TryParseDate(record.Date, out _))
        {
            check.Add("date", "The date must be a real date written yyyy-MM-dd.");
        }

        if (check.TotalCharacters > FieldJournalLimits.MaximumTotalCharacters)
        {
            check.Add("pages", $"A Field Journal holds at most {FieldJournalLimits.MaximumTotalCharacters} characters of text.");
        }

        return check.Problems;
    }

    /// <summary>Reads a record's date: exactly <c>yyyy-MM-dd</c>, a real day, the year from 1900 to 9999.</summary>
    /// <param name="text">The date text.</param>
    /// <param name="date">The date.</param>
    /// <returns>True when it is one.</returns>
    public static bool TryParseDate(string text, out DateTime date)
    {
        date = default;
        return text != null
            && text.Length == 10
            && DateTime.TryParseExact(text, "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out date)
            && date.Year >= 1900;
    }
```

Each card must sit on the kind of page it belongs to:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/FieldJournalValidator.cs
        var printsHeadline = entry.Kind is FieldJournalEntryKind.Season or FieldJournalEntryKind.Discovery;
        if (page.Headline != null)
        {
            if (!printsHeadline)
            {
                check.Add(at + ".headline", "Only a Season or Discovery page carries a headline.");
            }

            check.Text(at + ".headline.headline", page.Headline.Headline, FieldJournalLimits.MaximumLine, required: true, nonBlank: true, oneLine: true);
            check.Text(at + ".headline.subHead", page.Headline.SubHead, FieldJournalLimits.MaximumShortText, required: true);
            check.Text(at + ".headline.byline", page.Headline.Byline, FieldJournalLimits.MaximumLine, required: false, oneLine: true);
        }

        if (page.Discovery != null)
        {
            if (entry.Kind != FieldJournalEntryKind.Discovery)
            {
                check.Add(at + ".discovery", "Only a Discovery page carries a Discovery card.");
            }

            Discovery(check, page.Discovery, at + ".discovery");
        }

        if (page.Season != null)
        {
            if (entry.Kind != FieldJournalEntryKind.Season)
            {
                check.Add(at + ".season", "Only a Season page carries a Season card.");
            }

            Season(check, page.Season, at + ".season");
        }
```

The checker: keys of a strict form, texts with no control character (the line break allowed
only where the field is not one line), no unpaired surrogate, and a running total:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/FieldJournalValidator.cs
    private sealed class Checker
    {
        private readonly Dictionary<string, string[]> _problems = new(StringComparer.Ordinal);
        private int _count;

        public IReadOnlyDictionary<string, string[]> Problems => _problems;

        public bool Full => _count >= MaximumProblems;

        public long TotalCharacters { get; private set; }

        public void Add(string field, string message)
        {
            if (Full)
            {
                return;
            }

            _problems[field] = _problems.TryGetValue(field, out var earlier) ? [.. earlier, message] : [message];
            _count++;
        }

        public void Number(string field, int value, int minimum, int maximum)
        {
            if (value < minimum || value > maximum)
            {
                Add(field, $"Must be from {minimum} to {maximum}.");
            }
        }

        public void Key(string field, string value)
        {
            if (value == null)
            {
                Add(field, "Is missing (send an empty text for none).");
                return;
            }

            if (value.Length > FieldJournalLimits.MaximumKey)
            {
                Add(field, $"Has at most {FieldJournalLimits.MaximumKey} characters.");
                return;
            }

            foreach (var c in value)
            {
                if (c is not ((>= 'a' and <= 'z') or (>= '0' and <= '9') or '-' or '_'))
                {
                    Add(field, "Holds lower-case letters, digits, '-' and '_' only.");
                    return;
                }
            }

            TotalCharacters += value.Length;
        }

        public void Text(string field, string value, int maximum, bool required, bool nonBlank = false, bool oneLine = false)
        {
            if (value == null)
            {
                if (required)
                {
                    Add(field, "Is missing (send an empty text for none).");
                }

                return;
            }

            TotalCharacters += value.Length;
            if (value.Length > maximum)
            {
                Add(field, $"Has at most {maximum} characters.");
                return;
            }

            if (nonBlank && string.IsNullOrWhiteSpace(value))
            {
                Add(field, "Must not be blank.");
                return;
            }

            for (var i = 0; i < value.Length; i++)
            {
                var c = value[i];
                if (c == '\n' && !oneLine)
                {
                    continue;
                }

                if (char.IsControl(c) || c is '\u2028' or '\u2029' or '\uFFFE' or '\uFFFF')
                {
                    Add(field, oneLine ? "Holds no line break or control character." : "Holds no control character but the line break.");
                    return;
                }

                if (char.IsHighSurrogate(c) && i + 1 < value.Length && char.IsLowSurrogate(value[i + 1]))
                {
                    i++;
                    continue;
                }

                if (char.IsSurrogate(c))
                {
                    Add(field, "Holds a broken character (an unpaired surrogate).");
                    return;
                }
            }
        }
    }
```

**Watch for.**
- The builder validates again and throws `ArgumentException` for an invalid record, so the
  library is safe even if a caller forgets the check.
- An art key is checked for the key form (`a-z`, `0-9`, `-`, `_`), so `../secret` or a full
  file name never reaches the asset lookup.
- The total-character check runs over everything, so many fields each within their own limit
  still cannot add up to an oversized document (tested).
- Problems stop at `MaximumProblems`, so a hostile record cannot make a huge error answer.

**See also.** "Answer the standard validation and not-found bodies from a controller" in
BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md for how the controller answers these
problems; "Test a validator with hostile input and assert the exact field paths" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Cap the size of a request body for one action

**When you want this.** One action accepts a large JSON body (a whole game's record) and every
other action should keep the server's default limit.

**The shape.** `[RequestSizeLimit(FieldJournalLimits.MaximumRequestBytes)]` on the action; the
limit is a named constant beside the other limits of the record.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Controllers/JournalController.cs
    [HttpPost]
    [RequestSizeLimit(FieldJournalLimits.MaximumRequestBytes)]
    [ProducesResponseType(typeof(FieldJournalTicket), StatusCodes.Status200OK)]
    public IActionResult Build([FromBody] FieldJournalRecord record, CancellationToken cancellationToken)
```

**Watch for.**
- A body over the limit is refused by the web server while it is read, before the validator
  runs: `UsePlatformBackend` answers such a refusal below `/api` with 413 `validation_failed`
  ("The request is too large.") in the standard problem body and notes it at debug level only
  (MAINTAINER-README.txt, THE FIELD JOURNAL), so the generated client reports it like any
  other error.

**See also.** "Check an untrusted record against explicit limits and report problems by field
path", where the limit sits beside the record's other limits.

## Building the PDF

### Build a multi-page PDF by hand with CodeBrix.PdfDocuments

**When you want this.** A designed document - a newspaper-like page layout with mastheads,
boxes, columns, art and embedded fonts - not a report generator's table. CodeBrix.PdfDocuments
gives you a `PdfDocument`, pages, and an `XGraphics` per page to draw on in points (origin top
left, y downwards).

**The shape.** `JournalPdfBuilder.Build(record)` validates, registers the fonts, creates the
document and its metadata, draws a cover, one page (or flow of notices) per record page, the
Final Edition, the heritage note and the sources, then saves into a `MemoryStream` and returns
a `JournalPdf` (bytes, page count, every drawn line, the suggested file name). `NewPage` disposes
the previous page's graphics, adds an A4 page in points and paints the paper and frame.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
/// <summary>A built Field Journal.</summary>
/// <param name="Bytes">The PDF.</param>
/// <param name="PageCount">Its pages.</param>
/// <param name="DrawnText">Every line of text drawn on its pages, in order (for tests and for search).</param>
/// <param name="FileName">The file name it is offered for download under (<see cref="JournalPdfBuilder.SuggestedFileName"/>).</param>
public sealed record JournalPdf(byte[] Bytes, int PageCount, IReadOnlyList<string> DrawnText, string FileName);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
public sealed class JournalPdfBuilder
{
    private const double PageWidth = 595.28;
    private const double PageHeight = 841.89;
    private const double Margin = 42;
    private const double ColumnGap = 18;

    private static readonly XColor Ink = XColor.FromArgb(30, 26, 23);
    private static readonly XColor Paper = XColor.FromArgb(244, 239, 227);
    private static readonly XColor GoldDeep = XColor.FromArgb(168, 118, 31);
    private static readonly XColor Red = XColor.FromArgb(184, 50, 42);
    private static readonly XColor Night = XColor.FromArgb(22, 33, 58);

    private PdfDocument _document;
    private XGraphics _gfx;
    private List<string> _drawn;
    private double _y;
    private bool _flowPage;

    private static readonly ConcurrentDictionary<string, XRect> BoundsCache = new(StringComparer.Ordinal);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    /// <summary>The file name a journal is suggested to be saved under.</summary>
    /// <param name="date">The date.</param>
    /// <returns>The name.</returns>
    public static string SuggestedFileName(DateTime date) =>
        "Goddess Temple Discovery - Field Journal " + date.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture) + ".pdf";

    /// <summary>Builds the journal.</summary>
    /// <param name="input">The game's record, as the frontend sent it and <see cref="FieldJournalValidator"/> passed it.</param>
    /// <returns>The PDF.</returns>
    /// <exception cref="ArgumentException">The record does not pass <see cref="FieldJournalValidator"/>.</exception>
    public JournalPdf Build(FieldJournalRecord input)
    {
        ArgumentNullException.ThrowIfNull(input);
        var problems = FieldJournalValidator.Validate(input);
        if (problems.Count > 0)
        {
            throw new ArgumentException("The Field Journal record is not valid: " + string.Join("; ", problems.Select(p => p.Key + ": " + string.Join(" ", p.Value))), nameof(input));
        }

        FieldJournalValidator.TryParseDate(input.Date, out var date);
        JournalFonts.EnsureRegistered();
        _drawn = new List<string>();
        using var document = new PdfDocument();
        _document = document;
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
        document.Info.Author = "Goddess Temple Discovery";
        document.Info.Subject = "The bound run of the Warka Herald's editions of one game";
        document.Info.Creator = "Goddess Temple Discovery · JournalPdfBuilder";

        Cover(input, date);
        foreach (var page in input.Pages)
        {
            switch (page.Entry.Kind)
            {
                case FieldJournalEntryKind.Season:
                    SeasonPage(page);
                    break;
                case FieldJournalEntryKind.Discovery:
                    DiscoveryPage(page);
                    break;
                default:
                    Notice(page.Entry);
                    break;
            }
        }

        if (input.Scores.Count > 0)
        {
            FinalEdition(input.Scores);
        }

        Heritage();
        Sources(input.Pages.Select(p => p.Entry));
        _gfx?.Dispose();
        _gfx = null;

        var pages = document.PageCount;
        using var stream = new MemoryStream();
        document.Save(stream);
        return new JournalPdf(stream.ToArray(), pages, _drawn, SuggestedFileName(date));
    }
```

(Between the two blocks the builder sets `document.Info.Title` to the game's title.)

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void NewPage(bool flow)
    {
        _gfx?.Dispose();
        var page = _document.AddPage();
        page.Width = PageWidth;
        page.Height = PageHeight;
        _gfx = XGraphics.FromPdfPage(page);
        _gfx.DrawRectangle(new XSolidBrush(Paper), 0, 0, PageWidth, PageHeight);
        _gfx.DrawRectangle(new XPen(GoldDeep, 0.6), 18, 18, PageWidth - 36, PageHeight - 36);
        _gfx.DrawRectangle(new XPen(GoldDeep, 0.4), 22, 22, PageWidth - 44, PageHeight - 44);
        _flowPage = flow;
        _y = Margin;
    }
```

A page is composed from small helpers placing art, rules, boxes and text at absolute points;
the discovery page shows the style:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void DiscoveryPage(FieldJournalPage page)
    {
        var entry = page.Entry;
        var card = page.Discovery;
        NewPage(false);
        Masthead("EXTRA! · " + CardText.Dateline(entry.SeasonYear));
        if (card != null && card.IsStarred)
        {
            Art("deco-extra-badge", new XRect(PageWidth - Margin - 56, 88, 56, 56));
        }

        var headline = card == null || page.Headline == null ? new FieldJournalHeadline { Headline = entry.Title.ToUpperInvariant() + " FOUND AT WARKA", SubHead = string.Empty } : page.Headline;
        _y = Headline(headline.Headline, headline.SubHead, _y);
        Slug(entry.Title);
        Byline(headline.Byline + (string.IsNullOrWhiteSpace(entry.TeamName) ? string.Empty : " · with " + entry.TeamName));

        var photo = new XRect(Margin, _y, 260, 230);
        Photograph(entry.ArtKey, photo, card == null ? entry.Title : CardText.ShortTitle(card.Title) + ". " + card.Level + "; " + card.ApproximateDate + ".");
        var side = new XRect(Margin + 278, _y, PageWidth - (2 * Margin) - 278, 230);
        Box(new XRect(side.X, side.Y, side.Width, 84), "WHERE IT IS NOW");
        Paragraph(card?.WhereNow ?? string.Empty, Font(9, XFontStyle.Regular), side.X + 8, side.Y + 26, side.Width - 16, side.Y + 82);
        var record = new XRect(side.X, side.Y + 94, side.Width, 136);
        Box(record, "THE RECORD");
        var ry = record.Y + 26;
        if (card != null)
        {
            ry = Paragraph("Excavated by: " + card.ExcavatedBy, Font(8.5, XFontStyle.Regular), record.X + 8, ry, record.Width - 16, record.Bottom - 4);
            ry = Paragraph("Season: " + card.SeasonFound, Font(8.5, XFontStyle.Regular), record.X + 8, ry, record.Width - 16, record.Bottom - 4);
            ry = Paragraph(string.Format(CultureInfo.InvariantCulture, "Dig Number {0} · {1} points{2}", card.DigNumber, card.Points, card.IsStarred ? " · one of Her stars" : string.Empty),
                Font(8.5, XFontStyle.Bold), record.X + 8, ry, record.Width - 16, record.Bottom - 4);
            if (!string.IsNullOrWhiteSpace(card.Cuneiform))
            {
                //Without the cuneiform font the signs are left out; their reading is still printed
                ry = JournalFonts.HasCuneiform ? Cuneiform(card.Cuneiform, record.X + 8, ry + 2, 14) : ry + 2;
                Paragraph(card.CuneiformReading, Font(7.5, XFontStyle.Italic), record.X + 8, ry, record.Width - 16, record.Bottom - 4);
            }
        }

        _y = photo.Bottom + 22;
        Columns(card == null ? new[] { entry.Text } : new[] { card.CardText, card.LongText }, entry.Sources);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void Photograph(string artKey, XRect box, string caption)
    {
        _gfx.DrawRectangle(new XPen(Ink, 2.2), new XSolidBrush(XColor.FromArgb(239, 227, 200)), box.X, box.Y, box.Width, box.Height - 30);
        _gfx.DrawRectangle(new XPen(Ink, 0.5), box.X + 5, box.Y + 5, box.Width - 10, box.Height - 40);
        Art(artKey, new XRect(box.X + 8, box.Y + 8, box.Width - 16, box.Height - 46));
        Paragraph(caption, Font(8, XFontStyle.Italic), box.X, box.Bottom - 26, box.Width, box.Bottom, centred: true);
    }

    private void Box(XRect box, string heading)
    {
        _gfx.DrawRectangle(new XPen(Ink, 1.2), box.X, box.Y, box.Width, box.Height);
        _gfx.DrawRectangle(new XSolidBrush(Night), box.X, box.Y, box.Width, 18);
        Text(heading, Font(8, XFontStyle.Bold), XColor.FromArgb(237, 230, 214), box.X + (box.Width / 2), box.Y + 9, XStringFormats.Center);
    }
```

**Watch for.**
- One `XGraphics` per page: the builder disposes the old one before adding a page and again at
  the end; the PdfDocuments AGENT-README says disposing finishes the page's content stream.
- `document.Save(stream)` leaves the stream open; `PageCount` is read before saving.
- The builder keeps per-build state in fields (`_document`, `_gfx`, `_y`), so its remark says
  "One builder builds one journal at a time; it is not safe to use from several threads at
  once" - the shelf makes a new builder per build.
- Dates and numbers are formatted with `CultureInfo.InvariantCulture`, so the server's culture
  never changes the document.

### Register embedded fonts with the PDF library so no system font is ever used

**When you want this.** A server or container has few or no fonts installed, and the
CodeBrix.PdfDocuments AGENT-README warns that an unavailable family is silently substituted. The
document must look the same everywhere and embed exactly the faces you ship.

**The shape.** For each family alias, an `EmbeddedFontResolver` over `EmbeddedResourceFontFace`
entries named `<family>-Regular`, `-Bold`, `-Italic`, `-BoldItalic`, registered with
`MetaFontResolver.Instance` once per FACE name. Registration runs once per process behind a
lock; the document then asks only for the aliases (`new XFont(JournalFonts.Serif, size,
style)`). A face the family lacks (Bold Italic) maps to the nearest one.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/JournalFonts.cs
/// <summary>
/// Registers the Assets library's embedded faces with the CodeBrix.PdfDocuments font system: Merriweather under one
/// family alias (its Bold-Italic face maps to Bold, which the set does
/// not carry) and, when it is embedded (<see cref="FontAssets.HasCuneiformFont"/>), Noto Sans Cuneiform under another.
/// Whatever a page uses is embedded in the PDF as a subset. No system font is ever used: the journal names only these
/// two aliases, and it names the cuneiform one only when that font is there.
/// </summary>
public static class JournalFonts
{
    /// <summary>The Merriweather family alias.</summary>
    public const string Serif = "GoddessTempleSerif";

    /// <summary>The Noto Sans Cuneiform family alias.</summary>
    public const string Cuneiform = "GoddessTempleCuneiform";

    private static readonly Lock Gate = new Lock();
    private static bool _registered;
    private static bool _cuneiform;

    /// <summary>
    /// True when the cuneiform face is registered (<see cref="FontAssets.HasCuneiformFont"/>, once
    /// <see cref="EnsureRegistered"/> has run): only then does the journal set cuneiform signs.
    /// </summary>
    public static bool HasCuneiform
    {
        get
        {
            EnsureRegistered();
            return _cuneiform;
        }
    }

    /// <summary>Registers the resolvers once per process. Safe to call from anywhere.</summary>
    public static void EnsureRegistered()
    {
        if (_registered)
        {
            return;
        }

        lock (Gate)
        {
            if (_registered)
            {
                return;
            }

            var assembly = AssetFiles.Assembly;
            Register(Serif, new Dictionary<string, string>
            {
                ["-Regular"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherRegular),
                ["-Bold"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherBold),
                ["-Italic"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherItalic),
                ["-BoldItalic"] = AssetFiles.ResourceNameOf(FontAssets.MerriweatherBold),
            }, assembly);

            if (FontAssets.HasCuneiformFont)
            {
                var face = AssetFiles.ResourceNameOf(FontAssets.NotoSansCuneiform);
                Register(Cuneiform, new Dictionary<string, string>
                {
                    ["-Regular"] = face,
                    ["-Bold"] = face,
                    ["-Italic"] = face,
                    ["-BoldItalic"] = face,
                }, assembly);
                _cuneiform = true;
            }

            _registered = true;
        }
    }

    private static void Register(string family, IReadOnlyDictionary<string, string> faces, System.Reflection.Assembly assembly)
    {
        var resources = new List<EmbeddedResourceFontFace>();
        foreach (var (suffix, resource) in faces)
        {
            resources.Add(new EmbeddedResourceFontFace(FaceName: family + suffix, EmbeddedResourceName: resource));
        }

        var resolver = new EmbeddedFontResolver(fontFamilyName: family, fontFaceResources: resources, fontEmbeddedResourceAssembly: assembly);
        foreach (var suffix in faces.Keys)
        {
            MetaFontResolver.Instance.RegisterFontResolver(family + suffix, resolver);
        }
    }
}
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private static XFont Font(double size, XFontStyle style) => new XFont(JournalFonts.Serif, size, style);
```

**Watch for.**
- The aliases ("GoddessTempleSerif", "GoddessTempleCuneiform") are names no installed family
  has; the document never names a real family, so no system font is looked up for it.
- The resource names come from `AssetFiles.ResourceNameOf`, the same index the file source
  uses: one place knows where the font bytes are.
- TrueType faces are embedded as subsets of the glyphs used (PdfDocuments AGENT-README, FONT
  EMBEDDING); a test asserts the cuneiform face appears with a subset tag and that the whole PDF
  is smaller than the font file.

### Wrap text by measuring words and flow it onto new pages

**When you want this.** Text of unknown length in a fixed-width column, with your own page
breaks - the PdfDocuments AGENT-README notes that its `XTextFormatter` has no automatic page
breaking.

**The shape.** `Lines` splits on whitespace and adds a word while `MeasureString` stays within
the width. `Paragraph` draws the lines from a top-left position with a line height of 1.32 times
the font size, stops at a bottom edge or (with `continueOnNewPage`) starts a new page, and
returns the next free y.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private double Paragraph(string text, XFont font, double x, double y, double width, double bottom = double.MaxValue,
        bool centred = false, bool continueOnNewPage = false, double lineHeight = 0)
    {
        if (string.IsNullOrWhiteSpace(text))
        {
            return y;
        }

        var height = lineHeight > 0 ? lineHeight : font.Size * 1.32;
        foreach (var line in Lines(text, font, width))
        {
            if (y + height > bottom)
            {
                if (!continueOnNewPage)
                {
                    break;
                }

                NewPage(_flowPage);
                y = Margin;
            }

            if (centred)
            {
                Text(line, font, Ink, x + (width / 2), y, XStringFormats.TopCenter);
            }
            else
            {
                Text(line, font, Ink, x, y, XStringFormats.TopLeft);
            }

            y += height;
        }

        return y;
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private IReadOnlyList<string> Lines(string text, XFont font, double width)
    {
        var lines = new List<string>();
        var line = string.Empty;
        foreach (var word in (text ?? string.Empty).Split((char[])null, StringSplitOptions.RemoveEmptyEntries))
        {
            var candidate = line.Length == 0 ? word : line + " " + word;
            if (line.Length > 0 && Measure(candidate, font) > width)
            {
                lines.Add(line);
                line = word;
            }
            else
            {
                line = candidate;
            }
        }

        if (line.Length > 0)
        {
            lines.Add(line);
        }

        return lines;
    }

    private double Measure(string text, XFont font) => _gfx.MeasureString(text, font).Width;
```

A headline is set at the largest size that fits in two lines:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private double Headline(string headline, string subHead, double y)
    {
        var size = 24.0;
        IReadOnlyList<string> lines;
        do
        {
            lines = Lines(headline, Font(size, XFontStyle.Bold), PageWidth - (2 * Margin));
            size -= 1;
        }
        while (lines.Count > 2 && size > 14);

        var font = Font(size + 1, XFontStyle.Bold);
        foreach (var line in lines)
        {
            Text(line, font, Ink, PageWidth / 2, y, XStringFormats.TopCenter);
            y += (size + 1) * 1.18;
        }

        if (!string.IsNullOrWhiteSpace(subHead))
        {
            y = Paragraph(subHead, Font(11.5, XFontStyle.Italic), Margin + 30, y + 4, PageWidth - (2 * Margin) - 60, centred: true);
        }

        Rule(y + 4, 0.6);
        return y + 14;
    }
```

**Watch for.**
- A single word wider than the column is placed alone on its line rather than split (the test
  "hostile but valid text still builds" uses a 9000-letter word).
- Every position is the top of the line (`XStringFormats.TopLeft` / `TopCenter`), which keeps
  the y arithmetic simple; the point overloads without a format position the BASELINE instead.

### Set a story in two balanced columns that continue on the next page

**When you want this.** Newspaper-style body text: two columns that end level when the story
fits on the page, and fill the first column to the foot of the page and continue otherwise.

**The shape.** Lay all paragraphs out into lines first (a blank line between paragraphs, a
marker character for the small italic sources line), sum their heights, and set the column
bottom to half of it when it fits; then place line by line, switching column or page when the
next line would pass the bottom, and draw the rule between the columns at the end.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void Columns(IEnumerable<string> texts, string sources)
    {
        var width = (PageWidth - (2 * Margin) - ColumnGap) / 2;
        var font = Font(9.5, XFontStyle.Regular);
        var lines = new List<string>();
        foreach (var text in texts.Where(t => !string.IsNullOrWhiteSpace(t)))
        {
            foreach (var paragraph in text.Split("\n\n", StringSplitOptions.RemoveEmptyEntries))
            {
                lines.AddRange(Lines(paragraph, font, width));
                lines.Add(string.Empty);
            }
        }

        if (!string.IsNullOrWhiteSpace(sources))
        {
            lines.Add("\u0001Sources: " + sources);
        }

        const double lineHeight = 12.6;
        var column = 0;
        var top = _y;
        var y = top;

        //Balance the two columns when the story fits on this page; otherwise fill the first to the foot of the page
        var total = lines.Sum(l => l.Length == 0 ? lineHeight / 2 : l.StartsWith('\u0001') ? lineHeight * 2 : lineHeight);
        var bottom = PageHeight - Margin;
        if (total <= 2 * (bottom - top))
        {
            bottom = Math.Min(bottom, top + (total / 2) + (2 * lineHeight));
        }
        foreach (var raw in lines)
        {
            var italic = raw.StartsWith('\u0001');
            var parts = italic ? Lines(raw.Substring(1), Font(7.5, XFontStyle.Italic), width) : new[] { raw };
            foreach (var line in parts)
            {
                if (y + lineHeight > bottom)
                {
                    if (column == 0)
                    {
                        column = 1;
                    }
                    else
                    {
                        NewPage(false);
                        Text("(continued)", Font(8, XFontStyle.Italic), GoldDeep, PageWidth / 2, Margin, XStringFormats.TopCenter);
                        top = Margin + 18;
                        bottom = PageHeight - Margin;
                        column = 0;
                    }

                    y = top;
                }

                var x = Margin + (column * (width + ColumnGap));
                if (line.Length > 0)
                {
                    Text(line, italic ? Font(7.5, XFontStyle.Italic) : font, Ink, x, y, XStringFormats.TopLeft);
                }

                y += line.Length == 0 ? lineHeight / 2 : lineHeight;
            }
        }

        _gfx.DrawLine(new XPen(GoldDeep, 0.5), PageWidth / 2, top, PageWidth / 2, Math.Max(top + 20, column == 1 ? bottom : y));
        _y = column == 1 ? bottom : y;
    }
```

### Set a line in a font that may refuse it, and leave it out if it does

**When you want this.** One line uses a special-purpose face (cuneiform signs, outside the Basic
Multilingual Plane) and a failure to set it should cost that line, not the document.

**The shape.** Create the `XFont` for the special alias and draw inside a `try`; on any
exception the line is skipped, the reading printed next to it still appears, and the y position
advances either way.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private double Cuneiform(string signs, double x, double y, double size)
    {
        //The Noto face draws the signs as text. Should the PDF font system refuse a sign, the line is left out (its
        //  reading is still printed): the backend has no graphics library to draw the signs as outlines
        try
        {
            var font = new XFont(JournalFonts.Cuneiform, size, XFontStyle.Regular);
            _gfx.DrawString(signs, font, new XSolidBrush(GoldDeep), x, y, XStringFormats.TopLeft);
            _drawn.Add(signs);
        }
        catch (Exception)
        {
            //left out
        }

        return y + (size * 1.5);
    }
```

**Watch for.**
- The caller checks the switch first (`JournalFonts.HasCuneiform`) so the special alias is never
  asked for when the face is not registered - otherwise the library would substitute a system
  font silently instead of failing.
- The backend has no raster graphics library to draw refused signs as outlines, so leaving
  the line out is the whole fallback; the printed reading keeps the meaning on the page.

## SVG art on the page

### Draw SVG art onto a PDF page as vector shapes

**When you want this.** The application's art is SVG (served to the frontend too) and the PDF
should carry it as crisp vectors, with no raster graphics library on the server.

**The shape.** `SvgPicture.Parse` reads the SVG safely (DTD processing prohibited, no resolver,
comments dropped) and finds the view box. `SvgToPdf.Draw` fits the view box (or a given part of
it) into a rectangle keeping the aspect ratio, clips to it, translates and scales the graphics,
and walks the elements: `path` (through `SvgPathToPdf`), `rect`, `circle`, `ellipse`,
`polygon`, `polyline`, `line` and `g` with transforms, inheriting fill, stroke, stroke width and
opacity. A `url(#id)` fill or stroke paints as the first stop's colour of the first gradient
with that id, looked up in one gradient table that `Draw` and `ContentBounds` both build with
the same helper; anything else is skipped.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgPicture.cs
    /// <summary>Parses SVG text (comments are dropped; a document type declaration is refused).</summary>
    /// <param name="svg">The SVG text.</param>
    /// <returns>The picture.</returns>
    /// <exception cref="FormatException">When the text is not an SVG document with a usable size.</exception>
    /// <exception cref="XmlException">When the text is not well-formed XML.</exception>
    public static SvgPicture Parse(string svg)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(svg);
        var settings = new XmlReaderSettings { DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null };
        using var text = new System.IO.StringReader(svg);
        using var reader = XmlReader.Create(text, settings);
        var document = XDocument.Load(reader, LoadOptions.None);
        var root = document.Root;
        if (root == null || root.Name.LocalName != "svg")
        {
            throw new FormatException("Not an SVG document.");
        }

        foreach (var comment in document.DescendantNodes().OfType<XComment>().ToArray())
        {
            comment.Remove();
        }

```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgToPdf.cs
/// <summary>
/// Draws an SVG picture onto a PDF page as vector shapes: <c>&lt;path&gt;</c> (through <see cref="SvgPathToPdf"/>),
/// <c>&lt;rect&gt;</c>, <c>&lt;circle&gt;</c>, <c>&lt;ellipse&gt;</c>, <c>&lt;polygon&gt;</c>, <c>&lt;polyline&gt;</c>,
/// <c>&lt;line&gt;</c> and <c>&lt;g transform&gt;</c> (translate, scale, rotate, matrix), with fill, stroke,
/// stroke-width and opacity inherited down the groups. A gradient paints as its first stop's colour; clip paths and
/// anything else are skipped. <see cref="ContentBounds"/> gives the part of a picture that is drawn, worked out from the
/// same shapes (no raster of the picture is made).
/// </summary>
public static class SvgToPdf
{
    /// <summary>The element kinds drawn.</summary>
    public static readonly IReadOnlyList<string> Supported = new[] { "path", "rect", "circle", "ellipse", "polygon", "polyline", "line", "g" };

    private sealed record Style(string Fill, string Stroke, double StrokeWidth, double Opacity, double FillOpacity, double StrokeOpacity, string FillRule);

    /// <summary>Draws SVG text fitted (aspect kept, centred) into a rectangle.</summary>
    /// <param name="gfx">The page graphics.</param>
    /// <param name="svg">The SVG text.</param>
    /// <param name="box">The rectangle.</param>
    /// <returns>The number of shapes drawn.</returns>
    public static int Draw(XGraphics gfx, string svg, XRect box) => Draw(gfx, svg, box, null);

    /// <summary>Draws the part <paramref name="source"/> of SVG text fitted (aspect kept, centred) into a rectangle.</summary>
    /// <param name="gfx">The page graphics.</param>
    /// <param name="svg">The SVG text.</param>
    /// <param name="box">The rectangle.</param>
    /// <param name="source">The part of the picture to show, in its own units; null for its whole view box.</param>
    /// <returns>The number of shapes drawn.</returns>
    public static int Draw(XGraphics gfx, string svg, XRect box, XRect? source)
    {
        ArgumentNullException.ThrowIfNull(gfx);
        var picture = SvgPicture.Parse(svg);
        var view = source ?? new XRect(picture.MinX, picture.MinY, picture.Width, picture.Height);
        var scale = Math.Min(box.Width / view.Width, box.Height / view.Height);
        var dx = box.X + ((box.Width - (view.Width * scale)) / 2) - (view.X * scale);
        var dy = box.Y + ((box.Height - (view.Height * scale)) / 2) - (view.Y * scale);
        var gradients = Gradients(picture);

        var state = gfx.Save();
        try
        {
            gfx.IntersectClip(new XRect(box.X + ((box.Width - (view.Width * scale)) / 2), box.Y + ((box.Height - (view.Height * scale)) / 2),
                view.Width * scale, view.Height * scale));
            gfx.TranslateTransform(dx, dy);
            gfx.ScaleTransform(scale, scale);
            var root = Inherit(new Style("#000000", "none", 1, 1, 1, 1, "nonzero"), picture.Root);
            return Children(gfx, picture.Root, root, gradients);
        }
        finally
        {
            gfx.Restore(state);
        }
    }
```

An element with its own transform saves and restores the graphics state around itself, and an
SVG transform list composes left to right:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgToPdf.cs
    private static int Element(XGraphics gfx, XElement element, Style inherited, IReadOnlyDictionary<string, string> gradients)
    {
        var name = element.Name.LocalName;
        if (!Supported.Contains(name))
        {
            return 0;
        }

        var style = Inherit(inherited, element);
        var transform = (string)element.Attribute("transform");
        var saved = transform == null ? null : gfx.Save();
        try
        {
            if (transform != null)
            {
                gfx.MultiplyTransform(ParseTransform(transform));
            }

            if (name == "g")
            {
                return Children(gfx, element, style, gradients);
            }

            var path = Shape(element);
            if (path == null)
            {
                return 0;
            }

            var brush = Brush(style, gradients);
            var pen = Pen(style, gradients);
            if (name == "line")
            {
                brush = null;
            }

            path.FillMode = style.FillRule == "evenodd" ? XFillMode.Alternate : XFillMode.Winding;
            if (brush == null && pen == null)
            {
                return 0;
            }

            if (brush != null && pen != null)
            {
                gfx.DrawPath(pen, brush, path);
            }
            else if (brush != null)
            {
                gfx.DrawPath(brush, path);
            }
            else
            {
                gfx.DrawPath(pen, path);
            }

            return 1;
        }
        finally
        {
            if (saved != null)
            {
                gfx.Restore(saved);
            }
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgToPdf.cs
            //SVG applies the list left to right to the coordinate system: the leftmost transform is outermost
            matrix.Prepend(step);
            i = close + 1;
```

The gradient table is built once per picture by one helper, so drawing and measuring agree on
which colour a `url(#id)` reference means even when a picture declares the same id twice:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgToPdf.cs
    //The gradient table Draw and ContentBounds share: the first gradient of an id paints, a later one of the same id is ignored
    private static Dictionary<string, string> Gradients(SvgPicture picture) =>
        picture.Root.Descendants()
            .Where(e => e.Name.LocalName is "linearGradient" or "radialGradient" && e.Attribute("id") != null)
            .GroupBy(e => (string)e.Attribute("id"), StringComparer.Ordinal)
            .ToDictionary(g => g.Key, g => FirstStop(g.First()), StringComparer.Ordinal);
```

**Watch for.**
- DTD processing is prohibited and no XML resolver is set; a test asserts a document type
  declaration is refused with an `XmlException`.
- `gfx.Save()` / `gfx.Restore(state)` around every transformed element, and around the whole
  picture with its clip: the PdfDocuments AGENT-README says the clip can only shrink and a saved
  state is the way back.
- `fill-rule="evenodd"` maps to `XFillMode.Alternate`, the default to `XFillMode.Winding`.
- Named colours other than white and black, CSS classes, text and clip paths are not drawn; art
  meant for this path must stay within the supported subset (a test parses, measures and draws
  every picture of the game).
- A test, `two_gradients_of_one_id_paint_as_the_first_in_Draw_and_in_ContentBounds`, pins the
  shared gradient table: both entry points must read a duplicated id the same way.

**See also.** "Test SVG-to-PDF drawing with a fixture of every element, transform arithmetic
and real art".

### Crop a picture to the part that is drawn, worked out from its shapes

**When you want this.** Decorative pieces sit inside a square view box with empty margins, and
placing them into a wide box should use the drawn part, not the empty square - without
rasterising the picture to find its pixels.

**The shape.** `SvgToPdf.ContentBounds` walks the same elements with the same inherited style,
transforms and gradient table as `Draw`, adds each painted shape's box (strokes widened by half
their width, paths by their control points, alpha above 8 of 255 only), and cuts the result to
the view box. The builder
caches the bounds per art key for the life of the process and passes them to `Draw` as the
source rectangle.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgToPdf.cs
    /// <summary>
    /// The part of SVG text that is drawn, in its own units: the box around every shape <see cref="Draw(XGraphics, string, XRect, XRect?)"/>
    /// paints (with an alpha above 8 of 255, strokes widened by half their width, curves by their control points), cut
    /// to the view box; the whole view box when nothing is drawn there. Deco pieces sit in a square box, so the journal
    /// crops to this.
    /// </summary>
    /// <param name="svg">The SVG text.</param>
    /// <returns>The bounds.</returns>
    public static XRect ContentBounds(string svg)
    {
        var picture = SvgPicture.Parse(svg);
        var view = new XRect(picture.MinX, picture.MinY, picture.Width, picture.Height);
        var gradients = Gradients(picture);
        var root = Inherit(new Style("#000000", "none", 1, 1, 1, 1, "nonzero"), picture.Root);
        var box = new Box();
        ChildBounds(picture.Root, root, XMatrix.Identity, gradients, box);
        if (!box.Any)
        {
            return view;
        }

        var left = Math.Max(view.X, box.MinX);
        var top = Math.Max(view.Y, box.MinY);
        var right = Math.Min(view.Right, box.MaxX);
        var bottom = Math.Min(view.Bottom, box.MaxY);
        return right <= left || bottom <= top ? view : new XRect(left, top, right - left, bottom - top);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private static readonly ConcurrentDictionary<string, XRect> BoundsCache = new(StringComparer.Ordinal);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void Art(string artKey, XRect box)
    {
        if (!ArtCatalog.Contains(artKey))
        {
            return;
        }

        var svg = ArtCatalog.ReadSvg(artKey);
        var source = BoundsCache.GetOrAdd(artKey, _ => SvgToPdf.ContentBounds(svg));
        SvgToPdf.Draw(_gfx, svg, box, source);
    }
```

**Watch for.**
- Control-point bounds of a curve contain the curve, so the box can be a little larger than the
  ink, never smaller.
- The cache is a static `ConcurrentDictionary`, safe across builds on several threads even
  though a builder itself is single-threaded.

**See also.** "Crop an SVG picture to its drawn part and show it in a pane as a blob address"
in BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md, which serves the cropped picture to
a pane in the page.

### Parse SVG path data once and send it to several sinks

**When you want this.** The same path grammar is needed to draw (into an `XGraphicsPath`), to
measure (bounds) and to validate (count segments) - one parser, several consumers.

**The shape.** A private `ISink` interface (`MoveTo`, `LineTo`, `CurveTo`, `Close`); the parser
turns every command (absolute and relative, quadratics raised to cubics, arcs converted to at
most four cubics) into sink calls; `Builder`, `BoundsSink` and `SegmentCounter` implement it.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgPathToPdf.cs
public static class SvgPathToPdf
{
    /// <summary>The design box the emblem path data is authored in.</summary>
    public const double DefaultDesignBox = 100.0;

    /// <summary>
    /// Builds a path from <paramref name="pathData"/>, scaling the square design box
    /// <c>0..designBox</c> so that it fits centred inside <paramref name="destination"/>.
    /// </summary>
    public static XGraphicsPath Build(string pathData, XRect destination, double designBox = DefaultDesignBox)
    {
        var scale = Math.Min(destination.Width / designBox, destination.Height / designBox);
        var offsetX = destination.X + (destination.Width - designBox * scale) / 2.0;
        var offsetY = destination.Y + (destination.Height - designBox * scale) / 2.0;
        return Build(pathData, scale, scale, offsetX, offsetY);
    }

    /// <summary>Builds a path, mapping source point <c>(x, y)</c> to <c>(x * sx + dx, y * sy + dy)</c>.</summary>
    public static XGraphicsPath Build(string pathData, double sx, double sy, double dx, double dy)
    {
        var path = new XGraphicsPath { FillMode = XFillMode.Winding };
        var builder = new Builder(path, sx, sy, dx, dy);
        Parse(pathData, builder);
        return path;
    }

    /// <summary>
    /// Parses <paramref name="pathData"/> and reports the number of drawing segments produced.
    /// Throws <see cref="FormatException"/> on malformed input; used by the self-test.
    /// </summary>
    public static int CountSegments(string pathData)
    {
        var counter = new SegmentCounter();
        Parse(pathData, counter);
        return counter.Segments;
    }

    /// <summary>
    /// The smallest rectangle holding every point and control point of <paramref name="pathData"/> (which holds the
    /// path itself), in its own coordinates; null when the path draws nothing. Throws <see cref="FormatException"/> on
    /// malformed input.
    /// </summary>
    public static XRect? ControlPointBounds(string pathData)
    {
        var bounds = new BoundsSink();
        Parse(pathData, bounds);
        return bounds.Rect;
    }

    /// <summary>Receives the flattened path, in source coordinates.</summary>
    private interface ISink
    {
        void MoveTo(double x, double y);
        void LineTo(double x, double y);
        void CurveTo(double c1X, double c1Y, double c2X, double c2Y, double x, double y);
        void Close();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/Pdf/SvgPathToPdf.cs
    private sealed class BoundsSink : ISink
    {
        private double _minX = double.MaxValue, _minY = double.MaxValue, _maxX = double.MinValue, _maxY = double.MinValue;
        private bool _drawn;

        public XRect? Rect => _drawn ? new XRect(_minX, _minY, _maxX - _minX, _maxY - _minY) : null;

        public void MoveTo(double x, double y) => Add(x, y);

        public void LineTo(double x, double y)
        {
            Add(x, y);
            _drawn = true;
        }

        public void CurveTo(double c1X, double c1Y, double c2X, double c2Y, double x, double y)
        {
            Add(c1X, c1Y);
            Add(c2X, c2Y);
            Add(x, y);
            _drawn = true;
        }

        public void Close()
        {
        }

        private void Add(double x, double y)
        {
            if (double.IsNaN(x) || double.IsNaN(y) || double.IsInfinity(x) || double.IsInfinity(y))
            {
                throw new FormatException("Path produced a non-finite coordinate.");
            }

            _minX = Math.Min(_minX, x);
            _minY = Math.Min(_minY, y);
            _maxX = Math.Max(_maxX, x);
            _maxY = Math.Max(_maxY, y);
        }
    }
```

**Watch for.**
- Non-finite coordinates throw `FormatException` in the measuring sinks, so a malformed path is
  an error rather than an infinite box.
- After a close-path the builder re-issues a move before the next segment, because the current
  point returns to the sub-path's start.

## Testing the documents

### Record every drawn line so tests can read the document back

**When you want this.** You want to assert what a generated PDF says - the heritage note
verbatim, every team, a byline - without a PDF text extractor.

**The shape.** Every text the builder draws goes through one `Text` helper that also appends the
string to a list; the result record carries it as `DrawnText` ("for tests and for search").

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Journal/JournalPdfBuilder.cs
    private void Text(string text, XFont font, XColor colour, double x, double y, XStringFormat format)
    {
        if (string.IsNullOrEmpty(text))
        {
            return;
        }

        _gfx.DrawString(text, font, new XSolidBrush(colour), x, y, format);
        _drawn.Add(text);
    }
```

**Watch for.**
- The list holds drawn LINES, after wrapping. Tests that look for a paragraph normalise
  whitespace on both sides (`Words(...)`) and search the joined text.
- The cuneiform helper adds its line only when it was actually drawn, so the list reflects the
  document, not the intent.

**See also.** "Test a generated PDF: header, page count, drawn text, embedded fonts"; "Set a
line in a font that may refuse it, and leave it out if it does".

### Test a generated PDF: header, page count, drawn text, embedded fonts

**When you want this.** The document is the product; tests should prove it is a real PDF, has
the pages the record implies, says what it must, and embeds the fonts it should - without
comparing images.

**The shape.** Build each fixture's PDF once in a static `Lazy` shared by the tests. Check the
`%PDF-` header and `%%EOF` trailer; reopen the bytes with `PdfReader.Open(..., Import)` and
compare the page count; search the builder's `DrawnText`; search the raw bytes (Latin-1) for the
font name and a subset tag; compare the PDF's size with the font file's.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
public class JournalPdfBuilderTests
{
    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Full = new(() => Build(Records.FullGame()));

    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Short = new(() => Build(Records.ThreeSeasons()));

    private static (FieldJournalRecord, JournalPdf) Build(FieldJournalRecord record) => (record, new JournalPdfBuilder().Build(record));

    private static string Words(string text) => string.Join(" ", text.Split((char[])null, StringSplitOptions.RemoveEmptyEntries));

    [Fact]
    public void a_short_game_builds_a_pdf()
    {
        //Arrange
        var bytes = Short.Value.Pdf.Bytes;

        //Assert
        Encoding.ASCII.GetString(bytes, 0, 5).Should().Be("%PDF-");
        Encoding.ASCII.GetString(bytes, bytes.Length - 32, 32).TrimEnd('\r', '\n', ' ').Should().EndWith("%%EOF");
    }

    [Fact]
    public void the_pdf_has_the_expected_pages()
    {
        foreach (var (record, pdf) in new[] { Short.Value, Full.Value })
        {
            //Arrange
            var seasons = record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season);
            var discoveries = record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Discovery);
            var finalEdition = record.Scores.Count > 0 ? 1 : 0;

            //Act
            using var document = PdfReader.Open(new MemoryStream(pdf.Bytes), PdfDocumentOpenMode.Import);

            //Assert - the cover, a page per season and per discovery, the papers, the final edition, the note, the sources
            document.PageCount.Should().Be(pdf.PageCount);
            pdf.PageCount.Should().BeGreaterThanOrEqualTo(1 + seasons + discoveries + finalEdition + 2);
        }

        Short.Value.Record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season).Should().Be(4);
        Full.Value.Record.Pages.Count(p => p.Entry.Kind == FieldJournalEntryKind.Season).Should().Be(12);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
    [Fact]
    public void the_pdf_carries_the_heritage_note_verbatim()
    {
        //Arrange
        var text = Words(string.Join(" ", Short.Value.Pdf.DrawnText));

        //Assert - every word of both paragraphs, in order, as the note's own text has them
        text.Should().Contain(HeritageNote.Title);
        text.Should().Contain(Words(HeritageNote.FirstParagraph));
        text.Should().Contain(Words(HeritageNote.SecondParagraph));
        text.Should().Contain("I wish to acknowledge the deep and ongoing pain felt by the people of Iraq");
        text.Should().Contain("No part of this creative work is intended to celebrate individuals who espoused or were aligned with Nazi ideology");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
    public void the_cuneiform_signs_are_printed_with_their_reading_and_the_pdf_embeds_a_subset_of_the_cuneiform_font()
    {
        //Arrange
        var record = Records.Small();

        //Act
        var pdf = new JournalPdfBuilder().Build(record);

        //Assert - the sample carries Noto Sans Cuneiform
        JournalFonts.HasCuneiform.Should().BeTrue();
        pdf.DrawnText.Should().Contain("\U00012239");
        pdf.DrawnText.Should().Contain("inanna");
        pdf.DrawnText.Should().Contain("Fonts: Merriweather and Noto Sans Cuneiform, SIL Open Font License 1.1.");
        var bytes = Encoding.Latin1.GetString(pdf.Bytes);
        bytes.Should().MatchRegex(@"/BaseFont /[A-Z]{6}\+Noto#20Sans#20Cuneiform", "a subset of the face is embedded (subset tag + its name)");
        pdf.Bytes.Length.Should().BeLessThan(FontAssets.ReadBytes(FontAssets.NotoSansCuneiform).Length, "only a subset of the face is embedded");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
    [Fact]
    public void a_record_that_does_not_pass_the_checks_is_refused()
    {
        //Arrange
        var record = Records.Small();
        record.Date = "28/11/2026";
        Action act = () => new JournalPdfBuilder().Build(record);

        //Assert
        act.Should().Throw<ArgumentException>().WithMessage("*date*");
    }

    [Fact]
    public void hostile_but_valid_text_still_builds()
    {
        //Arrange - a word longer than any column, text in other scripts and emoji, an unknown art key, a headline
        //  far too long for two lines, a card page without its card
        var record = Records.Small();
        record.Pages[0].Entry.Text = new string('W', 9000);
        record.Pages[1].Entry.Text = "Ἀθῆναι · القاهرة · 東京 · 😀 \U0001F3FA";
        record.Pages[1].Entry.ArtKey = "no-such-picture";
        record.Pages[1].Headline.Headline = string.Concat(Enumerable.Repeat("WORD ", 59));
        record.Pages.Add(new FieldJournalPage { Entry = new FieldJournalEntry { Kind = FieldJournalEntryKind.Discovery, Title = "A Find", Text = string.Empty, ArtKey = string.Empty, SeasonYear = string.Empty, Sources = string.Empty } });

        //Act
        var pdf = new JournalPdfBuilder().Build(record);

        //Assert
        Encoding.ASCII.GetString(pdf.Bytes, 0, 5).Should().Be("%PDF-");
        pdf.DrawnText.Should().Contain("A FIND FOUND AT WARKA");
    }
```

**Watch for.**
- Page counts are asserted as a lower bound (`1 + seasons + discoveries + final + 2`) because
  notices flow several to a page and long stories continue onto new pages.
- A "hostile but valid" test feeds what passes validation but stresses layout: a word longer
  than a column, other scripts and emoji, an unknown art key, a headline too long for two lines,
  a card page without its card.
- The heritage note is checked word for word against the constants, after whitespace is
  normalised on both sides, because the PDF holds wrapped lines. Its dashes are part of its
  text; a separate test checks that the note keeps its two paragraphs, the sources'
  diacritics and those dashes.

**See also.** "Record every drawn line so tests can read the document back"; "Register
embedded fonts with the PDF library so no system font is ever used"; "Build an expensive
result once for a whole class with a static Lazy" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Let a developer dump the generated document from a test run

**When you want this.** Assertions cannot judge a layout; a person must look at the PDF now and
then, without a special program.

**The shape.** A test that does nothing unless an environment variable names a file, and then
writes the whole-game fixture's PDF there.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
    [Fact]
    public void writes_the_journal_when_asked()
    {
        //Only with GODDESSTEMPLE_DUMP_JOURNAL=<file>: a look at the pages by eye
        var path = Environment.GetEnvironmentVariable("GODDESSTEMPLE_DUMP_JOURNAL");
        if (!string.IsNullOrWhiteSpace(path))
        {
            File.WriteAllBytes(path, Full.Value.Pdf.Bytes);
        }
    }
```

**Watch for.**
- The sample's MAINTAINER-README.txt documents the variable
  (`GODDESSTEMPLE_DUMP_JOURNAL=<file.pdf>` on the journal tests), so it is discoverable.

### Test SVG-to-PDF drawing with a fixture of every element, transform arithmetic and real art

**When you want this.** Vector drawing code has no visible output in a test; check what it can:
how many shapes it drew, where transforms put points, what bounds it computes - and that every
real picture of the application goes through.

**The shape.** One SVG fixture with one of each supported element (and a gradient fill) plus a
`text` that is skipped, drawn onto a PDF page and its shapes counted; transform tests through
`ParseTransform(...).Transform(point)`; `ContentBounds` checked against bounds worked out by hand
in the comment; a test that `Draw` and `ContentBounds` agree on which gradient an id names when
it is declared twice (the first wins in both, since both read one gradient table); a loop over
every key of the art catalog that parses, measures and draws each picture; a DTD refused.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    private const string Fixture =
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">" +
        "<defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#D9A441\"/><stop offset=\"1\" stop-color=\"#000\"/></linearGradient></defs>" +
        "<path d=\"M10,10 L30,10 L20,30 Z\" fill=\"#B8322A\"/>" +
        "<rect x=\"40\" y=\"10\" width=\"20\" height=\"10\" fill=\"url(#g)\" stroke=\"#1E1A17\" stroke-width=\"1\"/>" +
        "<circle cx=\"80\" cy=\"15\" r=\"5\" fill=\"#2A4B8D\" opacity=\"0.5\"/>" +
        "<ellipse cx=\"20\" cy=\"50\" rx=\"8\" ry=\"4\" fill=\"#C8955A\"/>" +
        "<polygon points=\"40,40 60,40 50,60\" fill=\"#7A8A3A\"/>" +
        "<polyline points=\"70,40 80,60 90,40\" fill=\"none\" stroke=\"#1E1A17\" stroke-width=\"2\"/>" +
        "<line x1=\"10\" y1=\"80\" x2=\"90\" y2=\"80\" stroke=\"#A8761F\"/>" +
        "<g transform=\"translate(50,90) scale(2) rotate(45) matrix(1 0 0 1 0 0)\" fill=\"#EDE6D6\"><rect x=\"-2\" y=\"-2\" width=\"4\" height=\"4\"/></g>" +
        "<text x=\"0\" y=\"0\">skipped</text>" +
        "</svg>";
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    [Fact]
    public void every_supported_element_kind_is_drawn()
    {
        //Arrange
        using var document = new PdfDocument();
        var page = document.AddPage();
        using var gfx = XGraphics.FromPdfPage(page);

        //Act
        var drawn = SvgToPdf.Draw(gfx, Fixture, new XRect(50, 50, 300, 300));

        //Assert - path, rect, circle, ellipse, polygon, polyline, line and the rect inside the group; the text is skipped
        drawn.Should().Be(8);
        using var stream = new MemoryStream();
        document.Save(stream);
        stream.Length.Should().BeGreaterThan(500);
    }
```

Transforms are tested by where they put a point:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    [Fact]
    public void transforms_compose_left_to_right_as_svg_says()
    {
        //Act
        var matrix = SvgToPdf.ParseTransform("translate(10,20) scale(2)");
        var point = matrix.Transform(new XPoint(1, 1));

        //Assert - scale first, then translate
        point.X.Should().BeApproximately(12, 1e-9);
        point.Y.Should().BeApproximately(22, 1e-9);
    }

    [Fact]
    public void a_rotation_about_a_point_keeps_that_point()
    {
        //Act
        var point = SvgToPdf.ParseTransform("rotate(90 5 5)").Transform(new XPoint(5, 5));
        var turned = SvgToPdf.ParseTransform("rotate(90)").Transform(new XPoint(1, 0));

        //Assert
        point.X.Should().BeApproximately(5, 1e-9);
        point.Y.Should().BeApproximately(5, 1e-9);
        turned.X.Should().BeApproximately(0, 1e-9);
        turned.Y.Should().BeApproximately(1, 1e-9);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    [Fact]
    public void ContentBounds_is_the_box_around_what_is_painted()
    {
        //Arrange - a filled square, and a stroked line 2 wide, under a group's transform; an unpainted shape and a
        //  nearly transparent one do not count
        const string svg =
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 400\">" +
            "<rect x=\"100\" y=\"120\" width=\"50\" height=\"30\" fill=\"#B8322A\"/>" +
            "<g transform=\"translate(200,0) scale(2)\"><line x1=\"10\" y1=\"100\" x2=\"40\" y2=\"100\" stroke=\"#1E1A17\" stroke-width=\"2\"/></g>" +
            "<rect x=\"0\" y=\"0\" width=\"400\" height=\"10\" fill=\"none\"/>" +
            "<rect x=\"0\" y=\"390\" width=\"400\" height=\"10\" fill=\"#000000\" opacity=\"0.01\"/>" +
            "</svg>";

        //Act
        var bounds = SvgToPdf.ContentBounds(svg);

        //Assert - the square spans x 100..150, y 120..150; the line, widened by 1 and then scaled and moved, spans
        //  x 200 + 2 * 9 = 218 .. 200 + 2 * 41 = 282 and y 2 * 99 = 198 .. 2 * 101 = 202
        bounds.X.Should().BeApproximately(100, 1e-9);
        bounds.Y.Should().BeApproximately(120, 1e-9);
        bounds.Right.Should().BeApproximately(282, 1e-9);
        bounds.Bottom.Should().BeApproximately(202, 1e-9);
    }
```

Draw and ContentBounds read one gradient table, in which the first gradient of an id wins; a test
proves the two agree when an id is used twice:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    [Fact]
    public void two_gradients_of_one_id_paint_as_the_first_in_Draw_and_in_ContentBounds()
    {
        //Arrange - the first gradient of id "g" has a colour, the second has no stop (so it paints nothing)
        const string svg =
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">" +
            "<defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#D9A441\"/></linearGradient>" +
            "<radialGradient id=\"g\"/></defs>" +
            "<rect x=\"10\" y=\"20\" width=\"30\" height=\"40\" fill=\"url(#g)\"/>" +
            "</svg>";
        using var document = new PdfDocument();
        var page = document.AddPage();
        using var gfx = XGraphics.FromPdfPage(page);

        //Act
        var drawn = SvgToPdf.Draw(gfx, svg, new XRect(50, 50, 300, 300));
        var bounds = SvgToPdf.ContentBounds(svg);

        //Assert
        drawn.Should().Be(1);
        (bounds.X, bounds.Y, bounds.Width, bounds.Height).Should().Be((10.0, 20.0, 30.0, 40.0));
    }
```

Every picture of the application is parsed, measured and drawn, one page each:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    public void every_picture_of_the_game_parses_draws_and_has_drawn_bounds_inside_its_view_box()
    {
        using var document = new PdfDocument();
        foreach (var key in ArtCatalog.Keys)
        {
            //Arrange
            var svg = ArtCatalog.ReadSvg(key);
            var picture = SvgPicture.Parse(svg);
            var page = document.AddPage();
            using var gfx = XGraphics.FromPdfPage(page);

            //Act
            var bounds = SvgToPdf.ContentBounds(svg);
            var drawn = SvgToPdf.Draw(gfx, svg, new XRect(50, 50, 300, 300), bounds);

            //Assert
            drawn.Should().BeGreaterThan(0, key);
            bounds.Width.Should().BeGreaterThan(0, key);
            bounds.Height.Should().BeGreaterThan(0, key);
            bounds.X.Should().BeGreaterThanOrEqualTo(picture.MinX, key);
            bounds.Y.Should().BeGreaterThanOrEqualTo(picture.MinY, key);
            bounds.Right.Should().BeLessThanOrEqualTo(picture.MinX + picture.Width + 1e-9, key);
            bounds.Bottom.Should().BeLessThanOrEqualTo(picture.MinY + picture.Height + 1e-9, key);
        }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/SvgToPdfTests.cs
    [Fact]
    public void a_document_type_declaration_is_refused()
    {
        //Arrange
        const string svg = "<!DOCTYPE svg [<!ENTITY x \"y\">]><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"/>";
        System.Action act = () => SvgPicture.Parse(svg);

        //Assert
        act.Should().Throw<System.Xml.XmlException>();
```

**Watch for.**
- The expected bounds are derived in the comment (`200 + 2 * 9 = 218`), so a reader can check the
  arithmetic, not just the number.
- Passing the key as the assertion's reason (`Should().BeGreaterThan(0, key)`) names the picture
  that failed inside a loop.
- Drawing each picture onto its own page of one document, after measuring it, runs `Draw` with
  the bounds `ContentBounds` worked out, as the journal does.

**See also.** "Draw SVG art onto a PDF page as vector shapes"; "Crop a picture to the part that
is drawn, worked out from its shapes"; "Give a failure message the item it failed on" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.
