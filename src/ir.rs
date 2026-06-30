use std::collections::HashMap;
use std::fmt;

use crate::ast::*;
use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};

#[derive(Clone, Debug, PartialEq)]
pub struct IrModule {
    pub functions: Vec<IrFunction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrFunction {
    pub name: String,
    pub params: Vec<IrParam>,
    pub return_type: IrType,
    pub return_tensor: Option<TensorInfo>,
    pub body: Vec<IrStmt>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrParam {
    pub name: String,
    pub ty: IrType,
    pub tensor: Option<TensorInfo>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IrStmt {
    Let {
        name: String,
        ty: IrType,
        value: IrExpr,
    },
    Assign {
        name: String,
        ty: IrType,
        tensor: Option<TensorInfo>,
        value: IrExpr,
    },
    Expr(IrExpr),
    If {
        condition: IrExpr,
        then_body: Vec<IrStmt>,
        else_body: Vec<IrStmt>,
    },
    While {
        condition: IrExpr,
        body: Vec<IrStmt>,
    },
    For {
        initializer: Box<IrStmt>,
        condition: IrExpr,
        update: Box<IrStmt>,
        body: Vec<IrStmt>,
    },
    Break,
    Continue,
    Return(Option<IrExpr>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrExpr {
    pub ty: IrType,
    pub tensor: Option<TensorInfo>,
    pub kind: IrExprKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IrExprKind {
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Variable(String),
    TensorLiteral {
        info: TensorInfo,
        values: Vec<IrExpr>,
    },
    TensorOp {
        op: IrTensorOp,
        args: Vec<IrExpr>,
    },
    Unary {
        op: IrUnaryOp,
        expr: Box<IrExpr>,
    },
    Binary {
        op: IrBinaryOp,
        left: Box<IrExpr>,
        right: Box<IrExpr>,
    },
    Call {
        name: String,
        args: Vec<IrExpr>,
    },
    Read {
        prompt: Box<IrExpr>,
    },
    Print {
        value: Box<IrExpr>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IrUnaryOp {
    Plus,
    Negate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IrBinaryOp {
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
pub enum IrTensorOp {
    Matmul,
    Relu,
    Softmax,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IrType {
    Void,
    Bool,
    String,
    Tensor,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float32,
    Float64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TensorInfo {
    pub element: TensorElement,
    pub shape: Vec<usize>,
    pub storage: TensorStorage,
}

impl TensorInfo {
    pub fn element_count(&self) -> usize {
        self.shape.iter().product()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TensorStorage {
    Dense,
    Sparse { pattern: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TensorElement {
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float32,
    Float64,
}

impl TensorElement {
    pub fn ir_type(self) -> IrType {
        match self {
            Self::Int8 => IrType::Int8,
            Self::Int16 => IrType::Int16,
            Self::Int32 => IrType::Int32,
            Self::Int64 => IrType::Int64,
            Self::UInt8 => IrType::UInt8,
            Self::UInt16 => IrType::UInt16,
            Self::UInt32 => IrType::UInt32,
            Self::UInt64 => IrType::UInt64,
            Self::Float32 => IrType::Float32,
            Self::Float64 => IrType::Float64,
        }
    }
}

impl fmt::Display for TensorElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Int8 => "Int8",
            Self::Int16 => "Int16",
            Self::Int32 => "Int32",
            Self::Int64 => "Int64",
            Self::UInt8 => "UInt8",
            Self::UInt16 => "UInt16",
            Self::UInt32 => "UInt32",
            Self::UInt64 => "UInt64",
            Self::Float32 => "Float32",
            Self::Float64 => "Float64",
        };
        f.write_str(name)
    }
}

impl IrType {
    pub fn is_integer(self) -> bool {
        matches!(
            self,
            Self::Bool
                | Self::Int8
                | Self::Int16
                | Self::Int32
                | Self::Int64
                | Self::UInt8
                | Self::UInt16
                | Self::UInt32
                | Self::UInt64
        )
    }

    pub fn is_signed_integer(self) -> bool {
        matches!(self, Self::Int8 | Self::Int16 | Self::Int32 | Self::Int64)
    }

    pub fn is_unsigned_integer(self) -> bool {
        matches!(
            self,
            Self::UInt8 | Self::UInt16 | Self::UInt32 | Self::UInt64
        )
    }

    pub fn is_float(self) -> bool {
        matches!(self, Self::Float32 | Self::Float64)
    }

    pub fn zero_literal(self) -> &'static str {
        match self {
            Self::Void => "",
            Self::String | Self::Tensor => "null",
            Self::Bool => "0",
            Self::Float32 | Self::Float64 => "0.0",
            _ => "0",
        }
    }
}

impl fmt::Display for IrType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Void => "Void",
            Self::Bool => "Bool",
            Self::String => "String",
            Self::Tensor => "Tensor",
            Self::Int8 => "Int8",
            Self::Int16 => "Int16",
            Self::Int32 => "Int32",
            Self::Int64 => "Int64",
            Self::UInt8 => "UInt8",
            Self::UInt16 => "UInt16",
            Self::UInt32 => "UInt32",
            Self::UInt64 => "UInt64",
            Self::Float32 => "Float32",
            Self::Float64 => "Float64",
        };
        f.write_str(name)
    }
}

pub fn lower_to_ir(program: &Program) -> Result<IrModule, Vec<Diagnostic>> {
    let mut lowerer = Lowerer::default();
    lowerer.lower(program)
}

#[derive(Default)]
struct Lowerer {
    diagnostics: DiagnosticBag,
    signatures: HashMap<String, FunctionSignature>,
    loop_depth: usize,
    tensor_lifetime_scope_depth: usize,
}

impl Lowerer {
    fn lower(&mut self, program: &Program) -> Result<IrModule, Vec<Diagnostic>> {
        self.collect_signatures(program);

        let mut functions = Vec::new();
        for item in &program.items {
            match item {
                Item::Declaration(Declaration::Function(function)) => {
                    if let Some(function) = self.lower_function(function) {
                        functions.push(function);
                    }
                }
                Item::Declaration(Declaration::Model(model)) => {
                    functions.extend(self.lower_model_functions(model));
                }
                Item::Declaration(Declaration::Class(class)) => {
                    functions.extend(self.lower_class_functions(class));
                }
                Item::Declaration(Declaration::Const(decl)) => self.unsupported(
                    decl.span,
                    "constante top-level non supportee par LLVM IR V0",
                    "place la constante dans une fonction pour ce jalon",
                ),
                Item::Declaration(Declaration::Var(decl)) => self.unsupported(
                    decl.span,
                    "variable top-level non supportee par LLVM IR V0",
                    "place la variable dans une fonction pour ce jalon",
                ),
                Item::Statement(stmt) => self.unsupported(
                    stmt.span(),
                    "instruction top-level non supportee par LLVM IR V0",
                    "declare une fonction main() pour produire du LLVM IR",
                ),
                Item::Module(_) | Item::Import(_) => {}
            }
        }

        if functions.is_empty() {
            self.diagnostics.error(
                None,
                "aucune fonction a emettre en LLVM IR",
                Some("ajoute au moins une fonction top-level"),
            );
        }

        if self.diagnostics.has_errors() {
            Err(std::mem::take(&mut self.diagnostics).into_vec())
        } else {
            Ok(IrModule { functions })
        }
    }

    fn collect_signatures(&mut self, program: &Program) {
        for item in &program.items {
            match item {
                Item::Declaration(Declaration::Function(function)) => {
                    self.collect_function_signature(function.name.clone(), function);
                }
                Item::Declaration(Declaration::Model(model)) => {
                    for member in &model.members {
                        if let ModelMember::Function(function) = member {
                            self.collect_function_signature(
                                format!("{}.{}", model.name, function.name),
                                function,
                            );
                        }
                    }
                }
                Item::Declaration(Declaration::Class(class)) => {
                    for member in &class.members {
                        if let ClassMember::Function(function) = member {
                            self.collect_function_signature(
                                format!("{}.{}", class.name, function.name),
                                function,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn collect_function_signature(&mut self, name: String, function: &FunctionDecl) {
        let Some(return_info) = self.value_info_from_type(&function.return_type) else {
            return;
        };

        let mut params = Vec::new();
        for param in &function.params {
            let Some(info) = self.value_info_from_type(&param.ty) else {
                continue;
            };
            params.push(info);
        }

        self.signatures.insert(
            name,
            FunctionSignature {
                params,
                return_type: return_info.ty,
                return_tensor: return_info.tensor,
                span: function.span,
            },
        );
    }

    fn lower_function(&mut self, function: &FunctionDecl) -> Option<IrFunction> {
        self.lower_function_with_captures(function.name.clone(), function, &[])
    }

    fn lower_function_with_captures(
        &mut self,
        emitted_name: String,
        function: &FunctionDecl,
        captures: &[CapturedDecl],
    ) -> Option<IrFunction> {
        let return_info = self.value_info_from_type(&function.return_type)?;
        let return_type = return_info.ty;
        let mut scope = Scope::default();
        let mut params = Vec::new();
        let mut body = Vec::new();

        for capture in captures {
            let info = self.value_info_from_type(&capture.ty)?;
            let ty = info.ty;
            let Some(initializer) = &capture.initializer else {
                continue;
            };
            let value = if ty == IrType::Tensor {
                let tensor = info.tensor.as_ref()?;
                self.lower_tensor_value(initializer, tensor, &scope, capture.span)?
            } else {
                self.lower_expr(initializer, &scope, Some(ty))?
            };
            scope.define(capture.name.clone(), info, capture.span);
            body.push(IrStmt::Let {
                name: capture.name.clone(),
                ty,
                value,
            });
        }

        for param in &function.params {
            let Some(info) = self.value_info_from_type(&param.ty) else {
                continue;
            };
            scope.define_param(param.name.clone(), info.clone(), param.span);
            params.push(IrParam {
                name: param.name.clone(),
                ty: info.ty,
                tensor: info.tensor,
            });
        }

        for stmt in &function.body.statements {
            if let Some(stmt) =
                self.lower_statement(stmt, &mut scope, return_type, return_info.tensor.as_ref())
            {
                let terminates = stmt_always_returns(&stmt);
                body.push(stmt);
                if terminates {
                    break;
                }
            }
        }

        if return_type != IrType::Void && !body_always_returns(&body) {
            self.diagnostics.error(
                Some(function.span),
                format!(
                    "fonction `{}` sans return compatible LLVM IR V0",
                    function.name
                ),
                Some("ajoute un return top-level dans le corps de la fonction"),
            );
        }

        Some(IrFunction {
            name: emitted_name,
            params,
            return_type,
            return_tensor: return_info.tensor,
            body,
        })
    }

    fn lower_model_functions(&mut self, model: &ModelDecl) -> Vec<IrFunction> {
        let captures = model
            .members
            .iter()
            .filter_map(|member| {
                if let ModelMember::Var(field) = member {
                    Some(CapturedDecl::from_var(field))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        model
            .members
            .iter()
            .filter_map(|member| {
                if let ModelMember::Function(function) = member {
                    self.lower_function_with_captures(
                        format!("{}.{}", model.name, function.name),
                        function,
                        &captures,
                    )
                } else {
                    None
                }
            })
            .collect()
    }

    fn lower_class_functions(&mut self, class: &ClassDecl) -> Vec<IrFunction> {
        let captures = class
            .members
            .iter()
            .filter_map(|member| match member {
                ClassMember::Const(constant) => Some(CapturedDecl::from_const(constant)),
                ClassMember::Var(field) => Some(CapturedDecl::from_var(field)),
                ClassMember::Function(_) => None,
            })
            .collect::<Vec<_>>();

        class
            .members
            .iter()
            .filter_map(|member| {
                if let ClassMember::Function(function) = member {
                    self.lower_function_with_captures(
                        format!("{}.{}", class.name, function.name),
                        function,
                        &captures,
                    )
                } else {
                    None
                }
            })
            .collect()
    }

    fn lower_statement(
        &mut self,
        stmt: &Statement,
        scope: &mut Scope,
        return_type: IrType,
        return_tensor: Option<&TensorInfo>,
    ) -> Option<IrStmt> {
        match stmt {
            Statement::Const(decl) => {
                let info = self.value_info_from_type(&decl.ty)?;
                let ty = info.ty;
                if ty == IrType::Tensor && !self.ensure_tensor_lifetime_scope(decl.span) {
                    return None;
                }
                let value = if ty == IrType::Tensor {
                    let tensor = info.tensor.as_ref()?;
                    self.lower_tensor_value(&decl.value, tensor, scope, decl.span)?
                } else {
                    self.lower_expr(&decl.value, scope, Some(ty))?
                };
                scope.define(decl.name.clone(), info, decl.span);
                Some(IrStmt::Let {
                    name: decl.name.clone(),
                    ty,
                    value,
                })
            }
            Statement::Var(decl) => self.lower_var_decl(decl, scope),
            Statement::Assignment(assignment) => self.lower_assignment(assignment, scope),
            Statement::Return { value, span } => match (value, return_type) {
                (None, IrType::Void) => Some(IrStmt::Return(None)),
                (Some(_), IrType::Void) => {
                    self.unsupported(*span, "return avec valeur dans fonction Void", "");
                    None
                }
                (Some(value), IrType::Tensor) => {
                    let tensor = return_tensor?;
                    let value = self.lower_tensor_value(value, tensor, scope, *span)?;
                    Some(IrStmt::Return(Some(value)))
                }
                (Some(value), expected) => {
                    let value = self.lower_expr(value, scope, Some(expected))?;
                    Some(IrStmt::Return(Some(value)))
                }
                (None, _) => {
                    self.diagnostics.error(
                        Some(*span),
                        "return sans valeur non supporte pour fonction non Void",
                        Some("retourne une expression scalaire"),
                    );
                    None
                }
            },
            Statement::Expr(expr) => self.lower_expr(expr, scope, None).map(IrStmt::Expr),
            Statement::Break { span } => {
                if self.loop_depth == 0 {
                    self.diagnostics.error(
                        Some(*span),
                        "break en dehors d'une boucle LLVM IR V0",
                        Some("place break dans un for ou while"),
                    );
                    return None;
                }
                Some(IrStmt::Break)
            }
            Statement::Continue { span } => {
                if self.loop_depth == 0 {
                    self.diagnostics.error(
                        Some(*span),
                        "continue en dehors d'une boucle LLVM IR V0",
                        Some("place continue dans un for ou while"),
                    );
                    return None;
                }
                Some(IrStmt::Continue)
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
                span,
            } => {
                let condition = self.lower_expr(condition, scope, Some(IrType::Bool))?;
                if condition.ty != IrType::Bool {
                    self.diagnostics.error(
                        Some(*span),
                        format!("condition if de type {}, Bool attendu", condition.ty),
                        Some("les branches LLVM V0 exigent une condition Bool"),
                    );
                    return None;
                }

                let mut then_scope = scope.clone();
                self.tensor_lifetime_scope_depth += 1;
                let then_body = self.lower_statement_sequence(
                    &then_branch.statements,
                    &mut then_scope,
                    return_type,
                    return_tensor,
                );
                self.tensor_lifetime_scope_depth -= 1;
                let else_body = if let Some(else_branch) = else_branch {
                    let mut else_scope = scope.clone();
                    self.tensor_lifetime_scope_depth += 1;
                    let else_body = self.lower_statement_sequence(
                        &else_branch.statements,
                        &mut else_scope,
                        return_type,
                        return_tensor,
                    );
                    self.tensor_lifetime_scope_depth -= 1;
                    else_body
                } else {
                    Vec::new()
                };

                Some(IrStmt::If {
                    condition,
                    then_body,
                    else_body,
                })
            }
            Statement::For {
                initializer,
                condition,
                update,
                body,
                span,
            } => {
                let mut loop_scope = scope.clone();
                let initializer = self.lower_var_decl(initializer, &mut loop_scope)?;
                let condition = self.lower_expr(condition, &loop_scope, Some(IrType::Bool))?;
                if condition.ty != IrType::Bool {
                    self.diagnostics.error(
                        Some(*span),
                        format!("condition for de type {}, Bool attendu", condition.ty),
                        Some("les boucles LLVM V0 exigent une condition Bool"),
                    );
                    return None;
                }
                let update = self.lower_assignment(update, &mut loop_scope)?;
                let mut body_scope = loop_scope.clone();
                self.loop_depth += 1;
                self.tensor_lifetime_scope_depth += 1;
                let body = self.lower_statement_sequence(
                    &body.statements,
                    &mut body_scope,
                    return_type,
                    return_tensor,
                );
                self.tensor_lifetime_scope_depth -= 1;
                self.loop_depth -= 1;

                Some(IrStmt::For {
                    initializer: Box::new(initializer),
                    condition,
                    update: Box::new(update),
                    body,
                })
            }
            Statement::While {
                condition,
                body,
                span,
            } => {
                let condition = self.lower_expr(condition, scope, Some(IrType::Bool))?;
                if condition.ty != IrType::Bool {
                    self.diagnostics.error(
                        Some(*span),
                        format!("condition while de type {}, Bool attendu", condition.ty),
                        Some("les boucles LLVM V0 exigent une condition Bool"),
                    );
                    return None;
                }

                let mut body_scope = scope.clone();
                self.loop_depth += 1;
                self.tensor_lifetime_scope_depth += 1;
                let body = self.lower_statement_sequence(
                    &body.statements,
                    &mut body_scope,
                    return_type,
                    return_tensor,
                );
                self.tensor_lifetime_scope_depth -= 1;
                self.loop_depth -= 1;

                Some(IrStmt::While { condition, body })
            }
            Statement::Try { span, .. } => {
                self.unsupported(
                    *span,
                    "try/catch non supporte par LLVM IR V0",
                    "jalon futur: strategie Result<T,E> et erreurs",
                );
                None
            }
            Statement::Profile { span, .. } => {
                self.unsupported(
                    *span,
                    "profile non supporte par LLVM IR V0",
                    "le profiling dependra du runtime",
                );
                None
            }
        }
    }

    fn lower_var_decl(&mut self, decl: &VarDecl, scope: &mut Scope) -> Option<IrStmt> {
        let info = self.value_info_from_type(&decl.ty)?;
        let ty = info.ty;
        if ty == IrType::Tensor && !self.ensure_tensor_lifetime_scope(decl.span) {
            return None;
        }
        let Some(initializer) = &decl.initializer else {
            self.diagnostics.error(
                Some(decl.span),
                "variable sans initialiseur non supportee par LLVM IR V0",
                Some("LLVM IR V0 exige une valeur initiale explicite"),
            );
            scope.define(decl.name.clone(), info, decl.span);
            return None;
        };
        let value = if ty == IrType::Tensor {
            let tensor = info.tensor.as_ref()?;
            self.lower_tensor_value(initializer, tensor, scope, decl.span)?
        } else {
            self.lower_expr(initializer, scope, Some(ty))?
        };
        scope.define(decl.name.clone(), info, decl.span);
        Some(IrStmt::Let {
            name: decl.name.clone(),
            ty,
            value,
        })
    }

    fn lower_assignment(&mut self, assignment: &Assignment, scope: &mut Scope) -> Option<IrStmt> {
        let Some(entry) = scope.lookup_entry(&assignment.target) else {
            self.diagnostics.error(
                Some(assignment.span),
                format!("variable `{}` inconnue dans l'IR", assignment.target),
                None,
            );
            return None;
        };
        let expected = entry.info;
        let value = if expected.ty == IrType::Tensor {
            if !entry.tensor_assignable {
                self.unsupported(
                    assignment.span,
                    "assignation Tensor sur parametre emprunte non supportee par LLVM IR V0",
                    "assigne uniquement des Tensor locaux possedes pour ce jalon",
                );
                return None;
            }
            let tensor = expected.tensor.as_ref()?;
            self.lower_tensor_value(&assignment.value, tensor, scope, assignment.span)?
        } else {
            self.lower_expr(&assignment.value, scope, Some(expected.ty))?
        };
        Some(IrStmt::Assign {
            name: assignment.target.clone(),
            ty: expected.ty,
            tensor: expected.tensor,
            value,
        })
    }

    fn ensure_tensor_lifetime_scope(&mut self, span: Span) -> bool {
        if self.tensor_lifetime_scope_depth == 0 {
            return true;
        }

        self.diagnostics.error(
            Some(span),
            "Tensor local possede dans une portee conditionnelle ou iterative non supporte par LLVM IR V0",
            Some("declare le Tensor avant la branche/boucle, puis assigne-le dans la portee si necessaire"),
        );
        false
    }

    fn lower_statement_sequence(
        &mut self,
        statements: &[Statement],
        scope: &mut Scope,
        return_type: IrType,
        return_tensor: Option<&TensorInfo>,
    ) -> Vec<IrStmt> {
        let mut lowered = Vec::new();
        for stmt in statements {
            if let Some(stmt) = self.lower_statement(stmt, scope, return_type, return_tensor) {
                let terminates = stmt_terminates_block(&stmt);
                lowered.push(stmt);
                if terminates {
                    break;
                }
            }
        }
        lowered
    }

    fn lower_expr(
        &mut self,
        expr: &Expr,
        scope: &Scope,
        expected: Option<IrType>,
    ) -> Option<IrExpr> {
        match expr {
            Expr::Literal(literal) => self.lower_literal(literal, expected),
            Expr::Identifier { name, span } => {
                let Some(info) = scope.lookup(name) else {
                    self.diagnostics.error(
                        Some(*span),
                        format!("variable `{name}` absente de l'IR"),
                        Some("LLVM IR V0 ne supporte que les variables locales et parametres"),
                    );
                    return None;
                };
                Some(IrExpr {
                    ty: info.ty,
                    tensor: info.tensor,
                    kind: IrExprKind::Variable(name.clone()),
                })
            }
            Expr::Unary {
                operator,
                expr,
                span,
            } => {
                let expr = self.lower_expr(expr, scope, expected)?;
                let op = match operator {
                    UnaryOp::Plus => IrUnaryOp::Plus,
                    UnaryOp::Minus => IrUnaryOp::Negate,
                };
                if !expr.ty.is_integer() && !expr.ty.is_float() {
                    self.diagnostics.error(
                        Some(*span),
                        "operateur unaire LLVM IR V0 exige un type numerique",
                        None,
                    );
                    return None;
                }
                Some(IrExpr {
                    ty: expr.ty,
                    tensor: None,
                    kind: IrExprKind::Unary {
                        op,
                        expr: Box::new(expr),
                    },
                })
            }
            Expr::Binary {
                left,
                operator,
                right,
                span,
            } => self.lower_binary_expr(left, *operator, right, *span, scope, expected),
            Expr::Call {
                callee,
                type_args,
                args,
                span,
            } => self.lower_call_expr(callee, type_args, args, *span, scope, expected),
            Expr::Member { span, .. } => {
                self.unsupported(
                    *span,
                    "acces membre non supporte par LLVM IR V0",
                    "les classes ne sont pas encore abaissees en LLVM",
                );
                None
            }
        }
    }

    fn lower_literal(&mut self, literal: &Literal, expected: Option<IrType>) -> Option<IrExpr> {
        match literal {
            Literal::Integer { value, span } => {
                let ty = expected.unwrap_or(IrType::Int64);
                if !ty.is_integer() {
                    self.diagnostics.error(
                        Some(*span),
                        format!("entier utilise dans un contexte {ty}"),
                        Some("utilise un type entier compatible"),
                    );
                    return None;
                }
                Some(IrExpr {
                    ty,
                    tensor: None,
                    kind: IrExprKind::Integer(*value),
                })
            }
            Literal::Float { value, span } => {
                let ty = expected.unwrap_or(IrType::Float64);
                if !ty.is_float() {
                    self.diagnostics.error(
                        Some(*span),
                        format!("flottant utilise dans un contexte {ty}"),
                        Some("utilise Float32 ou Float64"),
                    );
                    return None;
                }
                Some(IrExpr {
                    ty,
                    tensor: None,
                    kind: IrExprKind::Float(*value),
                })
            }
            Literal::Bool { value, .. } => Some(IrExpr {
                ty: IrType::Bool,
                tensor: None,
                kind: IrExprKind::Bool(*value),
            }),
            Literal::String { value, span } => {
                if let Some(expected) = expected
                    && expected != IrType::String
                {
                    self.diagnostics.error(
                        Some(*span),
                        format!("chaine utilisee dans un contexte {expected}"),
                        Some("utilise un type String ou change la valeur"),
                    );
                    return None;
                }
                Some(IrExpr {
                    ty: IrType::String,
                    tensor: None,
                    kind: IrExprKind::String(value.clone()),
                })
            }
            Literal::Char { span, .. } => {
                self.unsupported(
                    *span,
                    "Char non supporte par LLVM IR V0",
                    "utilise un entier pour ce jalon",
                );
                None
            }
        }
    }

    fn lower_binary_expr(
        &mut self,
        left: &Expr,
        operator: BinaryOp,
        right: &Expr,
        span: Span,
        scope: &Scope,
        expected: Option<IrType>,
    ) -> Option<IrExpr> {
        let op = match operator {
            BinaryOp::Add => IrBinaryOp::Add,
            BinaryOp::Subtract => IrBinaryOp::Subtract,
            BinaryOp::Multiply => IrBinaryOp::Multiply,
            BinaryOp::Divide => IrBinaryOp::Divide,
            BinaryOp::Modulo => IrBinaryOp::Modulo,
            BinaryOp::Equal => IrBinaryOp::Equal,
            BinaryOp::NotEqual => IrBinaryOp::NotEqual,
            BinaryOp::Less => IrBinaryOp::Less,
            BinaryOp::Greater => IrBinaryOp::Greater,
            BinaryOp::LessEqual => IrBinaryOp::LessEqual,
            BinaryOp::GreaterEqual => IrBinaryOp::GreaterEqual,
            BinaryOp::And => IrBinaryOp::And,
            BinaryOp::Or => IrBinaryOp::Or,
        };

        let arithmetic_result_hint = matches!(
            op,
            IrBinaryOp::Add
                | IrBinaryOp::Subtract
                | IrBinaryOp::Multiply
                | IrBinaryOp::Divide
                | IrBinaryOp::Modulo
        )
        .then_some(expected)
        .flatten();
        let left_hint = if is_literal(left) {
            arithmetic_result_hint
        } else {
            None
        };
        let left = self.lower_expr(left, scope, left_hint)?;
        let right_hint = if is_literal(right) {
            Some(left.ty)
        } else {
            arithmetic_result_hint
        };
        let right = self.lower_expr(right, scope, right_hint)?;

        let result_type = match op {
            IrBinaryOp::Equal
            | IrBinaryOp::NotEqual
            | IrBinaryOp::Less
            | IrBinaryOp::Greater
            | IrBinaryOp::LessEqual
            | IrBinaryOp::GreaterEqual => IrType::Bool,
            IrBinaryOp::And | IrBinaryOp::Or => IrType::Bool,
            _ => left.ty,
        };

        if left.ty != right.ty {
            self.diagnostics.error(
                Some(span),
                format!(
                    "LLVM IR V0 exige deux operandes du meme type, recu {} et {}",
                    left.ty, right.ty
                ),
                Some("ajoute un cast explicite ou aligne les annotations de type"),
            );
            return None;
        }

        if matches!(op, IrBinaryOp::And | IrBinaryOp::Or) && left.ty != IrType::Bool {
            self.diagnostics
                .error(Some(span), "and/or LLVM IR V0 exigent Bool", None);
            return None;
        }

        Some(IrExpr {
            ty: result_type,
            tensor: None,
            kind: IrExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
        })
    }

    fn lower_call_expr(
        &mut self,
        callee: &Expr,
        type_args: &[TypeRef],
        args: &[Expr],
        span: Span,
        scope: &Scope,
        expected: Option<IrType>,
    ) -> Option<IrExpr> {
        if !type_args.is_empty() {
            self.unsupported(
                span,
                "appel generique non supporte par LLVM IR V0",
                "cast<T> et quantize<T> seront abaisses plus tard",
            );
            return None;
        }

        let (name, is_member_call) = match callee {
            Expr::Identifier { name, .. } => (name.clone(), false),
            Expr::Member { object, field, .. } => {
                let Expr::Identifier { name: owner, .. } = object.as_ref() else {
                    self.unsupported(
                        span,
                        "callee membre complexe non supporte par LLVM IR V0",
                        "utilise NomModele.forward(...) ou NomClasse.methode(...) pour ce jalon",
                    );
                    return None;
                };
                (format!("{owner}.{field}"), true)
            }
            _ => {
                self.unsupported(
                    span,
                    "callee complexe non supporte par LLVM IR V0",
                    "utilise un appel direct de fonction top-level",
                );
                return None;
            }
        };

        if !is_member_call && name == "print" {
            return self.lower_print_call(args, span, scope);
        }

        if !is_member_call && matches!(name.as_str(), "read" | "input") {
            return self.lower_read_call(&name, args, span, scope, expected);
        }

        if !is_member_call && matches!(name.as_str(), "matmul" | "relu" | "softmax") {
            return self.lower_tensor_builtin(&name, args, span, scope);
        }

        if !is_member_call && matches!(name.as_str(), "tensor" | "sparse_tensor") {
            self.unsupported(
                span,
                format!("{name}(...) exige un contexte Tensor explicite en LLVM IR V0"),
                "exemple: x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)",
            );
            return None;
        }

        let Some(signature) = self.signatures.get(&name).cloned() else {
            self.unsupported(
                span,
                format!("fonction `{name}` non emise en LLVM IR V0"),
                "seuls les appels aux fonctions top-level Jkatems sont supportes",
            );
            return None;
        };

        if args.len() != signature.params.len() {
            self.diagnostics.error(
                Some(span),
                format!(
                    "appel `{name}` avec {} argument(s), {} attendu(s)",
                    args.len(),
                    signature.params.len()
                ),
                None,
            );
            return None;
        }

        let mut lowered_args = Vec::new();
        for (arg, expected) in args.iter().zip(signature.params.iter()) {
            let lowered = self.lower_expr(arg, scope, Some(expected.ty))?;
            if expected.ty == IrType::Tensor {
                if lowered.ty != IrType::Tensor {
                    self.diagnostics.error(
                        Some(arg.span()),
                        format!("argument Tensor attendu, recu {}", lowered.ty),
                        Some("la signature appelee emprunte un Tensor compatible"),
                    );
                    return None;
                }
                if lowered.tensor != expected.tensor {
                    self.diagnostics.error(
                        Some(arg.span()),
                        "argument Tensor incompatible avec la signature appelee",
                        Some("verifie element, shape et storage du parametre Tensor"),
                    );
                    return None;
                }
            }
            lowered_args.push(lowered);
        }

        Some(IrExpr {
            ty: signature.return_type,
            tensor: signature.return_tensor,
            kind: IrExprKind::Call {
                name,
                args: lowered_args,
            },
        })
    }

    fn lower_read_call(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        scope: &Scope,
        expected: Option<IrType>,
    ) -> Option<IrExpr> {
        if args.len() != 1 {
            self.diagnostics.error(
                Some(span),
                format!("{name} attend 1 argument, {} recu(s)", args.len()),
                Some("exemple: age: Int32 = read(\"Age: \")"),
            );
            return None;
        }

        let ty = expected.unwrap_or(IrType::String);
        if ty == IrType::Void || ty == IrType::Tensor {
            self.diagnostics.error(
                Some(span),
                format!("{name} runtime V0 ne peut pas lire {ty}"),
                Some("types supportes: Bool, entiers, Float32, Float64 et String"),
            );
            return None;
        }

        let prompt = self.lower_expr(&args[0], scope, Some(IrType::String))?;
        Some(IrExpr {
            ty,
            tensor: None,
            kind: IrExprKind::Read {
                prompt: Box::new(prompt),
            },
        })
    }

    fn lower_print_call(&mut self, args: &[Expr], span: Span, scope: &Scope) -> Option<IrExpr> {
        if args.len() != 1 {
            self.diagnostics.error(
                Some(span),
                format!("print attend 1 argument, {} recu(s)", args.len()),
                Some("runtime V0: print accepte scalaires, String et Tensor local"),
            );
            return None;
        }

        let value = self.lower_expr(&args[0], scope, None)?;
        if !is_printable_type(value.ty) {
            self.diagnostics.error(
                Some(args[0].span()),
                format!("print runtime V0 ne supporte pas {}", value.ty),
                Some("types supportes: Bool, entiers, Float32, Float64, String, Tensor"),
            );
            return None;
        }

        Some(IrExpr {
            ty: IrType::Void,
            tensor: None,
            kind: IrExprKind::Print {
                value: Box::new(value),
            },
        })
    }

    fn lower_tensor_builtin(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        let op = match name {
            "matmul" => IrTensorOp::Matmul,
            "relu" => IrTensorOp::Relu,
            "softmax" => IrTensorOp::Softmax,
            _ => return None,
        };

        let expected_arity = if op == IrTensorOp::Matmul { 2 } else { 1 };
        if args.len() != expected_arity {
            self.diagnostics.error(
                Some(span),
                format!(
                    "{name} attend {expected_arity} argument(s), {} recu(s)",
                    args.len()
                ),
                None,
            );
            return None;
        }

        let mut lowered_args = Vec::with_capacity(args.len());
        for arg in args {
            let value = self.lower_expr(arg, scope, Some(IrType::Tensor))?;
            if value.ty != IrType::Tensor {
                self.diagnostics.error(
                    Some(arg.span()),
                    format!("{name} attend un Tensor, recu {}", value.ty),
                    None,
                );
                return None;
            }
            lowered_args.push(value);
        }

        let info = match op {
            IrTensorOp::Matmul => {
                let left = lowered_args[0].tensor.as_ref()?;
                let right = lowered_args[1].tensor.as_ref()?;
                if left.shape.len() != 2
                    || right.shape.len() != 2
                    || left.shape[1] != right.shape[0]
                {
                    self.unsupported(
                        span,
                        "matmul LLVM IR V0 exige deux tenseurs 2D compatibles",
                        "exemple: [m, k] x [k, n] -> [m, n]",
                    );
                    return None;
                }
                if left.element != right.element {
                    self.unsupported(
                        span,
                        "matmul LLVM IR V0 exige deux tenseurs du meme element",
                        "convertis explicitement avant matmul",
                    );
                    return None;
                }
                TensorInfo {
                    element: left.element,
                    shape: vec![left.shape[0], right.shape[1]],
                    storage: TensorStorage::Dense,
                }
            }
            IrTensorOp::Relu => {
                let input = lowered_args[0].tensor.as_ref()?;
                TensorInfo {
                    element: input.element,
                    shape: input.shape.clone(),
                    storage: input.storage.clone(),
                }
            }
            IrTensorOp::Softmax => {
                let input = lowered_args[0].tensor.as_ref()?;
                if !matches!(
                    input.element,
                    TensorElement::Float32 | TensorElement::Float64
                ) {
                    self.unsupported(
                        span,
                        "softmax LLVM IR V0 exige Tensor<Float32> ou Tensor<Float64>",
                        "convertis le tenseur avant softmax",
                    );
                    return None;
                }
                TensorInfo {
                    element: input.element,
                    shape: input.shape.clone(),
                    storage: input.storage.clone(),
                }
            }
        };

        Some(IrExpr {
            ty: IrType::Tensor,
            tensor: Some(info),
            kind: IrExprKind::TensorOp {
                op,
                args: lowered_args,
            },
        })
    }

    fn lower_type(&mut self, ty: &TypeRef) -> Option<IrType> {
        if matches!(ty, TypeRef::Generic { name, .. } if name == "Tensor" || name == "SparseTensor")
        {
            self.tensor_info_from_type(ty)?;
            return Some(IrType::Tensor);
        }

        let TypeRef::Named { name, span } = ty else {
            self.unsupported(
                ty.span(),
                format!("type `{ty}` non supporte par LLVM IR V0"),
                "ce jalon accepte les scalaires primitifs, String et Tensor dense local",
            );
            return None;
        };

        let lowered = match name.as_str() {
            "Void" => IrType::Void,
            "Bool" => IrType::Bool,
            "String" => IrType::String,
            "Int8" => IrType::Int8,
            "Int16" => IrType::Int16,
            "Int32" => IrType::Int32,
            "Int64" => IrType::Int64,
            "UInt8" => IrType::UInt8,
            "UInt16" => IrType::UInt16,
            "UInt32" => IrType::UInt32,
            "UInt64" => IrType::UInt64,
            "Float32" => IrType::Float32,
            "Float64" => IrType::Float64,
            "Float16" | "Float8" | "Float4" | "Int4" => {
                self.unsupported(
                    *span,
                    format!("type `{name}` reserve aux optimisations IA futures"),
                    "LLVM IR V0 commence avec Int8/16/32/64, UInt8/16/32/64, Float32, Float64, String et Tensor dense local",
                );
                return None;
            }
            _ => {
                self.unsupported(
                    *span,
                    format!("type `{name}` non supporte par LLVM IR V0"),
                    "utilise un type scalaire primitif, String ou Tensor dense local pour ce jalon",
                );
                return None;
            }
        };

        Some(lowered)
    }

    fn value_info_from_type(&mut self, ty: &TypeRef) -> Option<IrValueInfo> {
        if matches!(ty, TypeRef::Generic { name, .. } if name == "Tensor" || name == "SparseTensor")
        {
            return self.tensor_info_from_type(ty).map(IrValueInfo::tensor);
        }

        self.lower_type(ty).map(IrValueInfo::scalar)
    }

    fn tensor_info_from_type(&mut self, ty: &TypeRef) -> Option<TensorInfo> {
        let TypeRef::Generic { name, args, span } = ty else {
            self.unsupported(
                ty.span(),
                format!("type `{ty}` non supporte comme Tensor LLVM IR V0"),
                "utilise Tensor<Element, shape=[...]>",
            );
            return None;
        };

        if name != "Tensor" && name != "SparseTensor" {
            self.unsupported(
                *span,
                format!("type `{name}` non supporte comme Tensor LLVM IR V0"),
                "seuls Tensor dense et SparseTensor dense-backed sont executables pour ce jalon",
            );
            return None;
        }

        let element = args.iter().find_map(|arg| {
            if let TypeArg::Type(ty) = arg {
                Some(ty)
            } else {
                None
            }
        });
        let Some(element) = element.and_then(|ty| self.tensor_element_from_type(ty)) else {
            self.unsupported(
                *span,
                "Tensor LLVM IR V0 exige un element numerique supporte",
                "utilise Int8/16/32/64, UInt8/16/32/64, Float32 ou Float64",
            );
            return None;
        };

        let shape = args.iter().find_map(|arg| {
            if let TypeArg::Shape { dimensions, .. } = arg {
                Some(dimensions.clone())
            } else {
                None
            }
        });
        let Some(shape) = shape else {
            self.unsupported(
                *span,
                "Tensor LLVM IR V0 exige shape=[...]",
                "exemple: Tensor<Int32, shape=[2, 2]>",
            );
            return None;
        };

        if shape.is_empty() || shape.contains(&0) {
            self.unsupported(
                *span,
                "shape Tensor invalide pour LLVM IR V0",
                "les dimensions doivent etre strictement positives",
            );
            return None;
        }

        let storage = if name == "SparseTensor" {
            let Some(pattern) = args.iter().find_map(|arg| {
                if let TypeArg::Pattern { value, .. } = arg {
                    Some(value.clone())
                } else {
                    None
                }
            }) else {
                self.unsupported(
                    *span,
                    "SparseTensor LLVM IR V0 exige pattern=\"...\"",
                    "exemple: SparseTensor<Int32, shape=[2, 2], pattern=\"coo\">",
                );
                return None;
            };
            TensorStorage::Sparse { pattern }
        } else {
            TensorStorage::Dense
        };

        Some(TensorInfo {
            element,
            shape,
            storage,
        })
    }

    fn tensor_element_from_type(&mut self, ty: &TypeRef) -> Option<TensorElement> {
        let TypeRef::Named { name, span } = ty else {
            self.unsupported(
                ty.span(),
                "element Tensor generique non supporte par LLVM IR V0",
                "utilise un type numerique nomme",
            );
            return None;
        };

        match name.as_str() {
            "Int8" => Some(TensorElement::Int8),
            "Int16" => Some(TensorElement::Int16),
            "Int32" => Some(TensorElement::Int32),
            "Int64" => Some(TensorElement::Int64),
            "UInt8" => Some(TensorElement::UInt8),
            "UInt16" => Some(TensorElement::UInt16),
            "UInt32" => Some(TensorElement::UInt32),
            "UInt64" => Some(TensorElement::UInt64),
            "Float32" => Some(TensorElement::Float32),
            "Float64" => Some(TensorElement::Float64),
            _ => {
                self.unsupported(
                    *span,
                    format!("element Tensor `{name}` non supporte par LLVM IR V0"),
                    "utilise Int8/16/32/64, UInt8/16/32/64, Float32 ou Float64",
                );
                None
            }
        }
    }

    fn lower_tensor_initializer(
        &mut self,
        initializer: &Expr,
        info: &TensorInfo,
        scope: &Scope,
        decl_span: Span,
    ) -> Option<IrExpr> {
        let Expr::Call {
            callee,
            type_args,
            args,
            span,
        } = initializer
        else {
            self.unsupported(
                initializer.span(),
                "Tensor LLVM IR V0 exige tensor(...) ou sparse_tensor(...) comme initialiseur",
                "exemple: x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)",
            );
            return None;
        };

        if !type_args.is_empty() {
            self.unsupported(
                *span,
                "tensor(...) LLVM IR V0 ne prend pas d'arguments generiques",
                "la forme et l'element viennent du type de la variable",
            );
            return None;
        }

        let Expr::Identifier { name, .. } = callee.as_ref() else {
            self.unsupported(
                *span,
                "constructeur Tensor complexe non supporte",
                "utilise tensor(...) directement",
            );
            return None;
        };

        let expected_constructor = match &info.storage {
            TensorStorage::Dense => "tensor",
            TensorStorage::Sparse { .. } => "sparse_tensor",
        };
        if name != expected_constructor {
            self.unsupported(
                initializer.span(),
                format!(
                    "{} LLVM IR V0 exige {expected_constructor}(...) comme initialiseur",
                    tensor_kind_name(info)
                ),
                "le constructeur doit correspondre au type declare",
            );
            return None;
        }

        let expected_len = info.element_count();
        if args.len() != expected_len {
            self.diagnostics.error(
                Some(decl_span),
                format!(
                    "tensor(...) contient {} element(s), {expected_len} attendu(s) par shape {:?}",
                    args.len(),
                    info.shape
                ),
                Some("le nombre de valeurs doit egaler le produit des dimensions"),
            );
            return None;
        }

        let element_ty = info.element.ir_type();
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            let value = self.lower_expr(arg, scope, Some(element_ty))?;
            values.push(value);
        }

        Some(IrExpr {
            ty: IrType::Tensor,
            tensor: Some(info.clone()),
            kind: IrExprKind::TensorLiteral {
                info: info.clone(),
                values,
            },
        })
    }

    fn lower_tensor_value(
        &mut self,
        initializer: &Expr,
        expected: &TensorInfo,
        scope: &Scope,
        decl_span: Span,
    ) -> Option<IrExpr> {
        if is_tensor_constructor_call(initializer) {
            return self.lower_tensor_initializer(initializer, expected, scope, decl_span);
        }

        let value = self.lower_expr(initializer, scope, Some(IrType::Tensor))?;
        if value.ty != IrType::Tensor {
            self.diagnostics.error(
                Some(initializer.span()),
                format!("initialiseur Tensor attendu, recu {}", value.ty),
                Some("utilise tensor(...), matmul(...), relu(...), softmax(...) ou un appel retournant Tensor"),
            );
            return None;
        }
        if value.tensor.as_ref() != Some(expected) {
            self.diagnostics.error(
                Some(initializer.span()),
                "Tensor incompatible avec le type attendu",
                Some("verifie element, shape et storage du Tensor"),
            );
            return None;
        }
        Some(value)
    }

    fn unsupported(&mut self, span: Span, message: impl Into<String>, hint: impl Into<String>) {
        let hint = hint.into();
        self.diagnostics.error(
            Some(span),
            message.into(),
            if hint.is_empty() { None } else { Some(&hint) },
        );
    }
}

#[derive(Clone, Debug)]
struct FunctionSignature {
    params: Vec<IrValueInfo>,
    return_type: IrType,
    return_tensor: Option<TensorInfo>,
    #[allow(dead_code)]
    span: Span,
}

#[derive(Clone, Debug)]
struct CapturedDecl {
    name: String,
    ty: TypeRef,
    initializer: Option<Expr>,
    span: Span,
}

impl CapturedDecl {
    fn from_var(decl: &VarDecl) -> Self {
        Self {
            name: decl.name.clone(),
            ty: decl.ty.clone(),
            initializer: decl.initializer.clone(),
            span: decl.span,
        }
    }

    fn from_const(decl: &ConstDecl) -> Self {
        Self {
            name: decl.name.clone(),
            ty: decl.ty.clone(),
            initializer: Some(decl.value.clone()),
            span: decl.span,
        }
    }
}

#[derive(Clone, Default)]
struct Scope {
    values: HashMap<String, ScopeEntry>,
}

impl Scope {
    fn define(&mut self, name: String, info: IrValueInfo, span: Span) {
        self.values.insert(
            name,
            ScopeEntry {
                info,
                span,
                tensor_assignable: true,
            },
        );
    }

    fn define_param(&mut self, name: String, info: IrValueInfo, span: Span) {
        self.values.insert(
            name,
            ScopeEntry {
                info,
                span,
                tensor_assignable: false,
            },
        );
    }

    fn lookup(&self, name: &str) -> Option<IrValueInfo> {
        self.lookup_entry(name).map(|entry| entry.info)
    }

    fn lookup_entry(&self, name: &str) -> Option<ScopeEntry> {
        self.values.get(name).cloned()
    }
}

#[derive(Clone, Debug)]
struct ScopeEntry {
    info: IrValueInfo,
    #[allow(dead_code)]
    span: Span,
    tensor_assignable: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct IrValueInfo {
    ty: IrType,
    tensor: Option<TensorInfo>,
}

impl IrValueInfo {
    fn scalar(ty: IrType) -> Self {
        Self { ty, tensor: None }
    }

    fn tensor(info: TensorInfo) -> Self {
        Self {
            ty: IrType::Tensor,
            tensor: Some(info),
        }
    }
}

fn is_literal(expr: &Expr) -> bool {
    matches!(expr, Expr::Literal(_))
}

fn is_tensor_constructor_call(expr: &Expr) -> bool {
    let Expr::Call { callee, .. } = expr else {
        return false;
    };
    matches!(
        callee.as_ref(),
        Expr::Identifier { name, .. } if name == "tensor" || name == "sparse_tensor"
    )
}

fn is_printable_type(ty: IrType) -> bool {
    matches!(
        ty,
        IrType::Bool
            | IrType::String
            | IrType::Tensor
            | IrType::Int8
            | IrType::Int16
            | IrType::Int32
            | IrType::Int64
            | IrType::UInt8
            | IrType::UInt16
            | IrType::UInt32
            | IrType::UInt64
            | IrType::Float32
            | IrType::Float64
    )
}

fn tensor_kind_name(info: &TensorInfo) -> &'static str {
    match &info.storage {
        TensorStorage::Dense => "Tensor",
        TensorStorage::Sparse { .. } => "SparseTensor",
    }
}

fn body_always_returns(body: &[IrStmt]) -> bool {
    body.iter().any(stmt_always_returns)
}

fn stmt_always_returns(stmt: &IrStmt) -> bool {
    match stmt {
        IrStmt::Return(_) => true,
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => {
            !else_body.is_empty()
                && body_always_returns(then_body)
                && body_always_returns(else_body)
        }
        IrStmt::Let { .. }
        | IrStmt::Assign { .. }
        | IrStmt::Expr(_)
        | IrStmt::Break
        | IrStmt::Continue
        | IrStmt::While { .. }
        | IrStmt::For { .. } => false,
    }
}

fn stmt_terminates_block(stmt: &IrStmt) -> bool {
    match stmt {
        IrStmt::Return(_) | IrStmt::Break | IrStmt::Continue => true,
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => {
            !else_body.is_empty()
                && body_terminates_block(then_body)
                && body_terminates_block(else_body)
        }
        IrStmt::Let { .. }
        | IrStmt::Assign { .. }
        | IrStmt::Expr(_)
        | IrStmt::While { .. }
        | IrStmt::For { .. } => false,
    }
}

fn body_terminates_block(body: &[IrStmt]) -> bool {
    body.iter().any(stmt_terminates_block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_source;

    fn lower(source: &str) -> Result<IrModule, Vec<Diagnostic>> {
        let program = check_source(source)
            .expect("source should be semantically valid")
            .program;
        lower_to_ir(&program)
    }

    #[test]
    fn lowers_scalar_function() {
        let module = lower(
            r#"
            fun add(a: Int32, b: Int32) -> Int32 {
                result: Int32 = a + b
                return result
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert_eq!(module.functions.len(), 1);
        assert_eq!(module.functions[0].name, "add");
    }

    #[test]
    fn lowers_if_else_statement() {
        let module = lower(
            r#"
            fun max(a: Int32, b: Int32) -> Int32 {
                if a > b {
                    return a
                } else {
                    return b
                }
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(module.functions[0].body[0], IrStmt::If { .. }));
    }

    #[test]
    fn lowers_print_int32_builtin() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                value: Int32 = 42
                print(value)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(
            &module.functions[0].body[1],
            IrStmt::Expr(IrExpr {
                kind: IrExprKind::Print { .. },
                ..
            })
        ));
    }

    #[test]
    fn lowers_print_bool_and_float_builtins() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                ok: Bool = true
                value: Float64 = 3.5
                print(ok)
                print(value)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(
            &module.functions[0].body[2],
            IrStmt::Expr(IrExpr {
                kind: IrExprKind::Print { .. },
                ..
            })
        ));
        assert!(matches!(
            &module.functions[0].body[3],
            IrStmt::Expr(IrExpr {
                kind: IrExprKind::Print { .. },
                ..
            })
        ));
    }

    #[test]
    fn lowers_read_builtin_from_expected_type() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                age: Int32 = read("age: ")
                name: String = input("name: ")
                print(age)
                print(name)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(
            &module.functions[0].body[0],
            IrStmt::Let {
                ty: IrType::Int32,
                value: IrExpr {
                    ty: IrType::Int32,
                    kind: IrExprKind::Read { .. },
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            &module.functions[0].body[1],
            IrStmt::Let {
                ty: IrType::String,
                value: IrExpr {
                    ty: IrType::String,
                    kind: IrExprKind::Read { .. },
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn lowers_while_loop() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                i: Int32 = 0
                limit: Int32 = 3
                one: Int32 = 1
                while i < limit {
                    i = i + one
                }
                return i
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(module.functions[0].body[3], IrStmt::While { .. }));
    }

    #[test]
    fn lowers_for_loop() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                total: Int32 = 0
                one: Int32 = 1
                for (i: Int32 = 0; i < 3; i = i + one) {
                    total = total + i
                }
                return total
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(module.functions[0].body[2], IrStmt::For { .. }));
    }

    #[test]
    fn lowers_print_string_and_tensor_builtins() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                message: String = "ok"
                values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                print(message)
                print(values)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(matches!(
            &module.functions[0].body[0],
            IrStmt::Let {
                ty: IrType::String,
                value: IrExpr {
                    kind: IrExprKind::String(_),
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            &module.functions[0].body[1],
            IrStmt::Let {
                ty: IrType::Tensor,
                value: IrExpr {
                    kind: IrExprKind::TensorLiteral { .. },
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            &module.functions[0].body[3],
            IrStmt::Expr(IrExpr {
                kind: IrExprKind::Print { .. },
                ..
            })
        ));
    }

    #[test]
    fn lowers_tensor_abi_and_tensor_ops() {
        let module = lower(
            r#"
            fun passthrough(x: Tensor<Int32, shape=[2, 2]>) -> Tensor<Int32, shape=[2, 2]> {
                return x
            }

            fun main() -> Int32 {
                a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
                c: Tensor<Int32, shape=[2, 2]> = matmul(a, b)
                d: Tensor<Int32, shape=[2, 2]> = relu(c)
                e: Tensor<Int32, shape=[2, 2]> = passthrough(d)
                print(e)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert!(module.functions[0].return_tensor.is_some());
        assert!(module.functions[0].params[0].tensor.is_some());
        assert!(matches!(
            &module.functions[1].body[2],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::TensorOp {
                        op: IrTensorOp::Matmul,
                        ..
                    },
                    ..
                },
                ..
            }
        ));
        assert!(matches!(
            &module.functions[1].body[4],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::Call { .. },
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn lowers_tensor_return_literal_with_interprocedural_ownership() {
        let module = lower(
            r#"
            fun make_values() -> Tensor<Int32, shape=[2, 2]> {
                return tensor(1, 2, 3, 4)
            }

            fun main() -> Int32 {
                values: Tensor<Int32, shape=[2, 2]> = make_values()
                print(values)
                return 0
            }
            "#,
        )
        .expect("IR lowering should use return Tensor context");

        assert!(module.functions[0].return_tensor.is_some());
        assert!(matches!(
            &module.functions[0].body[0],
            IrStmt::Return(Some(IrExpr {
                kind: IrExprKind::TensorLiteral { .. },
                ..
            }))
        ));
    }

    #[test]
    fn lowers_tensor_assignment() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
                b = a
                print(b)
                return 0
            }
            "#,
        )
        .expect("IR lowering should support Tensor assignment");

        assert!(matches!(
            &module.functions[0].body[2],
            IrStmt::Assign {
                ty: IrType::Tensor,
                tensor: Some(_),
                value: IrExpr {
                    kind: IrExprKind::Variable(name),
                    ..
                },
                ..
            } if name == "a"
        ));
    }

    #[test]
    fn lowers_model_and_class_member_functions() {
        let module = lower(
            r#"
            model Tiny {
                weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

                fun forward(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
                    return matmul(x, weights)
                }
            }

            class Linear () {
                weights: Tensor<Int32, shape=[2, 2]> = tensor(2, 0, 0, 3)

                fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
                    return matmul(x, weights)
                }
            }

            fun main() -> Int32 {
                input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
                model_output: Tensor<Int32, shape=[1, 2]> = Tiny.forward(input)
                class_output: Tensor<Int32, shape=[1, 2]> = Linear.apply(input)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert_eq!(module.functions[0].name, "Tiny.forward");
        assert_eq!(module.functions[1].name, "Linear.apply");
        assert_eq!(module.functions[2].name, "main");
        assert!(matches!(
            &module.functions[0].body[0],
            IrStmt::Let {
                name,
                value: IrExpr {
                    kind: IrExprKind::TensorLiteral { .. },
                    ..
                },
                ..
            } if name == "weights"
        ));
        assert!(matches!(
            &module.functions[0].body[1],
            IrStmt::Return(Some(IrExpr {
                kind: IrExprKind::TensorOp {
                    op: IrTensorOp::Matmul,
                    ..
                },
                ..
            }))
        ));
        assert!(matches!(
            &module.functions[2].body[1],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::Call { name, .. },
                    ..
                },
                ..
            } if name == "Tiny.forward"
        ));
        assert!(matches!(
            &module.functions[2].body[2],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::Call { name, .. },
                    ..
                },
                ..
            } if name == "Linear.apply"
        ));
    }

    #[test]
    fn lowers_sparse_tensor_constructor() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                x: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_tensor(1, 0, 0, 2)
                print(x)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        let IrStmt::Let { value, .. } = &module.functions[0].body[0] else {
            panic!("sparse tensor should be lowered as let");
        };
        assert!(matches!(
            value.tensor.as_ref().map(|info| &info.storage),
            Some(TensorStorage::Sparse { pattern }) if pattern == "coo"
        ));
    }

    #[test]
    fn lowers_break_and_continue() {
        let module = lower(
            r#"
            fun main() -> Int32 {
                i: Int32 = 0
                one: Int32 = 1
                limit: Int32 = 4
                while i < limit {
                    i = i + one
                    if i == one {
                        continue
                    }
                    if i == limit {
                        break
                    }
                }
                return i
            }
            "#,
        )
        .expect("IR lowering should succeed");

        let IrStmt::While { body, .. } = &module.functions[0].body[3] else {
            panic!("while should be lowered");
        };
        assert!(matches!(body[1], IrStmt::If { .. }));
        assert!(matches!(body[2], IrStmt::If { .. }));
    }

    #[test]
    fn rejects_tensor_without_initializer_for_llvm_v0() {
        let diagnostics = lower(
            r#"
            fun main() -> Void {
                x: Tensor<Int8, shape=[1, 2]>
            }
            "#,
        )
        .expect_err("IR lowering should fail");

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("sans initialiseur"))
        );
    }

    #[test]
    fn rejects_tensor_declared_inside_if_lifetime_scope() {
        let diagnostics = lower(
            r#"
            fun main() -> Int32 {
                flag: Bool = true
                if flag {
                    tmp: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                    print(tmp)
                }
                return 0
            }
            "#,
        )
        .expect_err("IR lowering should reject branch-local owned Tensor");

        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("portee conditionnelle ou iterative")
        }));
    }

    #[test]
    fn rejects_tensor_declared_inside_loop_lifetime_scope() {
        let diagnostics = lower(
            r#"
            fun main() -> Int32 {
                one: Int32 = 1
                for (i: Int32 = 0; i < 2; i = i + one) {
                    tmp: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                    print(tmp)
                }
                return 0
            }
            "#,
        )
        .expect_err("IR lowering should reject loop-local owned Tensor");

        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("portee conditionnelle ou iterative")
        }));
    }

    #[test]
    fn rejects_variable_without_initializer() {
        let diagnostics = lower(
            r#"
            fun main() -> Void {
                x: Int32
            }
            "#,
        )
        .expect_err("IR lowering should fail");

        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("sans initialiseur"))
        );
    }
}
