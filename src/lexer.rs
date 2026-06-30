use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};
use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    source: &'a str,
    chars: Vec<(usize, char)>,
    current: usize,
    line: usize,
    column: usize,
    diagnostics: DiagnosticBag,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().collect(),
            current: 0,
            line: 1,
            column: 1,
            diagnostics: DiagnosticBag::new(),
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, Vec<Diagnostic>> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            self.skip_whitespace_and_comments();

            if self.is_at_end() {
                break;
            }

            match self.next_token() {
                Some(token) => tokens.push(token),
                None => {
                    self.advance();
                }
            }
        }

        let eof_position = self.source.len();
        tokens.push(Token::new(
            TokenKind::Eof,
            Span::new(eof_position, eof_position, self.line, self.column),
        ));

        if self.diagnostics.has_errors() {
            Err(self.diagnostics.into_vec())
        } else {
            Ok(tokens)
        }
    }

    fn next_token(&mut self) -> Option<Token> {
        let (start, start_line, start_column) = self.location();
        let ch = self.advance()?;

        let kind = match ch {
            ':' => TokenKind::Colon,
            ';' => TokenKind::Semicolon,
            ',' => TokenKind::Comma,
            '.' => TokenKind::Dot,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '<' => {
                if self.match_char('=') {
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                }
            }
            '>' => {
                if self.match_char('=') {
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                }
            }
            '=' => {
                if self.match_char('=') {
                    TokenKind::EqualEqual
                } else {
                    TokenKind::Assign
                }
            }
            '!' => {
                if self.match_char('=') {
                    TokenKind::BangEqual
                } else {
                    self.diagnostics.error(
                        Some(Span::new(
                            start,
                            self.byte_position(),
                            start_line,
                            start_column,
                        )),
                        "caractere ! invalide",
                        Some("utilise != pour une comparaison d'inegalite"),
                    );
                    return None;
                }
            }
            '+' => TokenKind::Plus,
            '-' => {
                if self.match_char('>') {
                    TokenKind::Arrow
                } else {
                    TokenKind::Minus
                }
            }
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '@' => TokenKind::At,
            '"' => return Some(self.string_token(start, start_line, start_column)),
            '\'' => return Some(self.char_token(start, start_line, start_column)),
            ch if ch.is_ascii_digit() => {
                return Some(self.number_token(start, start_line, start_column));
            }
            ch if is_identifier_start(ch) => {
                return Some(self.identifier_token(start, start_line, start_column));
            }
            ch => {
                self.diagnostics.error(
                    Some(Span::new(
                        start,
                        self.byte_position(),
                        start_line,
                        start_column,
                    )),
                    format!("caractere inattendu `{ch}`"),
                    Some("verifie la syntaxe officielle Jkatems"),
                );
                return None;
            }
        };

        Some(Token::new(
            kind,
            Span::new(start, self.byte_position(), start_line, start_column),
        ))
    }

    fn string_token(&mut self, start: usize, start_line: usize, start_column: usize) -> Token {
        let mut value = String::new();
        let mut terminated = false;

        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                terminated = true;
                break;
            }

            if ch == '\\' {
                self.advance();
                match self.advance() {
                    Some('n') => value.push('\n'),
                    Some('r') => value.push('\r'),
                    Some('t') => value.push('\t'),
                    Some('"') => value.push('"'),
                    Some('\\') => value.push('\\'),
                    Some(other) => {
                        self.diagnostics.error(
                            Some(Span::new(
                                start,
                                self.byte_position(),
                                start_line,
                                start_column,
                            )),
                            format!("sequence d'echappement inconnue `\\{other}`"),
                            Some("echappements supportes: \\n, \\r, \\t, \\\", \\\\"),
                        );
                    }
                    None => break,
                }
            } else {
                value.push(ch);
                self.advance();
            }
        }

        if !terminated {
            self.diagnostics.error(
                Some(Span::new(
                    start,
                    self.byte_position(),
                    start_line,
                    start_column,
                )),
                "chaine non terminee",
                Some("ajoute un guillemet fermant"),
            );
        }

        Token::new(
            TokenKind::String(value),
            Span::new(start, self.byte_position(), start_line, start_column),
        )
    }

    fn char_token(&mut self, start: usize, start_line: usize, start_column: usize) -> Token {
        let value = match self.advance() {
            Some('\\') => match self.advance() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some('\'') => '\'',
                Some('\\') => '\\',
                Some(other) => {
                    self.diagnostics.error(
                        Some(Span::new(
                            start,
                            self.byte_position(),
                            start_line,
                            start_column,
                        )),
                        format!("sequence d'echappement inconnue `\\{other}`"),
                        Some("echappements supportes: \\n, \\r, \\t, \\', \\\\"),
                    );
                    other
                }
                None => '\0',
            },
            Some(ch) => ch,
            None => '\0',
        };

        if !self.match_char('\'') {
            self.diagnostics.error(
                Some(Span::new(
                    start,
                    self.byte_position(),
                    start_line,
                    start_column,
                )),
                "caractere non termine",
                Some("un Char doit contenir un seul caractere entre apostrophes"),
            );
        }

        Token::new(
            TokenKind::Char(value),
            Span::new(start, self.byte_position(), start_line, start_column),
        )
    }

    fn number_token(&mut self, start: usize, start_line: usize, start_column: usize) -> Token {
        while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            self.advance();
        }

        let is_float =
            self.peek() == Some('.') && self.peek_next().is_some_and(|next| next.is_ascii_digit());

        if is_float {
            self.advance();
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.advance();
            }
        }

        let text = &self.source[start..self.byte_position()];
        let kind = if is_float {
            match text.parse::<f64>() {
                Ok(value) => TokenKind::Float(value),
                Err(_) => {
                    self.diagnostics.error(
                        Some(Span::new(
                            start,
                            self.byte_position(),
                            start_line,
                            start_column,
                        )),
                        "nombre flottant invalide",
                        None,
                    );
                    TokenKind::Float(0.0)
                }
            }
        } else {
            match text.parse::<i64>() {
                Ok(value) => TokenKind::Integer(value),
                Err(_) => {
                    self.diagnostics.error(
                        Some(Span::new(
                            start,
                            self.byte_position(),
                            start_line,
                            start_column,
                        )),
                        "entier invalide ou trop grand",
                        None,
                    );
                    TokenKind::Integer(0)
                }
            }
        };

        Token::new(
            kind,
            Span::new(start, self.byte_position(), start_line, start_column),
        )
    }

    fn identifier_token(&mut self, start: usize, start_line: usize, start_column: usize) -> Token {
        while self.peek().is_some_and(is_identifier_continue) {
            self.advance();
        }

        let text = &self.source[start..self.byte_position()];
        let kind = match text {
            "module" => TokenKind::Module,
            "import" => TokenKind::Import,
            "const" => TokenKind::Const,
            "fun" => TokenKind::Fun,
            "class" => TokenKind::Class,
            "model" => TokenKind::Model,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "while" => TokenKind::While,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "try" => TokenKind::Try,
            "catch" => TokenKind::Catch,
            "profile" => TokenKind::Profile,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            _ => TokenKind::Identifier(text.to_string()),
        };

        Token::new(
            kind,
            Span::new(start, self.byte_position(), start_line, start_column),
        )
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            while self.peek().is_some_and(|ch| ch.is_whitespace()) {
                self.advance();
            }

            if self.peek() == Some('#') && self.peek_next() == Some('!') {
                let (start, start_line, start_column) = self.location();
                self.advance();
                self.advance();

                let mut terminated = false;
                while !self.is_at_end() {
                    if self.peek() == Some('!') && self.peek_next() == Some('#') {
                        self.advance();
                        self.advance();
                        terminated = true;
                        break;
                    }
                    self.advance();
                }

                if !terminated {
                    self.diagnostics.error(
                        Some(Span::new(
                            start,
                            self.byte_position(),
                            start_line,
                            start_column,
                        )),
                        "commentaire multiligne non termine",
                        Some("ferme le commentaire avec !#"),
                    );
                }

                continue;
            }

            if self.peek() == Some('#') {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.advance();
                }
                continue;
            }

            break;
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn advance(&mut self) -> Option<char> {
        let (_, ch) = *self.chars.get(self.current)?;
        self.current += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.current).map(|(_, ch)| *ch)
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.current + 1).map(|(_, ch)| *ch)
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.chars.len()
    }

    fn byte_position(&self) -> usize {
        self.chars
            .get(self.current)
            .map(|(byte, _)| *byte)
            .unwrap_or(self.source.len())
    }

    fn location(&self) -> (usize, usize, usize) {
        (self.byte_position(), self.line, self.column)
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_identifier_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_both_comment_styles() {
        let tokens = Lexer::new("# one\n#! two\nlines !#\nname: Int32")
            .tokenize()
            .expect("lexing should succeed");

        assert!(matches!(tokens[0].kind, TokenKind::Identifier(_)));
        assert_eq!(tokens[0].span.line, 4);
    }

    #[test]
    fn tokenizes_annotations_and_generics() {
        let tokens = Lexer::new("@fuse\nx: Tensor<Int8, shape=[1, 2]>")
            .tokenize()
            .expect("lexing should succeed");

        assert!(tokens.iter().any(|token| token.kind == TokenKind::At));
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Less));
        assert!(tokens.iter().any(|token| token.kind == TokenKind::LBracket));
    }
}
