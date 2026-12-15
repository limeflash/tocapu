# c4 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: Serena · Date: 2026-12-15T02:54:29Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Build failures: 0; round trip failures: 2; largest rename: 0 edits in 0 files
Passed: 27; failed: 2; refused: 1; skipped: 95

## Failures

- packages/zod/src/v3/ZodError.ts | /ZodError/message | round trip:  M packages/zod/src/v3/types.ts
- packages/zod/src/v3/ZodError.ts | /ZodError/toString | round trip:  M packages/zod/src/v4/classic/tests/error.test.ts

## First 50 refusals

- packages/zod/src/compile.ts | /postProcessor | Error executing tool rename_symbol: ValueError: Language server for typescript returned no rename edits for symbol '/postProcessor'. The symbol might not support renaming.

Wall: 76.092 s; median edit: 0.353 s
Left behind: []
