import os
import re
import sys
import tomllib

def verify_zed_extension(extension_path, expected_version=None):
    if not os.path.exists(extension_path):
        print(f"Extension path not found: {extension_path}")
        sys.exit(1)

    extension_toml_path = os.path.join(extension_path, 'extension.toml')
    if not os.path.exists(extension_toml_path):
        print(f"extension.toml not found in {extension_path}")
        sys.exit(1)

    with open(extension_toml_path, 'rb') as extension_toml:
        try:
            config = tomllib.load(extension_toml)
        except tomllib.TOMLDecodeError as error:
            print(f"Failed to parse extension.toml: {error}")
            sys.exit(1)

    print(f"Verifying Zed extension: {config.get('name')}@{config.get('version')}")

    required_fields = ['id', 'name', 'version', 'schema_version', 'description',
                       'language_servers']
    for field in required_fields:
        if field not in config:
            print(f"Missing required field in extension.toml: {field}")
            sys.exit(1)

    if not isinstance(config['id'], str) or not config['id'].strip():
        print('extension.toml id must be a non-empty string')
        sys.exit(1)
    if not isinstance(config['name'], str) or not config['name'].strip():
        print('extension.toml name must be a non-empty string')
        sys.exit(1)
    if not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*', config['id']):
        print('extension.toml id must be kebab-case')
        sys.exit(1)
    if any(word in config['id'].split('-') for word in ('zed', 'extension')):
        print('extension.toml id must not contain zed or extension')
        sys.exit(1)
    if not isinstance(config['schema_version'], int):
        print('extension.toml schema_version must be an integer')
        sys.exit(1)
    if config.get('schema_version') < 1:
        print('extension.toml schema_version must be 1 or greater')
        sys.exit(1)

    if expected_version and config['version'] != expected_version.removeprefix('v'):
        print(f"extension.toml version must be {expected_version}")
        sys.exit(1)

    language_servers = config['language_servers']
    if not isinstance(language_servers, dict) or set(language_servers) != {'kml'}:
        print('extension.toml must declare exactly the kml language server')
        sys.exit(1)
    server = language_servers['kml']
    if not isinstance(server, dict) or server.get('languages') != ['Markdown']:
        print('kml language server must target the built-in Markdown language')
        sys.exit(1)

    if 'enabled' in config and not isinstance(config['enabled'], bool):
        print('extension.toml enabled must be a boolean when present')
        sys.exit(1)

    license_path = os.path.join(extension_path, 'LICENSE')
    if not os.path.isfile(license_path):
        print(f'LICENSE not found in {extension_path}')
        sys.exit(1)
    with open(license_path, encoding='utf-8') as license_file:
        if not license_file.read(200).startswith('MIT License'):
            print('Zed extension license must be an accepted MIT license')
            sys.exit(1)

    source_path = os.path.join(extension_path, 'src', 'lib.rs')
    if not os.path.isfile(source_path):
        print(f'src/lib.rs not found in {extension_path}')
        sys.exit(1)
    with open(source_path, encoding='utf-8') as source_file:
        source = source_file.read()
    for marker in ('fn language_server_command', 'zed::register_extension!'):
        if marker not in source:
            print(f'src/lib.rs is missing required extension capability: {marker}')
            sys.exit(1)

    print("Zed extension verification passed.")

if __name__ == "__main__":
    target_dir = sys.argv[1] if len(sys.argv) > 1 else 'editors/zed'
    expected_version = sys.argv[2] if len(sys.argv) > 2 else None
    verify_zed_extension(target_dir, expected_version)
