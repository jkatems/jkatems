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
            .push_str("%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32, ptr, ptr, i64 }\n\n");
        for object in &module.objects {
            let mut field_types = vec!["ptr".to_string()];
            field_types.extend(
                object
                    .fields
                    .iter()
                    .map(|field| llvm_type(field.info.ty).to_string()),
            );
            let fields = field_types.join(", ");
            self.output.push_str(&format!(
                "%jkatems.obj.{} = type {{ {} }}\n",
                sanitize_ident(&object.name),
                fields
            ));
        }
        if !module.objects.is_empty() {
            self.output.push('\n');
        }
        self.output.push_str("declare ptr @jkt_runtime_version()\n");
        self.output
            .push_str("declare void @jkt_runtime_diagnostics()\n");
        self.output
            .push_str("declare ptr @jkt_try_buffer_alloc()\n");
        self.output
            .push_str("declare void @jkt_try_buffer_free(ptr)\n");
        self.output.push_str("declare void @jkt_try_push(ptr)\n");
        self.output.push_str("declare void @jkt_try_pop()\n");
        self.output.push_str("declare ptr @jkt_try_error()\n");
        self.output
            .push_str("declare i32 @setjmp(ptr) returns_twice\n");
        self.output.push_str("declare i64 @jkt_profile_begin()\n");
        self.output.push_str("declare void @jkt_profile_end(i64)\n");
        self.output.push_str("declare ptr @jkt_arena_create()\n");
        self.output.push_str("declare void @jkt_arena_reset(ptr)\n");
        self.output
            .push_str("declare void @jkt_arena_destroy(ptr)\n");
        self.output
            .push_str("declare ptr @jkt_object_alloc(i64, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_object_retain(ptr)\n");
        self.output
            .push_str("declare void @jkt_object_release(ptr)\n");
        self.output
            .push_str("declare i64 @jkt_object_ref_count(ptr)\n");
        self.output
            .push_str("declare i64 @jkt_object_live_allocations()\n");
        self.output
            .push_str("declare i64 @jkt_object_live_bytes()\n");
        self.output.push_str("declare void @jkt_print_bool(i8)\n");
        self.output.push_str("declare void @jkt_print_char(i32)\n");
        self.output.push_str("declare void @jkt_print_i64(i64)\n");
        self.output.push_str("declare void @jkt_print_u64(i64)\n");
        self.output
            .push_str("declare void @jkt_print_f64(double)\n");
        self.output
            .push_str("declare void @jkt_print_string(ptr)\n");
        self.output.push_str("declare ptr @jkt_tensor_alloc(i64)\n");
        self.output
            .push_str("declare ptr @jkt_tensor_alloc_in_arena(ptr, i64)\n");
        self.output
            .push_str("declare ptr @jkt_tensor_desc_alloc()\n");
        self.output
            .push_str("declare ptr @jkt_tensor_i64_array_alloc(i64)\n");
        self.output
            .push_str("declare void @jkt_tensor_desc_free(ptr)\n");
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
            .push_str("declare void @jkt_tensor_require_element_count(ptr, i64)\n");
        self.output
            .push_str("declare i64 @jkt_tensor_require_positive_dimension(i64)\n");
        self.output
            .push_str("declare void @jkt_tensor_copy(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_assign(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_print(ptr)\n");
        self.output
            .push_str("declare void @jkt_sparse_finalize(ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_to_sparse_coo(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_to_sparse_csr(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_sparse_to_dense(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_cast(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_matmul(ptr, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_matmul_relu(ptr, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_matmul_relu_softmax(ptr, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_relu(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_tensor_softmax(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_model_save_begin(ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_model_save_tensor(ptr, ptr, ptr)\n");
        self.output
            .push_str("declare void @jkt_model_save_end(ptr)\n");
        self.output
            .push_str("declare void @jkt_model_load_tensor_cached(ptr, ptr, ptr, ptr)\n");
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
        self.output.push_str("declare i32 @jkt_read_char(ptr)\n");
        self.output
            .push_str("declare ptr @jkt_read_string(ptr)\n\n");

        for object in &module.objects {
            self.emit_object_destructor(object);
            self.emit_object_vtable(object);
        }
        if !module.objects.is_empty() {
            self.output.push('\n');
        }

        for function in &module.functions {
            let mut emitter = FunctionEmitter::new(module.objects.clone());
            emitter.emit_function(function);
            for global in &emitter.globals {
                self.output.push_str(global);
                self.output.push('\n');
            }
            self.output.push_str(&emitter.output);
            self.output.push('\n');
        }
    }

    fn emit_object_destructor(&mut self, object: &IrObjectType) {
        let object_name = sanitize_ident(&object.name);
        self.output.push_str(&format!(
            "define void @__jkatems_obj_destroy_{}(ptr %self) {{\n",
            object_name
        ));
        self.output.push_str("entry:\n");
        for (index, field) in object.fields.iter().enumerate() {
            let field_index = index + 1;
            match field.info.ty {
                IrType::Tensor => {
                    self.output.push_str(&format!(
                        "  %field{index} = getelementptr inbounds %jkatems.obj.{object_name}, ptr %self, i64 0, i32 {field_index}\n"
                    ));
                    self.output
                        .push_str(&format!("  %tensor{index} = load ptr, ptr %field{index}\n"));
                    self.output.push_str(&format!(
                        "  call void @jkt_tensor_desc_free(ptr %tensor{index})\n"
                    ));
                }
                IrType::Object => {
                    self.output.push_str(&format!(
                        "  %field{index} = getelementptr inbounds %jkatems.obj.{object_name}, ptr %self, i64 0, i32 {field_index}\n"
                    ));
                    self.output
                        .push_str(&format!("  %object{index} = load ptr, ptr %field{index}\n"));
                    self.output.push_str(&format!(
                        "  call void @jkt_object_release(ptr %object{index})\n"
                    ));
                }
                _ => {}
            }
        }
        self.output.push_str("  ret void\n}\n\n");
    }

    fn emit_object_vtable(&mut self, object: &IrObjectType) {
        let object_name = sanitize_ident(&object.name);
        let entries = object
            .methods
            .iter()
            .map(|method| format!("ptr @{}", sanitize_ident(&method.function)))
            .collect::<Vec<_>>()
            .join(", ");
        self.output.push_str(&format!(
            "@__jkatems_vtable_{object_name} = private constant [{} x ptr] [{}]\n\n",
            object.methods.len(),
            entries
        ));
    }
}

struct FunctionEmitter {
    objects: HashMap<String, IrObjectType>,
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
    owned_objects: Vec<String>,
    function_return_type: IrType,
    function_return_tensor: Option<TensorInfo>,
    function_return_object: Option<String>,
    tensor_return_dest: Option<String>,
    function_arena: Option<String>,
    try_buffers: Vec<String>,
}

impl FunctionEmitter {
    fn new(objects: Vec<IrObjectType>) -> Self {
        Self {
            objects: objects
                .into_iter()
                .map(|object| (object.name.clone(), object))
                .collect(),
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
            owned_objects: Vec::new(),
            function_return_type: IrType::Void,
            function_return_tensor: None,
            function_return_object: None,
            tensor_return_dest: None,
            function_arena: None,
            try_buffers: Vec::new(),
        }
    }

    fn emit_function(&mut self, function: &IrFunction) {
        self.global_prefix = sanitize_ident(&function.name);
        self.function_return_type = function.return_type;
        self.function_return_tensor = function.return_tensor.clone();
        self.function_return_object = function.return_object.clone();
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
            if param.ty == IrType::Tensor || param.ty == IrType::Object {
                self.locals.insert(
                    param.name.clone(),
                    LocalSlot {
                        ty: param.ty,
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
                if *ty == IrType::Object {
                    self.emit_object_let(name, value);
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
                if *ty == IrType::Object {
                    let temporary_object = is_temporary_object_expr(value);
                    let value = self.emit_expr(value);
                    if slot.ptr == value {
                        return false;
                    }
                    if let Some(index) = self
                        .owned_objects
                        .iter()
                        .position(|object| object == &slot.ptr)
                    {
                        self.line(format!("  call void @jkt_object_release(ptr {})", slot.ptr));
                        self.owned_objects.remove(index);
                    }
                    if !temporary_object {
                        self.line(format!("  call void @jkt_object_retain(ptr {value})"));
                        self.owned_objects.push(value.clone());
                    } else if !self.owned_objects.iter().any(|object| object == &value) {
                        self.owned_objects.push(value.clone());
                    }
                    self.locals.insert(
                        name.clone(),
                        LocalSlot {
                            ty: IrType::Object,
                            ptr: value.clone(),
                        },
                    );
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
            IrStmt::FieldAssign {
                object,
                field,
                value,
            } => {
                self.emit_field_assign(object, field, value);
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
            IrStmt::Try {
                body,
                error_name,
                catch_body,
            } => self.emit_try(body, error_name, catch_body),
            IrStmt::Profile { body } => {
                let started = self.next_temp();
                self.line(format!("  {started} = call i64 @jkt_profile_begin()"));
                let terminated = self.emit_stmt_sequence(body);
                if !terminated {
                    self.line(format!("  call void @jkt_profile_end(i64 {started})"));
                }
                terminated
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
                if expr.ty == IrType::Object {
                    let value = self.emit_object_return_value(expr);
                    self.emit_function_cleanup();
                    self.line(format!("  ret ptr {value}"));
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

    fn emit_try(&mut self, body: &[IrStmt], error_name: &str, catch_body: &[IrStmt]) -> bool {
        let body_label = self.next_block_label("try.body");
        let catch_label = self.next_block_label("try.catch");
        let end_label = self.next_block_label("try.end");
        let buffer = self.next_temp();
        self.line(format!("  {buffer} = call ptr @jkt_try_buffer_alloc()"));
        self.line(format!("  call void @jkt_try_push(ptr {buffer})"));
        let status = self.next_temp();
        self.line(format!("  {status} = call i32 @setjmp(ptr {buffer})"));
        let succeeded = self.next_temp();
        self.line(format!("  {succeeded} = icmp eq i32 {status}, 0"));
        self.line(format!(
            "  br i1 {succeeded}, label %{body_label}, label %{catch_label}"
        ));

        let saved_locals = self.locals.clone();
        self.line(format!("{body_label}:"));
        self.try_buffers.push(buffer.clone());
        let body_terminated = self.emit_stmt_sequence(body);
        self.try_buffers.pop();
        if !body_terminated {
            self.line("  call void @jkt_try_pop()");
            self.line(format!("  call void @jkt_try_buffer_free(ptr {buffer})"));
            self.line(format!("  br label %{end_label}"));
        }

        self.locals = saved_locals.clone();
        self.line(format!("{catch_label}:"));
        let error = self.next_temp();
        self.line(format!("  {error} = call ptr @jkt_try_error()"));
        self.line("  call void @jkt_try_pop()");
        self.line(format!("  call void @jkt_try_buffer_free(ptr {buffer})"));
        let error_slot = self.allocate_local(error_name, IrType::String);
        self.line(format!("  store ptr {error}, ptr {}", error_slot.ptr));
        self.locals.insert(error_name.to_string(), error_slot);
        let catch_terminated = self.emit_stmt_sequence(catch_body);
        if !catch_terminated {
            self.line(format!("  br label %{end_label}"));
        }

        self.locals = saved_locals;
        if body_terminated && catch_terminated {
            true
        } else {
            self.line(format!("{end_label}:"));
            false
        }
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
                if expr.ty == IrType::Tensor || expr.ty == IrType::Object {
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
            IrExprKind::Cast { value } => self.emit_cast(expr.ty, value),
            IrExprKind::Call { name, args } => {
                if expr.ty == IrType::Tensor {
                    let Some(info) = expr.tensor.as_ref() else {
                        return String::new();
                    };
                    let ptr = self.allocate_tensor_buffer("tmp", info);
                    self.emit_tensor_call(name, args, &ptr);
                    return ptr;
                }

                let (rendered_args, tensor_temporaries, object_temporaries) =
                    self.render_call_args(args);

                if expr.ty == IrType::Void {
                    self.line(format!(
                        "  call void @{}({rendered_args})",
                        sanitize_ident(name)
                    ));
                    self.release_tensor_operands(tensor_temporaries);
                    self.release_object_temporaries(object_temporaries);
                    String::new()
                } else {
                    let temp = self.next_temp();
                    self.line(format!(
                        "  {temp} = call {} @{}({rendered_args})",
                        llvm_type(expr.ty),
                        sanitize_ident(name)
                    ));
                    self.release_tensor_operands(tensor_temporaries);
                    self.release_object_temporaries(object_temporaries);
                    if expr.ty == IrType::Object {
                        self.owned_objects.push(temp.clone());
                    }
                    temp
                }
            }
            IrExprKind::DynamicCall { method, slot, args } => {
                if expr.ty == IrType::Tensor {
                    let Some(info) = expr.tensor.as_ref() else {
                        return String::new();
                    };
                    let ptr = self.allocate_tensor_buffer("tmp", info);
                    self.emit_dynamic_call(expr, method, *slot, args, Some(&ptr));
                    return ptr;
                }
                self.emit_dynamic_call(expr, method, *slot, args, None)
            }
            IrExprKind::LoadModel {
                object,
                fields,
                path,
            } => self.emit_model_load_construct("tmp", object, fields, path),
            IrExprKind::SaveModel { object, path } => {
                self.emit_model_save(object, path);
                String::new()
            }
            IrExprKind::ObjectConstruct {
                object,
                fields,
                init,
                init_args,
            } => self.emit_object_construct("tmp", object, fields, init.as_deref(), init_args),
            IrExprKind::ObjectField { object, field } => self.emit_object_field(object, field),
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

    fn emit_cast(&mut self, target: IrType, value: &IrExpr) -> String {
        let rendered = self.emit_expr(value);
        if llvm_type(target) == llvm_type(value.ty) {
            return rendered;
        }
        let temp = self.next_temp();
        let instruction = if value.ty.is_float() && target.is_float() {
            if target == IrType::Float64 {
                "fpext"
            } else {
                "fptrunc"
            }
        } else if value.ty.is_float() {
            if target.is_signed_integer() {
                "fptosi"
            } else {
                "fptoui"
            }
        } else if target.is_float() {
            if value.ty.is_signed_integer() {
                "sitofp"
            } else {
                "uitofp"
            }
        } else {
            let source_bits = integer_bits(value.ty);
            let target_bits = integer_bits(target);
            if source_bits > target_bits {
                "trunc"
            } else if value.ty.is_signed_integer() {
                "sext"
            } else {
                "zext"
            }
        };
        self.line(format!(
            "  {temp} = {instruction} {} {rendered} to {}",
            llvm_type(value.ty),
            llvm_type(target)
        ));
        temp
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
            IrType::Char => {
                self.line(format!("  call void @jkt_print_char(i32 {rendered})"));
            }
            IrType::Int4 => {
                let extended = self.next_temp();
                self.line(format!("  {extended} = sext i8 {rendered} to i64"));
                self.line(format!("  call void @jkt_print_i64(i64 {extended})"));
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
            IrType::Float4 | IrType::Float8 | IrType::Float16 | IrType::Float32 => {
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
            IrType::Void | IrType::Tensor | IrType::Object => {}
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

    fn emit_object_let(&mut self, name: &str, value: &IrExpr) {
        let ptr = match &value.kind {
            IrExprKind::ObjectConstruct {
                object,
                fields,
                init,
                init_args,
            } => self.emit_object_construct(name, object, fields, init.as_deref(), init_args),
            _ => self.emit_expr(value),
        };
        self.locals.insert(
            name.to_string(),
            LocalSlot {
                ty: IrType::Object,
                ptr,
            },
        );
    }

    fn emit_object_construct(
        &mut self,
        name: &str,
        object_name: &str,
        fields: &[(String, IrExpr)],
        init: Option<&str>,
        init_args: &[IrExpr],
    ) -> String {
        let ptr = format!("%{}.object.{}", sanitize_ident(name), self.local_counter);
        self.local_counter += 1;
        let size_ptr = self.next_temp();
        let size = self.next_temp();
        let type_name = self.string_global(object_name);
        self.line(format!(
            "  {size_ptr} = getelementptr %jkatems.obj.{}, ptr null, i64 1",
            sanitize_ident(object_name)
        ));
        self.line(format!("  {size} = ptrtoint ptr {size_ptr} to i64"));
        self.line(format!(
            "  {ptr} = call ptr @jkt_object_alloc(i64 {size}, ptr {type_name}, ptr @__jkatems_obj_destroy_{})",
            sanitize_ident(object_name)
        ));
        let vtable_field = self.object_vtable_field_ptr(&ptr, object_name);
        self.line(format!(
            "  store ptr @__jkatems_vtable_{}, ptr {vtable_field}",
            sanitize_ident(object_name)
        ));
        self.owned_objects.push(ptr.clone());
        for (index, (_field_name, value)) in fields.iter().enumerate() {
            let field_ptr = self.object_field_ptr(&ptr, object_name, index);
            if value.ty == IrType::Tensor {
                let Some(tensor_info) = value.tensor.as_ref() else {
                    continue;
                };
                let tensor_ptr = self.allocate_heap_tensor_field("field", tensor_info);
                self.emit_tensor_value_into(&tensor_ptr, value);
                self.line(format!("  store ptr {tensor_ptr}, ptr {field_ptr}"));
            } else if value.ty == IrType::Object {
                let rendered = self.emit_expr(value);
                self.line(format!("  call void @jkt_object_retain(ptr {rendered})"));
                self.line(format!("  store ptr {rendered}, ptr {field_ptr}"));
            } else {
                let rendered = self.emit_expr(value);
                self.line(format!(
                    "  store {} {rendered}, ptr {field_ptr}",
                    llvm_type(value.ty)
                ));
            }
        }
        if let Some(init_name) = init {
            if init_args.is_empty() {
                self.line(format!(
                    "  call void @{}(ptr {ptr})",
                    sanitize_ident(init_name)
                ));
            } else {
                let (rendered_args, tensor_temporaries, object_temporaries) =
                    self.render_call_args(init_args);
                self.line(format!(
                    "  call void @{}(ptr {ptr}, {rendered_args})",
                    sanitize_ident(init_name)
                ));
                self.release_tensor_operands(tensor_temporaries);
                self.release_object_temporaries(object_temporaries);
            }
        }
        ptr
    }

    fn emit_model_load_construct(
        &mut self,
        name: &str,
        object_name: &str,
        fields: &[(String, IrExpr)],
        path: &IrExpr,
    ) -> String {
        let ptr = self.emit_object_construct(name, object_name, fields, None, &[]);
        let path_ptr = self.emit_expr(path);
        let type_name = self.string_global(object_name);
        let Some(object_ty) = self.objects.get(object_name).cloned() else {
            return ptr;
        };
        for (index, field) in object_ty.fields.iter().enumerate() {
            if field.info.ty != IrType::Tensor {
                continue;
            }
            let field_ptr = self.object_field_ptr(&ptr, object_name, index);
            let desc = self.next_temp();
            let field_name = self.string_global(&field.name);
            self.line(format!("  {desc} = load ptr, ptr {field_ptr}"));
            self.line(format!(
                "  call void @jkt_model_load_tensor_cached(ptr {path_ptr}, ptr {type_name}, ptr {field_name}, ptr {desc})"
            ));
        }
        ptr
    }

    fn emit_model_save(&mut self, object: &IrExpr, path: &IrExpr) {
        let object_ptr = self.emit_expr(object);
        let path_ptr = self.emit_expr(path);
        let Some(object_name) = object.object.as_ref() else {
            return;
        };
        let type_name = self.string_global(object_name);
        self.line(format!(
            "  call void @jkt_model_save_begin(ptr {path_ptr}, ptr {type_name})"
        ));
        let Some(object_ty) = self.objects.get(object_name).cloned() else {
            self.line(format!("  call void @jkt_model_save_end(ptr {path_ptr})"));
            return;
        };
        for (index, field) in object_ty.fields.iter().enumerate() {
            if field.info.ty != IrType::Tensor {
                continue;
            }
            let field_ptr = self.object_field_ptr(&object_ptr, object_name, index);
            let desc = self.next_temp();
            let field_name = self.string_global(&field.name);
            self.line(format!("  {desc} = load ptr, ptr {field_ptr}"));
            self.line(format!(
                "  call void @jkt_model_save_tensor(ptr {path_ptr}, ptr {field_name}, ptr {desc})"
            ));
        }
        self.line(format!("  call void @jkt_model_save_end(ptr {path_ptr})"));
    }

    fn emit_object_field(&mut self, object: &IrExpr, field: &str) -> String {
        let object_ptr = self.emit_expr(object);
        let Some(object_name) = object.object.as_ref() else {
            return object.ty.zero_literal().to_string();
        };
        let Some(object_ty) = self.objects.get(object_name) else {
            return object.ty.zero_literal().to_string();
        };
        let Some((index, field_info)) = object_ty
            .fields
            .iter()
            .enumerate()
            .find(|(_, candidate)| candidate.name == field)
            .map(|(index, field)| (index, field.info.clone()))
        else {
            return object.ty.zero_literal().to_string();
        };
        let field_ptr = self.object_field_ptr(&object_ptr, object_name, index);
        let loaded = self.next_temp();
        self.line(format!(
            "  {loaded} = load {}, ptr {field_ptr}",
            llvm_type(field_info.ty)
        ));
        loaded
    }

    fn emit_dynamic_call(
        &mut self,
        expr: &IrExpr,
        method: &str,
        slot: usize,
        args: &[IrExpr],
        tensor_dest: Option<&str>,
    ) -> String {
        let Some(receiver) = args.first() else {
            return expr.ty.zero_literal().to_string();
        };
        let receiver_ptr = self.emit_expr(receiver);
        let vtable_field = self.next_temp();
        let Some(object_name) = receiver.object.as_ref() else {
            return expr.ty.zero_literal().to_string();
        };
        self.line(format!(
            "  {vtable_field} = getelementptr inbounds %jkatems.obj.{}, ptr {receiver_ptr}, i64 0, i32 0",
            sanitize_ident(object_name)
        ));
        let vtable = self.next_temp();
        self.line(format!("  {vtable} = load ptr, ptr {vtable_field}"));
        let slot_ptr = self.next_temp();
        self.line(format!(
            "  {slot_ptr} = getelementptr inbounds ptr, ptr {vtable}, i64 {slot}"
        ));
        let function_ptr = self.next_temp();
        self.line(format!("  {function_ptr} = load ptr, ptr {slot_ptr}"));

        let (rendered_args, tensor_temporaries, object_temporaries) = self.render_call_args(args);
        if let Some(dest) = tensor_dest {
            if rendered_args.is_empty() {
                self.line(format!("  call void {function_ptr}(ptr {dest})"));
            } else {
                self.line(format!(
                    "  call void {function_ptr}(ptr {dest}, {rendered_args}) ; dynamic {method}"
                ));
            }
            self.release_tensor_operands(tensor_temporaries);
            self.release_object_temporaries(object_temporaries);
            return String::new();
        }

        if expr.ty == IrType::Void {
            self.line(format!(
                "  call void {function_ptr}({rendered_args}) ; dynamic {method}"
            ));
            self.release_tensor_operands(tensor_temporaries);
            self.release_object_temporaries(object_temporaries);
            return String::new();
        }

        let result = self.next_temp();
        self.line(format!(
            "  {result} = call {} {function_ptr}({rendered_args}) ; dynamic {method}",
            llvm_type(expr.ty)
        ));
        self.release_tensor_operands(tensor_temporaries);
        self.release_object_temporaries(object_temporaries);
        if expr.ty == IrType::Object {
            self.owned_objects.push(result.clone());
        }
        result
    }

    fn emit_field_assign(&mut self, object: &IrExpr, field: &str, value: &IrExpr) {
        let object_ptr = self.emit_expr(object);
        let Some(object_name) = object.object.as_ref() else {
            return;
        };
        let Some(object_ty) = self.objects.get(object_name) else {
            return;
        };
        let Some((index, field_info)) = object_ty
            .fields
            .iter()
            .enumerate()
            .find(|(_, candidate)| candidate.name == field)
            .map(|(index, field)| (index, field.info.clone()))
        else {
            return;
        };
        let field_ptr = self.object_field_ptr(&object_ptr, object_name, index);
        if field_info.ty == IrType::Tensor {
            let Some(tensor_info) = field_info.tensor.as_ref() else {
                return;
            };
            let dest = self.next_temp();
            self.line(format!("  {dest} = load ptr, ptr {field_ptr}"));
            let source = self.emit_expr(value);
            self.copy_tensor(&dest, &source, tensor_info);
            return;
        }
        if field_info.ty == IrType::Object {
            let old = self.next_temp();
            self.line(format!("  {old} = load ptr, ptr {field_ptr}"));
            self.line(format!("  call void @jkt_object_release(ptr {old})"));
            let rendered = self.emit_expr(value);
            self.line(format!("  call void @jkt_object_retain(ptr {rendered})"));
            self.line(format!("  store ptr {rendered}, ptr {field_ptr}"));
            if is_temporary_object_expr(value) {
                self.release_object_temporaries(vec![rendered]);
            }
            return;
        }
        let rendered = self.emit_expr(value);
        self.line(format!(
            "  store {} {rendered}, ptr {field_ptr}",
            llvm_type(field_info.ty)
        ));
    }

    fn emit_print_tensor(&mut self, value: &IrExpr) {
        let desc = self.emit_tensor_operand(value);
        self.line(format!("  call void @jkt_tensor_print(ptr {})", desc.ptr));
        self.release_tensor_operand(desc);
    }

    fn allocate_tensor_buffer(&mut self, name: &str, info: &TensorInfo) -> String {
        self.allocate_tensor_buffer_with_tracking(name, info, true)
    }

    fn allocate_tensor_buffer_with_tracking(
        &mut self,
        name: &str,
        info: &TensorInfo,
        track_ownership: bool,
    ) -> String {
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
        let byte_size = self.tensor_byte_size_value(info);
        self.line(format!(
            "  {data_ptr} = call ptr @jkt_tensor_alloc_in_arena(ptr {arena}, i64 {byte_size})"
        ));
        self.line(format!("  {desc_ptr} = alloca %jkatems.tensor.desc"));
        self.store_tensor_descriptor(&desc_ptr, &data_ptr, info);
        if track_ownership {
            self.owned_tensors.push(desc_ptr.clone());
        }
        desc_ptr
    }

    fn allocate_heap_tensor_field(&mut self, name: &str, info: &TensorInfo) -> String {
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
        let byte_size = self.tensor_byte_size_value(info);
        self.line(format!(
            "  {data_ptr} = call ptr @jkt_tensor_alloc(i64 {byte_size})"
        ));
        self.line(format!("  {desc_ptr} = call ptr @jkt_tensor_desc_alloc()"));
        self.store_heap_tensor_descriptor(&desc_ptr, &data_ptr, info);
        desc_ptr
    }

    fn emit_tensor_value_into(&mut self, dest: &str, value: &IrExpr) {
        match &value.kind {
            IrExprKind::TensorLiteral {
                info,
                constructor,
                values,
            } => {
                let element_ty = info.element.ir_type();
                if *constructor == TensorConstructor::SparseDebug {
                    self.store_tensor_desc_i32_field(dest, 7, 2);
                }
                self.line(format!(
                    "  call void @jkt_tensor_require_element_count(ptr {dest}, i64 {})",
                    values.len()
                ));
                for (index, value) in values.iter().enumerate() {
                    let rendered = self.emit_expr(value);
                    self.store_tensor_element(dest, info, index, &rendered, element_ty);
                }
                if matches!(
                    constructor,
                    TensorConstructor::SparseCoo | TensorConstructor::SparseCsr
                ) {
                    self.line(format!("  call void @jkt_sparse_finalize(ptr {dest})"));
                }
            }
            IrExprKind::TensorOp { op, args } => {
                let Some(info) = value.tensor.as_ref() else {
                    return;
                };
                self.emit_tensor_op(dest, info, *op, args);
            }
            IrExprKind::Call { name, args } => self.emit_tensor_call(name, args, dest),
            IrExprKind::DynamicCall { method, slot, args } => {
                self.emit_dynamic_call(value, method, *slot, args, Some(dest));
            }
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
        let (rendered_args, tensor_temporaries, object_temporaries) = self.render_call_args(args);
        if rendered_args.is_empty() {
            self.line(format!("  call void @{}(ptr {dest})", sanitize_ident(name)));
        } else {
            self.line(format!(
                "  call void @{}(ptr {dest}, {rendered_args})",
                sanitize_ident(name)
            ));
        }
        self.release_tensor_operands(tensor_temporaries);
        self.release_object_temporaries(object_temporaries);
    }

    fn render_call_args(&mut self, args: &[IrExpr]) -> (String, Vec<TensorOperand>, Vec<String>) {
        let mut rendered = Vec::new();
        let mut tensor_temporaries = Vec::new();
        let mut object_temporaries = Vec::new();
        for arg in args {
            if arg.ty == IrType::Tensor {
                let value = self.emit_tensor_operand(arg);
                rendered.push(format!("{} {}", llvm_type(arg.ty), value.ptr));
                if value.temporary {
                    tensor_temporaries.push(value);
                }
                continue;
            }
            if arg.ty == IrType::Object {
                let temporary = is_temporary_object_expr(arg);
                let value = self.emit_expr(arg);
                rendered.push(format!("{} {value}", llvm_type(arg.ty)));
                if temporary {
                    object_temporaries.push(value);
                }
                continue;
            }

            let value = self.emit_expr(arg);
            rendered.push(format!("{} {value}", llvm_type(arg.ty)));
        }
        (rendered.join(", "), tensor_temporaries, object_temporaries)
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
                let left_operand = self.emit_tensor_operand(left);
                let right_operand = self.emit_tensor_operand(right);
                self.line(format!(
                    "  call void @jkt_tensor_matmul(ptr {dest}, ptr {}, ptr {})",
                    left_operand.ptr, right_operand.ptr
                ));
                self.release_tensor_operands(vec![right_operand, left_operand]);
            }
            IrTensorOp::MatmulRelu => {
                let [left, right] = args else {
                    return;
                };
                let left_operand = self.emit_tensor_operand(left);
                let right_operand = self.emit_tensor_operand(right);
                self.line(format!(
                    "  call void @jkt_tensor_matmul_relu(ptr {dest}, ptr {}, ptr {})",
                    left_operand.ptr, right_operand.ptr
                ));
                self.release_tensor_operands(vec![right_operand, left_operand]);
            }
            IrTensorOp::MatmulReluSoftmax => {
                let [left, right] = args else {
                    return;
                };
                let left_operand = self.emit_tensor_operand(left);
                let right_operand = self.emit_tensor_operand(right);
                self.line(format!(
                    "  call void @jkt_tensor_matmul_relu_softmax(ptr {dest}, ptr {}, ptr {})",
                    left_operand.ptr, right_operand.ptr
                ));
                self.release_tensor_operands(vec![right_operand, left_operand]);
            }
            IrTensorOp::Relu => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_tensor_relu(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
            IrTensorOp::Softmax => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_tensor_softmax(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
            IrTensorOp::ToSparseCoo => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_tensor_to_sparse_coo(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
            IrTensorOp::ToSparseCsr => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_tensor_to_sparse_csr(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
            IrTensorOp::ToDense => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_sparse_to_dense(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
            IrTensorOp::Quantize | IrTensorOp::Dequantize => {
                let Some(input) = args.first() else {
                    return;
                };
                let input_operand = self.emit_tensor_operand(input);
                self.line(format!(
                    "  call void @jkt_tensor_cast(ptr {dest}, ptr {})",
                    input_operand.ptr
                ));
                self.release_tensor_operand(input_operand);
            }
        }
    }

    fn emit_tensor_operand(&mut self, expr: &IrExpr) -> TensorOperand {
        match &expr.kind {
            IrExprKind::Variable(name) => {
                let ptr = self
                    .locals
                    .get(name)
                    .map(|slot| slot.ptr.clone())
                    .unwrap_or_else(|| expr.ty.zero_literal().to_string());
                TensorOperand {
                    ptr,
                    temporary: false,
                }
            }
            _ => {
                let ptr = self.emit_expr(expr);
                TensorOperand {
                    ptr,
                    temporary: is_temporary_tensor_expr(expr),
                }
            }
        }
    }

    fn release_tensor_operands(&mut self, operands: Vec<TensorOperand>) {
        for operand in operands {
            self.release_tensor_operand(operand);
        }
    }

    fn release_tensor_operand(&mut self, operand: TensorOperand) {
        if operand.temporary && operand.ptr != "null" && !operand.ptr.is_empty() {
            self.line(format!(
                "  call void @jkt_tensor_release(ptr {})",
                operand.ptr
            ));
            self.owned_tensors.retain(|desc| desc != &operand.ptr);
        }
    }

    fn release_object_temporaries(&mut self, temporaries: Vec<String>) {
        for object in temporaries {
            if object == "null" || object.is_empty() {
                continue;
            }
            self.line(format!("  call void @jkt_object_release(ptr {object})"));
            if let Some(index) = self.owned_objects.iter().position(|owned| owned == &object) {
                self.owned_objects.remove(index);
            }
        }
    }

    fn emit_object_return_value(&mut self, expr: &IrExpr) -> String {
        let value = self.emit_expr(expr);
        if value == "null" || value.is_empty() {
            return value;
        }
        if let Some(index) = self
            .owned_objects
            .iter()
            .position(|object| object == &value)
        {
            self.owned_objects.remove(index);
        } else {
            self.line(format!("  call void @jkt_object_retain(ptr {value})"));
        }
        value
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
        let element_ptr = self.tensor_element_ptr(&data, info.element.ir_type(), index);
        self.line(format!(
            "  store {} {value}, ptr {element_ptr}",
            llvm_type(ty)
        ));
    }

    fn store_tensor_descriptor(&mut self, desc: &str, data: &str, info: &TensorInfo) {
        let shape_values = self.tensor_shape_values(info);
        let stride_values = self.tensor_stride_values(&shape_values);
        let element_count = self.product_i64_values(&shape_values);
        let shape = self.tensor_i64_stack_array("shape", &shape_values);
        let strides = self.tensor_i64_stack_array("strides", &stride_values);
        let pattern = match &info.storage {
            TensorStorage::Dense => "null".to_string(),
            TensorStorage::Sparse { pattern } => self.string_global(pattern),
        };

        self.store_tensor_desc_ptr_field(desc, 0, data);
        self.store_tensor_desc_ptr_field(desc, 1, &shape);
        self.store_tensor_desc_ptr_field(desc, 2, &strides);
        self.store_tensor_desc_ptr_field(desc, 3, &pattern);
        self.store_tensor_desc_i64_field(desc, 4, info.shape.len());
        self.store_tensor_desc_i64_value_field(desc, 5, &element_count);
        self.store_tensor_desc_i32_field(desc, 6, tensor_dtype_code(info.element));
        self.store_tensor_desc_i32_field(desc, 7, tensor_storage_code(&info.storage));
        self.store_tensor_desc_ptr_field(desc, 8, "null");
        self.store_tensor_desc_ptr_field(desc, 9, "null");
        self.store_tensor_desc_i64_value_field(desc, 10, &element_count);
    }

    fn store_heap_tensor_descriptor(&mut self, desc: &str, data: &str, info: &TensorInfo) {
        let shape_values = self.tensor_shape_values(info);
        let stride_values = self.tensor_stride_values(&shape_values);
        let element_count = self.product_i64_values(&shape_values);
        let shape = self.tensor_i64_heap_array("shape", &shape_values);
        let strides = self.tensor_i64_heap_array("strides", &stride_values);
        let pattern = match &info.storage {
            TensorStorage::Dense => "null".to_string(),
            TensorStorage::Sparse { pattern } => self.string_global(pattern),
        };

        self.store_tensor_desc_ptr_field(desc, 0, data);
        self.store_tensor_desc_ptr_field(desc, 1, &shape);
        self.store_tensor_desc_ptr_field(desc, 2, &strides);
        self.store_tensor_desc_ptr_field(desc, 3, &pattern);
        self.store_tensor_desc_i64_field(desc, 4, info.shape.len());
        self.store_tensor_desc_i64_value_field(desc, 5, &element_count);
        self.store_tensor_desc_i32_field(desc, 6, tensor_dtype_code(info.element));
        self.store_tensor_desc_i32_field(desc, 7, tensor_storage_code(&info.storage));
        self.store_tensor_desc_ptr_field(desc, 8, "null");
        self.store_tensor_desc_ptr_field(desc, 9, "null");
        self.store_tensor_desc_i64_value_field(desc, 10, &element_count);
    }

    fn store_tensor_desc_ptr_field(&mut self, desc: &str, index: u8, value: &str) {
        let field = self.tensor_desc_field_ptr(desc, index);
        self.line(format!("  store ptr {value}, ptr {field}"));
    }

    fn store_tensor_desc_i64_field(&mut self, desc: &str, index: u8, value: usize) {
        let field = self.tensor_desc_field_ptr(desc, index);
        self.line(format!("  store i64 {value}, ptr {field}"));
    }

    fn store_tensor_desc_i64_value_field(&mut self, desc: &str, index: u8, value: &str) {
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

    fn tensor_element_ptr(&mut self, data: &str, element_ty: IrType, index: usize) -> String {
        let element_ptr = self.next_temp();
        self.line(format!(
            "  {element_ptr} = getelementptr inbounds {}, ptr {data}, i64 {index}",
            llvm_type(element_ty)
        ));
        element_ptr
    }

    fn tensor_i64_stack_array(&mut self, kind: &str, values: &[String]) -> String {
        let array = format!(
            "%{}.tensor.{}.{}",
            sanitize_ident(kind),
            self.local_counter,
            values.len()
        );
        self.local_counter += 1;
        self.line(format!("  {array} = alloca [{} x i64]", values.len()));
        for (index, value) in values.iter().enumerate() {
            let element_ptr = self.next_temp();
            self.line(format!(
                "  {element_ptr} = getelementptr inbounds [{} x i64], ptr {array}, i64 0, i64 {index}",
                values.len()
            ));
            self.line(format!("  store i64 {value}, ptr {element_ptr}"));
        }
        array
    }

    fn tensor_i64_heap_array(&mut self, kind: &str, values: &[String]) -> String {
        let array = format!(
            "%{}.tensor.heap.{}.{}",
            sanitize_ident(kind),
            self.local_counter,
            values.len()
        );
        self.local_counter += 1;
        self.line(format!(
            "  {array} = call ptr @jkt_tensor_i64_array_alloc(i64 {})",
            values.len()
        ));
        for (index, value) in values.iter().enumerate() {
            let element_ptr = self.next_temp();
            self.line(format!(
                "  {element_ptr} = getelementptr inbounds i64, ptr {array}, i64 {index}"
            ));
            self.line(format!("  store i64 {value}, ptr {element_ptr}"));
        }
        array
    }

    fn tensor_shape_values(&mut self, info: &TensorInfo) -> Vec<String> {
        info.shape
            .iter()
            .map(|dimension| self.tensor_shape_dim_value(dimension))
            .collect()
    }

    fn tensor_shape_dim_value(&mut self, dimension: &TensorShapeDim) -> String {
        match dimension {
            TensorShapeDim::Static(value) => value.to_string(),
            TensorShapeDim::Dynamic(name) => {
                let Some(slot) = self.locals.get(name).cloned() else {
                    let checked = self.next_temp();
                    self.line(format!(
                        "  {checked} = call i64 @jkt_tensor_require_positive_dimension(i64 0)"
                    ));
                    return checked;
                };
                let loaded = self.next_temp();
                self.line(format!(
                    "  {loaded} = load {}, ptr {}",
                    llvm_type(slot.ty),
                    slot.ptr
                ));
                let dimension = self.cast_integer_to_i64(slot.ty, &loaded);
                let checked = self.next_temp();
                self.line(format!(
                    "  {checked} = call i64 @jkt_tensor_require_positive_dimension(i64 {dimension})"
                ));
                checked
            }
        }
    }

    fn tensor_stride_values(&mut self, shape_values: &[String]) -> Vec<String> {
        let mut strides = Vec::with_capacity(shape_values.len());
        let mut current = "1".to_string();
        for (index, dimension) in shape_values.iter().rev().enumerate() {
            strides.push(current.clone());
            if index + 1 < shape_values.len() {
                current = self.mul_i64_values(&current, dimension);
            }
        }
        strides.reverse();
        strides
    }

    fn tensor_byte_size_value(&mut self, info: &TensorInfo) -> String {
        let shape_values = self.tensor_shape_values(info);
        let element_count = self.product_i64_values(&shape_values);
        self.mul_i64_values(
            &element_count,
            &tensor_element_byte_size(info.element).to_string(),
        )
    }

    fn product_i64_values(&mut self, values: &[String]) -> String {
        values.iter().fold("1".to_string(), |acc, value| {
            self.mul_i64_values(&acc, value)
        })
    }

    fn mul_i64_values(&mut self, left: &str, right: &str) -> String {
        if left == "1" {
            return right.to_string();
        }
        if right == "1" {
            return left.to_string();
        }
        let temp = self.next_temp();
        self.line(format!("  {temp} = mul i64 {left}, {right}"));
        temp
    }

    fn cast_integer_to_i64(&mut self, ty: IrType, value: &str) -> String {
        match ty {
            IrType::Int64 | IrType::UInt64 => value.to_string(),
            IrType::Int8 | IrType::Int16 | IrType::Int32 => {
                let extended = self.next_temp();
                self.line(format!(
                    "  {extended} = sext {} {value} to i64",
                    llvm_type(ty)
                ));
                extended
            }
            IrType::Bool | IrType::UInt8 | IrType::UInt16 | IrType::UInt32 => {
                let extended = self.next_temp();
                self.line(format!(
                    "  {extended} = zext {} {value} to i64",
                    llvm_type(ty)
                ));
                extended
            }
            _ => "0".to_string(),
        }
    }

    fn emit_tensor_cleanup(&mut self) {
        let owned_tensors = self.owned_tensors.clone();
        for desc in owned_tensors.iter().rev() {
            self.line(format!("  call void @jkt_tensor_release(ptr {desc})"));
        }
    }

    fn emit_object_cleanup(&mut self) {
        let owned_objects = self.owned_objects.clone();
        for object in owned_objects.iter().rev() {
            self.line(format!("  call void @jkt_object_release(ptr {object})"));
        }
    }

    fn emit_function_cleanup(&mut self) {
        for buffer in self.try_buffers.clone().iter().rev() {
            self.line("  call void @jkt_try_pop()");
            self.line(format!("  call void @jkt_try_buffer_free(ptr {buffer})"));
        }
        self.emit_object_cleanup();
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

    fn object_field_ptr(&mut self, object_ptr: &str, object_name: &str, index: usize) -> String {
        let field = self.next_temp();
        let index = index + 1;
        self.line(format!(
            "  {field} = getelementptr inbounds %jkatems.obj.{}, ptr {object_ptr}, i64 0, i32 {index}",
            sanitize_ident(object_name)
        ));
        field
    }

    fn object_vtable_field_ptr(&mut self, object_ptr: &str, object_name: &str) -> String {
        let field = self.next_temp();
        self.line(format!(
            "  {field} = getelementptr inbounds %jkatems.obj.{}, ptr {object_ptr}, i64 0, i32 0",
            sanitize_ident(object_name)
        ));
        field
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

struct TensorOperand {
    ptr: String,
    temporary: bool,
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
        IrType::String | IrType::Tensor | IrType::Object => "ptr",
        IrType::Int4 | IrType::Int8 | IrType::UInt8 => "i8",
        IrType::Char => "i32",
        IrType::Int16 | IrType::UInt16 => "i16",
        IrType::Int32 | IrType::UInt32 => "i32",
        IrType::Int64 | IrType::UInt64 => "i64",
        IrType::Float4 | IrType::Float8 | IrType::Float16 | IrType::Float32 => "float",
        IrType::Float64 => "double",
    }
}

fn read_function_name(ty: IrType) -> &'static str {
    match ty {
        IrType::Int8 => "jkt_read_i8",
        IrType::Int4 => "jkt_read_i8",
        IrType::Char => "jkt_read_char",
        IrType::Int16 => "jkt_read_i16",
        IrType::Int32 => "jkt_read_i32",
        IrType::Int64 => "jkt_read_i64",
        IrType::UInt8 => "jkt_read_u8",
        IrType::UInt16 => "jkt_read_u16",
        IrType::UInt32 => "jkt_read_u32",
        IrType::UInt64 => "jkt_read_u64",
        IrType::Float4 | IrType::Float8 | IrType::Float16 | IrType::Float32 => "jkt_read_f32",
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

fn tensor_element_byte_size(element: TensorElement) -> usize {
    match element {
        TensorElement::Int4 | TensorElement::Int8 | TensorElement::UInt8 => 1,
        TensorElement::Int16 | TensorElement::UInt16 => 2,
        TensorElement::Int32
        | TensorElement::UInt32
        | TensorElement::Float4
        | TensorElement::Float8
        | TensorElement::Float16
        | TensorElement::Float32 => 4,
        TensorElement::Int64 | TensorElement::UInt64 | TensorElement::Float64 => 8,
    }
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
        TensorElement::Int4 => 11,
        TensorElement::Float4 => 12,
        TensorElement::Float8 => 13,
        TensorElement::Float16 => 14,
    }
}

fn integer_bits(ty: IrType) -> u8 {
    match ty {
        IrType::Bool => 1,
        IrType::Int4 | IrType::Int8 | IrType::UInt8 => 8,
        IrType::Int16 | IrType::UInt16 => 16,
        IrType::Char | IrType::Int32 | IrType::UInt32 => 32,
        IrType::Int64 | IrType::UInt64 => 64,
        _ => 0,
    }
}

fn tensor_storage_code(storage: &TensorStorage) -> i32 {
    match storage {
        TensorStorage::Dense => 0,
        TensorStorage::Sparse { .. } => 1,
    }
}

fn is_temporary_tensor_expr(expr: &IrExpr) -> bool {
    expr.ty == IrType::Tensor
        && matches!(
            expr.kind,
            IrExprKind::TensorLiteral { .. }
                | IrExprKind::TensorOp { .. }
                | IrExprKind::Call { .. }
        )
}

fn is_temporary_object_expr(expr: &IrExpr) -> bool {
    expr.ty == IrType::Object
        && matches!(
            expr.kind,
            IrExprKind::ObjectConstruct { .. } | IrExprKind::Call { .. }
        )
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
                .contains("call ptr @jkt_tensor_alloc_in_arena(ptr %__jkatems.arena, i64")
        );
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_tensor_require_element_count(ptr, i64)")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_print(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
        assert!(output.llvm_ir.contains("getelementptr inbounds i32"));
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
        assert!(output.llvm_ir.contains(
            "%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32, ptr, ptr, i64 }"
        ));
        assert!(output.llvm_ir.contains("alloca %jkatems.tensor.desc"));
        assert!(output.llvm_ir.contains("alloca [2 x i64]"));
        assert!(output.llvm_ir.contains("store i64 2, ptr"));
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
                sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_coo(1, 0, 0, 2)
                print(c)
                print(probabilities)
                print(sparse)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile");

        assert!(output.llvm_ir.contains(
            "%jkatems.tensor.desc = type { ptr, ptr, ptr, ptr, i64, i64, i32, i32, ptr, ptr, i64 }"
        ));
        assert!(
            output
                .llvm_ir
                .contains("declare void @jkt_sparse_finalize(ptr)")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_sparse_finalize(ptr")
        );
        assert!(output.llvm_ir.contains("call void @jkt_tensor_matmul(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_softmax(ptr"));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_print(ptr"));
        assert!(output.llvm_ir.contains("alloca [2 x i64]"));
        assert!(output.llvm_ir.contains("store i64 2, ptr"));
    }

    #[test]
    fn emits_sparse_debug_fallback_without_compaction() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                sparse: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = sparse_tensor(1, 0, 0, 2)
                print(sparse)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile SparseTensor debug fallback");

        assert!(output.llvm_ir.contains("store i32 2, ptr"));
        assert!(
            !output
                .llvm_ir
                .contains("call void @jkt_sparse_finalize(ptr")
        );
    }

    #[test]
    fn emits_sparse_conversion_runtime_calls() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                dense: Tensor<Int32, shape=[2, 2]> = tensor(1, 0, 0, 2)
                coo: SparseTensor<Int32, shape=[2, 2], pattern="coo"> = to_sparse_coo(dense)
                csr: SparseTensor<Int32, shape=[2, 2], pattern="csr"> = to_sparse_csr(dense)
                restored: Tensor<Int32, shape=[2, 2]> = to_dense(csr)
                print(coo)
                print(restored)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile sparse conversions");

        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_tensor_to_sparse_coo(ptr")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_tensor_to_sparse_csr(ptr")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_sparse_to_dense(ptr")
        );
    }

    #[test]
    fn emits_model_persistence_runtime_calls() {
        let output = compile_source_to_llvm_ir(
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
                print(out)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile model persistence");

        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_model_save_begin(ptr")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_model_save_tensor(ptr")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_model_load_tensor_cached(ptr")
        );
        assert!(output.llvm_ir.contains(" ; dynamic apply"));
    }

    #[test]
    fn releases_nested_tensor_temporaries_after_last_use() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                a: Tensor<Int32, shape=[1, 2]> = tensor(1, 2)
                b: Tensor<Int32, shape=[2, 2]> = tensor(3, 4, 5, 6)
                activated: Tensor<Int32, shape=[1, 2]> = relu(matmul(a, b))
                print(activated)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should release nested Tensor temporaries");

        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_tensor_matmul_relu(ptr")
        );
        assert!(
            !output
                .llvm_ir
                .contains("call void @jkt_tensor_relu(ptr %activated.tensor.desc")
        );
    }

    #[test]
    fn emits_tensor_shape_and_strides_as_local_arrays() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                values: Tensor<Int32, shape=[2, 3]> = tensor(1, 2, 3, 4, 5, 6)
                print(values)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should materialize Tensor shape locally");

        assert!(output.llvm_ir.contains("alloca [2 x i64]"));
        assert!(output.llvm_ir.contains("store i64 2, ptr"));
        assert!(output.llvm_ir.contains("store i64 3, ptr"));
        assert!(
            output
                .llvm_ir
                .contains("call ptr @jkt_tensor_alloc_in_arena")
        );
        assert!(!output.llvm_ir.contains(".tensor.shape."));
        assert!(!output.llvm_ir.contains(".tensor.strides."));
    }

    #[test]
    fn emits_dynamic_tensor_shape_from_local_dimension() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                batch: Int64 = 2
                values: Tensor<Int32, shape=[batch, 2]> = tensor(1, 2, 3, 4)
                print(values)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile local dynamic Tensor shape");

        assert!(output.llvm_ir.contains("load i64, ptr %batch.addr."));
        assert!(
            output
                .llvm_ir
                .contains("call i64 @jkt_tensor_require_positive_dimension(i64")
        );
        assert!(output.llvm_ir.contains("mul i64"));
        assert!(
            output
                .llvm_ir
                .contains("call ptr @jkt_tensor_alloc_in_arena")
        );
        assert!(
            output
                .llvm_ir
                .contains("call void @jkt_tensor_require_element_count(ptr")
        );
        assert!(output.llvm_ir.contains("store i64 2, ptr"));
        assert!(!output.llvm_ir.contains(".tensor.shape."));
    }

    #[test]
    fn emits_dynamic_shape_signature_call() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun echo(batch: Int64, x: Tensor<Int32, shape=[batch, 2]>) -> Tensor<Int32, shape=[batch, 2]> {
                return x
            }

            fun main() -> Int32 {
                n: Int64 = 2
                values: Tensor<Int32, shape=[n, 2]> = tensor(1, 2, 3, 4)
                copied: Tensor<Int32, shape=[n, 2]> = echo(n, values)
                print(copied)
                return 0
            }
            "#,
        )
        .expect("LLVM IR should compile dynamic shape signature call");

        assert!(
            output
                .llvm_ir
                .contains("define void @echo(ptr %__jkatems.ret, i64 %batch, ptr %x)")
        );
        assert!(output.llvm_ir.contains("call void @echo(ptr"));
        assert!(
            output
                .llvm_ir
                .contains("call i64 @jkt_tensor_require_positive_dimension(i64")
        );
    }

    #[test]
    fn emits_model_and_class_member_functions() {
        let output = compile_source_to_llvm_ir(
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
                .contains("define void @Tiny.forward(ptr %__jkatems.ret, ptr %self, ptr %x)")
        );
        assert!(
            output
                .llvm_ir
                .contains("define void @Linear.apply(ptr %__jkatems.ret, ptr %self, ptr %x)")
        );
        assert!(
            output
                .llvm_ir
                .contains("%jkatems.obj.Tiny = type { ptr, ptr }")
        );
        assert!(
            output
                .llvm_ir
                .contains("%jkatems.obj.Linear = type { ptr, ptr }")
        );
        assert!(output.llvm_ir.contains("@__jkatems_vtable_Tiny"));
        assert!(output.llvm_ir.contains("@__jkatems_vtable_Linear"));
        assert!(output.llvm_ir.contains("%field.tensor.data."));
        assert!(output.llvm_ir.contains("call void @jkt_tensor_release(ptr"));
    }

    #[test]
    fn emits_v1_scalar_cast_profile_and_try() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                c: Char = ';'
                nibble: Int4 = 7
                f4: Float4 = 1.5
                f8: Float8 = cast<Float8>(f4)
                f16: Float16 = cast<Float16>(f8)
                value: Int32 = cast<Int32>(nibble)
                profile { print(c) }
                try { print(f16) } catch error { print(error) }
                return value
            }
            "#,
        )
        .expect("V1 scalar features should lower to LLVM");

        assert!(output.llvm_ir.contains("call void @jkt_print_char(i32"));
        assert!(output.llvm_ir.contains("call i64 @jkt_profile_begin()"));
        assert!(output.llvm_ir.contains("call void @jkt_profile_end(i64"));
        assert!(output.llvm_ir.contains("call i32 @setjmp(ptr"));
        assert!(output.llvm_ir.contains("try.catch"));
        assert!(output.llvm_ir.contains("call ptr @jkt_try_error()"));
    }

    #[test]
    fn emits_v1_quantize_and_dequantize() {
        let output = compile_source_to_llvm_ir(
            r#"
            fun main() -> Int32 {
                source: Tensor<Float32, shape=[2]> = tensor(1.25, -2.75)
                packed: Tensor<Int4, shape=[2]> = quantize<Int4>(source)
                restored: Tensor<Float16, shape=[2]> = dequantize<Float16>(packed)
                print(restored)
                return 0
            }
            "#,
        )
        .expect("V1 tensor conversions should lower to LLVM");

        assert_eq!(
            output
                .llvm_ir
                .matches("call void @jkt_tensor_cast(ptr")
                .count(),
            2
        );
        assert!(output.llvm_ir.contains("store i32 11, ptr"));
        assert!(output.llvm_ir.contains("store i32 14, ptr"));
    }
}
