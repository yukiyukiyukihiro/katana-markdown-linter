const fs = require('fs');
const os = require('os');
const path = require('path');
const childProcess = require('child_process');

function fail(message) {
    console.error(message);
    process.exit(1);
}

function parseJson(filePath) {
    try {
        return JSON.parse(fs.readFileSync(filePath, 'utf8'));
    } catch (error) {
        fail(`Failed to parse JSON: ${filePath}: ${error.message}`);
    }
}

function verifyRuntimeDependency(extensionRoot) {
    try {
        const resolved = require.resolve('vscode-languageclient/node', { paths: [extensionRoot] });
        if (!resolved.startsWith(fs.realpathSync(extensionRoot) + path.sep)) {
            fail('VSIX resolved vscode-languageclient outside the package');
        }
    } catch (error) {
        fail(`Runtime dependency vscode-languageclient is not packaged: ${error.message}`);
    }
}

function verifyVSCodeExtension(extensionPath, vsixPath) {
    if (!fs.existsSync(extensionPath)) {
        fail(`Extension path not found: ${extensionPath}`);
    }

    const packageJsonPath = path.join(extensionPath, 'package.json');
    if (!fs.existsSync(packageJsonPath)) {
        fail(`package.json not found in ${extensionPath}`);
    }

    const packageJson = parseJson(packageJsonPath);
    console.log(`Verifying VS Code extension: ${packageJson.name}@${packageJson.version}`);

    const requiredFields = ['name', 'version', 'publisher', 'engines', 'main', 'contributes'];
    for (const field of requiredFields) {
        if (!packageJson[field]) {
            fail(`Missing required field in package.json: ${field}`);
        }
    }

    if (!packageJson.engines.vscode) {
        fail('Missing required field in package.json.engines: vscode');
    }

    if (packageJson.publisher !== 'HiroyukiFuruno') {
        fail(`Unexpected publisher: ${packageJson.publisher}`);
    }

    if (packageJson.name !== 'vscode-katana-markdown-linter') {
        fail(`Unexpected extension name: ${packageJson.name}`);
    }

    for (const file of ['README.md', 'LICENSE']) {
        if (!fs.existsSync(path.join(extensionPath, file))) {
            fail(`Required extension file not found: ${file}`);
        }
    }

    // Main entry point check (usually out/extension.js)
    // Note: This check assumes the extension has been compiled.
    const mainPath = path.join(extensionPath, packageJson.main);
    if (!fs.existsSync(mainPath)) {
        fail(`Main entry point not found: ${mainPath}. Did you run npm run compile?`);
    }

    if (vsixPath) {
        if (!fs.existsSync(vsixPath)) {
            fail(`VSIX not found: ${vsixPath}`);
        }
        const entries = childProcess
            .execFileSync('unzip', ['-Z1', vsixPath], { encoding: 'utf8' })
            .split('\n')
            .filter(Boolean);
        const entrySet = new Set(entries.map((entry) => entry.toLowerCase()));
        const requiredEntries = [
            'extension/package.json',
            'extension/readme.md',
            'extension/license.txt',
            `extension/${packageJson.main.replace(/^\.\//, '')}`,
        ];
        for (const entry of requiredEntries) {
            if (!entrySet.has(entry.toLowerCase())) {
                fail(`VSIX is missing required entry: ${entry}`);
            }
        }
        const extractedRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'kml-vsix-'));
        try {
            childProcess.execFileSync('unzip', ['-q', vsixPath, '-d', extractedRoot]);
            const packaged = path.join(extractedRoot, 'extension');
            verifyRuntimeDependency(packaged);
            if (process.argv.includes('--test-extension')) {
                childProcess.execFileSync(process.execPath, [
                    './out/test/runTest.js', '--extension-dir=' + packaged
                ], { cwd: extensionPath, stdio: 'inherit' });
            }
        } finally {
            fs.rmSync(extractedRoot, { recursive: true, force: true });
        }
        console.log(`VSIX verification passed: ${vsixPath}`);
    }

    console.log('VS Code extension verification passed.');
}

const targetDir = process.argv[2] || 'editors/vscode';
verifyVSCodeExtension(targetDir, process.argv[3]);
