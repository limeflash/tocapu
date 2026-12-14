# c5 — flask

Commit: `49943b5a94413a530761350f04e896f76e8d620e` · Tool: tocapu · Date: 2026-12-14T13:59:21Z · OS: windows · Language: python · Source: https://github.com/pallets/flask

Left behind: []

## Cold references

| Symbol | Seconds | Equals loaded | Equals oracle |
|---|---:|---|---|
| src/flask/app.py /Flask/async_to_sync | 1.302 | true | false |
Left behind: []
| src/flask/app.py /Flask/do_teardown_request | 1.263 | true | true |
Left behind: []
| src/flask/app.py /Flask/log_exception | 1.277 | true | true |
Left behind: []

Passed: 40; failed: 10; refused: 0; eligible candidates: 175; median references: 0.013 s
Removed: uniqueness 162; name length/shape 118; bindings 41; quotes 134; fewer than two lines 16

## Failures

- src/flask/app.py | /Flask/async_to_sync | missing: src/flask/app.py:1129:             result = app.async_to_sync(func)(*args, **kwargs) ; src/flask/app.py:1137:             from asgiref.sync import async_to_sync as asgiref_async_to_sync | extra: 
- src/flask/cli.py | /FlaskGroup/make_context | missing: src/flask/cli.py:676:         return super().make_context(info_name, args, parent=parent, **extra) | extra: 
- src/flask/config.py | /Config/from_envvar | missing: src/flask/config.py:78:         app.config.from_envvar('YOURAPPLICATION_SETTINGS') | extra: 
- src/flask/ctx.py | /has_app_context | missing: src/flask/ctx.py:241:         from flask import has_app_context, g ; src/flask/ctx.py:243:         if has_app_context(): | extra: 
- src/flask/helpers.py | /get_template_attribute | missing: src/flask/helpers.py:315:         hello = get_template_attribute('_cider.html', 'hello') | extra: 
- src/flask/sansio/app.py | /App/extensions | missing: src/flask/app.py:131:         on the filesystem, can be used by extensions to improve debugging ; src/flask/app.py:147:         painful.  Certain extensions can make assumptions based on the ; src/flask/sansio/app.py:83:         on the filesystem, can be used by extensions to improve debugging ; src/flask/sansio/app.py:99:         painful.  Certain extensions can make assumptions based on the ; src/flask/sansio/app.py:197:     #: Flask extensions (and in the future probably also Flask itself). ; src/flask/sansio/app.py:377:         #: a place where extensions can store application specific state.  For ; src/flask/sessions.py:144:     #: This can be used by Flask extensions to make a decision in regards | extra: 
- src/flask/templating.py | /render_template | missing: src/flask/app.py:610:             Context keys passed to ``render_template`` are not overwritten. ; src/flask/app.py:618:         # The values passed to render_template take precedence. Keep a ; src/flask/helpers.py:161:             return render_template('index.html', foo=42) ; src/flask/helpers.py:166:             response = make_response(render_template('index.html', foo=42)) ; src/flask/helpers.py:174:         response = make_response(render_template('not_found.html'), 404) | extra: 
- src/flask/testing.py | /FlaskClient/session_transaction | missing: src/flask/testing.py:146:             with client.session_transaction() as session: | extra: 
- src/flask/wrappers.py | /Request/max_content_length | missing: src/flask/wrappers.py:84:             return super().max_content_length | extra: 
- src/flask/wrappers.py | /Request/url_rule | missing: src/flask/wrappers.py:35:     #: a before/after handler (``request.url_rule.methods``) etc. | extra: 

## Refusals

