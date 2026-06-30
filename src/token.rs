use crate::diagnostic::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Identifier(String),
    Integer(i64),
    Float(f64),
    String(String),
    Char(char),

    Module,
    Import,
    Const,
    Fun,
    Class,
    Model,
    Return,
    If,
    Else,
    For,
    While,
    Break,
    Continue,
    Try,
    Catch,
    Profile,
    True,
    False,
    And,
    Or,

    Colon,
    Semicolon,
    Comma,
    Dot,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    EqualEqual,
    BangEqual,
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Arrow,
    At,

    Eof,
}

impl TokenKind {
    pub fn label(&self) -> &'static str {
        match self {
            TokenKind::Identifier(_) => "identifiant",
            TokenKind::Integer(_) => "entier",
            TokenKind::Float(_) => "flottant",
            TokenKind::String(_) => "chaine",
            TokenKind::Char(_) => "caractere",
            TokenKind::Module => "module",
            TokenKind::Import => "import",
            TokenKind::Const => "const",
            TokenKind::Fun => "fun",
            TokenKind::Class => "class",
            TokenKind::Model => "model",
            TokenKind::Return => "return",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::For => "for",
            TokenKind::While => "while",
            TokenKind::Break => "break",
            TokenKind::Continue => "continue",
            TokenKind::Try => "try",
            TokenKind::Catch => "catch",
            TokenKind::Profile => "profile",
            TokenKind::True => "true",
            TokenKind::False => "false",
            TokenKind::And => "and",
            TokenKind::Or => "or",
            TokenKind::Colon => ":",
            TokenKind::Semicolon => ";",
            TokenKind::Comma => ",",
            TokenKind::Dot => ".",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBrace => "{",
            TokenKind::RBrace => "}",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::Less => "<",
            TokenKind::Greater => ">",
            TokenKind::LessEqual => "<=",
            TokenKind::GreaterEqual => ">=",
            TokenKind::EqualEqual => "==",
            TokenKind::BangEqual => "!=",
            TokenKind::Assign => "=",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::Percent => "%",
            TokenKind::Arrow => "->",
            TokenKind::At => "@",
            TokenKind::Eof => "fin du fichier",
        }
    }

    pub fn same_variant(&self, other: &TokenKind) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
