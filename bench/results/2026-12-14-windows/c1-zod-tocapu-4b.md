# c1 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: tocapu · Date: 2026-12-14T21:23:57Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Files: 333; symbols seen: 29158; passed: 472; failed: 0; refused: 986

By kind (passed, failed, refused): {"Class": (1, 0, 0), "Constant": (328, 0, 77), "Function": (32, 0, 274), "Interface": (14, 0, 19), "Method": (8, 0, 44), "Variable": (47, 0, 25), "field": (42, 0, 547)}

## Failures


## First 50 refusals

- packages/zod/src/v3/ZodError.ts | /ZodError/format | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/formErrors | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /default/suites | field | missing body
- packages/zod/src/v3/benchmarks/ipv4.ts | /add("E") callback | Function | missing body
- packages/zod/src/v3/benchmarks/object.ts | /add("valid: extra keys") callback/string | field | ambiguous/not found: 3 matches
- packages/zod/src/v3/benchmarks/object.ts | /add("valid: extra keys") callback/list | field | missing body
- packages/zod/src/v3/benchmarks/primitives.ts | /on("cycle") callback | Function | ambiguous/not found: 7 matches
- packages/zod/src/v3/benchmarks/primitives.ts | /default/suites | field | missing body
- packages/zod/src/v3/benchmarks/realworld.ts | /people/length | field | missing body
- packages/zod/src/v3/benchmarks/union.ts | /add("valid: c") callback | Function | missing body
- packages/zod/src/v3/helpers/parseUtil.ts | /ParseStatus/mergeObjectAsync/pair | Constant | missing body
- packages/zod/src/v3/helpers/parseUtil.ts | /DIRTY | Constant | ambiguous/not found: 2 matches
- packages/zod/src/v3/helpers/util.ts | /objectUtil/mergeShapes/second | field | missing body
- packages/zod/src/v3/tests/all-errors.test.ts | /test("default flattened errors type inference") callback | Function | missing body
- packages/zod/src/v3/tests/all-errors.test.ts | /test("all errors") callback/fieldErrors | field | ambiguous/not found: 5 matches
- packages/zod/src/v3/tests/anyunknown.test.ts | /test("check any inference") callback/t1 | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/array.test.ts | /test("failing validations") callback/expect() callback | Function | ambiguous/not found: 7 matches
- packages/zod/src/v3/tests/array.test.ts | /test("an upper size bound fails before any element is parsed") callback/schema/refine() callback | Function | missing body
- packages/zod/src/v3/tests/async-parsing.test.ts | /test("object async parse") callback | Function | missing body
- packages/zod/src/v3/tests/async-parsing.test.ts | /nativeEnumTest/asdf | Constant | missing body
- packages/zod/src/v3/tests/async-parsing.test.ts | /test("async validation non-empty strings") callback/testval/hello | field | missing body
- packages/zod/src/v3/tests/async-parsing.test.ts | /test("async validation multiple errors 2") callback/base/foo | field | missing body
- packages/zod/src/v3/tests/async-refinements.test.ts | /test("parse async test") callback/expect() callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/catch.test.ts | /test("basic catch") callback | Function | missing body
- packages/zod/src/v3/tests/catch.test.ts | /test("complex chain example") callback | Function | missing body
- packages/zod/src/v3/tests/catch.test.ts | /test("enum") callback/fruit | field | ambiguous/not found: 5 matches
- packages/zod/src/v3/tests/catch.test.ts | /test("catch error") callback/schema/name | field | missing body
- packages/zod/src/v3/tests/coerce.test.ts | /test("boolean coercion") callback/hello | field | missing body
- packages/zod/src/v3/tests/coerce.test.ts | /test("date coercion") callback/expect() callback | Function | ambiguous/not found: 10 matches
- packages/zod/src/v3/tests/complex.test.ts | /crazySchema/enum | field | missing body
- packages/zod/src/v3/tests/custom.test.ts | /test("passing validations") callback/example1/z.custom() callback | Function | missing body
- packages/zod/src/v3/tests/date.test.ts | /test("min max getters") callback | Function | missing body
- packages/zod/src/v3/tests/default.test.ts | /test("native enum") callback | Function | missing body
- packages/zod/src/v3/tests/description.test.ts | /test("description should not carry over to chained array schema") callback | Function | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("valid - discriminator value of various primitive types") callback/schema/val | field | ambiguous/not found: 12 matches
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("valid - discriminator value of various primitive types") callback/val | field | ambiguous/not found: 18 matches
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("valid - discriminator value of various primitive types") callback/val | field | ambiguous/not found: 18 matches
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("invalid - null") callback/expected | field | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("valid discriminator value, invalid data") callback/b | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("async - valid") callback | Function | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("async - invalid") callback/e | Variable | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("enum and nativeEnum") callback/MyEnum/d | Constant | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("optional and nullable") callback | Function | missing body
- packages/zod/src/v3/tests/discriminated-unions.test.ts | /test("optional and nullable") callback/expect() callback/key | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/enum.test.ts | /test("infer enum") callback | Function | missing body
- packages/zod/src/v3/tests/error.test.ts | /test("custom error with custom errormap") callback/errorMap | field | missing body
- packages/zod/src/v3/tests/error.test.ts | /test("array minimum") callback/zerr | Constant | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/error.test.ts | /test("custom path") callback/schema/password | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/tests/error.test.ts | /test("formatting with nullable and optional fields") callback/schema/nullableObject | field | missing body
- packages/zod/src/v3/tests/error.test.ts | /test("invalid and required and errorMap") callback/expect() callback/invalid_type_error | field | missing body

Wall: 65.725 s; median replace: 0.030 s; git diff: clean
Left behind: []
