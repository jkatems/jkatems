use std::collections::HashMap;
use std::fmt;

use crate::ast::*;
use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};

#[derive(Clone, Debug, PartialEq)]
pub struct IrModule {
    pub objects: Vec<IrObjectType>,
    pub functions: Vec<IrFunction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrObjectType {
    pub name: String,
    pub fields: Vec<IrObjectField>,
    pub methods: Vec<IrObjectMethod>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrObjectField {
    pub name: String,
    pub info: IrValueInfo,
    pub initializer: IrExpr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrObjectMethod {
    pub name: String,
    pub function: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrFunction {
    pub name: String,
    pub annotations: Vec<IrAnnotation>,
    pub params: Vec<IrParam>,
    pub return_type: IrType,
    pub return_tensor: Option<TensorInfo>,
    pub return_object: Option<String>,
    pub body: Vec<IrStmt>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IrAnnotation {
    pub name: String,
}

impl IrFunction {
    pub fn has_annotation(&self, name: &str) -> bool {
        self.annotations
            .iter()
            .any(|annotation| annotation.name == name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrParam {
    pub name: String,
    pub ty: IrType,
    pub tensor: Option<TensorInfo>,
    pub object: Option<String>,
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
    FieldAssign {
        object: IrExpr,
        field: String,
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
    Try {
        body: Vec<IrStmt>,
        error_name: String,
        catch_body: Vec<IrStmt>,
    },
    Profile {
        body: Vec<IrStmt>,
    },
    Return(Option<IrExpr>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IrExpr {
    pub ty: IrType,
    pub tensor: Option<TensorInfo>,
    pub object: Option<String>,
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
        constructor: TensorConstructor,
        values: Vec<IrExpr>,
    },
    TensorOp {
        op: IrTensorOp,
        args: Vec<IrExpr>,
    },
    ObjectConstruct {
        object: String,
        fields: Vec<(String, IrExpr)>,
        init: Option<String>,
        init_args: Vec<IrExpr>,
    },
    DynamicCall {
        method: String,
        slot: usize,
        args: Vec<IrExpr>,
    },
    LoadModel {
        object: String,
        fields: Vec<(String, IrExpr)>,
        path: Box<IrExpr>,
    },
    SaveModel {
        object: Box<IrExpr>,
        path: Box<IrExpr>,
    },
    ObjectField {
        object: Box<IrExpr>,
        field: String,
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
    Cast {
        value: Box<IrExpr>,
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
    MatmulRelu,
    MatmulReluSoftmax,
    Relu,
    Softmax,
    ToSparseCoo,
    ToSparseCsr,
    ToDense,
    Quantize,
    Dequantize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TensorConstructor {
    Dense,
    SparseDebug,
    SparseCoo,
    SparseCsr,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IrType {
    Void,
    Bool,
    String,
    Tensor,
    Object,
    Char,
    Int4,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float4,
    Float8,
    Float16,
    Float32,
    Float64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TensorInfo {
    pub element: TensorElement,
    pub shape: Vec<TensorShapeDim>,
    pub storage: TensorStorage,
}

impl TensorInfo {
    pub fn static_element_count(&self) -> Option<usize> {
        self.shape
            .iter()
            .map(TensorShapeDim::static_value)
            .try_fold(1usize, |acc, value| value.map(|value| acc * value))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TensorShapeDim {
    Static(usize),
    Dynamic(String),
}

impl TensorShapeDim {
    pub fn static_value(&self) -> Option<usize> {
        match self {
            Self::Static(value) => Some(*value),
            Self::Dynamic(_) => None,
        }
    }
}

impl fmt::Display for TensorShapeDim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(value) => write!(f, "{value}"),
            Self::Dynamic(name) => f.write_str(name),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TensorStorage {
    Dense,
    Sparse { pattern: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TensorElement {
    Int4,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float4,
    Float8,
    Float16,
    Float32,
    Float64,
}

impl TensorElement {
    pub fn ir_type(self) -> IrType {
        match self {
            Self::Int4 => IrType::Int4,
            Self::Int8 => IrType::Int8,
            Self::Int16 => IrType::Int16,
            Self::Int32 => IrType::Int32,
            Self::Int64 => IrType::Int64,
            Self::UInt8 => IrType::UInt8,
            Self::UInt16 => IrType::UInt16,
            Self::UInt32 => IrType::UInt32,
            Self::UInt64 => IrType::UInt64,
            Self::Float4 => IrType::Float4,
            Self::Float8 => IrType::Float8,
            Self::Float16 => IrType::Float16,
            Self::Float32 => IrType::Float32,
            Self::Float64 => IrType::Float64,
        }
    }
}

impl fmt::Display for TensorElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Int4 => "Int4",
            Self::Int8 => "Int8",
            Self::Int16 => "Int16",
            Self::Int32 => "Int32",
            Self::Int64 => "Int64",
            Self::UInt8 => "UInt8",
            Self::UInt16 => "UInt16",
            Self::UInt32 => "UInt32",
            Self::UInt64 => "UInt64",
            Self::Float4 => "Float4",
            Self::Float8 => "Float8",
            Self::Float16 => "Float16",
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
                | Self::Char
                | Self::Int4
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
        matches!(
            self,
            Self::Int4 | Self::Int8 | Self::Int16 | Self::Int32 | Self::Int64
        )
    }

    pub fn is_unsigned_integer(self) -> bool {
        matches!(
            self,
            Self::UInt8 | Self::UInt16 | Self::UInt32 | Self::UInt64
        )
    }

    pub fn is_float(self) -> bool {
        matches!(
            self,
            Self::Float4 | Self::Float8 | Self::Float16 | Self::Float32 | Self::Float64
        )
    }

    pub fn zero_literal(self) -> &'static str {
        match self {
            Self::Void => "",
            Self::String | Self::Tensor => "null",
            Self::Object => "null",
            Self::Bool => "0",
            Self::Float4 | Self::Float8 | Self::Float16 | Self::Float32 | Self::Float64 => "0.0",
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
            Self::Object => "Object",
            Self::Char => "Char",
            Self::Int4 => "Int4",
            Self::Int8 => "Int8",
            Self::Int16 => "Int16",
            Self::Int32 => "Int32",
            Self::Int64 => "Int64",
            Self::UInt8 => "UInt8",
            Self::UInt16 => "UInt16",
            Self::UInt32 => "UInt32",
            Self::UInt64 => "UInt64",
            Self::Float4 => "Float4",
            Self::Float8 => "Float8",
            Self::Float16 => "Float16",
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
    objects: HashMap<String, IrObjectType>,
    class_parents: HashMap<String, String>,
    loop_depth: usize,
    tensor_lifetime_scope_depth: usize,
}

impl Lowerer {
    fn lower(&mut self, program: &Program) -> Result<IrModule, Vec<Diagnostic>> {
        self.collect_object_types(program);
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
                    "constante top-level non supportee par LLVM IR V1",
                    "place la constante dans une fonction pour ce jalon",
                ),
                Item::Declaration(Declaration::Var(decl)) => self.unsupported(
                    decl.span,
                    "variable top-level non supportee par LLVM IR V1",
                    "place la variable dans une fonction pour ce jalon",
                ),
                Item::Statement(stmt) => self.unsupported(
                    stmt.span(),
                    "instruction top-level non supportee par LLVM IR V1",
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
            Ok(IrModule {
                objects: self.objects.values().cloned().collect(),
                functions,
            })
        }
    }

    fn collect_object_types(&mut self, program: &Program) {
        for item in &program.items {
            match item {
                Item::Declaration(Declaration::Model(model)) => {
                    let fields = model
                        .members
                        .iter()
                        .filter_map(|member| {
                            let ModelMember::Var(field) = member else {
                                return None;
                            };
                            self.object_field_from_var(field)
                        })
                        .collect::<Vec<_>>();
                    self.objects.insert(
                        model.name.clone(),
                        IrObjectType {
                            name: model.name.clone(),
                            fields,
                            methods: model
                                .members
                                .iter()
                                .filter_map(|member| {
                                    let ModelMember::Function(function) = member else {
                                        return None;
                                    };
                                    Some(IrObjectMethod {
                                        name: function.name.clone(),
                                        function: format!("{}.{}", model.name, function.name),
                                    })
                                })
                                .collect(),
                        },
                    );
                }
                Item::Declaration(Declaration::Class(class)) => {
                    if let Some(parent) = &class.parent {
                        self.class_parents
                            .insert(class.name.clone(), parent.clone());
                    }
                    let mut fields = class
                        .parent
                        .as_ref()
                        .and_then(|parent| self.objects.get(parent).cloned())
                        .map(|object| object.fields)
                        .unwrap_or_default();
                    let mut methods = class
                        .parent
                        .as_ref()
                        .and_then(|parent| self.objects.get(parent).cloned())
                        .map(|object| object.methods)
                        .unwrap_or_default();
                    fields.extend(class.members.iter().filter_map(|member| match member {
                        ClassMember::Const(constant) => self.object_field_from_const(constant),
                        ClassMember::Var(field) => self.object_field_from_var(field),
                        ClassMember::Function(_) => None,
                    }));
                    for member in &class.members {
                        let ClassMember::Function(function) = member else {
                            continue;
                        };
                        let function_name = format!("{}.{}", class.name, function.name);
                        if let Some(existing) = methods
                            .iter_mut()
                            .find(|method| method.name == function.name)
                        {
                            existing.function = function_name;
                        } else {
                            methods.push(IrObjectMethod {
                                name: function.name.clone(),
                                function: function_name,
                            });
                        }
                    }
                    self.objects.insert(
                        class.name.clone(),
                        IrObjectType {
                            name: class.name.clone(),
                            fields,
                            methods,
                        },
                    );
                }
                _ => {}
            }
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
                            self.collect_method_signature(&model.name, function);
                        }
                    }
                }
                Item::Declaration(Declaration::Class(class)) => {
                    for member in &class.members {
                        if let ClassMember::Function(function) = member {
                            self.collect_method_signature(&class.name, function);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn collect_method_signature(&mut self, owner: &str, function: &FunctionDecl) {
        let Some(return_info) = self.value_info_from_type(&function.return_type) else {
            return;
        };

        let mut params = vec![IrValueInfo::object(owner.to_string())];
        for param in &function.params {
            let Some(info) = self.value_info_from_type(&param.ty) else {
                continue;
            };
            params.push(info);
        }

        self.signatures.insert(
            format!("{owner}.{}", function.name),
            FunctionSignature {
                params,
                return_type: return_info.ty,
                return_tensor: return_info.tensor,
                return_object: return_info.object,
                span: function.span,
            },
        );
    }

    fn object_field_from_var(&mut self, field: &VarDecl) -> Option<IrObjectField> {
        let info = self.value_info_from_type(&field.ty)?;
        let initializer = field.initializer.as_ref()?;
        let value = self.lower_object_field_initializer(initializer, &info, field.span)?;
        Some(IrObjectField {
            name: field.name.clone(),
            info,
            initializer: value,
        })
    }

    fn object_field_from_const(&mut self, constant: &ConstDecl) -> Option<IrObjectField> {
        let info = self.value_info_from_type(&constant.ty)?;
        let value = self.lower_object_field_initializer(&constant.value, &info, constant.span)?;
        Some(IrObjectField {
            name: constant.name.clone(),
            info,
            initializer: value,
        })
    }

    fn lower_object_field_initializer(
        &mut self,
        initializer: &Expr,
        info: &IrValueInfo,
        span: Span,
    ) -> Option<IrExpr> {
        let scope = Scope::default();
        if info.ty == IrType::Tensor {
            self.lower_tensor_value(initializer, info.tensor.as_ref()?, &scope, span)
        } else {
            self.lower_expr(initializer, &scope, Some(info.ty))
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
                return_object: return_info.object,
                span: function.span,
            },
        );
    }

    fn lower_function(&mut self, function: &FunctionDecl) -> Option<IrFunction> {
        self.lower_function_with_self(function.name.clone(), function, None)
    }

    fn lower_function_with_self(
        &mut self,
        emitted_name: String,
        function: &FunctionDecl,
        self_object: Option<&str>,
    ) -> Option<IrFunction> {
        let return_info = self.value_info_from_type(&function.return_type)?;
        let return_type = return_info.ty;
        let mut scope = Scope::default();
        let mut params = Vec::new();
        let mut body = Vec::new();

        if let Some(object_name) = self_object {
            let info = IrValueInfo::object(object_name.to_string());
            scope.define_param("self".to_string(), info.clone(), function.span);
            params.push(IrParam {
                name: "self".to_string(),
                ty: IrType::Object,
                tensor: None,
                object: info.object,
            });
            if let Some(parent) = self.class_parents.get(object_name).cloned() {
                scope.define_param(
                    "super".to_string(),
                    IrValueInfo::object(parent),
                    function.span,
                );
            }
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
                object: info.object,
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
                    "fonction `{}` sans return compatible LLVM IR V1",
                    function.name
                ),
                Some("ajoute un return top-level dans le corps de la fonction"),
            );
        }

        Some(IrFunction {
            name: emitted_name,
            annotations: lower_annotations(&function.annotations),
            params,
            return_type,
            return_tensor: return_info.tensor,
            return_object: return_info.object,
            body,
        })
    }

    fn lower_model_functions(&mut self, model: &ModelDecl) -> Vec<IrFunction> {
        model
            .members
            .iter()
            .filter_map(|member| {
                if let ModelMember::Function(function) = member {
                    self.lower_function_with_self(
                        format!("{}.{}", model.name, function.name),
                        function,
                        Some(&model.name),
                    )
                } else {
                    None
                }
            })
            .collect()
    }

    fn lower_class_functions(&mut self, class: &ClassDecl) -> Vec<IrFunction> {
        class
            .members
            .iter()
            .filter_map(|member| {
                if let ClassMember::Function(function) = member {
                    self.lower_function_with_self(
                        format!("{}.{}", class.name, function.name),
                        function,
                        Some(&class.name),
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
                        "break en dehors d'une boucle LLVM IR V1",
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
                        "continue en dehors d'une boucle LLVM IR V1",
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
                        Some("les branches LLVM V1 exigent une condition Bool"),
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
                        Some("les boucles LLVM V1 exigent une condition Bool"),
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
                        Some("les boucles LLVM V1 exigent une condition Bool"),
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
            Statement::Try {
                body,
                error_name,
                catch_body,
                ..
            } => {
                let mut body_scope = scope.clone();
                let body = self.lower_statement_sequence(
                    &body.statements,
                    &mut body_scope,
                    return_type,
                    return_tensor,
                );
                let mut catch_scope = scope.clone();
                catch_scope.define(
                    error_name.clone(),
                    IrValueInfo::scalar(IrType::String),
                    catch_body.span,
                );
                let catch_body = self.lower_statement_sequence(
                    &catch_body.statements,
                    &mut catch_scope,
                    return_type,
                    return_tensor,
                );
                Some(IrStmt::Try {
                    body,
                    error_name: error_name.clone(),
                    catch_body,
                })
            }
            Statement::Profile { body, .. } => {
                let mut profile_scope = scope.clone();
                let body = self.lower_statement_sequence(
                    &body.statements,
                    &mut profile_scope,
                    return_type,
                    return_tensor,
                );
                Some(IrStmt::Profile { body })
            }
        }
    }

    fn lower_var_decl(&mut self, decl: &VarDecl, scope: &mut Scope) -> Option<IrStmt> {
        let mut info = self.value_info_from_type(&decl.ty)?;
        let ty = info.ty;
        if ty == IrType::Tensor && !self.ensure_tensor_lifetime_scope(decl.span) {
            return None;
        }
        let Some(initializer) = &decl.initializer else {
            self.diagnostics.error(
                Some(decl.span),
                "variable sans initialiseur non supportee par LLVM IR V1",
                Some("LLVM IR V1 exige une valeur initiale explicite"),
            );
            scope.define(decl.name.clone(), info, decl.span);
            return None;
        };
        let value = if ty == IrType::Tensor {
            let tensor = info.tensor.as_ref()?;
            self.lower_tensor_value(initializer, tensor, scope, decl.span)?
        } else {
            if ty == IrType::Object
                && let Some(object) = info.object.clone()
            {
                scope.define(
                    "__jkatems_expected_object".to_string(),
                    IrValueInfo {
                        ty: IrType::Object,
                        tensor: None,
                        object: Some(object),
                    },
                    decl.span,
                );
            }
            let lowered = self.lower_expr(initializer, scope, Some(ty));
            scope.values.remove("__jkatems_expected_object");
            lowered?
        };
        if ty == IrType::Object && value.object.is_some() {
            info.object = value.object.clone();
        }
        scope.define(decl.name.clone(), info, decl.span);
        Some(IrStmt::Let {
            name: decl.name.clone(),
            ty,
            value,
        })
    }

    fn lower_assignment(&mut self, assignment: &Assignment, scope: &mut Scope) -> Option<IrStmt> {
        if let Some((object_name, field)) = assignment.target.split_once('.') {
            let object = self.lower_expr(
                &Expr::Identifier {
                    name: object_name.to_string(),
                    span: assignment.span,
                },
                scope,
                Some(IrType::Object),
            )?;
            let field_expr = self.lower_member_expr(
                &Expr::Identifier {
                    name: object_name.to_string(),
                    span: assignment.span,
                },
                field,
                assignment.span,
                scope,
            )?;
            let value = if field_expr.ty == IrType::Tensor {
                self.lower_tensor_value(
                    &assignment.value,
                    field_expr.tensor.as_ref()?,
                    scope,
                    assignment.span,
                )?
            } else {
                self.lower_expr(&assignment.value, scope, Some(field_expr.ty))?
            };
            return Some(IrStmt::FieldAssign {
                object,
                field: field.to_string(),
                value,
            });
        }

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
                    "assignation Tensor sur parametre emprunte non supportee par LLVM IR V1",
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
            "Tensor local possede dans une portee conditionnelle ou iterative non supporte par LLVM IR V1",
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
                        Some("LLVM IR V1 ne supporte que les variables locales et parametres"),
                    );
                    return None;
                };
                Some(IrExpr {
                    ty: info.ty,
                    tensor: info.tensor,
                    object: info.object,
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
                        "operateur unaire LLVM IR V1 exige un type numerique",
                        None,
                    );
                    return None;
                }
                Some(IrExpr {
                    ty: expr.ty,
                    tensor: None,
                    object: None,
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
            Expr::Member {
                object,
                field,
                span,
            } => self.lower_member_expr(object, field, *span, scope),
        }
    }

    fn lower_member_expr(
        &mut self,
        object: &Expr,
        field: &str,
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        let object_expr = self.lower_expr(object, scope, Some(IrType::Object))?;
        let Some(object_name) = object_expr.object.as_ref() else {
            self.unsupported(
                span,
                "acces membre exige une instance model/class",
                "utilise self.champ ou instance.champ",
            );
            return None;
        };
        let Some(object_ty) = self.objects.get(object_name) else {
            self.unsupported(span, format!("type objet `{object_name}` inconnu"), "");
            return None;
        };
        let Some(field_info) = object_ty
            .fields
            .iter()
            .find(|candidate| candidate.name == field)
            .map(|field| field.info.clone())
        else {
            self.unsupported(
                span,
                format!("champ `{field}` absent de `{object_name}`"),
                "verifie la declaration du model/class",
            );
            return None;
        };
        Some(IrExpr {
            ty: field_info.ty,
            tensor: field_info.tensor,
            object: field_info.object,
            kind: IrExprKind::ObjectField {
                object: Box::new(object_expr),
                field: field.to_string(),
            },
        })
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
                    object: None,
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
                    object: None,
                    kind: IrExprKind::Float(*value),
                })
            }
            Literal::Bool { value, .. } => Some(IrExpr {
                ty: IrType::Bool,
                tensor: None,
                object: None,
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
                    object: None,
                    kind: IrExprKind::String(value.clone()),
                })
            }
            Literal::Char { value, .. } => Some(IrExpr {
                ty: IrType::Char,
                tensor: None,
                object: None,
                kind: IrExprKind::Integer(*value as i64),
            }),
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
                    "LLVM IR V1 exige deux operandes du meme type, recu {} et {}",
                    left.ty, right.ty
                ),
                Some("ajoute un cast explicite ou aligne les annotations de type"),
            );
            return None;
        }

        if matches!(op, IrBinaryOp::And | IrBinaryOp::Or) && left.ty != IrType::Bool {
            self.diagnostics
                .error(Some(span), "and/or LLVM IR V1 exigent Bool", None);
            return None;
        }

        Some(IrExpr {
            ty: result_type,
            tensor: None,
            object: None,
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
            if let Expr::Identifier { name, .. } = callee
                && matches!(name.as_str(), "cast" | "quantize" | "dequantize")
            {
                return self.lower_conversion_builtin(name, type_args, args, span, scope);
            }
            self.unsupported(
                span,
                "appel generique non supporte par LLVM IR V1",
                "seuls cast<T>, quantize<T> et dequantize<T> sont disponibles",
            );
            return None;
        }

        let (name, is_member_call, receiver) = match callee {
            Expr::Identifier { name, .. } => {
                if self.objects.contains_key(name) {
                    return self.lower_object_constructor(name, args, span, scope);
                }
                (name.clone(), false, None)
            }
            Expr::Member { object, field, .. } => {
                let Expr::Identifier { name: owner, .. } = object.as_ref() else {
                    self.unsupported(
                        span,
                        "callee membre complexe non supporte par LLVM IR V1",
                        "utilise NomModele.forward(...) ou NomClasse.methode(...) pour ce jalon",
                    );
                    return None;
                };
                if owner == "super" {
                    let Some(info) = scope.lookup("super") else {
                        self.unsupported(
                            span,
                            "super utilise en dehors d'une classe enfant",
                            "utilise super.methode(...) uniquement dans une methode avec parent",
                        );
                        return None;
                    };
                    let parent_name = info.object.as_ref()?;
                    let Some(method_name) = self.resolve_method_name(parent_name, field) else {
                        self.unsupported(
                            span,
                            format!("methode parente `{field}` absente de `{parent_name}`"),
                            "verifie la classe parente",
                        );
                        return None;
                    };
                    (
                        method_name,
                        true,
                        Some(Expr::Identifier {
                            name: "self".to_string(),
                            span,
                        }),
                    )
                } else if let Some(info) = scope.lookup(owner)
                    && info.ty == IrType::Object
                {
                    let object_name = info.object.as_ref()?;
                    let Some(method_name) = self.resolve_method_name(object_name, field) else {
                        self.unsupported(
                            span,
                            format!("methode `{field}` absente de `{object_name}`"),
                            "verifie la classe concrete ou ses parents",
                        );
                        return None;
                    };
                    let Some(slot) = self.method_slot(object_name, field) else {
                        self.unsupported(
                            span,
                            format!("slot vtable absent pour `{object_name}.{field}`"),
                            "verifie la declaration de la classe ou de son parent",
                        );
                        return None;
                    };
                    return self.lower_dynamic_method_call(
                        method_name,
                        slot,
                        Expr::Identifier {
                            name: owner.clone(),
                            span,
                        },
                        args,
                        span,
                        scope,
                    );
                } else if self.objects.contains_key(owner) {
                    let Some(method_name) = self.resolve_method_name(owner, field) else {
                        self.unsupported(
                            span,
                            format!("methode `{field}` absente de `{owner}`"),
                            "verifie la classe ou ses parents",
                        );
                        return None;
                    };
                    (
                        method_name,
                        true,
                        Some(Expr::Call {
                            callee: Box::new(Expr::Identifier {
                                name: owner.clone(),
                                span,
                            }),
                            type_args: Vec::new(),
                            args: Vec::new(),
                            span,
                        }),
                    )
                } else {
                    (format!("{owner}.{field}"), true, None)
                }
            }
            _ => {
                self.unsupported(
                    span,
                    "callee complexe non supporte par LLVM IR V1",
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

        if !is_member_call
            && matches!(
                name.as_str(),
                "matmul" | "relu" | "softmax" | "to_sparse_coo" | "to_sparse_csr" | "to_dense"
            )
        {
            return self.lower_tensor_builtin(&name, args, span, scope);
        }

        if !is_member_call && name == "load_model" {
            return self.lower_load_model_call(args, span, scope, expected);
        }

        if !is_member_call && name == "save_model" {
            return self.lower_save_model_call(args, span, scope);
        }

        if !is_member_call
            && matches!(
                name.as_str(),
                "tensor" | "sparse_tensor" | "sparse_coo" | "sparse_csr"
            )
        {
            self.unsupported(
                span,
                format!("{name}(...) exige un contexte Tensor explicite en LLVM IR V1"),
                "exemple: x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)",
            );
            return None;
        }

        let Some(signature) = self.signatures.get(&name).cloned() else {
            self.unsupported(
                span,
                format!("fonction `{name}` non emise en LLVM IR V1"),
                "seuls les appels aux fonctions top-level Jkatems sont supportes",
            );
            return None;
        };

        let effective_arg_count = args.len() + usize::from(receiver.is_some());
        if effective_arg_count != signature.params.len() {
            self.diagnostics.error(
                Some(span),
                format!(
                    "appel `{name}` avec {} argument(s), {} attendu(s)",
                    effective_arg_count,
                    signature.params.len()
                ),
                None,
            );
            return None;
        }

        let mut lowered_args = Vec::new();
        let mut call_args = Vec::new();
        if let Some(receiver) = receiver {
            call_args.push(receiver);
        }
        call_args.extend(args.iter().cloned());
        for (arg, expected) in call_args.iter().zip(signature.params.iter()) {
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
                if !tensor_infos_compatible(expected.tensor.as_ref(), lowered.tensor.as_ref()) {
                    self.diagnostics.error(
                        Some(arg.span()),
                        "argument Tensor incompatible avec la signature appelee",
                        Some("verifie element, shape et storage du parametre Tensor"),
                    );
                    return None;
                }
            }
            if expected.ty == IrType::Object
                && (lowered.ty != IrType::Object
                    || !self
                        .object_assignable(lowered.object.as_deref(), expected.object.as_deref()))
            {
                self.diagnostics.error(
                    Some(arg.span()),
                    "argument self incompatible avec la methode appelee",
                    Some("utilise une instance du bon model/class"),
                );
                return None;
            }
            lowered_args.push(lowered);
        }

        Some(IrExpr {
            ty: signature.return_type,
            tensor: signature.return_tensor,
            object: signature.return_object,
            kind: IrExprKind::Call {
                name,
                args: lowered_args,
            },
        })
    }

    fn lower_dynamic_method_call(
        &mut self,
        signature_name: String,
        slot: usize,
        receiver: Expr,
        args: &[Expr],
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        let Some(signature) = self.signatures.get(&signature_name).cloned() else {
            self.unsupported(
                span,
                format!("methode `{signature_name}` non emise en LLVM IR V1"),
                "verifie la classe concrete ou ses parents",
            );
            return None;
        };
        if args.len() + 1 != signature.params.len() {
            self.diagnostics.error(
                Some(span),
                format!(
                    "appel `{signature_name}` avec {} argument(s), {} attendu(s)",
                    args.len() + 1,
                    signature.params.len()
                ),
                None,
            );
            return None;
        }

        let mut lowered_args = Vec::new();
        let mut call_args = vec![receiver];
        call_args.extend(args.iter().cloned());
        for (arg, expected) in call_args.iter().zip(signature.params.iter()) {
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
                if !tensor_infos_compatible(expected.tensor.as_ref(), lowered.tensor.as_ref()) {
                    self.diagnostics.error(
                        Some(arg.span()),
                        "argument Tensor incompatible avec la signature appelee",
                        Some("verifie element, shape et storage du parametre Tensor"),
                    );
                    return None;
                }
            }
            if expected.ty == IrType::Object && lowered.ty != IrType::Object {
                self.diagnostics.error(
                    Some(arg.span()),
                    "argument self incompatible avec la methode appelee",
                    Some("utilise une instance du bon model/class"),
                );
                return None;
            }
            lowered_args.push(lowered);
        }
        let method = signature_name
            .rsplit('.')
            .next()
            .unwrap_or(&signature_name)
            .to_string();

        Some(IrExpr {
            ty: signature.return_type,
            tensor: signature.return_tensor,
            object: signature.return_object,
            kind: IrExprKind::DynamicCall {
                method,
                slot,
                args: lowered_args,
            },
        })
    }

    fn lower_object_constructor(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        let object = self.objects.get(name).cloned()?;
        let init_name = self.resolve_method_name(name, "init");
        let mut init_args = Vec::new();
        if let Some(init_function) = init_name.as_ref() {
            let signature = self.signatures.get(init_function).cloned()?;
            if args.len() + 1 != signature.params.len() {
                self.diagnostics.error(
                    Some(span),
                    format!(
                        "constructeur `{name}` avec {} argument(s), {} attendu(s)",
                        args.len(),
                        signature.params.len().saturating_sub(1)
                    ),
                    Some("la signature vient de fun init(...) -> Void"),
                );
                return None;
            }
            for (arg, expected) in args.iter().zip(signature.params.iter().skip(1)) {
                init_args.push(self.lower_expr(arg, scope, Some(expected.ty))?);
            }
        } else if !args.is_empty() {
            self.diagnostics.error(
                Some(span),
                format!("`{name}` n'a pas de constructeur init(...)"),
                Some("ajoute fun init(...) -> Void ou appelle Type() sans argument"),
            );
            return None;
        }
        Some(IrExpr {
            ty: IrType::Object,
            tensor: None,
            object: Some(name.to_string()),
            kind: IrExprKind::ObjectConstruct {
                object: object.name,
                fields: object
                    .fields
                    .into_iter()
                    .map(|field| (field.name, field.initializer))
                    .collect(),
                init: init_name,
                init_args,
            },
        })
    }

    fn lower_load_model_call(
        &mut self,
        args: &[Expr],
        span: Span,
        scope: &Scope,
        expected: Option<IrType>,
    ) -> Option<IrExpr> {
        if args.len() != 1 {
            self.diagnostics.error(
                Some(span),
                format!("load_model attend 1 argument, {} recu(s)", args.len()),
                Some("exemple: layer: Linear = load_model(\"linear.jkm\")"),
            );
            return None;
        }
        if expected != Some(IrType::Object) {
            self.diagnostics.error(
                Some(span),
                "load_model exige un contexte model/class explicite",
                Some("declare la variable cible: layer: Linear = load_model(\"linear.jkm\")"),
            );
            return None;
        }

        let object_name = self.expected_object_name_from_scope_context(scope, span)?;
        let object = self.objects.get(&object_name).cloned()?;
        let path = self.lower_expr(&args[0], scope, Some(IrType::String))?;
        Some(IrExpr {
            ty: IrType::Object,
            tensor: None,
            object: Some(object_name.clone()),
            kind: IrExprKind::LoadModel {
                object: object_name,
                fields: object
                    .fields
                    .into_iter()
                    .map(|field| (field.name, field.initializer))
                    .collect(),
                path: Box::new(path),
            },
        })
    }

    fn expected_object_name_from_scope_context(
        &mut self,
        scope: &Scope,
        span: Span,
    ) -> Option<String> {
        let Some(name) = scope.lookup("__jkatems_expected_object") else {
            self.diagnostics.error(
                Some(span),
                "type objet attendu absent pour load_model",
                Some("utilise load_model seulement dans une declaration typee model/class"),
            );
            return None;
        };
        name.object.clone()
    }

    fn lower_save_model_call(
        &mut self,
        args: &[Expr],
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        if args.len() != 2 {
            self.diagnostics.error(
                Some(span),
                format!("save_model attend 2 arguments, {} recu(s)", args.len()),
                Some("exemple: save_model(layer, \"linear.jkm\")"),
            );
            return None;
        }
        let object = self.lower_expr(&args[0], scope, Some(IrType::Object))?;
        if object.ty != IrType::Object || object.object.is_none() {
            self.diagnostics.error(
                Some(args[0].span()),
                "save_model attend une instance model/class en premier argument",
                Some("exemple: save_model(layer, \"linear.jkm\")"),
            );
            return None;
        }
        let path = self.lower_expr(&args[1], scope, Some(IrType::String))?;
        Some(IrExpr {
            ty: IrType::Void,
            tensor: None,
            object: None,
            kind: IrExprKind::SaveModel {
                object: Box::new(object),
                path: Box::new(path),
            },
        })
    }

    fn resolve_method_name(&self, object: &str, method: &str) -> Option<String> {
        let mut cursor = Some(object);
        while let Some(name) = cursor {
            let candidate = format!("{name}.{method}");
            if self.signatures.contains_key(&candidate) {
                return Some(candidate);
            }
            cursor = self.class_parents.get(name).map(String::as_str);
        }
        None
    }

    fn method_slot(&self, object: &str, method: &str) -> Option<usize> {
        self.objects
            .get(object)?
            .methods
            .iter()
            .position(|candidate| candidate.name == method)
    }

    fn object_assignable(&self, actual: Option<&str>, expected: Option<&str>) -> bool {
        let (Some(actual), Some(expected)) = (actual, expected) else {
            return actual == expected;
        };
        actual == expected || self.class_inherits(actual, expected)
    }

    fn class_inherits(&self, child: &str, parent: &str) -> bool {
        let mut cursor = child;
        let mut visited = std::collections::HashSet::new();
        while let Some(next) = self.class_parents.get(cursor) {
            if !visited.insert(cursor.to_string()) {
                return false;
            }
            if next == parent {
                return true;
            }
            cursor = next;
        }
        false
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
                format!("{name} runtime V1 ne peut pas lire {ty}"),
                Some("types supportes: Bool, entiers, Float32, Float64 et String"),
            );
            return None;
        }

        let prompt = self.lower_expr(&args[0], scope, Some(IrType::String))?;
        Some(IrExpr {
            ty,
            tensor: None,
            object: None,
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
                Some("runtime V1: print accepte scalaires, String et Tensor local"),
            );
            return None;
        }

        let value = self.lower_expr(&args[0], scope, None)?;
        if !is_printable_type(value.ty) {
            self.diagnostics.error(
                Some(args[0].span()),
                format!("print runtime V1 ne supporte pas {}", value.ty),
                Some("types supportes: Bool, entiers, Float32, Float64, String, Tensor"),
            );
            return None;
        }

        Some(IrExpr {
            ty: IrType::Void,
            tensor: None,
            object: None,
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
            "to_sparse_coo" => IrTensorOp::ToSparseCoo,
            "to_sparse_csr" => IrTensorOp::ToSparseCsr,
            "to_dense" => IrTensorOp::ToDense,
            _ => return None,
        };

        let expected_arity = if matches!(
            op,
            IrTensorOp::Matmul | IrTensorOp::MatmulRelu | IrTensorOp::MatmulReluSoftmax
        ) {
            2
        } else {
            1
        };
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
            IrTensorOp::Matmul | IrTensorOp::MatmulRelu | IrTensorOp::MatmulReluSoftmax => {
                let left = lowered_args[0].tensor.as_ref()?;
                let right = lowered_args[1].tensor.as_ref()?;
                if left.shape.len() != 2 || right.shape.len() != 2 {
                    self.unsupported(
                        span,
                        "matmul LLVM IR V1 exige deux tenseurs 2D compatibles",
                        "exemple: [m, k] x [k, n] -> [m, n]",
                    );
                    return None;
                }
                if let (Some(left_inner), Some(right_inner)) =
                    (left.shape[1].static_value(), right.shape[0].static_value())
                    && left_inner != right_inner
                {
                    self.unsupported(
                        span,
                        "matmul LLVM IR V1 exige deux tenseurs 2D compatibles",
                        "exemple: [m, k] x [k, n] -> [m, n]",
                    );
                    return None;
                }
                if left.element != right.element {
                    self.unsupported(
                        span,
                        "matmul LLVM IR V1 exige deux tenseurs du meme element",
                        "convertis explicitement avant matmul",
                    );
                    return None;
                }
                TensorInfo {
                    element: left.element,
                    shape: vec![left.shape[0].clone(), right.shape[1].clone()],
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
                        "softmax LLVM IR V1 exige Tensor<Float32> ou Tensor<Float64>",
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
            IrTensorOp::ToSparseCoo | IrTensorOp::ToSparseCsr => {
                let input = lowered_args[0].tensor.as_ref()?;
                TensorInfo {
                    element: input.element,
                    shape: input.shape.clone(),
                    storage: TensorStorage::Sparse {
                        pattern: match op {
                            IrTensorOp::ToSparseCoo => "coo",
                            _ => "csr",
                        }
                        .to_string(),
                    },
                }
            }
            IrTensorOp::ToDense => {
                let input = lowered_args[0].tensor.as_ref()?;
                TensorInfo {
                    element: input.element,
                    shape: input.shape.clone(),
                    storage: TensorStorage::Dense,
                }
            }
            IrTensorOp::Quantize | IrTensorOp::Dequantize => {
                let input = lowered_args[0].tensor.as_ref()?;
                input.clone()
            }
        };

        Some(IrExpr {
            ty: IrType::Tensor,
            tensor: Some(info),
            object: None,
            kind: IrExprKind::TensorOp {
                op,
                args: lowered_args,
            },
        })
    }

    fn lower_conversion_builtin(
        &mut self,
        name: &str,
        type_args: &[TypeRef],
        args: &[Expr],
        span: Span,
        scope: &Scope,
    ) -> Option<IrExpr> {
        if type_args.len() != 1 || args.len() != 1 {
            self.diagnostics.error(
                Some(span),
                format!("{name}<T> exige un type cible et exactement une valeur"),
                None,
            );
            return None;
        }

        if name == "cast" {
            let target = self.lower_type(&type_args[0])?;
            let value = self.lower_expr(&args[0], scope, None)?;
            let scalar = |ty: IrType| ty.is_integer() || ty.is_float() || ty == IrType::Char;
            if !scalar(target) || !scalar(value.ty) {
                self.diagnostics.error(
                    Some(span),
                    format!("cast<{target}> ne peut pas convertir {}", value.ty),
                    Some("cast<T> accepte les types numeriques et Char"),
                );
                return None;
            }
            return Some(IrExpr {
                ty: target,
                tensor: None,
                object: None,
                kind: IrExprKind::Cast {
                    value: Box::new(value),
                },
            });
        }

        let target = self.tensor_element_from_type(&type_args[0])?;
        let value = self.lower_expr(&args[0], scope, Some(IrType::Tensor))?;
        if value.ty != IrType::Tensor {
            self.diagnostics.error(
                Some(args[0].span()),
                format!("{name}<T> attend un Tensor"),
                None,
            );
            return None;
        }
        let source = value.tensor.as_ref()?;
        let info = TensorInfo {
            element: target,
            shape: source.shape.clone(),
            storage: source.storage.clone(),
        };
        Some(IrExpr {
            ty: IrType::Tensor,
            tensor: Some(info),
            object: None,
            kind: IrExprKind::TensorOp {
                op: if name == "quantize" {
                    IrTensorOp::Quantize
                } else {
                    IrTensorOp::Dequantize
                },
                args: vec![value],
            },
        })
    }

    fn lower_type(&mut self, ty: &TypeRef) -> Option<IrType> {
        if matches!(ty, TypeRef::Generic { name, .. } if name == "Tensor" || name == "SparseTensor")
        {
            self.tensor_info_from_type(ty)?;
            return Some(IrType::Tensor);
        }

        if let TypeRef::Named { name, .. } = ty
            && self.objects.contains_key(name)
        {
            return Some(IrType::Object);
        }

        let TypeRef::Named { name, span } = ty else {
            self.unsupported(
                ty.span(),
                format!("type `{ty}` non supporte par LLVM IR V1"),
                "ce jalon accepte les scalaires primitifs, String et Tensor dense local",
            );
            return None;
        };

        let lowered = match name.as_str() {
            "Void" => IrType::Void,
            "Bool" => IrType::Bool,
            "Char" => IrType::Char,
            "String" => IrType::String,
            "Int4" => IrType::Int4,
            "Int8" => IrType::Int8,
            "Int16" => IrType::Int16,
            "Int32" => IrType::Int32,
            "Int64" => IrType::Int64,
            "UInt8" => IrType::UInt8,
            "UInt16" => IrType::UInt16,
            "UInt32" => IrType::UInt32,
            "UInt64" => IrType::UInt64,
            "Float4" => IrType::Float4,
            "Float8" => IrType::Float8,
            "Float16" => IrType::Float16,
            "Float32" => IrType::Float32,
            "Float64" => IrType::Float64,
            _ => {
                self.unsupported(
                    *span,
                    format!("type `{name}` non supporte par LLVM IR V1"),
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

        if let TypeRef::Named { name, .. } = ty
            && self.objects.contains_key(name)
        {
            return Some(IrValueInfo::object(name.clone()));
        }

        self.lower_type(ty).map(IrValueInfo::scalar)
    }

    fn tensor_info_from_type(&mut self, ty: &TypeRef) -> Option<TensorInfo> {
        let TypeRef::Generic { name, args, span } = ty else {
            self.unsupported(
                ty.span(),
                format!("type `{ty}` non supporte comme Tensor LLVM IR V1"),
                "utilise Tensor<Element, shape=[...]>",
            );
            return None;
        };

        if name != "Tensor" && name != "SparseTensor" {
            self.unsupported(
                *span,
                format!("type `{name}` non supporte comme Tensor LLVM IR V1"),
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
                "Tensor LLVM IR V1 exige un element numerique supporte",
                "utilise Int8/16/32/64, UInt8/16/32/64, Float32 ou Float64",
            );
            return None;
        };

        let shape = args.iter().find_map(|arg| {
            if let TypeArg::Shape { dimensions, .. } = arg {
                Some(
                    dimensions
                        .iter()
                        .map(|dimension| match dimension {
                            ShapeDimension::Literal(value) => TensorShapeDim::Static(*value),
                            ShapeDimension::Named(name) => TensorShapeDim::Dynamic(name.clone()),
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            }
        });
        let Some(shape) = shape else {
            self.unsupported(
                *span,
                "Tensor LLVM IR V1 exige shape=[...]",
                "exemple: Tensor<Int32, shape=[2, 2]>",
            );
            return None;
        };

        if shape.is_empty()
            || shape
                .iter()
                .any(|dimension| matches!(dimension, TensorShapeDim::Static(0)))
        {
            self.unsupported(
                *span,
                "shape Tensor invalide pour LLVM IR V1",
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
                    "SparseTensor LLVM IR V1 exige pattern=\"...\"",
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
                "element Tensor generique non supporte par LLVM IR V1",
                "utilise un type numerique nomme",
            );
            return None;
        };

        match name.as_str() {
            "Int4" => Some(TensorElement::Int4),
            "Int8" => Some(TensorElement::Int8),
            "Int16" => Some(TensorElement::Int16),
            "Int32" => Some(TensorElement::Int32),
            "Int64" => Some(TensorElement::Int64),
            "UInt8" => Some(TensorElement::UInt8),
            "UInt16" => Some(TensorElement::UInt16),
            "UInt32" => Some(TensorElement::UInt32),
            "UInt64" => Some(TensorElement::UInt64),
            "Float4" => Some(TensorElement::Float4),
            "Float8" => Some(TensorElement::Float8),
            "Float16" => Some(TensorElement::Float16),
            "Float32" => Some(TensorElement::Float32),
            "Float64" => Some(TensorElement::Float64),
            _ => {
                self.unsupported(
                    *span,
                    format!("element Tensor `{name}` non supporte par LLVM IR V1"),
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
                "Tensor LLVM IR V1 exige tensor(...), sparse_tensor(...), sparse_coo(...) ou sparse_csr(...) comme initialiseur",
                "exemple: x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)",
            );
            return None;
        };

        if !type_args.is_empty() {
            self.unsupported(
                *span,
                "tensor(...) LLVM IR V1 ne prend pas d'arguments generiques",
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

        let constructor = match (&info.storage, name.as_str()) {
            (TensorStorage::Dense, "tensor") => TensorConstructor::Dense,
            (TensorStorage::Sparse { .. }, "sparse_tensor") => TensorConstructor::SparseDebug,
            (TensorStorage::Sparse { pattern }, "sparse_coo") if pattern == "coo" => {
                TensorConstructor::SparseCoo
            }
            (TensorStorage::Sparse { pattern }, "sparse_csr") if pattern == "csr" => {
                TensorConstructor::SparseCsr
            }
            _ => {
                self.unsupported(
                    initializer.span(),
                    format!(
                        "{} LLVM IR V1 a un constructeur incompatible",
                        tensor_kind_name(info)
                    ),
                    "utilise tensor(...), sparse_coo(...), sparse_csr(...), ou sparse_tensor(...) comme fallback debug",
                );
                return None;
            }
        };
        if matches!(info.storage, TensorStorage::Dense) && constructor != TensorConstructor::Dense {
            self.unsupported(
                initializer.span(),
                "Tensor dense exige tensor(...) comme initialiseur",
                "le constructeur doit correspondre au type declare",
            );
            return None;
        }

        if let Some(expected_len) = info.static_element_count()
            && args.len() != expected_len
        {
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
            object: None,
            kind: IrExprKind::TensorLiteral {
                info: info.clone(),
                constructor,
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

        let mut value = self.lower_expr(initializer, scope, Some(IrType::Tensor))?;
        if value.ty != IrType::Tensor {
            self.diagnostics.error(
                Some(initializer.span()),
                format!("initialiseur Tensor attendu, recu {}", value.ty),
                Some("utilise tensor(...), matmul(...), relu(...), softmax(...) ou un appel retournant Tensor"),
            );
            return None;
        }
        if !tensor_info_compatible(expected, value.tensor.as_ref()) {
            self.diagnostics.error(
                Some(initializer.span()),
                "Tensor incompatible avec le type attendu",
                Some("verifie element, shape et storage du Tensor"),
            );
            return None;
        }
        value.tensor = Some(expected.clone());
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

fn lower_annotations(annotations: &[Annotation]) -> Vec<IrAnnotation> {
    annotations
        .iter()
        .map(|annotation| IrAnnotation {
            name: annotation.name.clone(),
        })
        .collect()
}

#[derive(Clone, Debug)]
struct FunctionSignature {
    params: Vec<IrValueInfo>,
    return_type: IrType,
    return_tensor: Option<TensorInfo>,
    return_object: Option<String>,
    #[allow(dead_code)]
    span: Span,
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
pub struct IrValueInfo {
    pub ty: IrType,
    pub tensor: Option<TensorInfo>,
    pub object: Option<String>,
}

impl IrValueInfo {
    fn scalar(ty: IrType) -> Self {
        Self {
            ty,
            tensor: None,
            object: None,
        }
    }

    fn tensor(info: TensorInfo) -> Self {
        Self {
            ty: IrType::Tensor,
            tensor: Some(info),
            object: None,
        }
    }

    fn object(name: String) -> Self {
        Self {
            ty: IrType::Object,
            tensor: None,
            object: Some(name),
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
        Expr::Identifier { name, .. }
            if matches!(
                name.as_str(),
                "tensor" | "sparse_tensor" | "sparse_coo" | "sparse_csr"
            )
    )
}

fn is_printable_type(ty: IrType) -> bool {
    matches!(
        ty,
        IrType::Bool
            | IrType::Char
            | IrType::String
            | IrType::Tensor
            | IrType::Int4
            | IrType::Int8
            | IrType::Int16
            | IrType::Int32
            | IrType::Int64
            | IrType::UInt8
            | IrType::UInt16
            | IrType::UInt32
            | IrType::UInt64
            | IrType::Float4
            | IrType::Float8
            | IrType::Float16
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

fn tensor_infos_compatible(expected: Option<&TensorInfo>, actual: Option<&TensorInfo>) -> bool {
    match (expected, actual) {
        (Some(expected), Some(actual)) => tensor_info_compatible(expected, Some(actual)),
        (None, None) => true,
        _ => false,
    }
}

fn tensor_info_compatible(expected: &TensorInfo, actual: Option<&TensorInfo>) -> bool {
    let Some(actual) = actual else {
        return false;
    };
    expected.element == actual.element
        && expected.storage == actual.storage
        && tensor_shapes_compatible(&expected.shape, &actual.shape)
}

fn tensor_shapes_compatible(expected: &[TensorShapeDim], actual: &[TensorShapeDim]) -> bool {
    expected.len() == actual.len()
        && expected
            .iter()
            .zip(actual.iter())
            .all(
                |(expected, actual)| match (expected.static_value(), actual.static_value()) {
                    (Some(expected), Some(actual)) => expected == actual,
                    _ => true,
                },
            )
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
        | IrStmt::FieldAssign { .. }
        | IrStmt::Expr(_)
        | IrStmt::Break
        | IrStmt::Continue
        | IrStmt::While { .. }
        | IrStmt::For { .. }
        | IrStmt::Profile { .. }
        | IrStmt::Try { .. } => false,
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
        | IrStmt::FieldAssign { .. }
        | IrStmt::Expr(_)
        | IrStmt::While { .. }
        | IrStmt::For { .. }
        | IrStmt::Profile { .. }
        | IrStmt::Try { .. } => false,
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
    fn lowers_model_persistence_builtins() {
        let module = lower(
            r#"
            model Linear {
                weights: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)

                fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
                    return matmul(x, self.weights)
                }
            }

            fun main() -> Int32 {
                layer: Linear = Linear()
                input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
                save_model(layer, "linear.jkm")
                loaded: Linear = load_model("linear.jkm")
                out: Tensor<Int32, shape=[1, 2]> = loaded.apply(input)
                return 0
            }
            "#,
        )
        .expect("IR lowering should support model persistence builtins");

        let main = module
            .functions
            .iter()
            .find(|function| function.name == "main")
            .expect("main should be lowered");
        assert!(matches!(
            &main.body[2],
            IrStmt::Expr(IrExpr {
                kind: IrExprKind::SaveModel { .. },
                ..
            })
        ));
        assert!(matches!(
            &main.body[3],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::LoadModel { .. },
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
    fn lowers_dynamic_shape_signature_with_renamed_local_dimension() {
        let module = lower(
            r#"
            fun echo(batch: Int64, x: Tensor<Int32, shape=[batch, 2]>) -> Tensor<Int32, shape=[batch, 2]> {
                return x
            }

            fun main() -> Int32 {
                n: Int64 = 2
                values: Tensor<Int32, shape=[n, 2]> = tensor(1, 2, 3, 4)
                copied: Tensor<Int32, shape=[n, 2]> = echo(n, values)
                return 0
            }
            "#,
        )
        .expect("IR lowering should accept dynamic shape names positionally");

        assert_eq!(module.functions[0].name, "echo");
        assert_eq!(module.functions[0].return_type, IrType::Tensor);
        assert!(module.functions[0].return_tensor.is_some());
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
                    return matmul(x, self.weights)
                }
            }

            class Linear () {
                weights: Tensor<Int32, shape=[2, 2]> = tensor(2, 0, 0, 3)

                fun apply(x: Tensor<Int32, shape=[1, 2]>) -> Tensor<Int32, shape=[1, 2]> {
                    return matmul(x, self.weights)
                }
            }

            fun main() -> Int32 {
                input: Tensor<Int32, shape=[1, 2]> = tensor(5, 6)
                tiny: Tiny = Tiny()
                layer: Linear = Linear()
                model_output: Tensor<Int32, shape=[1, 2]> = tiny.forward(input)
                class_output: Tensor<Int32, shape=[1, 2]> = layer.apply(input)
                return 0
            }
            "#,
        )
        .expect("IR lowering should succeed");

        assert_eq!(module.functions[0].name, "Tiny.forward");
        assert_eq!(module.functions[1].name, "Linear.apply");
        assert_eq!(module.functions[2].name, "main");
        assert!(module.objects.iter().any(|object| object.name == "Tiny"));
        assert!(module.objects.iter().any(|object| object.name == "Linear"));
        assert_eq!(module.functions[0].params[0].name, "self");
        assert_eq!(module.functions[0].params[0].ty, IrType::Object);
        assert!(matches!(
            &module.functions[0].body[0],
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
                    kind: IrExprKind::ObjectConstruct { object, .. },
                    ..
                },
                ..
            } if object == "Tiny"
        ));
        assert!(matches!(
            &module.functions[2].body[2],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::ObjectConstruct { object, .. },
                    ..
                },
                ..
            } if object == "Linear"
        ));
        assert!(matches!(
            &module.functions[2].body[3],
            IrStmt::Let {
                value: IrExpr {
                    kind: IrExprKind::DynamicCall { method, args, .. },
                    ..
                },
                ..
            } if method == "forward" && args.first().is_some_and(|arg| arg.ty == IrType::Object)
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
