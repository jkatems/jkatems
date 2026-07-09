use std::fmt;

use crate::diagnostic::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Item {
    Module(QualifiedName),
    Import(QualifiedName),
    Declaration(Declaration),
    Statement(Statement),
}

#[derive(Clone, Debug, PartialEq)]
pub struct QualifiedName {
    pub parts: Vec<String>,
    pub span: Span,
}

impl fmt::Display for QualifiedName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.parts.join("."))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Declaration {
    Const(ConstDecl),
    Var(VarDecl),
    Function(FunctionDecl),
    Model(ModelDecl),
    Class(ClassDecl),
}

impl Declaration {
    pub fn span(&self) -> Span {
        match self {
            Declaration::Const(decl) => decl.span,
            Declaration::Var(decl) => decl.span,
            Declaration::Function(decl) => decl.span,
            Declaration::Model(decl) => decl.span,
            Declaration::Class(decl) => decl.span,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Annotation {
    pub name: String,
    pub args: Vec<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstDecl {
    pub name: String,
    pub ty: TypeRef,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VarDecl {
    pub name: String,
    pub ty: TypeRef,
    pub initializer: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDecl {
    pub annotations: Vec<Annotation>,
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: TypeRef,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub ty: TypeRef,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelDecl {
    pub annotations: Vec<Annotation>,
    pub name: String,
    pub members: Vec<ModelMember>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClassDecl {
    pub name: String,
    pub parent: Option<String>,
    pub members: Vec<ClassMember>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModelMember {
    Var(VarDecl),
    Function(FunctionDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClassMember {
    Const(ConstDecl),
    Var(VarDecl),
    Function(FunctionDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Statement {
    Const(ConstDecl),
    Var(VarDecl),
    Assignment(Assignment),
    If {
        condition: Expr,
        then_branch: Block,
        else_branch: Option<Block>,
        span: Span,
    },
    For {
        initializer: VarDecl,
        condition: Expr,
        update: Assignment,
        body: Block,
        span: Span,
    },
    While {
        condition: Expr,
        body: Block,
        span: Span,
    },
    Break {
        span: Span,
    },
    Continue {
        span: Span,
    },
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Try {
        body: Block,
        error_name: String,
        catch_body: Block,
        span: Span,
    },
    Profile {
        body: Block,
        span: Span,
    },
    Expr(Expr),
}

impl Statement {
    pub fn span(&self) -> Span {
        match self {
            Statement::Const(decl) => decl.span,
            Statement::Var(decl) => decl.span,
            Statement::Assignment(assignment) => assignment.span,
            Statement::If { span, .. }
            | Statement::For { span, .. }
            | Statement::While { span, .. }
            | Statement::Break { span }
            | Statement::Continue { span }
            | Statement::Return { span, .. }
            | Statement::Try { span, .. }
            | Statement::Profile { span, .. } => *span,
            Statement::Expr(expr) => expr.span(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assignment {
    pub target: String,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeRef {
    Named {
        name: String,
        span: Span,
    },
    Generic {
        name: String,
        args: Vec<TypeArg>,
        span: Span,
    },
}

impl TypeRef {
    pub fn span(&self) -> Span {
        match self {
            TypeRef::Named { span, .. } | TypeRef::Generic { span, .. } => *span,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            TypeRef::Named { name, .. } | TypeRef::Generic { name, .. } => name,
        }
    }
}

impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeRef::Named { name, .. } => f.write_str(name),
            TypeRef::Generic { name, args, .. } => {
                let args = args
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{name}<{args}>")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeArg {
    Type(TypeRef),
    Shape {
        dimensions: Vec<ShapeDimension>,
        span: Span,
    },
    Pattern {
        value: String,
        span: Span,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ShapeDimension {
    Literal(usize),
    Named(String),
}

impl TypeArg {
    pub fn span(&self) -> Span {
        match self {
            TypeArg::Type(ty) => ty.span(),
            TypeArg::Shape { span, .. } | TypeArg::Pattern { span, .. } => *span,
        }
    }
}

impl fmt::Display for TypeArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeArg::Type(ty) => write!(f, "{ty}"),
            TypeArg::Shape { dimensions, .. } => {
                let dimensions = dimensions
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "shape=[{dimensions}]")
            }
            TypeArg::Pattern { value, .. } => write!(f, "pattern=\"{value}\""),
        }
    }
}

impl fmt::Display for ShapeDimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShapeDimension::Literal(value) => write!(f, "{value}"),
            ShapeDimension::Named(name) => f.write_str(name),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Identifier {
        name: String,
        span: Span,
    },
    Member {
        object: Box<Expr>,
        field: String,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        type_args: Vec<TypeRef>,
        args: Vec<Expr>,
        span: Span,
    },
    Binary {
        left: Box<Expr>,
        operator: BinaryOp,
        right: Box<Expr>,
        span: Span,
    },
    Unary {
        operator: UnaryOp,
        expr: Box<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Literal(literal) => literal.span(),
            Expr::Identifier { span, .. }
            | Expr::Member { span, .. }
            | Expr::Call { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Unary { span, .. } => *span,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Integer { value: i64, span: Span },
    Float { value: f64, span: Span },
    String { value: String, span: Span },
    Char { value: char, span: Span },
    Bool { value: bool, span: Span },
}

impl Literal {
    pub fn span(&self) -> Span {
        match self {
            Literal::Integer { span, .. }
            | Literal::Float { span, .. }
            | Literal::String { span, .. }
            | Literal::Char { span, .. }
            | Literal::Bool { span, .. } => *span,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnaryOp {
    Plus,
    Minus,
}
