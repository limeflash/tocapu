# c4 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: tocapu · Date: 2026-12-15T04:58:09Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Build failures: 0; round trip failures: 2; largest rename: 99 edits in 16 files
Passed: 27; failed: 2; refused: 1; skipped: 98

## Failures

- packages/zod/src/v3/ZodError.ts | /ZodError/toString | round trip:  M packages/zod/src/v4/classic/tests/error.test.ts
- packages/zod/src/v3/ZodError.ts | /ZodError/message | round trip:  M packages/zod/src/v3/types.ts

## First 50 refusals

- packages/zod/src/v3/ZodError.ts | /ZodError/constructor | not renamed: Request textDocument/prepareRename failed with message: You cannot rename this element.

Wall: 19.283 s; median edit: 0.056 s
Left behind: []
