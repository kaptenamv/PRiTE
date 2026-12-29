const vscode = require('vscode');

function activate(context) {
  const runCommand = vscode.commands.registerCommand('prite.run', () => {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'prite') {
      vscode.window.showErrorMessage('Open a .prite file first.');
      return;
    }
    editor.document.save().then(() => {
      const file = editor.document.fileName;
      const terminal = vscode.window.createTerminal('PRiTE');
      terminal.show();
      terminal.sendText(`prite run "${file}"`);
    });
  });
  context.subscriptions.push(runCommand);
}

function deactivate() {}

module.exports = { activate, deactivate };
