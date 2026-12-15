# c1 — yaml-cpp

Commit: `fce6a3c2ead8ac4146e7f6345f8e34b63f989311` · Tool: tocapu · Date: 2026-12-15T04:29:23Z · OS: windows · Language: cpp · Source: https://github.com/jbeder/yaml-cpp

Files: 31; symbols seen: 482; passed: 377; failed: 0; refused: 105

By kind (passed, failed, refused): {"Class": (9, 0, 0), "Enum": (4, 0, 26), "Function": (84, 0, 15), "Method": (239, 0, 53), "Variable": (6, 0, 0), "field": (1, 0, 1), "module": (34, 0, 10)}

## Failures


## First 50 refusals

- src/convert.cpp | /(anonymous namespace) | module | missing body
- src/emit.cpp | /YAML/operator<< | Function | ambiguous/not found: 2 matches
- src/emit.cpp | /YAML/operator<< | Function | ambiguous/not found: 2 matches
- src/emitfromevents.cpp | /YAML | module | ambiguous/not found: 2 matches
- src/emitfromevents.cpp | /(anonymous namespace) | module | missing body
- src/emitfromevents.cpp | /YAML | module | ambiguous/not found: 2 matches
- src/emitter.cpp | /YAML | module | missing body
- src/emitter.cpp | /YAML/Emitter/Emitter | Method | ambiguous/not found: 2 matches
- src/emitter.cpp | /YAML/Emitter/Emitter | Method | ambiguous/not found: 2 matches
- src/emitter.cpp | /YAML/Emitter/~Emitter | Method | missing body
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitter.cpp | /YAML/Emitter/Write | Method | ambiguous/not found: 10 matches
- src/emitterstate.cpp | /YAML/EmitterState/~EmitterState | Method | missing body
- src/emitterutils.cpp | /YAML/Utils/(anonymous namespace) | module | missing body
- src/exceptions.cpp | /YAML/Exception/~Exception | Method | missing body
- src/exceptions.cpp | /YAML/ParserException/~ParserException | Method | missing body
- src/exceptions.cpp | /YAML/RepresentationException/~RepresentationException | Method | missing body
- src/exceptions.cpp | /YAML/InvalidScalar/~InvalidScalar | Method | missing body
- src/exceptions.cpp | /YAML/KeyNotFound/~KeyNotFound | Method | missing body
- src/exceptions.cpp | /YAML/InvalidNode/~InvalidNode | Method | missing body
- src/exceptions.cpp | /YAML/BadConversion/~BadConversion | Method | missing body
- src/exceptions.cpp | /YAML/BadDereference/~BadDereference | Method | missing body
- src/exceptions.cpp | /YAML/BadSubscript/~BadSubscript | Method | missing body
- src/exceptions.cpp | /YAML/BadPushback/~BadPushback | Method | missing body
- src/exceptions.cpp | /YAML/BadInsert/~BadInsert | Method | missing body
- src/exceptions.cpp | /YAML/EmitterException/~EmitterException | Method | missing body
- src/exceptions.cpp | /YAML/BadStream/~BadStream | Method | missing body
- src/exceptions.cpp | /YAML/BadFile/~BadFile | Method | missing body
- src/exceptions.cpp | /YAML/NonUniqueMapKey/~NonUniqueMapKey | Method | missing body
- src/exp.cpp | /YAML | module | ambiguous/not found: 2 matches
- src/exp.cpp | /YAML | module | ambiguous/not found: 2 matches
- src/exp.cpp | /YAML/Exp/(anonymous namespace) | module | missing body
- src/exp.cpp | /YAML/Exp/Escape | Function | ambiguous/not found: 2 matches
- src/exp.cpp | /YAML/Exp/Escape | Function | ambiguous/not found: 2 matches
- src/fptostring.cpp | /YAML/FpToString | Function | ambiguous/not found: 3 matches
- src/fptostring.cpp | /YAML/FpToString | Function | ambiguous/not found: 3 matches
- src/fptostring.cpp | /YAML/FpToString | Function | ambiguous/not found: 3 matches
- src/node_data.cpp | /YAML/detail/node/m_amount | field | missing body
- src/node_data.cpp | /YAML/detail/node_data/begin | Method | ambiguous/not found: 2 matches
- src/node_data.cpp | /YAML/detail/node_data/begin | Method | ambiguous/not found: 2 matches
- src/node_data.cpp | /YAML/detail/node_data/end | Method | ambiguous/not found: 2 matches
- src/node_data.cpp | /YAML/detail/node_data/end | Method | ambiguous/not found: 2 matches

Wall: 452.975 s; median replace: 1.139 s; git diff: clean
Left behind: []
