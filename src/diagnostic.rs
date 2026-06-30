use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self {
            start,
            end,
            line,
            column,
        }
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
            line: self.line,
            column: self.column,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Option<Span>,
    pub message: String,
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn error(span: Option<Span>, message: impl Into<String>, hint: Option<&str>) -> Self {
        Self {
            severity: Severity::Error,
            span,
            message: message.into(),
            hint: hint.map(str::to_string),
        }
    }

    pub fn warning(span: Option<Span>, message: impl Into<String>, hint: Option<&str>) -> Self {
        Self {
            severity: Severity::Warning,
            span,
            message: message.into(),
            hint: hint.map(str::to_string),
        }
    }

    pub fn render(&self, file_name: Option<&str>) -> String {
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };

        let location = match (file_name, self.span) {
            (Some(file_name), Some(span)) => {
                format!("{file_name}:{}:{}: ", span.line, span.column)
            }
            (None, Some(span)) => format!("{}:{}: ", span.line, span.column),
            (Some(file_name), None) => format!("{file_name}: "),
            (None, None) => String::new(),
        };

        match &self.hint {
            Some(hint) => format!("{location}{severity}: {}\n  hint: {hint}", self.message),
            None => format!("{location}{severity}: {}", self.message),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(None))
    }
}

#[derive(Default)]
pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error(&mut self, span: Option<Span>, message: impl Into<String>, hint: Option<&str>) {
        self.diagnostics
            .push(Diagnostic::error(span, message, hint));
    }

    pub fn warning(&mut self, span: Option<Span>, message: impl Into<String>, hint: Option<&str>) {
        self.diagnostics
            .push(Diagnostic::warning(span, message, hint));
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }

    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }

    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    pub fn warnings(self) -> Vec<Diagnostic> {
        self.diagnostics
            .into_iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Warning)
            .collect()
    }
}
