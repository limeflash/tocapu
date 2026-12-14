# c1 — flask

Commit: `49943b5a94413a530761350f04e896f76e8d620e` · Tool: tocapu · Date: 2026-12-14T20:56:13Z · OS: windows · Language: python · Source: https://github.com/pallets/flask

Files: 24; symbols seen: 665; passed: 411; failed: 0; refused: 254

By kind (passed, failed, refused): {"Class": (49, 0, 4), "Constant": (0, 0, 7), "Function": (95, 0, 0), "Method": (267, 0, 0), "Variable": (0, 0, 243)}

## Failures


## First 50 refusals

- src/flask/app.py | /T_shell_context_processor | Variable | missing body
- src/flask/app.py | /T_teardown | Variable | missing body
- src/flask/app.py | /T_template_filter | Variable | missing body
- src/flask/app.py | /T_template_global | Variable | missing body
- src/flask/app.py | /T_template_test | Variable | missing body
- src/flask/app.py | /F | Constant | missing body
- src/flask/app.py | /Flask | Class | missing body
- src/flask/app.py | /Flask/default_config | Variable | missing body
- src/flask/app.py | /Flask/request_class | Variable | missing body
- src/flask/app.py | /Flask/response_class | Variable | missing body
- src/flask/app.py | /Flask/session_interface | Variable | missing body
- src/flask/app.py | /Flask/cli | Variable | missing body
- src/flask/app.py | /Flask/debug | Variable | missing body
- src/flask/app.py | /Flask/_got_first_request | Variable | missing body
- src/flask/blueprints.py | /Blueprint/cli | Variable | missing body
- src/flask/cli.py | /version_option | Variable | missing body
- src/flask/cli.py | /ScriptInfo/app_import_path | Variable | missing body
- src/flask/cli.py | /ScriptInfo/create_app | Variable | missing body
- src/flask/cli.py | /ScriptInfo/data | Variable | missing body
- src/flask/cli.py | /ScriptInfo/set_debug_flag | Variable | missing body
- src/flask/cli.py | /ScriptInfo/load_dotenv_defaults | Variable | missing body
- src/flask/cli.py | /ScriptInfo/_loaded_app | Variable | missing body
- src/flask/cli.py | /pass_script_info | Variable | missing body
- src/flask/cli.py | /F | Constant | missing body
- src/flask/cli.py | /_app_option | Variable | missing body
- src/flask/cli.py | /_debug_option | Variable | missing body
- src/flask/cli.py | /_env_file_option | Variable | missing body
- src/flask/cli.py | /FlaskGroup/create_app | Variable | missing body
- src/flask/cli.py | /FlaskGroup/load_dotenv | Variable | missing body
- src/flask/cli.py | /FlaskGroup/set_debug_flag | Variable | missing body
- src/flask/cli.py | /FlaskGroup/_loaded_plugin_commands | Variable | missing body
- src/flask/cli.py | /CertParamType/name | Variable | missing body
- src/flask/cli.py | /CertParamType/path_type | Variable | missing body
- src/flask/cli.py | /cli | Variable | missing body
- src/flask/config.py | /T | Constant | missing body
- src/flask/config.py | /ConfigAttribute/__name__ | Variable | missing body
- src/flask/config.py | /ConfigAttribute/get_converter | Variable | missing body
- src/flask/config.py | /Config/root_path | Variable | missing body
- src/flask/ctx.py | /_sentinel | Variable | missing body
- src/flask/ctx.py | /F | Constant | missing body
- src/flask/ctx.py | /AppContext/app | Variable | missing body
- src/flask/ctx.py | /AppContext/g | Variable | missing body
- src/flask/ctx.py | /AppContext/url_adapter | Variable | missing body
- src/flask/ctx.py | /AppContext/_request | Variable | missing body
- src/flask/ctx.py | /AppContext/_session | Variable | missing body
- src/flask/ctx.py | /AppContext/_flashes | Variable | missing body
- src/flask/ctx.py | /AppContext/_after_request_functions | Variable | missing body
- src/flask/ctx.py | /AppContext/_cv_token | Variable | missing body
- src/flask/ctx.py | /AppContext/_push_count | Variable | missing body
- src/flask/debughelpers.py | /DebugFilesKeyError/msg | Variable | missing body

Wall: 12.855 s; median replace: 0.018 s; git diff: clean
Left behind: []
