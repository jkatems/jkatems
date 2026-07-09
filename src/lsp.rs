use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types as lsp;
use tower_lsp::{Client, LanguageServer, LspService, Server};

use crate::analysis::{
    AnalysisSymbol, CompletionItem, SymbolKind, analyze_source, completions_at, definition_at,
    hover_at, offset_at_position,
};
use crate::diagnostic::{Diagnostic, Severity, Span};

pub async fn run_lsp_server() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(|client| Backend {
        client,
        documents: Arc::new(RwLock::new(HashMap::new())),
    });
    Server::new(stdin, stdout, socket).serve(service).await;
}

#[derive(Debug)]
struct Backend {
    client: Client,
    documents: Arc<RwLock<HashMap<lsp::Url, String>>>,
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: lsp::InitializeParams) -> Result<lsp::InitializeResult> {
        Ok(lsp::InitializeResult {
            capabilities: lsp::ServerCapabilities {
                text_document_sync: Some(lsp::TextDocumentSyncCapability::Kind(
                    lsp::TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(lsp::HoverProviderCapability::Simple(true)),
                completion_provider: Some(lsp::CompletionOptions {
                    resolve_provider: Some(false),
                    trigger_characters: Some(vec![
                        ".".to_string(),
                        "@".to_string(),
                        ":".to_string(),
                    ]),
                    ..lsp::CompletionOptions::default()
                }),
                definition_provider: Some(lsp::OneOf::Left(true)),
                document_symbol_provider: Some(lsp::OneOf::Left(true)),
                ..lsp::ServerCapabilities::default()
            },
            server_info: Some(lsp::ServerInfo {
                name: "jkatems-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: lsp::InitializedParams) {
        self.client
            .log_message(lsp::MessageType::INFO, "Jkatems LSP initialise")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: lsp::DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        self.documents
            .write()
            .await
            .insert(uri.clone(), text.clone());
        self.publish_diagnostics(uri, text).await;
    }

    async fn did_change(&self, params: lsp::DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        let Some(change) = params.content_changes.into_iter().last() else {
            return;
        };
        let text = change.text;
        self.documents
            .write()
            .await
            .insert(uri.clone(), text.clone());
        self.publish_diagnostics(uri, text).await;
    }

    async fn did_close(&self, params: lsp::DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.documents.write().await.remove(&uri);
        self.client.publish_diagnostics(uri, Vec::new(), None).await;
    }

    async fn hover(&self, params: lsp::HoverParams) -> Result<Option<lsp::Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let Some(text) = self.document_text(&uri).await else {
            return Ok(None);
        };
        let offset = offset_at_position(&text, position.line, position.character);
        let Some(contents) = hover_at(&text, offset) else {
            return Ok(None);
        };
        Ok(Some(lsp::Hover {
            contents: lsp::HoverContents::Markup(lsp::MarkupContent {
                kind: lsp::MarkupKind::Markdown,
                value: format!("```jkatems\n{contents}\n```"),
            }),
            range: None,
        }))
    }

    async fn completion(
        &self,
        params: lsp::CompletionParams,
    ) -> Result<Option<lsp::CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;
        let Some(text) = self.document_text(&uri).await else {
            return Ok(None);
        };
        let offset = offset_at_position(&text, position.line, position.character);
        let items = completions_at(&text, offset)
            .into_iter()
            .map(completion_item_to_lsp)
            .collect::<Vec<_>>();
        Ok(Some(lsp::CompletionResponse::Array(items)))
    }

    async fn goto_definition(
        &self,
        params: lsp::GotoDefinitionParams,
    ) -> Result<Option<lsp::GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        let Some(text) = self.document_text(&uri).await else {
            return Ok(None);
        };
        let offset = offset_at_position(&text, position.line, position.character);
        let Some(symbol) = definition_at(&text, offset) else {
            return Ok(None);
        };
        Ok(Some(lsp::GotoDefinitionResponse::Scalar(lsp::Location {
            uri,
            range: span_to_range(symbol.span),
        })))
    }

    async fn document_symbol(
        &self,
        params: lsp::DocumentSymbolParams,
    ) -> Result<Option<lsp::DocumentSymbolResponse>> {
        let uri = params.text_document.uri;
        let Some(text) = self.document_text(&uri).await else {
            return Ok(None);
        };
        let symbols = analyze_source(&text)
            .symbols
            .into_iter()
            .map(|symbol| symbol_to_lsp(&uri, symbol))
            .collect::<Vec<_>>();
        Ok(Some(lsp::DocumentSymbolResponse::Flat(symbols)))
    }
}

impl Backend {
    async fn document_text(&self, uri: &lsp::Url) -> Option<String> {
        self.documents.read().await.get(uri).cloned()
    }

    async fn publish_diagnostics(&self, uri: lsp::Url, text: String) {
        let diagnostics = analyze_source(&text)
            .diagnostics
            .into_iter()
            .map(diagnostic_to_lsp)
            .collect::<Vec<_>>();
        self.client
            .publish_diagnostics(uri, diagnostics, None)
            .await;
    }
}

fn diagnostic_to_lsp(diagnostic: Diagnostic) -> lsp::Diagnostic {
    lsp::Diagnostic {
        range: diagnostic
            .span
            .map(span_to_range)
            .unwrap_or_else(default_range),
        severity: Some(match diagnostic.severity {
            Severity::Error => lsp::DiagnosticSeverity::ERROR,
            Severity::Warning => lsp::DiagnosticSeverity::WARNING,
        }),
        source: Some("jkatems".to_string()),
        message: match diagnostic.hint {
            Some(hint) => format!("{}\nHint: {hint}", diagnostic.message),
            None => diagnostic.message,
        },
        ..lsp::Diagnostic::default()
    }
}

#[allow(deprecated)]
fn symbol_to_lsp(uri: &lsp::Url, symbol: AnalysisSymbol) -> lsp::SymbolInformation {
    lsp::SymbolInformation {
        name: symbol.name,
        kind: symbol_kind_to_lsp(symbol.kind),
        tags: None,
        deprecated: None,
        location: lsp::Location {
            uri: uri.clone(),
            range: span_to_range(symbol.span),
        },
        container_name: None,
    }
}

fn completion_item_to_lsp(item: CompletionItem) -> lsp::CompletionItem {
    lsp::CompletionItem {
        label: item.label,
        detail: Some(item.detail),
        kind: Some(lsp::CompletionItemKind::TEXT),
        ..lsp::CompletionItem::default()
    }
}

fn symbol_kind_to_lsp(kind: SymbolKind) -> lsp::SymbolKind {
    match kind {
        SymbolKind::Function => lsp::SymbolKind::FUNCTION,
        SymbolKind::Variable => lsp::SymbolKind::VARIABLE,
        SymbolKind::Constant => lsp::SymbolKind::CONSTANT,
        SymbolKind::Parameter => lsp::SymbolKind::VARIABLE,
        SymbolKind::Model | SymbolKind::Class => lsp::SymbolKind::CLASS,
        SymbolKind::Type => lsp::SymbolKind::TYPE_PARAMETER,
    }
}

fn span_to_range(span: Span) -> lsp::Range {
    let start = lsp::Position {
        line: span.line.saturating_sub(1) as u32,
        character: span.column.saturating_sub(1) as u32,
    };
    let width = span.end.saturating_sub(span.start).max(1) as u32;
    lsp::Range {
        start,
        end: lsp::Position {
            line: start.line,
            character: start.character + width,
        },
    }
}

fn default_range() -> lsp::Range {
    lsp::Range {
        start: lsp::Position::new(0, 0),
        end: lsp::Position::new(0, 1),
    }
}
