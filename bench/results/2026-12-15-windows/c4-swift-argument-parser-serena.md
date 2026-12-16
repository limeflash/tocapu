# c4 — swift-argument-parser

Commit: `56a2bc5f22e05cce8d3dfddda6112bd7aca01141` · Tool: Serena · Date: 2026-12-15T16:01:19Z · OS: windows · Language: swift · Source: https://github.com/apple/swift-argument-parser

Build failures: 0; round trip failures: 17; largest rename: 0 edits in 0 files
Passed: 10; failed: 17; refused: 3; skipped: 3

## Failures

- Sources/ArgumentParser/Parsable Properties/Errors.swift | /ExitCode | round trip:  M Examples/math/Math.swift
- Sources/ArgumentParser/Parsable Types/EnumerableFlag.swift | /EnumerableFlag[0]/name | round trip:  M "Sources/ArgumentParser/Parsable Properties/Flag.swift"
- Sources/ArgumentParser/Parsable Types/ParsableArguments.swift | /ParsableArguments[2]/message | round trip:  M Sources/ArgumentParserTestHelpers/TestHelpers+SwiftTesting.swift
- Sources/ArgumentParser/Parsable Types/ParsableCommand.swift | /ParsableCommand[0]/run | round trip:  M Examples/color/Color.swift
- Sources/ArgumentParser/Parsing/ArgumentDecoder.swift | /SingleValueDecoder | round trip:  M "Sources/ArgumentParser/Parsable Properties/OptionGroup.swift"
- Sources/ArgumentParser/Parsing/ArgumentDefinition.swift | /ArgumentDefinition.Kind/name | round trip:  M "Sources/ArgumentParser/Parsable Properties/Flag.swift"
- Sources/ArgumentParser/Parsing/ArgumentSet.swift | /LenientParser | round trip:  M Sources/ArgumentParser/Parsing/CommandParser.swift
- Sources/ArgumentParser/Parsing/ArgumentSet.swift | /ArgumentSet[5]/firstPositional | round trip:  M Sources/ArgumentParser/Parsing/CommandParser.swift
- Sources/ArgumentParser/Parsing/InputOrigin.swift | /InputOrigin[0]/insert | round trip:  M Sources/ArgumentParser/Parsing/ArgumentSet.swift
- Sources/ArgumentParser/Parsing/ParsedValues.swift | /ParsedValues[1]/element | round trip:  M Sources/ArgumentParser/Parsing/ArgumentDecoder.swift
- Sources/ArgumentParser/Parsing/SplitArguments.swift | /SplitArguments[0]/Index | round trip:  M Sources/ArgumentParser/Parsing/InputOrigin.swift
- Sources/ArgumentParser/Usage/HelpGenerator.swift | /HelpGenerator/usageMessage | round trip:  M Examples/color/Color.swift
- Sources/ArgumentParser/Usage/UsageGenerator.swift | /ArgumentSet/errorDescription | round trip: Error executing tool rename_symbol: PermissionError: [WinError 5] Access is denied: 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Usage\\UsageGenerator.swift.r3_kutdr.tmp' -> 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Usage\\UsageGenerator.swift'
- Sources/ArgumentParser/Validators/ParsableArgumentsValidation.swift | /ParsableArguments/_validate | round trip:  M "Sources/ArgumentParser/Parsable Types/ParsableArguments.swift"
- Sources/ArgumentParser/Validators/UniqueSubcommandNamesValidator.swift | /UniqueSubcommandNamesValidator/validate | round trip:  M Sources/ArgumentParser/Validators/AsyncCompletionsValidator.swift
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionShell | round trip:  M "Sources/ArgumentParser/Parsable Types/ParsableArguments.swift"
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionShell/format | round trip:  M Sources/ArgumentParser/Parsing/CommandParser.swift

## First 50 refusals

- Sources/ArgumentParser/Parsing/CommandParser.swift | /CommandParser[1]/parseBesidesCustomCompletion | Error executing tool rename_symbol: PermissionError: [WinError 5] Access is denied: 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Parsing\\CommandParser.swift._gqapat_.tmp' -> 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Parsing\\CommandParser.swift'
- Sources/ArgumentParser/Parsing/SplitArguments.swift | /SplitArguments[3]/peekNextValue | Error executing tool rename_symbol: PermissionError: [WinError 5] Access is denied: 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Parsing\\SplitArguments.swift.1mrqz9tg.tmp' -> 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParser\\Parsing\\SplitArguments.swift'
- Sources/ArgumentParser/Usage/HelpCommand.swift | /HelpCommand/run | Error executing tool rename_symbol: PermissionError: [WinError 5] Access is denied: 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParserTestHelpers\\TestHelpers+SwiftTesting.swift.4d5xkxmn.tmp' -> 'G:\\projects\\rust-serena\\target\\bench\\repos\\swift-argument-parser\\Sources\\ArgumentParserTestHelpers\\TestHelpers+SwiftTesting.swift'

Wall: 101.230 s; median edit: 0.822 s
Left behind: []
