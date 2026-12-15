# c1 — swift-argument-parser

Commit: `56a2bc5f22e05cce8d3dfddda6112bd7aca01141` · Tool: tocapu · Date: 2026-12-15T04:51:35Z · OS: windows · Language: swift · Source: https://github.com/apple/swift-argument-parser

Files: 53; symbols seen: 1329; passed: 615; failed: 0; refused: 714

By kind (passed, failed, refused): {"Class": (2, 0, 2), "Enum": (24, 0, 6), "Function": (0, 0, 11), "Interface": (7, 0, 10), "Method": (58, 0, 347), "Struct": (48, 0, 26), "Variable": (2, 0, 0), "field": (365, 0, 112), "module": (95, 0, 125), "operator": (0, 0, 7), "typeparameter": (14, 0, 68)}

## Failures


## First 50 refusals

- Sources/ArgumentParser/Completions/BashCompletionsGenerator.swift | /CommandInfoV0/valueCompletion(_:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionShell/init(rawValue:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionShell/format(completions:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionsGenerator/init(command:shell:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /CompletionsGenerator/init(command:shellName:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /String/shellEscapeForSingleQuotedString(iterationCount:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /String/replacing(_:with:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /String/firstMatch(of:at:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /String/matches(_:at:) | Method | missing body
- Sources/ArgumentParser/Completions/CompletionsGenerator.swift | /ArgumentInfoV0/commonCustomCompletionCall(command:) | Method | missing body
- Sources/ArgumentParser/Completions/FishCompletionsGenerator.swift | /CommandInfoV0/argumentSegments(_:) | Method | missing body
- Sources/ArgumentParser/Completions/FishCompletionsGenerator.swift | /ArgumentInfoV0/name(_:) | Method | missing body
- Sources/ArgumentParser/Completions/FishCompletionsGenerator.swift | /ArgumentInfoV0/optionSpecRequiresValue(_:) | Method | missing body
- Sources/ArgumentParser/Completions/FishCompletionsGenerator.swift | /String/fishEscapeForSingleQuotedString(iterationCount:) | Method | missing body
- Sources/ArgumentParser/Completions/ZshCompletionsGenerator.swift | /CommandInfoV0/argumentActionAndSetupScript(_:) | Method | missing body
- Sources/ArgumentParser/Completions/ZshCompletionsGenerator.swift | /CommandInfoV0/variableName(_:) | Method | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | Struct | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/Value | typeparameter | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(_parsedValue:) | Method | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(from:) | Method | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /ArgumentArrayParsingStrategy | Struct | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /ArgumentArrayParsingStrategy | module | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:) | Method | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:transform:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:transform:) | Method | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:)/T | typeparameter | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:)/T | typeparameter | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:) | Method | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:)/T | typeparameter | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:transform:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:transform:)/T | typeparameter | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:transform:) | Method | ambiguous/not found: 3 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:help:completion:transform:)/T | typeparameter | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:transform:) | Method | ambiguous/not found: 2 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(help:completion:transform:)/T | typeparameter | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument | module | ambiguous/not found: 10 matches
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:parsing:help:completion:) | Method | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(wrappedValue:parsing:help:completion:)/T | typeparameter | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(parsing:help:completion:) | Method | missing body
- Sources/ArgumentParser/Parsable Properties/Argument.swift | /Argument/init(parsing:help:completion:)/T | typeparameter | missing body

Wall: 48.942 s; median replace: 0.016 s; git diff: clean
Left behind: []
