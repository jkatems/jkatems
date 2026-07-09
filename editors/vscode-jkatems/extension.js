const fs = require("fs");
const path = require("path");
const vscode = require("vscode");
const { LanguageClient, TransportKind } = require("vscode-languageclient/node");

let client;

function activate(context) {
  const config = vscode.workspace.getConfiguration("jkatems");
  const configuredPath = config.get("serverPath");
  const serverPath = configuredPath && configuredPath.trim()
    ? configuredPath
    : resolveDefaultServerPath();

  const serverOptions = {
    command: serverPath,
    args: ["lsp"],
    transport: TransportKind.stdio
  };
  const clientOptions = {
    documentSelector: [
      { scheme: "file", language: "jkatems" }
    ],
    synchronize: {
      fileEvents: vscode.workspace.createFileSystemWatcher("**/*.{jk,jkatems}")
    }
  };

  client = new LanguageClient(
    "jkatemsLanguageServer",
    "Jkatems Language Server",
    serverOptions,
    clientOptions
  );
  context.subscriptions.push(client.start());
}

function deactivate() {
  if (!client) {
    return undefined;
  }
  return client.stop();
}

function resolveDefaultServerPath() {
  const folders = vscode.workspace.workspaceFolders || [];
  for (const folder of folders) {
    const candidate = path.join(folder.uri.fsPath, "target", "debug", executableName("jkatems"));
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return executableName("jkatems");
}

function executableName(base) {
  return process.platform === "win32" ? `${base}.exe` : base;
}

module.exports = {
  activate,
  deactivate
};
