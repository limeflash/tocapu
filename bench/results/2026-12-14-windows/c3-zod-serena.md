# c3 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: Serena · Date: 2026-12-15T02:52:50Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Before passed/failed/refused: [44, 6, 0]; after: [50, 0, 0]; oracle start disagreements: 0
build: baseline exit Some(2), errors 228; edited exit Some(2), errors 228
build: same
Passed: 94; failed: 6; refused: 0; skipped: 0

## Failures

- packages/zod/src/v4/classic/schemas.ts | /ZodFunction[1] | declaration is not before comments: OK
- packages/zod/src/v4/classic/tests/index.test.ts | /test("z.json") callback | declaration is not before comments: OK
- packages/zod/src/v4/core/api.ts | /_overwrite | declaration is not before comments: OK
- packages/zod/src/v4/core/util.ts | /installLazyProp | declaration is not before comments: OK
- packages/zod/src/v4/mini/schemas.ts | /mac | declaration is not before comments: OK
- packages/zod/src/v4/mini/schemas.ts | /ZodMiniURL[1] | declaration is not before comments: OK

## First 50 refusals


Wall: 97.299 s; median edit: 0.105 s
Left behind: []
