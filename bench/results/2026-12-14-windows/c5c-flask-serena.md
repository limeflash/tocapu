# c5 — flask

Commit: `49943b5a94413a530761350f04e896f76e8d620e` · Tool: Serena · Date: 2026-12-14T14:02:41Z · OS: windows · Language: python · Source: https://github.com/pallets/flask

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/flask/app.py /Flask/async_to_sync | 6.650 | true | false |
Left behind: []
| src/flask/app.py /Flask/do_teardown_request | 3.654 | true | true |
Left behind: []
| src/flask/app.py /Flask/handle_user_exception | 6.040 | true | true |
Left behind: []

Passed: 43; failed: 7; refused: 0; eligible candidates: 157; median references: 0.165 s
Removed: uniqueness 117; name length/shape 87; bindings 17; quotes 93; fewer than two lines 11

## Failures

- src/flask/app.py | /Flask/async_to_sync | missing: src/flask/app.py:1129:             result = app.async_to_sync(func)(*args, **kwargs) ; src/flask/app.py:1137:             from asgiref.sync import async_to_sync as asgiref_async_to_sync | extra: 
- src/flask/cli.py | /FlaskGroup/make_context | missing: src/flask/cli.py:676:         return super().make_context(info_name, args, parent=parent, **extra) | extra: 
- src/flask/config.py | /Config/get_namespace | missing: src/flask/config.py:332:             image_store_config = app.config.get_namespace('IMAGE_STORE_') | extra: 
- src/flask/ctx.py | /has_app_context | missing: src/flask/ctx.py:241:         from flask import has_app_context, g ; src/flask/ctx.py:243:         if has_app_context(): | extra: 
- src/flask/templating.py | /DispatchingJinjaLoader/get_source | missing: src/flask/templating.py:73:                 rv = loader.get_source(environment, template) ; src/flask/templating.py:93:                 return loader.get_source(environment, template) | extra: 
- src/flask/wrappers.py | /Request/_load_form_data | missing: src/flask/wrappers.py:198:         super()._load_form_data() | extra: 
- src/flask/wrappers.py | /Request/on_json_loading_failed | missing: src/flask/wrappers.py:214:             return super().on_json_loading_failed(e) | extra: 

## Refusals

