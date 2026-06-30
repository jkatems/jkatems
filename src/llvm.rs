use std::collections::HashMap;

use crate::ir::*;

pub fn emit_llvm_ir(module: &IrModule) -> String {
    let mut emitter = ModuleEmitter::default();
    emitter.emit(module);
    emitter.output
}

#[derive(Default)]
struct ModuleEmitter {
    output: String,
}

impl ModuleEmitter {
    fn emit(&mut self, module: &IrModule) {
        self.output
            .push_str("; ModuleID = 'jkatems'\nsource_filename = \"jkatems\"\n\n");
        self.output
            .push_str("%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }\n\n");
        self.output.push_str("declare ptr @jkt_runtime_version()\n");
        self.output
            .push_str("declare void @jkt_runtime_diagnostics()\n");
        self.output.push_str("declare ptr @jkt_arena_create()\n");
        self.output.push_str("declare void @jkt_arena_reset(ptr)\n");
        self.output
            .push_str("declare void @jkt_arena_destroy(ptr)\n");
        self.output.push_str("declare void @jkt_print_bool(i8)\n");
        self.output.push_str("declare void @jkt_print_i64(i64)\n");
        self.output.push_str("declare void @jkt_print_u64(i64)\n");
        self.output
            .push_str("declare void @jkt_print_f64(double)\n");
        self.output
            .push_str("declare void @jkt_print_string(ptr)\n");
        self.output.push_str("declare ptr @jkt_tensor_alloc(i64)\n");
        self.output
            .push_str("declare ptr @jkt_tensor_alloc_in_arena(ptr, i64)\n");
        self.output.push_str("declare void @jkt_tensor_free(ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_retain(ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_release(ptr)\n");
        self.output
            .push_str("declare i64 @jkt_tensor_ref_count(ptr)\n");
        self.output
            .push_str("declare i64 @jkt_tensor_live_allocations()\n");
        self.output
            .push_str("declare i64 @jkt_tensor_live_bytes()\n");
        self.output
            .push_str("declare i64 @jkt_tensor_total_allocation_count()\n");
        self.output
            .push_str("declare i64 @jkt_tensor_total_free_count()\n");
        self.output
            .push_str("declare void @jkt_tensor_copy(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_assign(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_print(ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_matmul(ptr, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_relu(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_softmax(ptr, ptr)\n");
        self.output.push_str("declare i8 @jkt_read_i8(ptr)\n");
        self.output.push_str("declare i16 @jkt_read_i16(ptr)\n");
        self.output.push_str("declare i32 @jkt_read_i32(ptr)\n");
        self.output.push_str("declare i64 @jkt_read_i64(ptr)\n");
        self.output.push_str("declare i8 @jkt_read_u8(ptr)\n");
        self.output.push_str("declare i16 @jkt_read_u16(ptr)\n");
        self.output.push_str("declare i32 @jkt_read_u32(ptr)\n");
        self.output.push_str("declare i64 @jkt_read_u64(ptr)\n");
        self.output.push_str("declare float @jkt_read_f32(ptr)\n");
        self.output.push_str("declare double @jkt_read_f64(ptr)\n");
        self.output.push_str("declare i8 @jkt_read_bool(ptr)\n");
        self.output
            .push_str("declare ptr @jkt_read_string(ptr)\n\n");

        for function in &module.functions {
            let mut emitter = FunctionEmitter::new();
            emitter.emit_function(function);
            for global in &emitter.globals {
                self.output.push_str(global);
                self.output.push('\n');
            }
            self.output.push_str(&emitter.output);
            self.output.push('\n');
        }
    }
}

struct FunctionEmitter {
    globals: Vec<String>,
    output: String,
    temp_counter: usize,
    block_counter: usize,
    local_counter: usize,
    global_counter: usize,
    global_prefix: String,
    locals: HashMap<String, LocalSlot>,
    loop_stack: Vec<LoopLabels>,
    owned_tensors: Vec<String>,
    function_return_type: IrType,
    function_return_tensor: Option<TensorInfo>,
    tensor_return_dest: Option<String>,
    function_arena: Option<String>,
}

impl FunctionEmitter {
    fn new() -> Self {
        Self {
            globals: Vec::new(),
            output: String::new(),
            temp_counter: 0,
            block_counter: 0,
            local_counter: 0,
            global_counter: 0,
            global_prefix: "fn".to_string(),
            locals: HashMap::new(),
            loop_stack: Vec::new(),
            owned_tensors: Vec::new(),
            function_return_type: IrType::Void,
            function_return_tensor: None,
            tensor_return_dest: None,
            function_arena: None,
        }
    }

    fn emit_function(&mut self, function: &IrFunction) {
        self.global_prefix = sanitize_ident(&function.name);
        self.function_return_type = function.return_type;
        self.function_return_tensor = function.return_tensor.clone();
        self.tensor_return_dest = function
            .return_tensor
            .as_ref()
            .map(|_| "%__jkatems.ret".to_string());
        self.function_arena = Some("%__jkatems.arena".to_string());

        let mut rendered_params = Vec::new();
        if function.return_tensor.is_some() {
            rendered_params.push("ptr %__jkatems.ret".to_string());
        }
        rendered_params.extend(
            function
                .params
                .iter()
                .map(|param| format!("{} %{}", llvm_type(param.ty), sanitize_ident(&param.name))),
        );
        let params = rendered_params.join(", ");
        let llvm_return_type = if function.return_tensor.is_some() {
            "void"
        } else {
            llvm_type(function.return_type)
        };

        self.line(format!(
            "define {} @{}({}) {{",
            llvm_return_type,
            sanitize_ident(&function.name),
            params
        ));
        self.line("entry:");
        self.line("  %__jkatems.arena = call ptr @jkt_arena_create()");

        for param in &function.params {
            if param.ty == IrType::Tensor {
                self.locals.insert(
                    param.name.clone(),
                    LocalSlot {
                        ty: IrType::Tensor,
                        ptr: format!("%{}", sanitize_ident(&param.name)),
                    },
                );
                continue;
            }
            let slot = self.allocate_local(&param.name, param.ty);
            self.line(format!(
                "  store {} %{}, ptr {}",
                llvm_type(param.ty),
                sanitize_ident(&param.name),
                slot.ptr
            ));
            self.locals.insert(param.name.clone(), slot);
        }

        let mut terminated = false;
        for stmt in &function.body {
            if terminated {
                break;
            }
            terminated = self.emit_stmt(stmt);
        }

        if !terminated {
            self.emit_function_cleanup();
            if function.return_tensor.is_some() || function.return_type == IrType::Void {
                self.line("  ret void");
            } else {
                self.line(format!(
                    "  ret {} {}",
                    llvm_type(function.return_type),
                    function.return_type.zero_literal()
                ));
            }
        }

        self.line("}");
    }

    fn emit_stmt(&mut self, stmt: &IrStmt) -> bool {
        match stmt {
            IrStmt::Let { name, ty, value } => {
                if *ty == IrType::Tensor {
                    self.emit_tensor_let(name, value);
                    return false;
                }
                let slot = self.allocate_local(name, *ty);
                let value = self.emit_expr(value);
                if !value.is_empty() {
                    self.line(format!(
                        "  store {} {value}, ptr {}",
                        llvm_type(*ty),
                        slot.ptr
                    ));
                }
                self.locals.insert(name.clone(), slot);
                false
            }
            IrStmt::Assign {
                name, ty, value, ..
            } => {
                let Some(slot) = self.locals.get(name).cloned() else {
                    return false;
                };
                if *ty == IrType::Tensor {
                    let source = self.emit_expr(value);
                    self.line(format!(
                        "  call void @jkt_tensor_assign(ptr {}, ptr {source})",
                        slot.ptr
                    ));
                    return false;
                }
                let value = self.emit_expr(value);
                if !value.is_empty() {
                    self.line(format!(
                        "  store {} {value}, ptr {}",
                        llvm_type(slot.ty),
                        slot.ptr
                    ));
                }
                false
            }
            IrStmt::Break => {
                if let Some(labels) = self.loop_stack.last() {
                    self.line(format!("  br label %{}", labels.break_label));
                }
                true
            }
            IrStmt::Continue => {
                if let Some(labels) = self.loop_stack.last() {
                    self.line(format!("  br label %{}", labels.continue_label));
                }
                true
            }
            IrStmt::Expr(expr) => {
                self.emit_expr(expr);
                false
            }
            IrStmt::If {
                condition,
                then_body,
                else_body,
            } => self.emit_if(condition, then_body, else_body),
            IrStmt::While { condition, body } => self.emit_while(condition, body),
            IrStmt::For {
                initializer,
                condition,
                update,
                body,
            } => self.emit_for(initializer, condition, update, body),
            IrStmt::Return(None) => {
                self.emit_function_cleanup();
                self.line("  ret void");
                true
            }
            IrStmt::Return(Some(expr)) => {
                if let Some(info) = self.function_return_tensor.clone() {
                    if let Some(dest) = self.tensor_return_dest.clone() {
                        let source = self.emit_expr(expr);
                        self.copy_tensor(&dest, &source, &info);
                    }
                    self.emit_function_cleanup();
                    self.line("  ret void");
                    return true;
                }
                let value = self.emit_expr(expr);
                self.emit_function_cleanup();
                self.line(format!("  ret {} {value}", llvm_type(expr.ty)));
                true
            }
        }
    }

    fn emit_for(
        &mut self,
        initializer: &IrStmt,
        condition: &IrExpr,
        update: &IrStmt,
        body: &[IrStmt],
    ) -> bool {
        let cond_label = self.next_block_label("for.cond");
        let body_label = self.next_block_label("for.body");
        let update_label = self.next_block_label("for.update");
        let end_label = self.next_block_label("for.end");
        let outer_locals = self.locals.clone();

        self.emit_stmt(initializer);
        let loop_locals = self.locals.clone();

        self.line(format!("  br label %{cond_label}"));
        self.line(format!("{cond_label}:"));
        self.locals = loop_locals.clone();
        let condition = self.emit_expr(condition);
        self.line(format!(
            "  br i1 {condition}, label %{body_label}, label %{end_label}"
        ));

        self.line(format!("{body_label}:"));
        self.locals = loop_locals.clone();
        self.loop_stack.push(LoopLabels {
            break_label: end_label.clone(),
            continue_label: update_label.clone(),
        });
        let body_terminated = self.emit_stmt_sequence(body);
        self.loop_stack.pop();
        if !body_terminated {
            self.line(format!("  br label %{update_label}"));
        }

        self.line(format!("{update_label}:"));
        self.locals = loop_locals;
        self.emit_stmt(update);
        self.line(format!("  br label %{cond_label}"));

        self.locals = outer_locals;
        self.line(format!("{end_label}:"));
        false
    }

    fn emit_while(&mut self, condition: &IrExpr, body: &[IrStmt]) -> bool {
        let cond_label = self.next_block_label("while.cond");
        let body_label = self.next_block_label("while.body");
        let end_label = self.next_block_label("while.end");

        self.line(format!("  br label %{cond_label}"));
        self.line(format!("{cond_label}:"));
        let condition = self.emit_expr(condition);
        self.line(format!(
            "  br i1 {condition}, label %{body_label}, label %{end_label}"
        ));

        let saved_locals = self.locals.clone();

        self.line(format!("{body_label}:"));
        self.locals = saved_locals.clone();
        self.loop_stack.push(LoopLabels {
            break_label: end_label.clone(),
            continue_label: cond_label.clone(),
        });
        let body_terminated = self.emit_stmt_sequence(body);
        self.loop_stack.pop();
        if !body_terminated {
            self.line(format!("  br label %{cond_label}"));
        }

        self.locals = saved_locals;
        self.line(format!("{end_label}:"));
        false
    }

    fn emit_if(&mut self, condition: &IrExpr, then_body: &[IrStmt], else_body: &[IrStmt]) -> bool {
        let then_label = self.next_block_label("if.then");
        let else_label = self.next_block_label("if.else");
        let end_label = self.next_block_label("if.end");
        let condition = self.emit_expr(condition);
        self.line(format!(
            "  br i1 {condition}, label %{then_label}, label %{else_label}"
        ));

        let saved_locals = self.locals.clone();

        self.line(format!("{then_label}:"));
        self.locals = saved_locals.clone();
        let then_terminated = self.emit_stmt_sequence(then_body);
        if !then_terminated {
            self.line(format!("  br label %{end_label}"));
        }

        self.line(format!("{else_label}:"));
        self.locals = saved_locals.clone();
        let else_terminated = self.emit_stmt_sequence(else_body);
        if !else_terminated {
            self.line(format!("  br label %{end_label}"));
        }

        self.locals = saved_locals;

        if then_terminated && else_terminated {
            true
        } else {
            self.line(format!("{end_label}:"));
            false
        }
    }

    fn emit_stmt_sequence(&mut self, body: &[IrStmt]) -> bool {
        let mut terminated = false;
        for stmt in body {
            if terminated {
                break;
            }
            terminated = self.emit_stmt(stmt);
        }
        terminated
    }

    fn emit_expr(&mut self, expr: &IrExpr) -> String {
        match &expr.kind {
            IrExprKind::Integer(value) => value.to_string(),
            IrExprKind::Float(value) => format_float(*value),
            IrExprKind::Bool(value) => {
                if *value {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            IrExprKind::String(value) => self.string_global(value),
            IrExprKind::TensorLiteral { .. } | IrExprKind::TensorOp { .. } => {
                let Some(info) = expr.tensor.as_ref() else {
                    return String::new();
                };
                let ptr = self.allocate_tensor_buffer("tmp", info);
                self.emit_tensor_value_into(&ptr, expr);
                ptr
            }
            IrExprKind::Variable(name) => {
                let Some(slot) = self.locals.get(name).cloned() else {
                    return expr.ty.zero_literal().to_string();
                };
                if expr.ty == IrType::Tensor {
                    return slot.ptr;
                }
                let temp = self.next_temp();
                self.line(format!(
                    "  {temp} = load {}, ptr {}",
                    llvm_type(slot.ty),
                    slot.ptr
                ));
                temp
            }
            IrExprKind::Unary { op, expr: operand } => {
                let value = self.emit_expr(operand);
                match op {
                    IrUnaryOp::Plus => value,
                    IrUnaryOp::Negate if operand.ty.is_float() => {
                        let temp = self.next_temp();
                        self.line(format!("  {temp} = fneg {} {value}", llvm_type(operand.ty)));
                        temp
                    }
                    IrUnaryOp::Negate => {
                        let temp = self.next_temp();
                        self.line(format!(
                            "  {temp} = sub {} 0, {value}",
                            llvm_type(operand.ty)
                        ));
                        temp
                    }
                }
            }
            IrExprKind::Binary { op, left, right } => {
                let left_value = self.emit_expr(left);
                let right_value = self.emit_expr(right);
                let temp = self.next_temp();
                let instruction = binary_instruction(*op, left.ty);
                self.line(format!(
                    "  {temp} = {instruction} {} {left_value}, {right_value}",
                    llvm_type(left.ty)
                ));
                temp
            }
            IrExprKind::Call { name, args } => {
                if expr.ty == IrType::Tensor {
                    let Some(info) = expr.tensor.as_ref() else {
                        return String::new();
                    };
                    let ptr = self.allocate_tensor_buffer("tmp", info);
                    self.emit_tensor_call(name, args, &ptr);
                    return ptr;
                }

                let rendered_args = self.render_call_args(args);

                if expr.ty == IrType::Void {
                    self.line(format!(
                        "  call void @{}({rendered_args})",
                        sanitize_ident(name)
                    ));
                    String::new()
                } else {
                    let temp = self.next_temp();
                    self.line(format!(
                        "  {temp} = call {} @{}({rendered_args})",
                        llvm_type(expr.ty),
                        sanitize_ident(name)
                    ));
                    temp
                }
            }
            IrExprKind::Read { prompt } => self.emit_read(expr.ty, prompt),
            IrExprKind::Print { value } => {
                self.emit_print(value);
                String::new()
            }
        }
    }

    fn emit_read(&mut self, ty: IrType, prompt: &IrExpr) -> String {
        let prompt = self.emit_expr(prompt);

        match ty {
            IrType::String => self.emit_runtime_read("ptr", "jkt_read_string", &prompt),
            IrType::Bool => {
                let loaded = self.emit_runtime_read("i8", "jkt_read_bool", &prompt);
                let value = self.next_temp();
                self.line(format!("  {value} = icmp ne i8 {loaded}, 0"));
                value
            }
            ty if ty.is_integer() || ty.is_float() => {
                self.emit_runtime_read(llvm_type(ty), read_function_name(ty), &prompt)
            }
            _ => ty.zero_literal().to_string(),
        }
    }

    fn emit_runtime_read(
        &mut self,
        return_type: &str,
        function_name: &str,
        prompt: &str,
    ) -> String {
        let value = self.next_temp();
        self.line(format!(
            "  {value} = call {return_type} @{function_name}(ptr {prompt})"
        ));
        value
    }

    fn emit_print(&mut self, value: &IrExpr) {
        if value.ty == IrType::Tensor {
            self.emit_print_tensor(value);
            return;
        }

        let rendered = self.emit_expr(value);
        self.emit_print_rendered(value.ty, &rendered);
    }

    fn emit_print_rendered(&mut self, ty: IrType, rendered: &str) {
        match ty {
            IrType::Bool => {
                let extended = self.next_temp();
                self.line(format!("  {extended} = zext i1 {rendered} to i8"));
                self.line(format!("  call void @jkt_print_bool(i8 {extended})"));
            }
            IrType::Int8 | IrType::Int16 => {
                let extended = self.next_temp();
                self.line(format!(
                    "  {extended} = sext {} {rendered} to i64",
                    llvm_type(ty)
                ));
                self.line(format!("  call void @jkt_print_i64(i64 {extended})"));
            }
            IrType::UInt8 | IrType::UInt16 => {
                let extended = self.next_temp();
                self.line(format!(
                    "  {extended} = zext {} {rendered} to i64",
                    llvm_type(ty)
                ));
                self.line(format!("  call void @jkt_print_u64(i64 {extended})"));
            }
            IrType::Int32 => {
                let extended = self.next_temp();
                self.line(format!("  {extended} = sext i32 {rendered} to i64"));
                self.line(format!("  call void @jkt_print_i64(i64 {extended})"));
            }
            IrType::UInt32 => {
                let extended = self.next_temp();
                self.line(format!("  {extended} = zext i32 {rendered} to i64"));
                self.line(format!("  call void @jkt_print_u64(i64 {extended})"));
            }
            IrType::Int64 => {
                self.line(format!("  call void @jkt_print_i64(i64 {rendered})"));
            }
            IrType::UInt64 => {
                self.line(format!("  call void @jkt_print_u64(i64 {rendered})"));
            }
            IrType::Float32 => {
                let extended = self.next_temp();
                self.line(format!("  {extended} = fpext float {rendered} to double"));
                self.line(format!("  call void @jkt_print_f64(double {extended})"));
            }
            IrType::Float64 => {
                self.line(format!("  call void @jkt_print_f64(double {rendered})"));
            }
            IrType::String => {
                self.line(format!("  call void @jkt_print_string(ptr {rendered})"));
            }
            IrType::Void | IrType::Tensor => {}
        }
    }

    fn emit_tensor_let(&mut self, name: &str, value: &IrExpr) {
        let Some(info) = value.tensor.as_ref() else {
            return;
        };
        let ptr = self.allocate_tensor_buffer(name, info);
        self.emit_tensor_value_into(&ptr, value);

        self.locals.insert(
            name.to_string(),
            LocalSlot {
                ty: IrType::Tensor,
                ptr,
            },
        );
    }

    fn emit_print_tensor(&mut self, value: &IrExpr) {
        let desc = self.emit_expr(value);
        self.line(format!("  call void @jkt_tensor_print(ptr {desc})"));
    }

    fn allocate_tensor_buffer(&mut self, name: &str, info: &TensorInfo) -> String {
        let data_ptr = format!(
            "%{}.tensor.data.{}",
            sanitize_ident(name),
            self.local_counter
        );
        let desc_ptr = format!(
            "%{}.tensor.desc.{}",
            sanitize_ident(name),
            self.local_counter
        );
        self.local_counter += 1;
        let arena = self
            .function_arena
            .clone()
            .unwrap_or_else(|| "null".to_string());
        self.line(format!(
            "  {data_ptr} = call ptr @jkt_tensor_alloc_in_arena(ptr {arena}, i64 {})",
            tensor_byte_size(info)
        ));
        self.line(format!("  {desc_ptr} = alloca %jkatems.tensor.desc"));
        self.store_tensor_descriptor(&desc_ptr, &data_ptr, info);
        self.owned_tensors.push(desc_ptr.clone());
        desc_ptr
    }

    fn emit_tensor_value_into(&mut self, dest: &str, value: &IrExpr) {
        match &value.kind {
            IrExprKind::TensorLiteral { info, values } => {
                let element_ty = info.element.ir_type();
                for (index, value) in values.iter().enumerate() {
                    let rendered = self.emit_expr(value);
                    self.store_tensor_element(dest, info, index, &rendered, element_ty);
                }
            }
            IrExprKind::TensorOp { op, args } => {
                let Some(info) = value.tensor.as_ref() else {
                    return;
                };
                self.emit_tensor_op(dest, info, *op, args);
            }
            IrExprKind::Call { name, args } => self.emit_tensor_call(name, args, dest),
            IrExprKind::Variable(_) => {
                let Some(info) = value.tensor.as_ref() else {
                    return;
                };
                let source = self.emit_expr(value);
                self.copy_tensor(dest, &source, info);
            }
            _ => {}
        }
    }

    fn emit_tensor_call(&mut self, name: &str, args: &[IrExpr], dest: &str) {
        let rendered_args = self.render_call_args(args);
        if rendered_args.is_empty() {
            self.line(format!("  call void @{}(ptr {dest})", sanitize_ident(name)));
        } else {
            self.line(format!(
                "  call void @{}(ptr {dest}, {rendered_args})",
                sanitize_ident(name)
            ));
        }
    }

    fn render_call_args(&mut self, args: &[IrExpr]) -> String {
        args.iter()
            .map(|arg| {
                let value = self.emit_expr(arg);
                format!("{} {value}", llvm_type(arg.ty))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn copy_tensor(&mut self, dest: &str, source: &str, _info: &TensorInfo) {
        self.line(format!(
            "  call void @jkt_tensor_copy(ptr {dest}, ptr {source})"
        ));
    }

    fn emit_tensor_op(&mut self, dest: &str, _info: &TensorInfo, op: IrTensorOp, args: &[IrExpr]) {
        match op {
            IrTensorOp::Matmul => {
                let [left, right] = args else {
                    return;
                };
                let left_ptr = self.emit_expr(left);
                let right_ptr = self.emit_expr(right);
                self.line(format!(
                    "  call void @jkt_tensor_matmul(ptr {dest}, ptr {left_ptr}, ptr {right_ptr})"
                ));
            }
            IrTensorOp::Relu => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_ptr = self.emit_expr(input);
                self.line(format!(
                    "  call void @jkt_tensor_relu(ptr {dest}, ptr {input_ptr})"
                ));
            }
            IrTensorOp::Softmax => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_ptr = self.emit_expr(input);
                self.line(format!(
                    "  call void @jkt_tensor_softmax(ptr {dest}, ptr {input_ptr})"
                ));
            }
        }
    }

    fn store_tensor_element(
        &mut self,
        ptr: &str,
        info: &TensorInfo,
        index: usize,
        value: &str,
        ty: IrType,
    ) {
        let data = self.load_tensor_data_ptr(ptr);
        let element_ptr = self.tensor_element_ptr(&data, &tensor_array_type(info), index);
        self.line(format!(
            "  store {} {value}, ptr {element_ptr}",
            llvm_type(ty)
        ));
    }

    fn store_tensor_descriptor(&mut self, desc: &str, data: &str, info: &TensorInfo) {
        let shape = self.tensor_i64_global("shape", &info.shape);
        let strides = self.tensor_i64_global("strides", &row_major_strides(&info.shape));
        let pattern = match &info.storage {
            TensorStorage::Dense => "null".to_string(),
            TensorStorage::Sparse { pattern } => self.string_global(pattern),
        };

        self.store_tensor_desc_ptr_field(desc, 0, data);
        self.store_tensor_desc_ptr_field(desc, 1, &shape);
        self.store_tensor_desc_ptr_field(desc, 2, &strides);
        self.store_tensor_desc_ptr_field(desc, 3, &pattern);
        self.store_tensor_desc_i64_field(desc, 4, info.shape.len());
        self.store_tensor_desc_i64_field(desc, 5, info.element_count());
        self.store_tensor_desc_i32_field(desc, 6, tensor_dtype_code(info.element));
        self.store_tensor_desc_i32_field(desc, 7, tensor_storage_code(&info.storage));
    }

    fn store_tensor_desc_ptr_field(&mut self, desc: &str, index: u8, value: &str) {
        let field = self.tensor_desc_field_ptr(desc, index);
        self.line(format!("  store ptr {value}, ptr {field}"));
    }

    fn store_tensor_desc_i64_field(&mut self, desc: &str, index: u8, value: usize) {
        let field = self.tensor_desc_field_ptr(desc, index);
        self.line(format!("  store i64 {value}, ptr {field}"));
    }

    fn store_tensor_desc_i32_field(&mut self, desc: &str, index: u8, value: i32) {
        let field = self.tensor_desc_field_ptr(desc, index);
        self.line(format!("  store i32 {value}, ptr {field}"));
    }

    fn tensor_desc_field_ptr(&mut self, desc: &str, index: u8) -> String {
        let field = self.next_temp();
        self.line(format!(
            "  {field} = getelementptr inbounds %jkatems.tensor.desc, ptr {desc}, i64 0, i32 {index}"
        ));
        field
    }

    fn load_tensor_data_ptr(&mut self, desc: &str) -> String {
        let field = self.tensor_desc_field_ptr(desc, 0);
        let data = self.next_temp();
        self.line(format!("  {data} = load ptr, ptr {field}"));
        data
    }

    fn tensor_element_ptr(&mut self, data: &str, array_type: &str, index: usize) -> String {
        let element_ptr = self.next_temp();
        self.line(format!(
            "  {element_ptr} = getelementptr inbounds {array_type}, ptr {data}, i64 0, i64 {index}"
        ));
        element_ptr
    }

    fn tensor_i64_global(&mut self, kind: &str, values: &[usize]) -> String {
        let name = format!(
            "@.jkatems.{}.tensor.{}.{}",
            self.global_prefix, kind, self.global_counter
        );
        self.global_counter += 1;
        let rendered = values
            .iter()
            .map(|value| format!("i64 {value}"))
            .collect::<Vec<_>>()
            .join(", ");
        self.globals.push(format!(
            "{name} = private unnamed_addr constant [{} x i64] [{rendered}]",
            values.len()
        ));
        name
    }

    fn emit_tensor_cleanup(&mut self) {
        let owned_tensors = self.owned_tensors.clone();
        for desc in owned_tensors.iter().rev() {
            self.line(format!("  call void @jkt_tensor_release(ptr {desc})"));
        }
    }

    fn emit_function_cleanup(&mut self) {
        self.emit_tensor_cleanup();
        if let Some(arena) = self.function_arena.clone() {
            self.line(format!("  call void @jkt_arena_destroy(ptr {arena})"));
        }
    }

    fn string_global(&mut self, value: &str) -> String {
        let name = format!(
            "@.jkatems.{}.str.{}",
            self.global_prefix, self.global_counter
        );
        self.global_counter += 1;

        let mut bytes = value.as_bytes().to_vec();
        bytes.push(0);
        let escaped = escape_llvm_bytes(&bytes);
        self.globals.push(format!(
            "{name} = private unnamed_addr constant [{} x i8] c\"{escaped}\"",
            bytes.len()
        ));
        name
    }

    fn next_temp(&mut self) -> String {
        let temp = format!("%t{}", self.temp_counter);
        self.temp_counter += 1;
        temp
    }

    fn next_block_label(&mut self, prefix: &str) -> String {
        let label = format!("{prefix}.{}", self.block_counter);
        self.block_counter += 1;
        label
    }

    fn allocate_local(&mut self, name: &str, ty: IrType) -> LocalSlot {
        let ptr = format!("%{}.addr.{}", sanitize_ident(name), self.local_counter);
        self.local_counter += 1;
        self.line(format!("  {ptr} = alloca {}", llvm_type(ty)));
        LocalSlot { ty, ptr }
    }

    fn line(&mut self, line: impl AsRef<str>) {
        self.output.push_str(line.as_ref());
        self.output.push('\n');
    }
}

#[derive(Clone)]
struct LocalSlot {
    ty: IrType,
    ptr: String,
}

#[derive(Clone)]
struct LoopLabels {
    break_label: String,
    continue_label: String,
}

fn llvm_type(ty: IrType) -> &'static str {
    match ty {
        IrType::Void => "void",
        IrType::Bool => "i1",
        IrType::String | IrType::Tensor => "ptr",
        IrType::Int8 | IrType::UInt8 => "i8",
        IrType::Int16 | IrType::UInt16 => "i16",
        IrType::Int32 | IrType::UInt32 => "i32",
        IrType::Int64 | IrType::UInt64 => "i64",
        IrType::Float32 => "float",
        IrType::Float64 => "double",
    }
}

fn read_function_name(ty: IrType) -> &'static str {
    match ty {
        IrType::Int8 => "jkt_read_i8",
        IrType::Int16 => "jkt_read_i16",
        IrType::Int32 => "jkt_read_i32",
        IrType::Int64 => "jkt_read_i64",
        IrType::UInt8 => "jkt_read_u8",
        IrType::UInt16 => "jkt_read_u16",
        IrType::UInt32 => "jkt_read_u32",
        IrType::UInt64 => "jkt_read_u64",
        IrType::Float32 => "jkt_read_f32",
        IrType::Float64 => "jkt_read_f64",
        _ => "jkt_read_string",
    }
}

fn binary_instruction(op: IrBinaryOp, ty: IrType) -> String {
    match op {
        IrBinaryOp::Add if ty.is_float() => "fadd".to_string(),
        IrBinaryOp::Add => "add".to_string(),
        IrBinaryOp::Subtract if ty.is_float() => "fsub".to_string(),
        IrBinaryOp::Subtract => "sub".to_string(),
        IrBinaryOp::Multiply if ty.is_float() => "fmul".to_string(),
        IrBinaryOp::Multiply => "mul".to_string(),
        IrBinaryOp::Divide if ty.is_float() => "fdiv".to_string(),
        IrBinaryOp::Divide if ty.is_unsigned_integer() => "udiv".to_string(),
        IrBinaryOp::Divide => "sdiv".to_string(),
        IrBinaryOp::Modulo if ty.is_float() => "frem".to_string(),
        IrBinaryOp::Modulo if ty.is_unsigned_integer() => "urem".to_string(),
        IrBinaryOp::Modulo => "srem".to_string(),
        IrBinaryOp::And => "and".to_string(),
        IrBinaryOp::Or => "or".to_string(),
        IrBinaryOp::Equal if ty.is_float() => "fcmp oeq".to_string(),
        IrBinaryOp::Equal => "icmp eq".to_string(),
        IrBinaryOp::NotEqual if ty.is_float() => "fcmp one".to_string(),
        IrBinaryOp::NotEqual => "icmp ne".to_string(),
        IrBinaryOp::Less if ty.is_float() => "fcmp olt".to_string(),
        IrBinaryOp::Less if ty.is_unsigned_integer() => "icmp ult".to_string(),
        IrBinaryOp::Less => "icmp slt".to_string(),
        IrBinaryOp::Greater if ty.is_float() => "fcmp ogt".to_string(),
        IrBinaryOp::Greater if ty.is_unsigned_integer() => "icmp ugt".to_string(),
        IrBinaryOp::Greater => "icmp sgt".to_string(),
        IrBinaryOp::LessEqual if ty.is_float() => "fcmp ole".to_string(),
        IrBinaryOp::LessEqual if ty.is_unsigned_integer() => "icmp ule".to_string(),
        IrBinaryOp::LessEqual => "icmp sle".to_string(),
        IrBinaryOp::GreaterEqual if ty.is_float() => "fcmp oge".to_string(),
        IrBinaryOp::GreaterEqual if ty.is_unsigned_integer() => "icmp uge".to_string(),
        IrBinaryOp::GreaterEqual => "icmp sge".to_string(),
    }
}

fn tensor_array_type(info: &TensorInfo) -> String {
    format!(
        "[{} x {}]",
        info.element_count(),
        llvm_type(info.element.ir_type())
    )
}

fn tensor_byte_size(info: &TensorInfo) -> usize {
    info.element_count() * tensor_element_byte_size(info.element)
}

fn tensor_element_byte_size(element: TensorElement) -> usize {
    match element {
        TensorElement::Int8 | TensorElement::UInt8 => 1,
        TensorElement::Int16 | TensorElement::UInt16 => 2,
        TensorElement::Int32 | TensorElement::UInt32 | TensorElement::Float32 => 4,
        TensorElement::Int64 | TensorElement::UInt64 | TensorElement::Float64 => 8,
    }
}

fn row_major_strides(shape: &[usize]) -> Vec<usize> {
    let mut strides = vec![1; shape.len()];
    let mut current = 1;
    for (index, dimension) in shape.iter().enumerate().rev() {
        strides[index] = current;
        current *= dimension;
    }
    strides
}

fn tensor_dtype_code(element: TensorElement) -> i32 {
    match element {
        TensorElement::Int8 => 1,
        TensorElement::Int16 => 2,
        TensorElement::Int32 => 3,
        TensorElement::Int64 => 4,
        TensorElement::UInt8 => 5,
        TensorElement::UInt16 => 6,
        TensorElement::UInt32 => 7,
        TensorElement::UInt64 => 8,
        TensorElement::Float32 => 9,
        TensorElement::Float64 => 10,
    }
}

fn tensor_storage_code(storage: &TensorStorage) -> i32 {
    match storage {
        TensorStorage::Dense => 0,
        TensorStorage::Sparse { .. } => 1,
    }
}

fn escape_llvm_bytes(bytes: &[u8]) -> String {
    let mut escaped = String::new();
    for byte in bytes {
        match *byte {
            b'\\' => escaped.push_str("\\5C"),
            b'"' => escaped.push_str("\\22"),
            0x20..=0x7e => escaped.push(*byte as char),
            _ => escaped.push_str(&format!("\\{byte:02X}")),
        }
    }
    escaped
}

fn format_float(value: f64) -> String {
    if value.is_nan() {
        return "0.0".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_positive() {
            "0x7FF0000000000000".to_string()
        } else {
            "0xFFF0000000000000".to_string()
        };
    }

    let rendered = value.to_string();
    if rendered.contains('.') || rendered.contains('e') || rendered.contains('E') {
        rendered
    } else {
        format!("{rendered}.0")
    }
}

fn sanitize_ident(name: &str) -> String {
    name.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::compile_source_to_llvm_ir;

    #[test]
    fn emits_add_function() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun add(a: Int32, b: Int32) -> Int32 {
                result: Int32 = a + b
                return result
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("define i32 @add"));
        assert!(output.llvm_ir.contains("= add i32"));
        assert!(output.llvm_ir.contains("ret i32"));
    }

    #[test]
    fn emits_function_call() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun add(a: Int32, b: Int32) -> Int32 {
                return a + b
            }

            fun main() -> Int32 {
                return add(20, 22)
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("call i32 @add(i32 20, i32 22)"));
    }

    #[test]
    fn emits_if_else_branches() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("br i1"));
        assert!(output.llvm_ir.contains("if.then"));
        assert!(output.llvm_ir.contains("if.else"));
    }

    #[test]
    fn emits_print_int32_runtime_call() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                value: Int32 = 42
                print(value)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("declare void @jkt_print_i64(i64)"));
        assert!(output.llvm_ir.contains("call void @jkt_print_i64(i64"));
    }

    #[test]
    fn emits_print_bool_and_float_runtime_calls() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("declare void @jkt_print_bool(i8)"));
        assert!(output.llvm_ir.contains("zext i1"));
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_print_f64(double)")
        );
        assert!(output.llvm_ir.contains("call void @jkt_print_bool(i8"));
        assert!(output.llvm_ir.contains("call void @jkt_print_f64(double"));
        assert!(output.llvm_ir.contains("double 3.5"));
    }

    #[test]
    fn emits_read_runtime_calls() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                age: Int32 = read("age: ")
                score: Float64 = read("score: ")
                enabled: Bool = read("enabled 0/1: ")
                name: String = input("name: ")
                print(age)
                print(score)
                print(enabled)
                print(name)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("declare i32 @jkt_read_i32(ptr)"));
        assert!(output.llvm_ir.contains("declare double @jkt_read_f64(ptr)"));
        assert!(output.llvm_ir.contains("declare i8 @jkt_read_bool(ptr)"));
        assert!(output.llvm_ir.contains("declare ptr @jkt_read_string(ptr)"));
        assert!(
            output
                .llvm_ir
                .contains("declare ptr @jkt_runtime_version()")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_runtime_diagnostics()")
        );
        assert!(output.llvm_ir.contains("call i32 @jkt_read_i32(ptr"));
        assert!(output.llvm_ir.contains("call double @jkt_read_f64(ptr"));
        assert!(output.llvm_ir.contains("call i8 @jkt_read_bool(ptr"));
        assert!(output.llvm_ir.contains("call ptr @jkt_read_string(ptr"));
    }

    #[test]
    fn emits_while_loop_blocks() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("while.cond"));
        assert!(output.llvm_ir.contains("while.body"));
        assert!(output.llvm_ir.contains("while.end"));
        assert!(output.llvm_ir.contains("br i1"));
    }

    #[test]
    fn emits_for_loop_blocks() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("for.cond"));
        assert!(output.llvm_ir.contains("for.body"));
        assert!(output.llvm_ir.contains("for.update"));
        assert!(output.llvm_ir.contains("for.end"));
    }

    #[test]
    fn emits_print_string_and_tensor_runtime_calls() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile");

        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_print_string(ptr)")
        );
        assert!(output.llvm_ir.contains("@.jkatems.main.str."));
        assert!(
            output
                .llvm_ir
                .contains("declare ptr @jkt_tensor_alloc(i64)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare ptr @jkt_tensor_alloc_in_arena(ptr, i64)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_free(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_release(ptr)")
        );
        assert!(output.llvm_ir.contains("declare ptr @jkt_arena_create()"));
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_arena_reset(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_arena_destroy(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_retain(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare i64 @jkt_tensor_ref_count(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare i64 @jkt_tensor_live_allocations()")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare i64 @jkt_tensor_live_bytes()")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare i64 @jkt_tensor_total_allocation_count()")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare i64 @jkt_tensor_total_free_count()")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_copy(ptr, ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_assign(ptr, ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_print(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
        assert!(output.llvm_ir.contains("getelementptr inbounds [4 x i32]"));
    }

    #[test]
    fn emits_break_and_continue_branches() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                total: Int32 = 0
                one: Int32 = 1
                skip: Int32 = 2
                stop: Int32 = 5
                limit: Int32 = 8
                for (i: Int32 = 0; i < limit; i = i + one) {
                    if i == skip {
                        continue
                    }
                    if i == stop {
                        break
                    }
                    total = total + i
                }
                return total
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("br label %for.update"));
        assert!(output.llvm_ir.contains("br label %for.end"));
    }

    #[test]
    fn emits_tensor_abi_hidden_return_pointer() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun passthrough(x: Tensor<Int32, shape=[2, 2]>) -> Tensor<Int32, shape=[2, 2]> {
                return x
            }

            fun main() -> Int32 {
                values: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                copied: Tensor<Int32, shape=[2, 2]> = passthrough(values)
                print(copied)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(
            output
                .llvm_ir
                .contains("define void @passthrough(ptr %__jkatems.ret, ptr %x)")
        );
        assert!(output.llvm_ir.contains("call void @passthrough(ptr"));
        assert!(
            output
                .llvm_ir
                .contains("%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32 }")
        );
        assert!(output.llvm_ir.contains("alloca %jkatems.tensor.desc"));
        assert!(output.llvm_ir.contains(".tensor.shape."));
        assert!(output.llvm_ir.contains(".tensor.strides."));
        assert!(output.llvm_ir.contains("store i32 3"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_copy(ptr"));
    }

    #[test]
    fn emits_tensor_return_literal_with_hidden_output() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile Tensor return literal");

        assert!(
            output
                .llvm_ir
                .contains("define void @make_values(ptr %__jkatems.ret)")
        );
        assert!(output.llvm_ir.contains("call void @make_values(ptr"));
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_tensor_copy(ptr %__jkatems.ret")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
    }

    #[test]
    fn emits_tensor_assignment_runtime_call() {
        let output = compile_source_to_llvm_ir(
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
        .expect("LLVM IR should compile Tensor assignment");

        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_assign(ptr, ptr)")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_assign(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
    }

    #[test]
    fn emits_tensor_kernels_and_sparse_debug_header() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3, 4)
                b: Tensor<Int32, shape=[2, 2]> = tensor(5, 6, 7, 8)
                c: Tensor<Int32, shape=[2, 2]> = matmul(a, b)
                logits: Tensor<Float64, shape=[1, 2]> = tensor(0.0, 1.0)
                probabilities: Tensor<Float64, shape=[1, 2]> = softmax(logits)
                sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_tensor(1, 0, 0, 2)
                print(c)
                print(probabilities)
                print(sparse)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains("call void @jkt_tensor_matmul(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_softmax(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_print(ptr"));
        assert!(output.llvm_ir.contains(".tensor.shape."));
        assert!(output.llvm_ir.contains(".tensor.strides."));
    }

    #[test]
    fn emits_model_and_class_member_functions() {
        let output = compile_source_to_llvm_ir(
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
                print(model_output)
                print(class_output)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(
            output
                .llvm_ir
                .contains("define void @Tiny.forward(ptr %__jkatems.ret, ptr %x)")
        );
        assert!(
            output
                .llvm_ir
                .contains("define void @Linear.apply(ptr %__jkatems.ret, ptr %x)")
        );
        assert!(output.llvm_ir.contains("call void @Tiny.forward(ptr"));
        assert!(output.llvm_ir.contains("call void @Linear.apply(ptr"));
        assert!(
            output
                .llvm_ir
                .contains("%weights.tensor.data.0 = call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64 16)")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
    }
}
