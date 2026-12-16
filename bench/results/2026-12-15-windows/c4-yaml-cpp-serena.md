# c4 — yaml-cpp

Commit: `fce6a3c2ead8ac4146e7f6345f8e34b63f989311` · Tool: Serena · Date: 2026-12-15T23:48:19Z · OS: windows · Language: cpp · Source: https://github.com/jbeder/yaml-cpp

Build failures: 0; round trip failures: 2; largest rename: 0 edits in 0 files
Passed: 1; failed: 2; refused: 27; skipped: 140

## Failures

- src/binary.cpp | /YAML/EncodeBase64 | round trip:  M include/yaml-cpp/binary.h
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/IsValidLiteralScalar | round trip: Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)

## First 50 refusals

- src/emitterutils.cpp | /YAML/Utils/WriteTagWithPrefix | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/exp.cpp | /YAML[1]/Exp/AlphaNumeric | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/exp.cpp | /YAML[1]/Exp/Ampersand | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/exp.cpp | /YAML[1]/Exp/EscBreak | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/scantag.cpp | /YAML/ScanTagSuffix | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/stream.cpp | /YAML/UtfIntroState/uis_utf32be_b2 | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/stream.cpp | /YAML/UtfIntroState/uis_utf8_bom2 | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/stream.cpp | /YAML/Utf8Adjust | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/contrib/graphbuilder.cpp | /YAML/GraphBuilderInterface | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/contrib/graphbuilder.cpp | /YAML/BuildGraphOfNextDocument | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/contrib/graphbuilderadapter.cpp | /YAML/Mark | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/IsLower | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/IsUpper | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/ToLower | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/tolower | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/IsEntirely | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/convert.cpp | /(anonymous namespace)/IsFlexibleCase | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emit.cpp | /YAML/Dump | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitter.cpp | /YAML/Binary | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitter.cpp | /YAML/_Null | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitter.cpp | /YAML/GetStringEscapingStyle | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/(anonymous enum)/REPLACEMENT_CHARACTER | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/IsAnchorChar | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/Utf8BytesIndicated | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/IsTrailingByte | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/GetNextCodePointAndAdvance | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace)/WriteCodePoint | Error executing tool rename_symbol: TimeoutError: Request timed out (timeout=55)

Wall: 1677.232 s; median edit: 55.135 s
Left behind: []
