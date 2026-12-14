# c5 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: tocapu · Date: 2026-12-14T13:59:38Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| packages/zod/src/v3/ZodError.ts /ErrorMapCtx | 2.036 | true | true |
Left behind: []
| packages/zod/src/v3/benchmarks/primitives.ts /literalSuite | 2.938 | true | true |
Left behind: []
| packages/zod/src/v3/helpers/parseUtil.ts /makeIssue/fullIssue | 2.620 | true | true |
Left behind: []

Passed: 47; failed: 3; refused: 4; eligible candidates: 1097; median references: 0.019 s
Removed: uniqueness 4620; name length/shape 7916; bindings 139; quotes 207; fewer than two lines 72

## Failures

- packages/zod/src/v3/types.ts | /ZodUndefinedDef | missing: packages/zod/src/v4/core/schemas.ts:1561: export interface $ZodUndefinedDef extends $ZodTypeDef { ; packages/zod/src/v4/core/schemas.ts:1567:   def: $ZodUndefinedDef; | extra: 
- packages/zod/src/v4/classic/tests/discriminated-unions.test.ts | /test("multiple discriminators") callback/Config | missing: packages/zod/src/v4/classic/deep-partial.ts:8:   T extends schemas.ZodObject<infer Shape, infer Config> ; packages/zod/src/v4/classic/deep-partial.ts:11:         Config ; packages/zod/src/v4/classic/schemas.ts:1602:   out Config extends core.$ZodObjectConfig = core.$strip, ; packages/zod/src/v4/classic/schemas.ts:1603: > extends _ZodType<core.$ZodObjectInternals<Shape, Config>>, ; packages/zod/src/v4/classic/schemas.ts:1604:     core.$ZodObject<Shape, Config> { ; packages/zod/src/v4/classic/schemas.ts:1623:   extend<U extends core.$ZodLooseShape>(shape: U): ZodObject<util.Extend<Shape, util.Writeable<U>>, Config>; ; packages/zod/src/v4/classic/schemas.ts:1627:   ): ZodObject<util.Extend<Shape, util.Writeable<U>>, Config>; ; packages/zod/src/v4/classic/schemas.ts:1636:   ): ZodObject<util.Flatten<Pick<Shape, Extract<keyof Shape, keyof M>>>, Config>; ; packages/zod/src/v4/classic/schemas.ts:1640:   ): ZodObject<util.Flatten<Omit<Shape, Extract<keyof Shape, keyof M>>>, Config>; ; packages/zod/src/v4/classic/schemas.ts:1646:     Config ; packages/zod/src/v4/classic/schemas.ts:1659:     Config ; packages/zod/src/v4/classic/schemas.ts:1667:     Config ; packages/zod/src/v4/classic/schemas.ts:1675:     Config ; packages/zod/src/v4/classic/schemas.ts:1683:     Config ; packages/zod/src/v4/classic/schemas.ts:1691:     Config ; packages/zod/src/v4/core/schemas.ts:2079:   out Config extends $ZodObjectConfig = $ZodObjectConfig, ; packages/zod/src/v4/core/schemas.ts:2082:   config: Config; ; packages/zod/src/v4/core/schemas.ts:2085:   output: $InferObjectOutput<Shape, Config["out"]>; ; packages/zod/src/v4/core/schemas.ts:2086:   input: $InferObjectInput<Shape, Config["in"]>; ; packages/zod/src/v4/core/util.ts:134: type ToZodTarget<S extends schemas.$ZodType, T> = S extends schemas.$ZodObject<infer Shape, infer Config> ; packages/zod/src/v4/core/util.ts:138:       : schemas.$ZodObject<ToZodExpand<ToZodShape<Shape, T>>, Config> ; packages/zod/src/v4/mini/deep-partial.ts:8:   T extends schemas.ZodMiniObject<infer Shape, infer Config> ; packages/zod/src/v4/mini/deep-partial.ts:11:         Config ; packages/zod/src/v4/mini/schemas.ts:928:   out Config extends core.$ZodObjectConfig = core.$strip, ; packages/zod/src/v4/mini/schemas.ts:929: > extends ZodMiniType<any, any, core.$ZodObjectInternals<Shape, Config>>, ; packages/zod/src/v4/mini/schemas.ts:930:     core.$ZodObject<Shape, Config> { | extra: 
- packages/zod/src/v4/core/api.ts | /_uppercase | missing:  | extra: packages/zod/src/v4/classic/schemas.ts:432:         return this.check(checks.uppercase(params)); ; packages/zod/src/v4/mini/tests/checks.test.ts:124:   const a = z.string().check(z.uppercase());

## Refusals

- packages/zod/src/v4/classic/tests/detached-methods.test.ts | /test("broad sweep: detaching builder methods does not throw or produce a corrupt schema") callback/methodName | declaration line not found
- packages/zod/src/v4/classic/tests/detached-methods.test.ts | /test("broad sweep: detaching builder methods does not throw or produce a corrupt schema") callback/probeValue | declaration line not found
- packages/zod/src/v4/classic/tests/record.test.ts | /test("v3-compat single-arg form: z.record(valueType)") callback/withMessage | declaration line not found
- packages/zod/src/v4/classic/tests/to-json-schema.test.ts | /test("override: do not run on references") callback/overrideCount | declaration line not found
