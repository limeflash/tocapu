# c1 — kotlinx-cli

Commit: `32112b630b3f1e01c2b446173410be895d456e5e` · Tool: tocapu · Date: 2026-12-15T04:46:58Z · OS: windows · Language: kotlin · Source: https://github.com/Kotlin/kotlinx-cli

Files: 7; symbols seen: 205; passed: 139; failed: 0; refused: 66

By kind (passed, failed, refused): {"Class": (33, 0, 1), "Enum": (2, 0, 0), "Function": (6, 0, 12), "Interface": (3, 0, 0), "Method": (48, 0, 17), "Struct": (1, 0, 0), "Variable": (1, 0, 26), "field": (45, 0, 5), "impl": (0, 0, 5)}

## Failures


## First 50 refusals

- core/commonMain/src/ArgParser.kt | /Subcommand/name | Variable | missing body
- core/commonMain/src/ArgParser.kt | /Subcommand/actionDescription | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParserResult/commandName | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser | Class | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser/programName | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser/useDefaultHelpShortName | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser/prefixStyle | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser/skipExtraArguments | Variable | missing body
- core/commonMain/src/ArgParser.kt | /ArgParser/subcommands | field | ambiguous/not found: 2 matches
- core/commonMain/src/ArgParser.kt | /ArgParser/subcommands | Method | ambiguous/not found: 2 matches
- core/commonMain/src/ArgParser.kt | /ArgParser/parse | Method | ambiguous/not found: 2 matches
- core/commonMain/src/ArgParser.kt | /ArgParser/parse | Method | ambiguous/not found: 2 matches
- core/commonMain/src/ArgType.kt | /ArgType/hasParameter | Variable | missing body
- core/commonMain/src/ArgType.kt | /ArgType/impl Boolean | impl | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Boolean/description | field | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Boolean/convert | Method | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl String | impl | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl String/description | field | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl String/convert | Method | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Int | impl | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Int/description | field | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Int/convert | Method | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Double | impl | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Double/description | field | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Double/convert | Method | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Companion | impl | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/impl Companion/Choice | Method | ambiguous/not found: 0 matches
- core/commonMain/src/ArgType.kt | /ArgType/Choice/toVariant | Variable | missing body
- core/commonMain/src/ArgType.kt | /ArgType/Choice/variantToString | Variable | missing body
- core/commonMain/src/ArgType.kt | /ArgType/Choice/<class initializer> | Method | missing body
- core/commonMain/src/ArgumentValues.kt | /ParsingValue/descriptor | Variable | missing body
- core/commonMain/src/ArgumentValues.kt | /ArgumentMultipleValues/<class initializer> | Method | missing body
- core/commonMain/src/Arguments.kt | /CLIEntityWrapper/entity | Variable | missing body
- core/commonMain/src/Arguments.kt | /CLIEntity/delegate | Variable | missing body
- core/commonMain/src/Arguments.kt | /CLIEntity/owner | Variable | missing body
- core/commonMain/src/Arguments.kt | /SingleArgument/<class initializer> | Method | missing body
- core/commonMain/src/Arguments.kt | /SingleNullableArgument/<class initializer> | Method | missing body
- core/commonMain/src/Arguments.kt | /MultipleArgument/<class initializer> | Method | missing body
- core/commonMain/src/Arguments.kt | /default | Function | ambiguous/not found: 2 matches
- core/commonMain/src/Arguments.kt | /default | Function | ambiguous/not found: 2 matches
- core/commonMain/src/Arguments.kt | /optional | Function | ambiguous/not found: 2 matches
- core/commonMain/src/Arguments.kt | /optional | Function | ambiguous/not found: 2 matches
- core/commonMain/src/Descriptors.kt | /Descriptor/type | Variable | missing body
- core/commonMain/src/Descriptors.kt | /Descriptor/fullName | Variable | missing body
- core/commonMain/src/Descriptors.kt | /Descriptor/description | Variable | missing body
- core/commonMain/src/Descriptors.kt | /Descriptor/defaultValue | Variable | missing body
- core/commonMain/src/Descriptors.kt | /Descriptor/required | Variable | missing body
- core/commonMain/src/Descriptors.kt | /Descriptor/deprecatedWarning | Variable | missing body
- core/commonMain/src/Descriptors.kt | /OptionDescriptor/optionFullFormPrefix | Variable | missing body
- core/commonMain/src/Descriptors.kt | /OptionDescriptor/optionShortFromPrefix | Variable | missing body

Wall: 65.134 s; median replace: 0.295 s; git diff: clean
Left behind: []
