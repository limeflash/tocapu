# c5 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: Serena · Date: 2026-12-14T14:04:14Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| packages/zod/src/v3/ZodError.ts /ErrorMapCtx | 1.563 | true | true |
Left behind: []
| packages/zod/src/v3/benchmarks/ipv4.ts /ipv4RegexF | 1.517 | true | true |
Left behind: []
| packages/zod/src/v3/benchmarks/string.ts /optionalStringSchema | 1.747 | true | true |
Left behind: []

Passed: 46; failed: 4; refused: 1; eligible candidates: 775; median references: 0.371 s
Removed: uniqueness 1318; name length/shape 6401; bindings 138; quotes 118; fewer than two lines 73

## Failures

- packages/zod/src/v3/types.ts | /ZodReadonlyDef | missing: packages/zod/src/v4/core/json-schema-processors.ts:824:   const def = schema._zod.def as schemas.$ZodReadonlyDef; ; packages/zod/src/v4/core/schemas.ts:4702: export interface $ZodReadonlyDef<T extends SomeType = $ZodType> extends $ZodTypeDef { ; packages/zod/src/v4/core/schemas.ts:4709:   def: $ZodReadonlyDef<T>; | extra: 
- packages/zod/src/v3/types.ts | /neverType | missing:  | extra: packages/zod/src/v3/tests/anyunknown.test.ts:24:   const t1 = z.never();
- packages/zod/src/v3/types.ts | /setType | missing:  | extra: packages/zod/src/v3/tests/readonly.test.ts:29:   z.set(z.promise(z.string())).readonly(), ; packages/zod/src/v3/tests/readonly.test.ts:78:         .set(z.promise(z.string())) ; packages/zod/src/v3/tests/readonly.test.ts:103:         .set(z.promise(z.string())) ; packages/zod/src/v3/tests/set.test.ts:8: const stringSet = z.set(z.string()); ; packages/zod/src/v3/tests/set.test.ts:11: const minTwo = z.set(z.string()).min(2); ; packages/zod/src/v3/tests/set.test.ts:12: const maxTwo = z.set(z.string()).max(2); ; packages/zod/src/v3/tests/set.test.ts:13: const justTwo = z.set(z.string()).size(2); ; packages/zod/src/v3/tests/set.test.ts:14: const nonEmpty = z.set(z.string()).nonempty(); ; packages/zod/src/v3/tests/set.test.ts:15: const nonEmptyMax = z.set(z.string()).nonempty().max(2); ; packages/zod/src/v3/tests/set.test.ts:107:       .set(z.string())
- packages/zod/src/v4/core/api.ts | /_slugify | missing:  | extra: packages/zod/src/v4/classic/schemas.ts:447:         return this.check(checks.slugify()); ; packages/zod/src/v4/classic/tests/string.test.ts:1083:   expect(z.string().check(z.slugify()).parse("Hello World")).toEqual("hello-world");

## Refusals

- packages/zod/src/v4/core/core.ts | /$constructor[0]/Definition | declaration line not found
