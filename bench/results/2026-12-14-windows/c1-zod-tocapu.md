# c1 — zod

Commit: `3202cedf255f9cb1df1b790ae481b8aa04009813` · Tool: tocapu · Date: 2026-12-14T16:33:47Z · OS: windows · Language: typescript · Source: https://github.com/colinhacks/zod

Files: 333; symbols seen: 29158; passed: 9624; failed: 0; refused: 19534

By kind (passed, failed, refused): {"Class": (44, 0, 4), "Constant": (6480, 0, 1500), "Enum": (30, 0, 0), "Function": (759, 0, 5562), "Interface": (326, 0, 203), "Method": (230, 0, 798), "Variable": (841, 0, 437), "field": (906, 0, 11026), "module": (8, 0, 4)}

## Failures


## First 50 refusals

- packages/zod/src/compile.ts | /postProcessor | Function | missing body
- packages/zod/src/v3/ZodError.ts | /ZodIssueCode | Constant | ambiguous/not found: 2 matches
- packages/zod/src/v3/ZodError.ts | /ZodIssueCode | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/format | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/format | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/format | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten | Method | ambiguous/not found: 3 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/fieldErrors | Constant | ambiguous/not found: 2 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/formErrors | Constant | ambiguous/not found: 2 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/sub | Constant | missing body
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/formErrors | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/ZodError.ts | /ZodError/flatten/fieldErrors | field | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/datetime.ts | /datetimeValidationSuite.add("new Date()") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /add("regex (no validation)") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /add("regex (no leap year)") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /add("regex (w/ leap year)") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /add("capture groups + code") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /on("cycle") callback | Function | missing body
- packages/zod/src/v3/benchmarks/datetime.ts | /default/suites | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /aSchema/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /objA/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /bSchema/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /objB/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /cSchema/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /objC/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /dSchema/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /doubleSuite.add("valid: a") callback | Function | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("valid: b") callback | Function | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: null") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: null") callback/_err | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: wrong shape") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: wrong shape") callback/_err | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /on("cycle") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /manySuite.add("valid: a") callback | Function | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("valid: c") callback | Function | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: null") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: null") callback/_err | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: wrong shape") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: wrong shape") callback/type | field | missing body
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /add("invalid: wrong shape") callback/_err | Variable | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /on("cycle") callback | Function | ambiguous/not found: 2 matches
- packages/zod/src/v3/benchmarks/discriminatedUnion.ts | /default/suites | field | missing body
- packages/zod/src/v3/benchmarks/index.ts | /suite | Constant | missing body
- packages/zod/src/v3/benchmarks/index.ts | /process.on("SIGINT") callback | Function | missing body
- packages/zod/src/v3/benchmarks/ipv4.ts | /suite.add("A") callback | Function | missing body
- packages/zod/src/v3/benchmarks/ipv4.ts | /add("B") callback | Function | missing body
- packages/zod/src/v3/benchmarks/ipv4.ts | /add("C") callback | Function | missing body
- packages/zod/src/v3/benchmarks/ipv4.ts | /add("D") callback | Function | missing body

Wall: 924.975 s; median replace: 0.026 s; git diff: clean
Left behind: []
