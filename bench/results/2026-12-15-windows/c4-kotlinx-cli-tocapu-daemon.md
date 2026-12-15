# c4 — kotlinx-cli

Commit: `32112b630b3f1e01c2b446173410be895d456e5e` · Tool: tocapu · Date: 2026-12-15T04:49:18Z · OS: windows · Language: kotlin · Source: https://github.com/Kotlin/kotlinx-cli

Build failures: 0; round trip failures: 2; largest rename: 19 edits in 2 files
Passed: 19; failed: 2; refused: 9; skipped: 9

## Failures

- core/commonMain/src/ArgParser.kt | /exitProcess | round trip: not renamed: language server error -32602: Function 'exitProcess' is already declared in Kt Light Package 'cli'
Function 'exitProcess' is already declared in Kt Light Package 'cli'
Function 'exitProcess' is already declared in Kt Light Package 'cli'
- core/commonMain/src/ArgumentValues.kt | /ParsingValue/isEmpty | round trip: not renamed: language server error -32602: Function 'isEmptyTocapu8' will be shadowed by function 'isEmpty'
Function 'isEmptyTocapu8' will be shadowed by function 'isEmpty'

## First 50 refusals

- core/commonMain/src/ArgParser.kt | /ArgumentValueDelegate/getValue | not renamed: the language server's edit does not match core/commonMain/src/ArgParser.kt:59; nothing was changed
- core/commonMain/src/ArgParser.kt | /Subcommand/helpMessage/get | not renamed: language server error -32602: This element cannot be renamed
- core/commonMain/src/ArgType.kt | /ArgType | not renamed: resource operation; nothing was changed
- core/commonMain/src/ArgType.kt | /ArgType/Choice/description/get | not renamed: language server error -32602: This element cannot be renamed
- core/commonMain/src/ArgumentValues.kt | /AbstractArgumentSingleValue/saveValue | not renamed: the language server's edit does not match core/commonMain/src/ArgumentValues.kt:101; nothing was changed
- core/commonMain/src/Arguments.kt | /CLIEntity/valueOrigin/get | not renamed: language server error -32602: This element cannot be renamed
- core/commonMain/src/Descriptors.kt | /OptionDescriptor/textDescription/get | not renamed: language server error -32602: This element cannot be renamed
- core/commonMain/src/Descriptors.kt | /ArgDescriptor/helpMessage/get | not renamed: language server error -32602: This element cannot be renamed
- core/commonMain/src/ArgParser.kt | /ArgumentValueDelegate/setValue | not renamed: the language server's edit does not match core/commonMain/src/ArgParser.kt:65; nothing was changed

Wall: 74.308 s; median edit: 1.178 s
Left behind: []
