# c4 — kotlinx-cli

Commit: `32112b630b3f1e01c2b446173410be895d456e5e` · Tool: Serena · Date: 2026-12-15T15:58:49Z · OS: windows · Language: kotlin · Source: https://github.com/Kotlin/kotlinx-cli

Build failures: 0; round trip failures: 15; largest rename: 0 edits in 0 files
Passed: 15; failed: 15; refused: 0; skipped: 5

## Failures

- core/commonMain/src/ArgParser.kt | /exitProcess | round trip: Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/kotlinx-cli/core/commonMain/src/ArgParser.kt'}, 'position': {'line': 9, 'character': 20}, 'newName': 'exitProcess'}
(caused by Function 'exitProcess' is already declared in Kt Light Package 'cli'
Function 'exitProcess' is already declared in Kt Light Package 'cli'
Function 'exitProcess' is already declared in Kt Light Package 'cli' (-32602))
- core/commonMain/src/ArgParser.kt | /ArgParser/argument | round trip:  M core/commonMain/src/ArgType.kt
- core/commonMain/src/ArgParser.kt | /ArgumentValueDelegate/getValue | round trip:  M core/commonMain/src/ArgParser.kt
- core/commonMain/src/ArgType.kt | /ArgType/convert | round trip:  M core/commonMain/src/ArgumentValues.kt
- core/commonMain/src/ArgType.kt | /ArgType/Int/convert | round trip: Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/kotlinx-cli/core/commonMain/src/ArgType.kt'}, 'position': {'line': 55, 'character': 12}, 'newName': 'convert'}
(caused by Function 'convert' is already declared in class 'ArgType' (-32602))
- core/commonMain/src/ArgType.kt | /ArgType/Choice/convert | round trip: Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/kotlinx-cli/core/commonMain/src/ArgType.kt'}, 'position': {'line': 110, 'character': 12}, 'newName': 'convert'}
(caused by Function 'convert' is already declared in class 'ArgType' (-32602))
- core/commonMain/src/ArgumentValues.kt | /ParsingValue/isEmpty | round trip: Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/kotlinx-cli/core/commonMain/src/ArgumentValues.kt'}, 'position': {'line': 24, 'character': 17}, 'newName': 'isEmpty'}
(caused by Function 'isEmptyTocapu12' will be shadowed by function 'isEmpty'
Function 'isEmptyTocapu12' will be shadowed by function 'isEmpty' (-32602))
- core/commonMain/src/ArgumentValues.kt | /ArgumentSingleValue | round trip:  M core/commonMain/src/Arguments.kt
- core/commonMain/src/ArgumentValues.kt | /ArgumentMultipleValues/isEmpty | round trip: Error executing tool rename_symbol: SolidLSPException: Error processing request textDocument/rename with params:
{'textDocument': {'uri': 'file:///G:/projects/rust-serena/target/bench/repos/kotlinx-cli/core/commonMain/src/ArgumentValues.kt'}, 'position': {'line': 166, 'character': 8}, 'newName': 'isEmpty'}
(caused by Function 'isEmpty' is already declared in class 'ParsingValue' (-32602))
- core/commonMain/src/Arguments.kt | /DefaultRequiredType/Default | round trip:  M core/commonMain/src/ArgParser.kt
- core/commonMain/src/Arguments.kt | /CLIEntity | round trip:  M core/commonMain/src/ArgParser.kt
- core/commonMain/src/Arguments.kt | /failAssertion | round trip:  M core/commonMain/src/Options.kt
- core/commonMain/src/ArgParser.kt | /Subcommand | round trip:  M core/commonTest/src/HelpTests.kt
- core/commonMain/src/ArgParser.kt | /Subcommand/execute | round trip:  M core/commonTest/src/HelpTests.kt
- core/commonMain/src/ArgParser.kt | /ArgParser | round trip: Error executing tool rename_symbol: FileNotFoundError: File or directory not found: G:\projects\rust-serena\target\bench\repos\kotlinx-cli\core/commonMain/src/ArgParser.kt

## First 50 refusals


Wall: 66.705 s; median edit: 0.505 s
Left behind: []
