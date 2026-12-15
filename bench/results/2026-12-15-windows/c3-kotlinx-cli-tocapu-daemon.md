# c3 — kotlinx-cli

Commit: `32112b630b3f1e01c2b446173410be895d456e5e` · Tool: tocapu · Date: 2026-12-15T04:48:35Z · OS: windows · Language: kotlin · Source: https://github.com/Kotlin/kotlinx-cli

Before passed/failed/refused: [33, 1, 0]; after: [30, 4, 0]; oracle start disagreements: 0
build: not run (no --build)
Passed: 63; failed: 5; refused: 0; skipped: 14

## Failures

- core/commonMain/src/ArgumentValues.kt | /ArgumentMultipleValues | first differing line 186: inserted 1 lines after ArgumentMultipleValues, core/commonMain/src/ArgumentValues.kt 188-188
- core/commonMain/src/Arguments.kt | /cast | first differing line 290: inserted 1 lines after cast, core/commonMain/src/Arguments.kt 291-291
- core/commonMain/src/Descriptors.kt | /ArgDescriptor | first differing line 162: inserted 1 lines after ArgDescriptor, core/commonMain/src/Descriptors.kt 164-164
- core/commonMain/src/ExperimentalCli.kt | /ExperimentalCli | declaration is not before comments: inserted 1 lines before ExperimentalCli, core/commonMain/src/ExperimentalCli.kt 9-9
- core/commonMain/src/ExperimentalCli.kt | /ExperimentalCli | first differing line 36: inserted 1 lines after ExperimentalCli, core/commonMain/src/ExperimentalCli.kt 38-38

## First 50 refusals


Wall: 41.525 s; median edit: 0.382 s
Left behind: []
