import * as assert from 'assert';
import * as vscode from 'vscode';
import * as path from 'node:path';
import { extractKmlVersion, getVersionLine, isCompatible } from '../../extension';

const extensionId = 'HiroyukiFuruno.vscode-katana-markdown-linter';

export async function run(): Promise<void> {
    const extension = vscode.extensions.getExtension(extensionId);
    assert.ok(extension, 'Extension should be present.');

    await extension.activate();
    assert.strictEqual(extension.isActive, true, 'Extension should activate.');

    assert.strictEqual(extractKmlVersion('0.18.3'), '0.18.3');
    assert.strictEqual(extractKmlVersion('kml 0.18.3'), '0.18.3');
    assert.strictEqual(extractKmlVersion('katana-markdown-linter 0.18.3'), '0.18.3');
    assert.strictEqual(extractKmlVersion('not a version'), null);

    assert.strictEqual(extractKmlVersion('failure 0.18.3'), null);
    const extensionVersion = String(extension.packageJSON.version);
    const versionLine = getVersionLine(extensionVersion);
    assert.ok(versionLine, 'Extension package version should have a major and minor version.');
    assert.strictEqual(isCompatible(extensionVersion, extensionVersion), true);
    assert.strictEqual(isCompatible(`kml ${versionLine}.0`, extensionVersion), true);
    assert.strictEqual(isCompatible('invalid', extensionVersion), false);

    const [major, minor] = versionLine.split('.').map(Number);
    assert.strictEqual(isCompatible(`${major}.${minor + 1}.0`, extensionVersion), false);
    if (minor > 0) {
        assert.strictEqual(isCompatible(`${major}.${minor - 1}.10`, extensionVersion), false);
    }
    await runLspIntegration();
    console.log('KML integration passed: diagnostics, safe fix, formatting and configuration reload.');
}

async function runLspIntegration(): Promise<void> {
    const folder = vscode.workspace.workspaceFolders?.[0];
    assert.ok(folder, 'The isolated integration workspace should be open.');
    const document = await vscode.workspace.openTextDocument(vscode.Uri.joinPath(folder.uri, 'sample.md'));
    await vscode.window.showTextDocument(document);
    await waitForDiagnostics(document.uri, diagnostics => diagnostics.some(item => item.code === 'MD018'));
    const diagnostics = vscode.languages.getDiagnostics(document.uri);
    assert.ok(diagnostics.some(item => item.code === 'MD018'), 'LSP should publish MD018.');

    const actions = await vscode.commands.executeCommand<vscode.CodeAction[]>(
        'vscode.executeCodeActionProvider', document.uri, new vscode.Range(0, 0, 0, 6));
    const quickFix = actions.find(action => action.kind?.value === vscode.CodeActionKind.QuickFix.value
        && action.title.includes('MD018'));
    assert.ok(quickFix?.edit, 'LSP should provide a safe MD018 quick fix.');
    await vscode.workspace.applyEdit(quickFix.edit);
    assert.strictEqual(document.getText(), '# Title\n', 'Quick fix should edit the heading text.');

    const replacement = new vscode.WorkspaceEdit();
    replacement.replace(document.uri, new vscode.Range(
        document.positionAt(0), document.positionAt(document.getText().length)), '# Title\n\ntext');
    await vscode.workspace.applyEdit(replacement);
    const formattingEdits = await vscode.commands.executeCommand<vscode.TextEdit[]>(
        'vscode.executeFormatDocumentProvider', document.uri, { tabSize: 2, insertSpaces: true });
    assert.ok(formattingEdits?.length, 'LSP should provide formatting edits.');
    const formatEdit = new vscode.WorkspaceEdit();
    formatEdit.set(document.uri, formattingEdits);
    await vscode.workspace.applyEdit(formatEdit);
    assert.ok(document.getText().endsWith('\n'), 'Formatting should normalize the terminal newline.');

    const invalid = new vscode.WorkspaceEdit();
    invalid.replace(document.uri, new vscode.Range(
        document.positionAt(0), document.positionAt(document.getText().length)), '#Title\n');
    await vscode.workspace.applyEdit(invalid);
    await waitForDiagnostics(document.uri, current => current.some(item => item.code === 'MD018'));
    await document.save();
    const configUri = vscode.Uri.joinPath(folder.uri, '.markdownlint.json');
    const configDocument = await vscode.workspace.openTextDocument(configUri);
    const configEdit = new vscode.WorkspaceEdit();
    configEdit.replace(configUri, new vscode.Range(
        configDocument.positionAt(0), configDocument.positionAt(configDocument.getText().length)),
        '{"default":false,"MD018":false}\n');
    await vscode.workspace.applyEdit(configEdit);
    await configDocument.save();
    await vscode.commands.executeCommand('workbench.action.closeActiveEditor');
    const reopened = await vscode.workspace.openTextDocument(document.uri);
    await vscode.window.showTextDocument(reopened);
    const savedConfig = Buffer.from(await vscode.workspace.fs.readFile(configUri)).toString('utf8');
    assert.ok(savedConfig.includes('"MD018":false'), 'Configuration edit should be saved.');
    const refresh = new vscode.WorkspaceEdit();
    refresh.replace(reopened.uri, new vscode.Range(
        reopened.positionAt(0), reopened.positionAt(reopened.getText().length)), '#Title\n');
    await vscode.workspace.applyEdit(refresh);
    const refreshedActions = await vscode.commands.executeCommand<vscode.CodeAction[]>(
        'vscode.executeCodeActionProvider', reopened.uri, new vscode.Range(0, 0, 0, 6));
    assert.ok(!refreshedActions.some(action => action.title.includes('MD018')),
        'Configuration changes should disable MD018 quick fixes.');
}

async function waitForDiagnostics(
    uri: vscode.Uri,
    predicate: (diagnostics: readonly vscode.Diagnostic[]) => boolean,
): Promise<void> {
    const current = vscode.languages.getDiagnostics(uri);
    if (predicate(current)) return;
    await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => {
            clearInterval(poll);
            disposable.dispose();
            reject(new Error(`Timed out waiting for diagnostics for ${path.basename(uri.fsPath)}`));
        }, 10000);
        const poll = setInterval(() => {
            const diagnostics = vscode.languages.getDiagnostics(uri);
            if (!predicate(diagnostics)) return;
            clearTimeout(timer);
            clearInterval(poll);
            disposable.dispose();
            resolve();
        }, 100);
        const disposable = vscode.languages.onDidChangeDiagnostics(event => {
            if (!event.uris.some(item => item.toString() === uri.toString())) return;
            const diagnostics = vscode.languages.getDiagnostics(uri);
            if (!predicate(diagnostics)) return;
            clearTimeout(timer);
            clearInterval(poll);
            disposable.dispose();
            resolve();
        });
    });
}
