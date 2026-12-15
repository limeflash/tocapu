# c3 — flask

Commit: `49943b5a94413a530761350f04e896f76e8d620e` · Tool: Serena · Date: 2026-12-15T02:48:30Z · OS: windows · Language: python · Source: https://github.com/pallets/flask

Before passed/failed/refused: [48, 2, 0]; after: [46, 0, 4]; oracle start disagreements: 0
build: baseline exit Some(0), errors 0; edited exit Some(0), errors 0
build: same
Passed: 94; failed: 2; refused: 4; skipped: 3

## Failures

- src/flask/app.py | /add_ctx | declaration is not before comments: OK
- src/flask/app.py | /remove_ctx | declaration is not before comments: OK

## First 50 refusals

- src/flask/cli.py | /F | Error executing tool insert_after_symbol: ValueError: Cannot insert after this symbol (not a function, class or method): LanguageServerSymbol[name='F', kind='Constant', num_children=0]. Consider using insert_before_symbol instead.
- src/flask/ctx.py | /F | Error executing tool insert_after_symbol: ValueError: Cannot insert after this symbol (not a function, class or method): LanguageServerSymbol[name='F', kind='Constant', num_children=0]. Consider using insert_before_symbol instead.
- src/flask/sansio/scaffold.py | /F | Error executing tool insert_after_symbol: ValueError: Cannot insert after this symbol (not a function, class or method): LanguageServerSymbol[name='F', kind='Constant', num_children=0]. Consider using insert_before_symbol instead.
- src/flask/app.py | /F | Error executing tool insert_after_symbol: ValueError: Cannot insert after this symbol (not a function, class or method): LanguageServerSymbol[name='F', kind='Constant', num_children=0]. Consider using insert_before_symbol instead.

Wall: 36.242 s; median edit: 0.104 s
Left behind: []
