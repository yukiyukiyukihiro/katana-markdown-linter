import { mkdtemp, rm, writeFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import * as path from 'node:path';
import { execFileSync } from 'node:child_process';
import { runTests } from '@vscode/test-electron';

async function main(): Promise<void> {
    // macOS のソケット名は103バイトまで。検証用の深い TMPDIR では VS Code が起動できない。
    const parent = process.platform === 'darwin' ? '/tmp' : tmpdir();
    const temporaryRoot = await mkdtemp(path.join(parent, 'kml-v-'));
    try {
        await runExtensionTests(temporaryRoot);
    } finally {
        await rm(temporaryRoot, { recursive: true, force: true });
    }
}

async function runExtensionTests(temporaryRoot: string): Promise<void> {
    const workspace = path.join(temporaryRoot, 'workspace');
    const data = path.join(temporaryRoot, 'profile');
    await mkdir(workspace, { recursive: true });
    await mkdir(path.join(data, 'User'), { recursive: true });
    await writeFile(path.join(data, 'User', 'settings.json'), JSON.stringify({
        'chat.disableAIFeatures': true,
        'telemetry.telemetryLevel': 'off',
        'workbench.startupEditor': 'none'
    }));
    const repositoryRoot = path.resolve(__dirname, '../../../..');
    const kmlName = process.platform === 'win32' ? 'kml.exe' : 'kml';
    const kml = path.join(repositoryRoot, 'target/debug', kmlName);
    const extensionDir = process.argv.find(value => value.startsWith('--extension-dir='))?.slice('--extension-dir='.length)
        || path.resolve(__dirname, '../..');
    const version = execFileSync(kml, ['--version'], { encoding: 'utf8' }).trim();
    await writeFile(path.join(workspace, '.markdownlint.json'), '{"default":false,"MD018":true}\n');
    await writeFile(path.join(workspace, 'sample.md'), '#Title\n');
    await mkdir(path.join(workspace, '.vscode'), { recursive: true });
    await writeFile(path.join(workspace, '.vscode/settings.json'), JSON.stringify({
        'kml.executablePath': kml
    }));
    console.log(`kml=${kml} version=${version} extension=${extensionDir}`);
    process.env.PATH = `${path.dirname(kml)}${path.delimiter}${process.env.PATH || ''}`;
    process.env.TMPDIR = temporaryRoot;
    await runTests({
        version: 'stable',
        extensionDevelopmentPath: extensionDir,
        extensionTestsPath: path.resolve(__dirname, 'suite/index'),
        launchArgs: [
            '--disable-extensions', '--disable-gpu', '--disable-telemetry',
            '--user-data-dir=' + data, '--extensions-dir=' + path.join(temporaryRoot, 'extensions'),
            workspace
        ]
    });
}

main().catch((error: unknown) => {
    console.error('Failed to run VS Code extension tests', error);
    process.exitCode = 1;
});
