# c3 — swift-argument-parser

Commit: `56a2bc5f22e05cce8d3dfddda6112bd7aca01141` · Tool: Serena · Date: 2026-12-15T16:00:23Z · OS: windows · Language: swift · Source: https://github.com/apple/swift-argument-parser

Before passed/failed/refused: [36, 14, 0]; after: [50, 0, 0]; oracle start disagreements: 0
build: not run (no --build)
Passed: 86; failed: 14; refused: 0; skipped: 0

## Failures

- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument[0] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument[4] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument[7] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Properties/Errors.swift | /ValidationError | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Properties/Option.swift | /Option[0] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Properties/OptionGroup.swift | /OptionGroup[3] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Types/AsyncParsableCommand.swift | /AsyncParsableCommand[0] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsable Types/CommandGroup.swift | /CommandGroup | declaration is not before comments: OK
- Sources/ArgumentParser/Parsing/ArgumentDecoder.swift | /ArgumentDecoder[0] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsing/ArgumentDefinition.swift | /ArgumentDefinitionContainer | declaration is not before comments: OK
- Sources/ArgumentParser/Parsing/Parsed.swift | /ParsedWrapper[0] | declaration is not before comments: OK
- Sources/ArgumentParser/Parsing/ParserError.swift | /ParserError | declaration is not before comments: OK
- Sources/ArgumentParser/Utilities/SwiftExtensions.swift | /_SendableMetatype[1] | declaration is not before comments: OK
- Sources/ArgumentParser/Validators/UniqueSubcommandNamesValidator.swift | /UniqueSubcommandNamesValidator | declaration is not before comments: OK

## First 50 refusals


Wall: 53.937 s; median edit: 0.104 s
Left behind: []
