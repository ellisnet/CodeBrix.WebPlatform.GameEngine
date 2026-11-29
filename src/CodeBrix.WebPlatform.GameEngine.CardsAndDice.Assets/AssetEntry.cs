namespace CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

/// <summary>
/// One catalogued file - a card, a back, a die, a symbol or a sound - and its provenance, as
/// <c>catalog.json</c> lists it. Keys are ordinal and case-sensitive.
/// </summary>
public sealed record AssetEntry
{
    /// <summary>
    /// The stable key: the file's path inside the artwork, with its category folder and extension
    /// (<c>playing/traditional/AS.svg</c>). It is also the file's name in
    /// <see cref="CardsAndDiceFileSource"/>.
    /// </summary>
    public required string Key { get; init; }

    /// <summary>A readable display name.</summary>
    public required string Name { get; init; }

    /// <summary>The top-level category (<c>playing</c>, <c>tarot</c>, <c>backs</c>, <c>dice</c>, <c>symbols</c>, <c>sounds</c>).</summary>
    public required string Category { get; init; }

    /// <summary>The original source address or the documented bundle path.</summary>
    public required string Source { get; init; }

    /// <summary>The licence identifier or public-domain designation (<c>CC0-1.0</c>, <c>Public-Domain</c>, <c>MIT</c>).</summary>
    public required string License { get; init; }

    /// <summary>The SHA-256 of the embedded bytes (64 lowercase hexadecimal digits).</summary>
    public required string Sha256 { get; init; }

    /// <summary>The SHA-256 of the original before conversion (the same as <see cref="Sha256"/> for an unchanged file).</summary>
    public required string SourceSha256 { get; init; }
}
