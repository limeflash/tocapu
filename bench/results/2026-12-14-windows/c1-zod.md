# c1 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: Serena · Date: 2026-12-14T11:20:17Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Files: 333; symbols seen: 9446; passed: 878; failed: 0; refused: 67

By kind (passed, failed, refused): {"Class": (5, 0, 0), "Constant": (114, 0, 0), "Constructor": (1, 0, 0), "Enum": (1, 0, 0), "Function": (562, 0, 53), "Interface": (71, 0, 0), "Method": (76, 0, 14), "Variable": (48, 0, 0)}

## Failures


## First 50 refusals

- packages/zod/src/v4/classic/schemas.ts | /ZodCatch[0]/removeCatch | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodEnum[0]/extract | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodFunction[0]/input[0] | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodMap[0]/size | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodObject[0]/partial[0] | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodOptional[0]/unwrap | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodAny[1]/core.$constructor("ZodAny") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodBigInt[1]/lt | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodBigInt[1]/positive | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodDate[1]/core.$constructor("ZodDate") callback/min | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodEnum[1]/core.$constructor("ZodEnum") callback/processJSONSchema | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodFile[1]/core.$constructor("ZodFile") callback/processJSONSchema | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodNull[1]/core.$constructor("ZodNull") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodNumber[1]/format | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodNumber[1]/minValue | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodOptional[1]/core.$constructor("ZodOptional") callback/processJSONSchema | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodPreprocess[1]/core.$constructor("ZodPreprocess") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodRecord[1]/core.$constructor("ZodRecord") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodSuccess[1]/core.$constructor("ZodSuccess") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodTransform[1]/core.$constructor("ZodTransform") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodType[1]/"~standard"[0] | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodType[1]/spa[1] | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodURL[1]/core.$constructor("ZodURL") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/schemas.ts | /ZodXor[1]/core.$constructor("ZodXor") callback/processJSONSchema | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/codec.test.ts | /test("codec type enforcement - correct encode/decode signatures") callback/decode[0] | Method | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/deep-partial.test.ts | /describe("deepPartial") callback/test("recurses through optional/nullable wrappers") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/hash.test.ts | /test("hash() API — types and runtime across all alg/enc combinations") callback/expect() callback[5] | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/in-out.test.ts | /describe("z.input / z.output") callback/test("flat codec: input/output give the right side") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/in-out.test.ts | /describe("z.input / z.output") callback/test("z.output carries checks attached to a pipe") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/optin-ladder.test.ts | /test("ladder: the #5941 / #5939 clobber invariants still hold") callback/z.preprocess() callback[0] | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/pickomit.test.ts | /test("pick/omit/required/partial - do not allow unknown keys") callback/expect() callback[2] | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/classic/tests/stringbool.test.ts | /test("z.stringbool exposes truthy/falsy/case via _zod.bag") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodAny[1]/core.$constructor("$ZodAny") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodBase64URL[1]/core.$constructor("$ZodBase64URL") callback/check | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodCatch[1]/core.$constructor("$ZodCatch") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodCustomStringFormat[1]/core.$constructor("$ZodCustomStringFormat") callback/check | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodDiscriminatedUnion[1]/core.$constructor("$ZodDiscriminatedUnion") callback/def.options.forEach() callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodEnum[1]/core.$constructor("$ZodEnum") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodFile[1]/core.$constructor("$ZodFile") callback/parse | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodIPv6[1]/core.$constructor("$ZodIPv6") callback/check | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodJWT[1]/core.$constructor("$ZodJWT") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodLazy[1]/core.$constructor("$ZodLazy") callback/util.defineLazyInternal("pattern") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodMap[1]/core.$constructor("$ZodMap") callback/parse | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodNonOptional[1]/core.$constructor("$ZodNonOptional") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodNullable[1]/core.$constructor("$ZodNullable") callback/util.defineLazyInternal("optout") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodObject[1]/core.$constructor("$ZodObject") callback/parse | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodOptional[1]/core.$constructor("$ZodOptional") callback/util.defineLazyInternal("values") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodPrefault[1]/core.$constructor("$ZodPrefault") callback/parse | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodReadonly[1]/core.$constructor("$ZodReadonly") callback/util.defineLazyInternal("optin") callback | Function | ambiguous/not found: 0 matches
- packages/zod/src/v4/core/schemas.ts | /$ZodSymbol[1]/core.$constructor("$ZodSymbol") callback/parse | Function | ambiguous/not found: 0 matches

Wall: 264.525 s; median replace: 0.105 s; git diff: clean
Left behind: []
