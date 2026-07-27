use std::collections::HashMap;

use crate::OptLevel;
use crate::ir::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptimizationStats {
    pub functions_before: usize,
    pub functions_after: usize,
    pub statements_before: usize,
    pub statements_after: usize,
    pub ir_nodes_before: usize,
    pub ir_nodes_after: usize,
    pub constant_folds: usize,
    pub dead_statements_removed: usize,
    pub copy_eliminations: usize,
    pub buffer_reuse_hints: usize,
    pub simple_inlines: usize,
    pub annotated_fuse_functions: usize,
    pub fused_matmul_relu: usize,
    pub fused_matmul_relu_softmax: usize,
    pub fusion_count: usize,
}

impl OptimizationStats {
    pub fn changed(&self) -> bool {
        self.constant_folds > 0
            || self.dead_statements_removed > 0
            || self.copy_eliminations > 0
            || self.buffer_reuse_hints > 0
            || self.simple_inlines > 0
            || self.annotated_fuse_functions > 0
            || self.fused_matmul_relu > 0
            || self.fused_matmul_relu_softmax > 0
            || self.functions_before != self.functions_after
            || self.statements_before != self.statements_after
    }
}

#[derive(Default)]
struct Optimizer {
    stats: OptimizationStats,
    inline_candidates: HashMap<String, InlineCandidate>,
}

#[derive(Clone)]
struct InlineCandidate {
    params: Vec<IrParam>,
    body: IrExpr,
}

pub fn optimize_ir(mut module: IrModule, level: OptLevel) -> (IrModule, OptimizationStats) {
    if level == OptLevel::None {
        return unoptimized(module);
    }
    let original = module.clone();
    let mut optimizer = Optimizer::default();
    optimizer.stats.functions_before = module.functions.len();
    optimizer.stats.statements_before = count_module_statements(&module);
    optimizer.stats.ir_nodes_before = count_module_ir_nodes(&module);
    if level == OptLevel::Aggressive {
        optimizer.collect_inline_candidates(&module);
    }

    for function in &mut module.functions {
        let has_fuse_annotation = function.has_annotation("fuse");
        if has_fuse_annotation {
            optimizer.stats.annotated_fuse_functions += 1;
        }
        if should_optimize_function(level, function, has_fuse_annotation) {
            function.body = optimizer.optimize_body(std::mem::take(&mut function.body));
        }
    }

    optimizer.stats.functions_after = module.functions.len();
    optimizer.stats.statements_after = count_module_statements(&module);
    optimizer.stats.ir_nodes_after = count_module_ir_nodes(&module);
    if level != OptLevel::Aggressive && optimizer.stats.fusion_count == 0 {
        return unoptimized(original);
    }
    (module, optimizer.stats)
}

fn should_optimize_function(
    level: OptLevel,
    function: &IrFunction,
    has_fuse_annotation: bool,
) -> bool {
    match level {
        OptLevel::None => false,
        OptLevel::Safe => has_fuse_annotation,
        OptLevel::Ai => has_fuse_annotation || body_has_tensor_ai_pattern(&function.body),
        OptLevel::Aggressive => true,
    }
}

fn unoptimized(module: IrModule) -> (IrModule, OptimizationStats) {
    let functions = module.functions.len();
    let statements = count_module_statements(&module);
    let nodes = count_module_ir_nodes(&module);
    (
        module,
        OptimizationStats {
            functions_before: functions,
            functions_after: functions,
            statements_before: statements,
            statements_after: statements,
            ir_nodes_before: nodes,
            ir_nodes_after: nodes,
            ..OptimizationStats::default()
        },
    )
}

impl Optimizer {
    fn collect_inline_candidates(&mut self, module: &IrModule) {
        for function in &module.functions {
            if function.return_type == IrType::Tensor || function.return_type == IrType::Object {
                continue;
            }
            if function
                .params
                .iter()
                .any(|param| matches!(param.ty, IrType::Tensor | IrType::Object | IrType::String))
            {
                continue;
            }
            let [IrStmt::Return(Some(expr))] = function.body.as_slice() else {
                continue;
            };
            if expression_is_scalar_pure(expr) {
                self.inline_candidates.insert(
                    function.name.clone(),
                    InlineCandidate {
                        params: function.params.clone(),
                        body: expr.clone(),
                    },
                );
            }
        }
    }

    fn optimize_body(&mut self, body: Vec<IrStmt>) -> Vec<IrStmt> {
        let mut optimized = Vec::new();
        let mut terminated = false;

        for stmt in body {
            if terminated {
                self.stats.dead_statements_removed += count_stmt_statements(&stmt);
                continue;
            }

            let mut stmt = self.optimize_stmt(stmt);
            if let Some(replacement) = self.eliminate_dead_or_copy_stmt(&stmt) {
                self.stats.dead_statements_removed += replacement.dead_removed;
                self.stats.copy_eliminations += replacement.copy_removed;
                continue;
            }

            if stmt_terminates(&stmt) {
                terminated = true;
            }

            if let IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } = &mut stmt {
                *value = self.optimize_expr(value.clone());
            }
            optimized.push(stmt);
        }

        optimized
    }

    fn optimize_stmt(&mut self, stmt: IrStmt) -> IrStmt {
        match stmt {
            IrStmt::Let { name, ty, value } => IrStmt::Let {
                name,
                ty,
                value: self.optimize_expr(value),
            },
            IrStmt::Assign {
                name,
                ty,
                tensor,
                value,
            } => IrStmt::Assign {
                name,
                ty,
                tensor,
                value: self.optimize_expr(value),
            },
            IrStmt::FieldAssign {
                object,
                field,
                value,
            } => IrStmt::FieldAssign {
                object: self.optimize_expr(object),
                field,
                value: self.optimize_expr(value),
            },
            IrStmt::Expr(expr) => IrStmt::Expr(self.optimize_expr(expr)),
            IrStmt::If {
                condition,
                then_body,
                else_body,
            } => {
                let condition = self.optimize_expr(condition);
                if let IrExprKind::Bool(value) = condition.kind {
                    self.stats.constant_folds += 1;
                    if value {
                        return IrStmt::If {
                            condition: IrExpr {
                                ty: IrType::Bool,
                                tensor: None,
                                object: None,
                                kind: IrExprKind::Bool(true),
                            },
                            then_body: self.optimize_body(then_body),
                            else_body: Vec::new(),
                        };
                    }
                    return IrStmt::If {
                        condition: IrExpr {
                            ty: IrType::Bool,
                            tensor: None,
                            object: None,
                            kind: IrExprKind::Bool(false),
                        },
                        then_body: Vec::new(),
                        else_body: self.optimize_body(else_body),
                    };
                }
                IrStmt::If {
                    condition,
                    then_body: self.optimize_body(then_body),
                    else_body: self.optimize_body(else_body),
                }
            }
            IrStmt::While { condition, body } => IrStmt::While {
                condition: self.optimize_expr(condition),
                body: self.optimize_body(body),
            },
            IrStmt::For {
                initializer,
                condition,
                update,
                body,
            } => IrStmt::For {
                initializer: Box::new(self.optimize_stmt(*initializer)),
                condition: self.optimize_expr(condition),
                update: Box::new(self.optimize_stmt(*update)),
                body: self.optimize_body(body),
            },
            IrStmt::Try {
                body,
                error_name,
                catch_body,
            } => IrStmt::Try {
                body: self.optimize_body(body),
                error_name,
                catch_body: self.optimize_body(catch_body),
            },
            IrStmt::Profile { body } => IrStmt::Profile {
                body: self.optimize_body(body),
            },
            IrStmt::Return(Some(expr)) => IrStmt::Return(Some(self.optimize_expr(expr))),
            other => other,
        }
    }

    fn optimize_expr(&mut self, expr: IrExpr) -> IrExpr {
        match expr.kind {
            IrExprKind::Unary { op, expr: operand } => {
                let operand = self.optimize_expr(*operand);
                if let Some(folded) = self.fold_unary(expr.ty, op, &operand) {
                    folded
                } else {
                    IrExpr {
                        ty: expr.ty,
                        tensor: expr.tensor,
                        object: expr.object,
                        kind: IrExprKind::Unary {
                            op,
                            expr: Box::new(operand),
                        },
                    }
                }
            }
            IrExprKind::Binary { op, left, right } => {
                let left = self.optimize_expr(*left);
                let right = self.optimize_expr(*right);
                if let Some(folded) = self.fold_binary(expr.ty, op, &left, &right) {
                    folded
                } else {
                    IrExpr {
                        ty: expr.ty,
                        tensor: expr.tensor,
                        object: expr.object,
                        kind: IrExprKind::Binary {
                            op,
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                    }
                }
            }
            IrExprKind::Cast { value } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::Cast {
                    value: Box::new(self.optimize_expr(*value)),
                },
            },
            IrExprKind::TensorOp { op, args } => {
                let args = args
                    .into_iter()
                    .map(|arg| self.optimize_expr(arg))
                    .collect::<Vec<_>>();
                let (op, args) = self.fuse_tensor_op(op, args);
                IrExpr {
                    ty: expr.ty,
                    tensor: expr.tensor,
                    object: expr.object,
                    kind: IrExprKind::TensorOp { op, args },
                }
            }
            IrExprKind::Call { name, args } => {
                let args = args
                    .into_iter()
                    .map(|arg| self.optimize_expr(arg))
                    .collect::<Vec<_>>();
                if let Some(inlined) = self.inline_call(&name, &args, expr.ty) {
                    inlined
                } else {
                    IrExpr {
                        ty: expr.ty,
                        tensor: expr.tensor,
                        object: expr.object,
                        kind: IrExprKind::Call { name, args },
                    }
                }
            }
            IrExprKind::DynamicCall { method, slot, args } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::DynamicCall {
                    method,
                    slot,
                    args: args
                        .into_iter()
                        .map(|arg| self.optimize_expr(arg))
                        .collect(),
                },
            },
            IrExprKind::ObjectConstruct {
                object,
                fields,
                init,
                init_args,
            } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::ObjectConstruct {
                    object,
                    fields: fields
                        .into_iter()
                        .map(|(name, value)| (name, self.optimize_expr(value)))
                        .collect(),
                    init,
                    init_args: init_args
                        .into_iter()
                        .map(|arg| self.optimize_expr(arg))
                        .collect(),
                },
            },
            IrExprKind::LoadModel {
                object,
                fields,
                path,
            } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::LoadModel {
                    object,
                    fields: fields
                        .into_iter()
                        .map(|(name, value)| (name, self.optimize_expr(value)))
                        .collect(),
                    path: Box::new(self.optimize_expr(*path)),
                },
            },
            IrExprKind::SaveModel { object, path } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::SaveModel {
                    object: Box::new(self.optimize_expr(*object)),
                    path: Box::new(self.optimize_expr(*path)),
                },
            },
            IrExprKind::ObjectField { object, field } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::ObjectField {
                    object: Box::new(self.optimize_expr(*object)),
                    field,
                },
            },
            IrExprKind::Read { prompt } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::Read {
                    prompt: Box::new(self.optimize_expr(*prompt)),
                },
            },
            IrExprKind::Print { value } => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: IrExprKind::Print {
                    value: Box::new(self.optimize_expr(*value)),
                },
            },
            other => IrExpr {
                ty: expr.ty,
                tensor: expr.tensor,
                object: expr.object,
                kind: other,
            },
        }
    }

    fn fold_unary(&mut self, ty: IrType, op: IrUnaryOp, operand: &IrExpr) -> Option<IrExpr> {
        match (op, &operand.kind) {
            (IrUnaryOp::Plus, IrExprKind::Integer(value)) => {
                self.stats.constant_folds += 1;
                Some(integer_expr(ty, *value))
            }
            (IrUnaryOp::Negate, IrExprKind::Integer(value)) => {
                self.stats.constant_folds += 1;
                Some(integer_expr(ty, -*value))
            }
            (IrUnaryOp::Plus, IrExprKind::Float(value)) => {
                self.stats.constant_folds += 1;
                Some(float_expr(ty, *value))
            }
            (IrUnaryOp::Negate, IrExprKind::Float(value)) => {
                self.stats.constant_folds += 1;
                Some(float_expr(ty, -*value))
            }
            _ => None,
        }
    }

    fn fold_binary(
        &mut self,
        ty: IrType,
        op: IrBinaryOp,
        left: &IrExpr,
        right: &IrExpr,
    ) -> Option<IrExpr> {
        match (&left.kind, &right.kind) {
            (IrExprKind::Integer(a), IrExprKind::Integer(b)) => {
                if let Some(value) = fold_integer_binary(op, left.ty, *a, *b) {
                    self.stats.constant_folds += 1;
                    return Some(value);
                }
            }
            (IrExprKind::Float(a), IrExprKind::Float(b)) => {
                if let Some(value) = fold_float_binary(op, *a, *b, ty) {
                    self.stats.constant_folds += 1;
                    return Some(value);
                }
            }
            (IrExprKind::Bool(a), IrExprKind::Bool(b)) => {
                if let Some(value) = fold_bool_binary(op, *a, *b) {
                    self.stats.constant_folds += 1;
                    return Some(value);
                }
            }
            _ => {}
        }

        if let Some(value) = fold_identity(op, left, right) {
            self.stats.constant_folds += 1;
            return Some(value);
        }
        None
    }

    fn fuse_tensor_op(&mut self, op: IrTensorOp, args: Vec<IrExpr>) -> (IrTensorOp, Vec<IrExpr>) {
        if args.len() != 1 {
            return (op, args);
        }
        let [input] = args.as_slice() else {
            return (op, args);
        };
        if op == IrTensorOp::Softmax
            && let IrExprKind::TensorOp {
                op: IrTensorOp::MatmulRelu,
                args: matmul_args,
            } = &input.kind
            && matmul_args.len() == 2
        {
            self.stats.fused_matmul_relu_softmax += 1;
            self.stats.fusion_count += 1;
            self.stats.buffer_reuse_hints += 1;
            return (IrTensorOp::MatmulReluSoftmax, matmul_args.clone());
        }
        if op != IrTensorOp::Relu {
            return (op, args);
        }
        let IrExprKind::TensorOp {
            op: IrTensorOp::Matmul,
            args: matmul_args,
        } = &input.kind
        else {
            return (op, args);
        };
        if matmul_args.len() != 2 {
            return (op, args);
        }
        self.stats.fused_matmul_relu += 1;
        self.stats.fusion_count += 1;
        self.stats.buffer_reuse_hints += 1;
        (IrTensorOp::MatmulRelu, matmul_args.clone())
    }

    fn inline_call(&mut self, name: &str, args: &[IrExpr], return_type: IrType) -> Option<IrExpr> {
        let candidate = self.inline_candidates.get(name)?;
        if candidate.params.len() != args.len() {
            return None;
        }
        let mut replacements = HashMap::new();
        for (param, arg) in candidate.params.iter().zip(args.iter()) {
            if !expression_is_scalar_pure(arg) {
                return None;
            }
            replacements.insert(param.name.clone(), arg.clone());
        }
        let mut inlined = substitute_expr(candidate.body.clone(), &replacements);
        inlined.ty = return_type;
        self.stats.simple_inlines += 1;
        Some(self.optimize_expr(inlined))
    }

    fn eliminate_dead_or_copy_stmt(&self, stmt: &IrStmt) -> Option<Elimination> {
        match stmt {
            IrStmt::Expr(expr) if expression_is_scalar_pure(expr) => Some(Elimination {
                dead_removed: 1,
                copy_removed: 0,
            }),
            IrStmt::Assign {
                name,
                ty,
                value:
                    IrExpr {
                        kind: IrExprKind::Variable(source),
                        ..
                    },
                ..
            } if is_scalar_type(*ty) && source == name => Some(Elimination {
                dead_removed: 0,
                copy_removed: 1,
            }),
            _ => None,
        }
    }
}

struct Elimination {
    dead_removed: usize,
    copy_removed: usize,
}

fn fold_integer_binary(op: IrBinaryOp, ty: IrType, a: i64, b: i64) -> Option<IrExpr> {
    let expr = match op {
        IrBinaryOp::Add => integer_expr(ty, a.checked_add(b)?),
        IrBinaryOp::Subtract => integer_expr(ty, a.checked_sub(b)?),
        IrBinaryOp::Multiply => integer_expr(ty, a.checked_mul(b)?),
        IrBinaryOp::Divide if b != 0 => integer_expr(ty, a.checked_div(b)?),
        IrBinaryOp::Modulo if b != 0 => integer_expr(ty, a.checked_rem(b)?),
        IrBinaryOp::Equal => bool_expr(a == b),
        IrBinaryOp::NotEqual => bool_expr(a != b),
        IrBinaryOp::Less => bool_expr(a < b),
        IrBinaryOp::Greater => bool_expr(a > b),
        IrBinaryOp::LessEqual => bool_expr(a <= b),
        IrBinaryOp::GreaterEqual => bool_expr(a >= b),
        _ => return None,
    };
    Some(expr)
}

fn fold_float_binary(op: IrBinaryOp, a: f64, b: f64, ty: IrType) -> Option<IrExpr> {
    let expr = match op {
        IrBinaryOp::Add => float_expr(ty, a + b),
        IrBinaryOp::Subtract => float_expr(ty, a - b),
        IrBinaryOp::Multiply => float_expr(ty, a * b),
        IrBinaryOp::Divide if b != 0.0 => float_expr(ty, a / b),
        IrBinaryOp::Equal => bool_expr(a == b),
        IrBinaryOp::NotEqual => bool_expr(a != b),
        IrBinaryOp::Less => bool_expr(a < b),
        IrBinaryOp::Greater => bool_expr(a > b),
        IrBinaryOp::LessEqual => bool_expr(a <= b),
        IrBinaryOp::GreaterEqual => bool_expr(a >= b),
        _ => return None,
    };
    Some(expr)
}

fn fold_bool_binary(op: IrBinaryOp, a: bool, b: bool) -> Option<IrExpr> {
    let expr = match op {
        IrBinaryOp::Equal => bool_expr(a == b),
        IrBinaryOp::NotEqual => bool_expr(a != b),
        IrBinaryOp::And => bool_expr(a && b),
        IrBinaryOp::Or => bool_expr(a || b),
        _ => return None,
    };
    Some(expr)
}

fn fold_identity(op: IrBinaryOp, left: &IrExpr, right: &IrExpr) -> Option<IrExpr> {
    match (op, &left.kind, &right.kind) {
        (IrBinaryOp::Add, _, IrExprKind::Integer(0))
        | (IrBinaryOp::Subtract, _, IrExprKind::Integer(0))
        | (IrBinaryOp::Multiply, _, IrExprKind::Integer(1)) => Some(left.clone()),
        (IrBinaryOp::Add, IrExprKind::Integer(0), _)
        | (IrBinaryOp::Multiply, IrExprKind::Integer(1), _) => Some(right.clone()),
        (IrBinaryOp::And, _, IrExprKind::Bool(true)) => Some(left.clone()),
        (IrBinaryOp::And, IrExprKind::Bool(true), _) => Some(right.clone()),
        (IrBinaryOp::Or, _, IrExprKind::Bool(false)) => Some(left.clone()),
        (IrBinaryOp::Or, IrExprKind::Bool(false), _) => Some(right.clone()),
        _ => None,
    }
}

fn integer_expr(ty: IrType, value: i64) -> IrExpr {
    IrExpr {
        ty,
        tensor: None,
        object: None,
        kind: IrExprKind::Integer(value),
    }
}

fn float_expr(ty: IrType, value: f64) -> IrExpr {
    IrExpr {
        ty,
        tensor: None,
        object: None,
        kind: IrExprKind::Float(value),
    }
}

fn bool_expr(value: bool) -> IrExpr {
    IrExpr {
        ty: IrType::Bool,
        tensor: None,
        object: None,
        kind: IrExprKind::Bool(value),
    }
}

fn expression_is_scalar_pure(expr: &IrExpr) -> bool {
    if !is_scalar_type(expr.ty) {
        return false;
    }
    match &expr.kind {
        IrExprKind::Integer(_)
        | IrExprKind::Float(_)
        | IrExprKind::Bool(_)
        | IrExprKind::String(_)
        | IrExprKind::Variable(_) => true,
        IrExprKind::Unary { expr, .. } => expression_is_scalar_pure(expr),
        IrExprKind::Binary { left, right, .. } => {
            expression_is_scalar_pure(left) && expression_is_scalar_pure(right)
        }
        IrExprKind::Call { .. } => false,
        _ => false,
    }
}

fn is_scalar_type(ty: IrType) -> bool {
    !matches!(ty, IrType::Void | IrType::Tensor | IrType::Object)
}

fn substitute_expr(expr: IrExpr, replacements: &HashMap<String, IrExpr>) -> IrExpr {
    match expr.kind {
        IrExprKind::Variable(name) => replacements.get(&name).cloned().unwrap_or(IrExpr {
            ty: expr.ty,
            tensor: expr.tensor,
            object: expr.object,
            kind: IrExprKind::Variable(name),
        }),
        IrExprKind::Unary { op, expr: operand } => IrExpr {
            ty: expr.ty,
            tensor: expr.tensor,
            object: expr.object,
            kind: IrExprKind::Unary {
                op,
                expr: Box::new(substitute_expr(*operand, replacements)),
            },
        },
        IrExprKind::Binary { op, left, right } => IrExpr {
            ty: expr.ty,
            tensor: expr.tensor,
            object: expr.object,
            kind: IrExprKind::Binary {
                op,
                left: Box::new(substitute_expr(*left, replacements)),
                right: Box::new(substitute_expr(*right, replacements)),
            },
        },
        other => IrExpr {
            ty: expr.ty,
            tensor: expr.tensor,
            object: expr.object,
            kind: other,
        },
    }
}

fn count_module_statements(module: &IrModule) -> usize {
    module
        .functions
        .iter()
        .map(|function| count_body_statements(&function.body))
        .sum()
}

fn count_module_ir_nodes(module: &IrModule) -> usize {
    module
        .functions
        .iter()
        .map(|function| 1 + function.body.iter().map(count_stmt_ir_nodes).sum::<usize>())
        .sum()
}

fn count_body_statements(body: &[IrStmt]) -> usize {
    body.iter().map(count_stmt_statements).sum()
}

fn count_stmt_statements(stmt: &IrStmt) -> usize {
    match stmt {
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => 1 + count_body_statements(then_body) + count_body_statements(else_body),
        IrStmt::While { body, .. } => 1 + count_body_statements(body),
        IrStmt::For {
            initializer,
            update,
            body,
            ..
        } => {
            1 + count_stmt_statements(initializer)
                + count_stmt_statements(update)
                + count_body_statements(body)
        }
        _ => 1,
    }
}

fn count_stmt_ir_nodes(stmt: &IrStmt) -> usize {
    match stmt {
        IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } | IrStmt::Expr(value) => {
            1 + count_expr_ir_nodes(value)
        }
        IrStmt::FieldAssign { object, value, .. } => {
            1 + count_expr_ir_nodes(object) + count_expr_ir_nodes(value)
        }
        IrStmt::If {
            condition,
            then_body,
            else_body,
        } => {
            1 + count_expr_ir_nodes(condition)
                + then_body.iter().map(count_stmt_ir_nodes).sum::<usize>()
                + else_body.iter().map(count_stmt_ir_nodes).sum::<usize>()
        }
        IrStmt::While { condition, body } => {
            1 + count_expr_ir_nodes(condition) + body.iter().map(count_stmt_ir_nodes).sum::<usize>()
        }
        IrStmt::For {
            initializer,
            condition,
            update,
            body,
        } => {
            1 + count_stmt_ir_nodes(initializer)
                + count_expr_ir_nodes(condition)
                + count_stmt_ir_nodes(update)
                + body.iter().map(count_stmt_ir_nodes).sum::<usize>()
        }
        IrStmt::Return(Some(expr)) => 1 + count_expr_ir_nodes(expr),
        IrStmt::Try {
            body, catch_body, ..
        } => {
            1 + body.iter().map(count_stmt_ir_nodes).sum::<usize>()
                + catch_body.iter().map(count_stmt_ir_nodes).sum::<usize>()
        }
        IrStmt::Profile { body } => 1 + body.iter().map(count_stmt_ir_nodes).sum::<usize>(),
        IrStmt::Break | IrStmt::Continue | IrStmt::Return(None) => 1,
    }
}

fn count_expr_ir_nodes(expr: &IrExpr) -> usize {
    match &expr.kind {
        IrExprKind::Unary { expr, .. }
        | IrExprKind::Cast { value: expr }
        | IrExprKind::Read { prompt: expr } => 1 + count_expr_ir_nodes(expr),
        IrExprKind::Binary { left, right, .. } => {
            1 + count_expr_ir_nodes(left) + count_expr_ir_nodes(right)
        }
        IrExprKind::TensorLiteral { values, .. } => {
            1 + values.iter().map(count_expr_ir_nodes).sum::<usize>()
        }
        IrExprKind::TensorOp { args, .. }
        | IrExprKind::Call { args, .. }
        | IrExprKind::DynamicCall { args, .. } => {
            1 + args.iter().map(count_expr_ir_nodes).sum::<usize>()
        }
        IrExprKind::ObjectConstruct {
            fields, init_args, ..
        } => {
            1 + fields
                .iter()
                .map(|(_, value)| count_expr_ir_nodes(value))
                .sum::<usize>()
                + init_args.iter().map(count_expr_ir_nodes).sum::<usize>()
        }
        IrExprKind::LoadModel { fields, path, .. } => {
            1 + fields
                .iter()
                .map(|(_, value)| count_expr_ir_nodes(value))
                .sum::<usize>()
                + count_expr_ir_nodes(path)
        }
        IrExprKind::SaveModel { object, path } => {
            1 + count_expr_ir_nodes(object) + count_expr_ir_nodes(path)
        }
        IrExprKind::ObjectField { object, .. } | IrExprKind::Print { value: object } => {
            1 + count_expr_ir_nodes(object)
        }
        IrExprKind::Integer(_)
        | IrExprKind::Float(_)
        | IrExprKind::Bool(_)
        | IrExprKind::String(_)
        | IrExprKind::Variable(_) => 1,
    }
}

fn body_has_tensor_ai_pattern(body: &[IrStmt]) -> bool {
    body.iter().any(stmt_has_tensor_ai_pattern)
}

fn stmt_has_tensor_ai_pattern(stmt: &IrStmt) -> bool {
    match stmt {
        IrStmt::Let { value, .. } | IrStmt::Assign { value, .. } | IrStmt::Expr(value) => {
            expr_has_tensor_ai_pattern(value)
        }
        IrStmt::FieldAssign { object, value, .. } => {
            expr_has_tensor_ai_pattern(object) || expr_has_tensor_ai_pattern(value)
        }
        IrStmt::If {
            condition,
            then_body,
            else_body,
        } => {
            expr_has_tensor_ai_pattern(condition)
                || body_has_tensor_ai_pattern(then_body)
                || body_has_tensor_ai_pattern(else_body)
        }
        IrStmt::While { condition, body } => {
            expr_has_tensor_ai_pattern(condition) || body_has_tensor_ai_pattern(body)
        }
        IrStmt::For {
            initializer,
            condition,
            update,
            body,
        } => {
            stmt_has_tensor_ai_pattern(initializer)
                || expr_has_tensor_ai_pattern(condition)
                || stmt_has_tensor_ai_pattern(update)
                || body_has_tensor_ai_pattern(body)
        }
        IrStmt::Return(Some(expr)) => expr_has_tensor_ai_pattern(expr),
        IrStmt::Try {
            body, catch_body, ..
        } => body_has_tensor_ai_pattern(body) || body_has_tensor_ai_pattern(catch_body),
        IrStmt::Profile { body } => body_has_tensor_ai_pattern(body),
        IrStmt::Break | IrStmt::Continue | IrStmt::Return(None) => false,
    }
}

fn expr_has_tensor_ai_pattern(expr: &IrExpr) -> bool {
    match &expr.kind {
        IrExprKind::TensorOp { op, args } => {
            matches!(
                op,
                IrTensorOp::Matmul
                    | IrTensorOp::MatmulRelu
                    | IrTensorOp::MatmulReluSoftmax
                    | IrTensorOp::Relu
                    | IrTensorOp::Softmax
            ) || args.iter().any(expr_has_tensor_ai_pattern)
        }
        IrExprKind::TensorLiteral { values, .. } => values.iter().any(expr_has_tensor_ai_pattern),
        IrExprKind::LoadModel { .. } | IrExprKind::SaveModel { .. } => true,
        IrExprKind::Unary { expr, .. }
        | IrExprKind::Cast { value: expr }
        | IrExprKind::Read { prompt: expr } => expr_has_tensor_ai_pattern(expr),
        IrExprKind::Binary { left, right, .. } => {
            expr_has_tensor_ai_pattern(left) || expr_has_tensor_ai_pattern(right)
        }
        IrExprKind::Call { args, .. } | IrExprKind::DynamicCall { args, .. } => {
            args.iter().any(expr_has_tensor_ai_pattern)
        }
        IrExprKind::ObjectConstruct {
            fields, init_args, ..
        } => {
            fields
                .iter()
                .any(|(_, value)| expr_has_tensor_ai_pattern(value))
                || init_args.iter().any(expr_has_tensor_ai_pattern)
        }
        IrExprKind::ObjectField { object, .. } | IrExprKind::Print { value: object } => {
            expr_has_tensor_ai_pattern(object)
        }
        IrExprKind::Integer(_)
        | IrExprKind::Float(_)
        | IrExprKind::Bool(_)
        | IrExprKind::String(_)
        | IrExprKind::Variable(_) => false,
    }
}

fn stmt_terminates(stmt: &IrStmt) -> bool {
    match stmt {
        IrStmt::Return(_) | IrStmt::Break | IrStmt::Continue => true,
        IrStmt::If {
            then_body,
            else_body,
            ..
        } => body_terminates(then_body) && body_terminates(else_body),
        _ => false,
    }
}

fn body_terminates(body: &[IrStmt]) -> bool {
    body.last().is_some_and(stmt_terminates)
}

#[cfg(test)]
mod tests {
    use crate::OptLevel;
    use crate::ir::{IrExprKind, IrStmt, IrTensorOp, lower_to_ir};
    use crate::lexer::Lexer;
    use crate::optimizer::optimize_ir;
    use crate::parser::Parser;
    use crate::semantic::SemanticAnalyzer;

    fn optimized(source: &str) -> crate::ir::IrModule {
        optimized_with_level(source, OptLevel::Ai).0
    }

    fn optimized_with_level(
        source: &str,
        level: OptLevel,
    ) -> (crate::ir::IrModule, crate::optimizer::OptimizationStats) {
        let tokens = Lexer::new(source)
            .tokenize()
            .expect("lexing should succeed");
        let program = Parser::new(tokens)
            .parse_program()
            .expect("parsing should succeed");
        SemanticAnalyzer::default()
            .analyze(&program)
            .expect("semantic should succeed");
        let ir = lower_to_ir(&program).expect("lowering should succeed");
        optimize_ir(ir, level)
    }

    #[test]
    fn skips_scalar_only_functions_without_ai_pattern() {
        let module = optimized(
            r#"
            fun main() -> Int64 {
                x: Int64 = 1 + 2
                return x
                y: Int64 = 99
            }
            "#,
        );

        let main = &module.functions[0];
        assert!(matches!(
            &main.body[0],
            IrStmt::Let {
                value: crate::ir::IrExpr {
                    kind: IrExprKind::Binary { .. },
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn fuses_relu_matmul() {
        let module = optimized(
            r#"
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[1, 2]> = tensor(1, 2)
                b: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
                c: Tensor<Int32, shape=[1, 2]> = relu(matmul(a, b))
                return 0
            }
            "#,
        );

        assert!(matches!(
            &module.functions[0].body[2],
            IrStmt::Let {
                value: crate::ir::IrExpr {
                    kind: IrExprKind::TensorOp {
                        op: IrTensorOp::MatmulRelu,
                        ..
                    },
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn safe_level_requires_fuse_annotation_for_tensor_fusion() {
        let (without_annotation, stats_without) = optimized_with_level(
            r#"
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[1, 2]> = tensor(1, 2)
                b: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
                c: Tensor<Int32, shape=[1, 2]> = relu(matmul(a, b))
                return 0
            }
            "#,
            OptLevel::Safe,
        );

        assert_eq!(stats_without.fusion_count, 0);
        assert!(matches!(
            &without_annotation.functions[0].body[2],
            IrStmt::Let {
                value: crate::ir::IrExpr {
                    kind: IrExprKind::TensorOp {
                        op: IrTensorOp::Relu,
                        ..
                    },
                    ..
                },
                ..
            }
        ));

        let (with_annotation, stats_with) = optimized_with_level(
            r#"
            @fuse
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[1, 2]> = tensor(1, 2)
                b: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
                c: Tensor<Int32, shape=[1, 2]> = relu(matmul(a, b))
                return 0
            }
            "#,
            OptLevel::Safe,
        );

        assert_eq!(stats_with.annotated_fuse_functions, 1);
        assert_eq!(stats_with.fusion_count, 1);
        assert!(matches!(
            &with_annotation.functions[0].body[2],
            IrStmt::Let {
                value: crate::ir::IrExpr {
                    kind: IrExprKind::TensorOp {
                        op: IrTensorOp::MatmulRelu,
                        ..
                    },
                    ..
                },
                ..
            }
        ));
    }
}
