# Policy Import & Enhancement Engine

This engine turns authorized policy information into a normalized Pack Guardian representation.

## Flow

1. Discover or receive existing policy information.
2. Normalize it into the common policy model.
3. Analyze overlaps, conflicts, and category coverage.
4. Produce recommendations.
5. Build a compatible Pack Guardian policy without modifying the original source policy.

## Safety boundary

The engine is intentionally designed to **import and improve compatible coverage**, not to bypass another administrator's controls. A source can be marked `readOnly`, and its provenance is retained in the generated policy.

The engine does not collect credentials, disable third-party products, remove restrictions, or rewrite external policy stores.
