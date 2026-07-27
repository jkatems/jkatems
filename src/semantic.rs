use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::ast::*;
use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};

#[derive(Default)]
pub struct SemanticAnalyzer {
    diagnostics: DiagnosticBag,
    functions: HashMap<String, FunctionSignature>,
    models: HashSet<String>,
    classes: HashSet<String>,
    class_parents: HashMap<String, String>,
    class_fields: HashMap<String, Vec<(String, TypeInfo)>>,
    class_methods: HashMap<String, HashMap<String, MethodSignature>>,
    loop_depth: usize,
}

impl SemanticAnalyzer {
    pub fn analyze(&mut self, program: &Program) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
        self.collect_headers(program);
        self.collect_declarations(program);

        let mut env = Environment::default();
        for item in &program.items {
            match item {
                Item::Declaration(decl) => self.analyze_declaration(decl, &mut env),
                Item::Statement(stmt) => self.analyze_statement(stmt, &mut env, None),
                Item::Module(_) | Item::Import(_) => {}
            }
        }

        if self.diagnostics.has_errors() {
            Err(std::mem::take(&mut self.diagnostics).into_vec())
        } else {
            Ok(std::mem::take(&mut self.diagnostics).warnings())
        }
    }

    fn collect_headers(&mut self, program: &Program) {
        let mut seen_body_item = false;
        let mut module_seen = false;

        for item in &program.items {
            match item {
                Item::Module(module) => {
                    if module_seen {
                        self.diagnostics.error(
                            Some(module.span),
                            "plusieurs declarations module",
                            Some("un fichier .jk ne doit declarer qu'un seul module"),
                        );
                    }
                    if seen_body_item {
                        self.diagnostics.error(
                            Some(module.span),
                            "declaration module placee trop tard",
                            Some("module doit apparaitre avant les imports et declarations"),
                        );
                    }
                    module_seen = true;
                }
                Item::Import(import) => {
                    if seen_body_item {
                        self.diagnostics.error(
                            Some(import.span),
                            "import place trop tard",
                            Some("les imports doivent etre places en haut du fichier"),
                        );
                    }
                }
                _ => seen_body_item = true,
            }
        }
    }

    fn collect_declarations(&mut self, program: &Program) {
        for item in &program.items {
            if let Item::Declaration(decl) = item {
                match decl {
                    Declaration::Function(function) => {
                        let params = function
                            .params
                            .iter()
                            .map(|param| self.resolve_type(&param.ty))
                            .collect();
                        let return_type = self.resolve_type(&function.return_type);

                        if self
                            .functions
                            .insert(
                                function.name.clone(),
                                FunctionSignature {
                                    params,
                                    return_type,
                                    span: function.span,
                                },
                            )
                            .is_some()
                        {
                            self.diagnostics.error(
                                Some(function.span),
                                format!("fonction `{}` deja declaree", function.name),
                                Some("renomme la fonction ou fusionne les declarations"),
                            );
                        }
                    }
                    Declaration::Model(model) => {
                        if !self.models.insert(model.name.clone()) {
                            self.diagnostics.error(
                                Some(model.span),
                                format!("modele `{}` deja declare", model.name),
                                Some("les noms de modeles doivent etre uniques dans la V1"),
                            );
                        }
                    }
                    Declaration::Class(class) => {
                        if !self.classes.insert(class.name.clone()) {
                            self.diagnostics.error(
                                Some(class.span),
                                format!("classe `{}` deja declaree", class.name),
                                Some("les noms de classes doivent etre uniques dans la V1"),
                            );
                        }
                        if let Some(parent) = &class.parent {
                            self.class_parents
                                .insert(class.name.clone(), parent.clone());
                        }
                    }
                    Declaration::Const(_) | Declaration::Var(_) => {}
                }
            }
        }
    }

    fn analyze_declaration(&mut self, decl: &Declaration, env: &mut Environment) {
        match decl {
            Declaration::Const(decl) => self.analyze_const_decl(decl, env),
            Declaration::Var(decl) => self.analyze_var_decl(decl, env),
            Declaration::Function(function) => self.analyze_function(function, &[]),
            Declaration::Model(model) => self.analyze_model(model),
            Declaration::Class(class) => self.analyze_class(class),
        }
    }

    fn analyze_class(&mut self, class: &ClassDecl) {
        if let Some(parent) = &class.parent {
            if parent == &class.name {
                self.diagnostics.error(
                    Some(class.span),
                    format!("classe `{}` ne peut pas heriter d'elle-meme", class.name),
                    Some("choisis une autre classe parente ou utilise des parentheses vides"),
                );
            } else if !self.classes.contains(parent) {
                self.diagnostics.error(
                    Some(class.span),
                    format!("classe parente `{parent}` inconnue"),
                    Some("declare la classe parente avant ou dans le meme fichier"),
                );
            } else if self.class_inherits(parent, &class.name) {
                self.diagnostics.error(
                    Some(class.span),
                    format!("cycle d'heritage detecte pour `{}`", class.name),
                    Some("la chaine de parents ne doit jamais revenir vers la classe enfant"),
                );
            }
        }

        let mut field_entries = class
            .parent
            .as_ref()
            .and_then(|parent| self.class_fields.get(parent).cloned())
            .unwrap_or_default();
        let inherited_field_names = field_entries
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<HashSet<_>>();
        let mut member_names = HashSet::new();
        let mut field_env = Environment::default();

        for member in &class.members {
            match member {
                ClassMember::Const(constant) => {
                    if inherited_field_names.contains(&constant.name) {
                        self.diagnostics.error(
                            Some(constant.span),
                            format!("champ herite `{}` deja declare", constant.name),
                            Some("le masquage de champs herites est interdit en V1"),
                        );
                    }
                    if !member_names.insert(constant.name.clone()) {
                        self.diagnostics.error(
                            Some(constant.span),
                            format!("membre `{}` deja declare dans la classe", constant.name),
                            Some("une classe ne peut pas contenir deux membres avec le meme nom"),
                        );
                    }
                    self.analyze_const_decl(constant, &mut field_env);
                    field_entries.push((constant.name.clone(), self.resolve_type(&constant.ty)));
                }
                ClassMember::Var(field) => {
                    if inherited_field_names.contains(&field.name) {
                        self.diagnostics.error(
                            Some(field.span),
                            format!("champ herite `{}` deja declare", field.name),
                            Some("le masquage de champs herites est interdit en V1"),
                        );
                    }
                    if !member_names.insert(field.name.clone()) {
                        self.diagnostics.error(
                            Some(field.span),
                            format!("membre `{}` deja declare dans la classe", field.name),
                            Some("une classe ne peut pas contenir deux membres avec le meme nom"),
                        );
                    }
                    let ty = self.resolve_type(&field.ty);
                    if let Some(initializer) = &field.initializer {
                        let actual = self.infer_expr(initializer, &mut Environment::default());
                        self.check_assignment(&ty, &actual, initializer, field.span);
                    }
                    field_entries.push((field.name.clone(), ty));
                }
                ClassMember::Function(function) => {
                    if !member_names.insert(function.name.clone()) {
                        self.diagnostics.error(
                            Some(function.span),
                            format!("membre `{}` deja declare dans la classe", function.name),
                            Some("une classe ne peut pas contenir deux membres avec le meme nom"),
                        );
                    }
                    self.check_method_override(class, function);
                }
            }
        }

        self.class_fields
            .insert(class.name.clone(), field_entries.clone());

        let mut methods = class
            .parent
            .as_ref()
            .and_then(|parent| self.class_methods.get(parent).cloned())
            .unwrap_or_default();
        for member in &class.members {
            if let ClassMember::Function(function) = member {
                methods.insert(function.name.clone(), self.method_signature(function));
            }
        }
        self.class_methods.insert(class.name.clone(), methods);

        for member in &class.members {
            if let ClassMember::Function(function) = member {
                let param_names: HashSet<_> = function
                    .params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect();
                let mut method_entries =
                    vec![("self".to_string(), TypeInfo::Class(class.name.clone()))];
                if let Some(parent) = &class.parent {
                    method_entries.push(("super".to_string(), TypeInfo::Class(parent.clone())));
                }
                method_entries.extend(
                    field_entries
                        .iter()
                        .filter(|(name, _)| !param_names.contains(name.as_str()))
                        .cloned(),
                );
                self.analyze_function(function, &method_entries);
            }
        }
    }

    fn check_method_override(&mut self, class: &ClassDecl, function: &FunctionDecl) {
        let Some(parent) = class.parent.as_ref() else {
            return;
        };
        let Some(parent_methods) = self.class_methods.get(parent) else {
            return;
        };
        let Some(parent_signature) = parent_methods.get(&function.name).cloned() else {
            return;
        };
        let actual = self.method_signature(function);
        if actual.params != parent_signature.params
            || actual.return_type != parent_signature.return_type
        {
            self.diagnostics.error(
                Some(function.span),
                format!("override incompatible pour `{}`", function.name),
                Some("une methode override doit garder exactement les memes parametres et le meme type de retour en V1"),
            );
        }
    }

    fn method_signature(&mut self, function: &FunctionDecl) -> MethodSignature {
        MethodSignature {
            params: function
                .params
                .iter()
                .map(|param| self.resolve_type(&param.ty))
                .collect(),
            return_type: self.resolve_type(&function.return_type),
            span: function.span,
        }
    }

    fn analyze_model(&mut self, model: &ModelDecl) {
        self.analyze_annotations(&model.annotations);

        let mut field_entries = Vec::new();
        let mut field_names = HashSet::new();

        for member in &model.members {
            if let ModelMember::Var(field) = member {
                let ty = self.resolve_type(&field.ty);
                if !field_names.insert(field.name.clone()) {
                    self.diagnostics.error(
                        Some(field.span),
                        format!("champ `{}` deja declare dans le modele", field.name),
                        Some("un modele ne peut pas contenir deux champs avec le meme nom"),
                    );
                }
                if let Some(initializer) = &field.initializer {
                    let actual = self.infer_expr(initializer, &mut Environment::default());
                    self.check_assignment(&ty, &actual, initializer, field.span);
                }
                field_entries.push((field.name.clone(), ty));
            }
        }

        for member in &model.members {
            if let ModelMember::Function(function) = member {
                let param_names: HashSet<_> = function
                    .params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect();
                let mut method_entries =
                    vec![("self".to_string(), TypeInfo::Model(model.name.clone()))];
                method_entries.extend(
                    field_entries
                        .iter()
                        .filter(|(name, _)| !param_names.contains(name.as_str()))
                        .cloned(),
                );
                self.analyze_function(function, &method_entries);
            }
        }
    }

    fn analyze_function(&mut self, function: &FunctionDecl, captured: &[(String, TypeInfo)]) {
        self.analyze_annotations(&function.annotations);

        let expected_return = self.resolve_type(&function.return_type);
        let mut env = Environment::default();
        let saved_loop_depth = self.loop_depth;
        self.loop_depth = 0;

        for (name, ty) in captured {
            env.declare(
                name.clone(),
                ScopeEntry {
                    ty: ty.clone(),
                    is_const: false,
                    span: function.span,
                },
                &mut self.diagnostics,
            );
        }

        for param in &function.params {
            let ty = self.resolve_type(&param.ty);
            env.declare(
                param.name.clone(),
                ScopeEntry {
                    ty,
                    is_const: false,
                    span: param.span,
                },
                &mut self.diagnostics,
            );
        }
        for param in &function.params {
            let ty = self.resolve_type(&param.ty);
            self.check_tensor_shape_dimensions(&ty, &env, param.span);
        }

        self.analyze_block(&function.body, &mut env, Some(&expected_return));
        self.loop_depth = saved_loop_depth;
    }

    fn analyze_block(
        &mut self,
        block: &Block,
        env: &mut Environment,
        expected_return: Option<&TypeInfo>,
    ) {
        env.push_scope();
        for stmt in &block.statements {
            self.analyze_statement(stmt, env, expected_return);
        }
        env.pop_scope();
    }

    fn analyze_statement(
        &mut self,
        stmt: &Statement,
        env: &mut Environment,
        expected_return: Option<&TypeInfo>,
    ) {
        match stmt {
            Statement::Const(decl) => self.analyze_const_decl(decl, env),
            Statement::Var(decl) => self.analyze_var_decl(decl, env),
            Statement::Assignment(assignment) => self.analyze_assignment(assignment, env),
            Statement::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                self.expect_bool(condition, env);
                self.analyze_block(then_branch, env, expected_return);
                if let Some(else_branch) = else_branch {
                    self.analyze_block(else_branch, env, expected_return);
                }
            }
            Statement::For {
                initializer,
                condition,
                update,
                body,
                ..
            } => {
                env.push_scope();
                self.analyze_var_decl(initializer, env);
                self.expect_bool(condition, env);
                self.analyze_assignment(update, env);
                self.loop_depth += 1;
                self.analyze_block(body, env, expected_return);
                self.loop_depth -= 1;
                env.pop_scope();
            }
            Statement::While {
                condition, body, ..
            } => {
                self.expect_bool(condition, env);
                self.loop_depth += 1;
                self.analyze_block(body, env, expected_return);
                self.loop_depth -= 1;
            }
            Statement::Break { span } => {
                if self.loop_depth == 0 {
                    self.diagnostics.error(
                        Some(*span),
                        "break en dehors d'une boucle",
                        Some("break est autorise uniquement dans for ou while"),
                    );
                }
            }
            Statement::Continue { span } => {
                if self.loop_depth == 0 {
                    self.diagnostics.error(
                        Some(*span),
                        "continue en dehors d'une boucle",
                        Some("continue est autorise uniquement dans for ou while"),
                    );
                }
            }
            Statement::Return { value, span } => {
                let Some(expected_return) = expected_return else {
                    self.diagnostics.error(
                        Some(*span),
                        "return en dehors d'une fonction",
                        Some("return est autorise uniquement dans un corps fun"),
                    );
                    return;
                };

                match (value, expected_return) {
                    (None, TypeInfo::Void) => {}
                    (None, _) => self.diagnostics.error(
                        Some(*span),
                        format!(
                            "return sans valeur dans une fonction retournant {expected_return}"
                        ),
                        Some("retourne une expression du type attendu"),
                    ),
                    (Some(expr), TypeInfo::Void) => {
                        self.infer_expr(expr, env);
                        self.diagnostics.error(
                            Some(expr.span()),
                            "return avec valeur dans une fonction Void",
                            Some("supprime la valeur retournee ou change le type de retour"),
                        );
                    }
                    (Some(expr), expected) => {
                        let actual = self.infer_expr(expr, env);
                        self.check_assignment(expected, &actual, expr, expr.span());
                    }
                }
            }
            Statement::Try {
                body,
                error_name,
                catch_body,
                span,
            } => {
                self.analyze_block(body, env, expected_return);
                env.push_scope();
                env.declare(
                    error_name.clone(),
                    ScopeEntry {
                        ty: TypeInfo::Named("Error".to_string()),
                        is_const: true,
                        span: *span,
                    },
                    &mut self.diagnostics,
                );
                self.analyze_block(catch_body, env, expected_return);
                env.pop_scope();
            }
            Statement::Profile { body, .. } => self.analyze_block(body, env, expected_return),
            Statement::Expr(expr) => {
                self.infer_expr(expr, env);
            }
        }
    }

    fn analyze_const_decl(&mut self, decl: &ConstDecl, env: &mut Environment) {
        let expected = self.resolve_type(&decl.ty);
        self.check_tensor_shape_dimensions(&expected, env, decl.span);
        let actual = self.infer_expr(&decl.value, env);
        self.check_assignment(&expected, &actual, &decl.value, decl.span);
        self.check_tensor_initializer_shape(&expected, &decl.value, decl.span);

        env.declare(
            decl.name.clone(),
            ScopeEntry {
                ty: expected,
                is_const: true,
                span: decl.span,
            },
            &mut self.diagnostics,
        );
    }

    fn analyze_var_decl(&mut self, decl: &VarDecl, env: &mut Environment) {
        let expected = self.resolve_type(&decl.ty);
        self.check_tensor_shape_dimensions(&expected, env, decl.span);

        if let Some(initializer) = &decl.initializer {
            let actual = self.infer_expr(initializer, env);
            self.check_assignment(&expected, &actual, initializer, decl.span);
            self.check_tensor_initializer_shape(&expected, initializer, decl.span);
        }

        env.declare(
            decl.name.clone(),
            ScopeEntry {
                ty: expected,
                is_const: false,
                span: decl.span,
            },
            &mut self.diagnostics,
        );
    }

    fn analyze_assignment(&mut self, assignment: &Assignment, env: &mut Environment) {
        if let Some((object_name, field)) = assignment.target.split_once('.') {
            let object_ty = env
                .lookup(object_name)
                .map(|entry| entry.ty.clone())
                .unwrap_or(TypeInfo::Unknown);
            let expected = match object_ty {
                TypeInfo::Class(ref name) => self.class_fields.get(name).and_then(|fields| {
                    fields
                        .iter()
                        .find(|(candidate, _)| candidate == field)
                        .map(|(_, ty)| ty.clone())
                }),
                _ => None,
            };
            let actual = self.infer_expr(&assignment.value, env);
            if let Some(expected) = expected {
                self.check_assignment(&expected, &actual, &assignment.value, assignment.span);
            } else if object_ty != TypeInfo::Unknown {
                self.diagnostics.error(
                    Some(assignment.span),
                    format!("champ `{field}` introuvable pour `{object_name}`"),
                    Some("verifie le nom du champ"),
                );
            }
            return;
        }

        let Some(entry) = env.lookup(&assignment.target).cloned() else {
            self.diagnostics.error(
                Some(assignment.span),
                format!("variable `{}` non declaree", assignment.target),
                Some("declare la variable avec `nom: Type = valeur` avant de l'utiliser"),
            );
            self.infer_expr(&assignment.value, env);
            return;
        };

        if entry.is_const {
            self.diagnostics.error(
                Some(assignment.span),
                format!(
                    "assignation interdite a la constante `{}`",
                    assignment.target
                ),
                Some("utilise une variable non const si la valeur doit changer"),
            );
        }

        let actual = self.infer_expr(&assignment.value, env);
        self.check_assignment(&entry.ty, &actual, &assignment.value, assignment.span);
    }

    fn expect_bool(&mut self, expr: &Expr, env: &mut Environment) {
        let actual = self.infer_expr(expr, env);
        if actual != TypeInfo::Unknown && actual != TypeInfo::Bool {
            self.diagnostics.error(
                Some(expr.span()),
                format!("condition de type {actual}, Bool attendu"),
                Some("les conditions if/while/for doivent produire un Bool"),
            );
        }
    }

    fn check_tensor_shape_dimensions(&mut self, ty: &TypeInfo, env: &Environment, span: Span) {
        let shape = match ty {
            TypeInfo::Tensor { shape, .. } | TypeInfo::SparseTensor { shape, .. } => shape,
            _ => return,
        };

        for dimension in shape {
            let ShapeDimension::Named(name) = dimension else {
                continue;
            };
            let Some(entry) = env.lookup(name) else {
                self.diagnostics.error(
                    Some(span),
                    format!("dimension de shape `{name}` non declaree"),
                    Some("declare une variable entiere avant de l'utiliser dans shape=[...]"),
                );
                continue;
            };
            if !matches!(
                entry.ty,
                TypeInfo::Numeric(
                    NumericKind::Int8
                        | NumericKind::Int16
                        | NumericKind::Int32
                        | NumericKind::Int64
                        | NumericKind::UInt8
                        | NumericKind::UInt16
                        | NumericKind::UInt32
                        | NumericKind::UInt64
                )
            ) {
                self.diagnostics.error(
                    Some(span),
                    format!("dimension de shape `{name}` non entiere"),
                    Some("utilise un type entier pour les dimensions dynamiques"),
                );
            }
        }
    }

    fn infer_expr(&mut self, expr: &Expr, env: &mut Environment) -> TypeInfo {
        match expr {
            Expr::Literal(literal) => match literal {
                Literal::Integer { .. } => TypeInfo::Numeric(NumericKind::Int64),
                Literal::Float { .. } => TypeInfo::Numeric(NumericKind::Float64),
                Literal::String { .. } => TypeInfo::String,
                Literal::Char { .. } => TypeInfo::Char,
                Literal::Bool { .. } => TypeInfo::Bool,
            },
            Expr::Identifier { name, span } => match env.lookup(name) {
                Some(entry) => entry.ty.clone(),
                None if self.functions.contains_key(name) => TypeInfo::Function(name.clone()),
                None if self.models.contains(name) => TypeInfo::Model(name.clone()),
                None if self.classes.contains(name) => TypeInfo::Class(name.clone()),
                None => {
                    self.diagnostics.error(
                        Some(*span),
                        format!("identifiant `{name}` non declare"),
                        Some("declare la variable, importe le symbole ou corrige le nom"),
                    );
                    TypeInfo::Unknown
                }
            },
            Expr::Member {
                object,
                field,
                span,
            } => {
                let object_ty = self.infer_expr(object, env);
                match &object_ty {
                    TypeInfo::Class(name) => self
                        .class_fields
                        .get(name)
                        .and_then(|fields| {
                            fields
                                .iter()
                                .find(|(candidate, _)| candidate == field)
                                .map(|(_, ty)| ty.clone())
                        })
                        .unwrap_or_else(|| {
                            self.diagnostics.error(
                                Some(*span),
                                format!("champ `{field}` absent de `{name}`"),
                                Some("verifie la declaration de la classe ou de son parent"),
                            );
                            TypeInfo::Unknown
                        }),
                    TypeInfo::Model(_) => TypeInfo::Unknown,
                    TypeInfo::Unknown => TypeInfo::Unknown,
                    actual => {
                        self.diagnostics.error(
                            Some(*span),
                            format!("acces membre sur {actual}, instance attendue"),
                            None,
                        );
                        TypeInfo::Unknown
                    }
                }
            }
            Expr::Call {
                callee,
                type_args,
                args,
                span,
            } => self.infer_call(callee, type_args, args, *span, env),
            Expr::Binary {
                left,
                operator,
                right,
                span,
            } => self.infer_binary(left, *operator, right, *span, env),
            Expr::Unary {
                operator,
                expr,
                span,
            } => self.infer_unary(*operator, expr, *span, env),
        }
    }

    fn infer_call(
        &mut self,
        callee: &Expr,
        type_args: &[TypeRef],
        args: &[Expr],
        span: Span,
        env: &mut Environment,
    ) -> TypeInfo {
        for type_arg in type_args {
            self.resolve_type(type_arg);
        }

        if let Expr::Member { object, .. } = callee {
            let object_ty = self.infer_expr(object, env);
            for arg in args {
                self.infer_expr(arg, env);
            }
            return match object_ty {
                TypeInfo::Class(_) | TypeInfo::Model(_) | TypeInfo::Unknown => TypeInfo::Unknown,
                actual => {
                    self.diagnostics.error(
                        Some(span),
                        format!("appel de methode sur {actual}, instance attendue"),
                        None,
                    );
                    TypeInfo::Unknown
                }
            };
        }

        if let Expr::Identifier { name, .. } = callee {
            let callee_type = env
                .lookup(name)
                .map(|entry| entry.ty.clone())
                .or_else(|| {
                    self.functions
                        .contains_key(name)
                        .then(|| TypeInfo::Function(name.clone()))
                })
                .unwrap_or(TypeInfo::Unknown);
            return self.infer_named_call(name, type_args, args, span, env, callee_type);
        }

        let callee_type = self.infer_expr(callee, env);
        match callee_type {
            TypeInfo::Layer(_) => {
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Unknown
            }
            TypeInfo::Unknown => {
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Unknown
            }
            _ => {
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Unknown
            }
        }
    }

    fn infer_named_call(
        &mut self,
        name: &str,
        type_args: &[TypeRef],
        args: &[Expr],
        span: Span,
        env: &mut Environment,
        callee_type: TypeInfo,
    ) -> TypeInfo {
        match name {
            name if self.models.contains(name) || self.classes.contains(name) => {
                if !type_args.is_empty() {
                    self.diagnostics.error(
                        Some(span),
                        format!("constructeur `{name}` ne prend pas d'argument generique en V1"),
                        None,
                    );
                }
                for arg in args {
                    self.infer_expr(arg, env);
                }
                if self.models.contains(name) {
                    TypeInfo::Model(name.to_string())
                } else {
                    TypeInfo::Class(name.to_string())
                }
            }
            "print" => {
                self.expect_arity(name, args, 1, span);
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Void
            }
            "read" | "input" => {
                self.expect_arity(name, args, 1, span);
                if !type_args.is_empty() {
                    self.diagnostics.error(
                        Some(span),
                        format!("{name}(...) ne prend pas d'argument generique"),
                        Some(
                            "le type lu vient du type de la variable: age: Int32 = read(\"Age: \")",
                        ),
                    );
                }
                for arg in args {
                    let actual = self.infer_expr(arg, env);
                    if actual != TypeInfo::String && actual != TypeInfo::Unknown {
                        self.diagnostics.error(
                            Some(arg.span()),
                            format!("{name}(...) attend un prompt String, recu {actual}"),
                            Some("exemple: name: String = read(\"Nom: \")"),
                        );
                    }
                }
                TypeInfo::Unknown
            }
            "len" => {
                self.expect_arity(name, args, 1, span);
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Numeric(NumericKind::Int32)
            }
            "tensor" | "sparse_tensor" | "sparse_coo" | "sparse_csr" => {
                if !type_args.is_empty() {
                    self.diagnostics.error(
                        Some(span),
                        format!("{name}(...) ne prend pas d'argument generique en V1"),
                        Some(
                            "la forme vient du type: x: Tensor<Int32, shape=[2, 2]> = tensor(...)",
                        ),
                    );
                }
                for arg in args {
                    match self.infer_expr(arg, env) {
                        TypeInfo::Numeric(_) | TypeInfo::Unknown => {}
                        actual => self.diagnostics.error(
                            Some(arg.span()),
                            format!("{name}(...) attend des valeurs numeriques, recu {actual}"),
                            Some(
                                "utilise des entiers ou flottants compatibles avec le type Tensor",
                            ),
                        ),
                    }
                }
                TypeInfo::Unknown
            }
            "cast" => {
                self.expect_arity(name, args, 1, span);
                if type_args.len() != 1 {
                    self.diagnostics.error(
                        Some(span),
                        "cast exige un type cible",
                        Some("exemple: cast<Int8>(value)"),
                    );
                    return TypeInfo::Unknown;
                }
                for arg in args {
                    self.infer_expr(arg, env);
                }
                self.resolve_type(&type_args[0])
            }
            "quantize" => {
                self.expect_arity(name, args, 1, span);
                if type_args.len() != 1 {
                    self.diagnostics.error(
                        Some(span),
                        "quantize exige un type cible",
                        Some("exemple: quantize<Int8>(tensor)"),
                    );
                    return TypeInfo::Unknown;
                }
                let target = self.resolve_type(&type_args[0]);
                let target_numeric = match target {
                    TypeInfo::Numeric(kind) => kind,
                    _ => {
                        self.diagnostics.error(
                            Some(type_args[0].span()),
                            "type de quantification invalide",
                            Some("quantize<T> attend un type numerique comme Int8"),
                        );
                        return TypeInfo::Unknown;
                    }
                };
                let Some(source) = args.first() else {
                    return TypeInfo::Unknown;
                };
                match self.infer_expr(source, env) {
                    TypeInfo::Tensor { shape, .. } => TypeInfo::Tensor {
                        element: target_numeric,
                        shape,
                    },
                    TypeInfo::SparseTensor { shape, pattern, .. } => TypeInfo::SparseTensor {
                        element: target_numeric,
                        shape,
                        pattern,
                    },
                    actual if actual != TypeInfo::Unknown => {
                        self.diagnostics.error(
                            Some(source.span()),
                            format!("quantize attend un Tensor, recu {actual}"),
                            Some("utilise quantize<Int8>(tensor) sur un tenseur"),
                        );
                        TypeInfo::Unknown
                    }
                    _ => TypeInfo::Unknown,
                }
            }
            "dequantize" => {
                self.expect_arity(name, args, 1, span);
                if type_args.len() != 1 {
                    self.diagnostics.error(
                        Some(span),
                        "dequantize exige un type cible",
                        Some("exemple: dequantize<Float32>(tensor)"),
                    );
                    return TypeInfo::Unknown;
                }
                let target = self.resolve_type(&type_args[0]);
                let target_numeric = match target {
                    TypeInfo::Numeric(kind) => kind,
                    _ => {
                        self.diagnostics.error(
                            Some(type_args[0].span()),
                            "type de dequantification invalide",
                            Some("dequantize<T> attend un type numerique comme Float32"),
                        );
                        return TypeInfo::Unknown;
                    }
                };
                let Some(source) = args.first() else {
                    return TypeInfo::Unknown;
                };
                match self.infer_expr(source, env) {
                    TypeInfo::Tensor { shape, .. } => TypeInfo::Tensor {
                        element: target_numeric,
                        shape,
                    },
                    actual if actual != TypeInfo::Unknown => {
                        self.diagnostics.error(
                            Some(source.span()),
                            format!("dequantize attend un Tensor, recu {actual}"),
                            Some("utilise dequantize<Float32>(tensor) sur un tenseur"),
                        );
                        TypeInfo::Unknown
                    }
                    _ => TypeInfo::Unknown,
                }
            }
            "matmul" => self.infer_matmul(args, span, env),
            "relu" | "softmax" => {
                self.expect_arity(name, args, 1, span);
                let Some(input) = args.first() else {
                    return TypeInfo::Unknown;
                };
                match self.infer_expr(input, env) {
                    tensor @ TypeInfo::Tensor { .. } | tensor @ TypeInfo::SparseTensor { .. } => {
                        tensor
                    }
                    actual if actual != TypeInfo::Unknown => {
                        self.diagnostics.error(
                            Some(input.span()),
                            format!("{name} attend un Tensor, recu {actual}"),
                            Some("les operations IA V1 travaillent sur Tensor ou SparseTensor"),
                        );
                        TypeInfo::Unknown
                    }
                    _ => TypeInfo::Unknown,
                }
            }
            "to_sparse_coo" | "to_sparse_csr" => {
                self.expect_arity(name, args, 1, span);
                let Some(input) = args.first() else {
                    return TypeInfo::Unknown;
                };
                match self.infer_expr(input, env) {
                    TypeInfo::Tensor { element, shape }
                    | TypeInfo::SparseTensor { element, shape, .. } => TypeInfo::SparseTensor {
                        element,
                        shape,
                        pattern: if name == "to_sparse_coo" {
                            "coo".to_string()
                        } else {
                            "csr".to_string()
                        },
                    },
                    actual if actual != TypeInfo::Unknown => {
                        self.diagnostics.error(
                            Some(input.span()),
                            format!("{name} attend un Tensor, recu {actual}"),
                            Some("utilise to_sparse_coo(tensor) ou to_sparse_csr(tensor)"),
                        );
                        TypeInfo::Unknown
                    }
                    _ => TypeInfo::Unknown,
                }
            }
            "to_dense" => {
                self.expect_arity(name, args, 1, span);
                let Some(input) = args.first() else {
                    return TypeInfo::Unknown;
                };
                match self.infer_expr(input, env) {
                    TypeInfo::Tensor { element, shape }
                    | TypeInfo::SparseTensor { element, shape, .. } => {
                        TypeInfo::Tensor { element, shape }
                    }
                    actual if actual != TypeInfo::Unknown => {
                        self.diagnostics.error(
                            Some(input.span()),
                            format!("{name} attend un Tensor, recu {actual}"),
                            Some("utilise to_dense(sparse) pour reconstruire un Tensor dense"),
                        );
                        TypeInfo::Unknown
                    }
                    _ => TypeInfo::Unknown,
                }
            }
            "load_model" => {
                self.expect_arity(name, args, 1, span);
                if let Some(path) = args.first() {
                    let actual = self.infer_expr(path, env);
                    if actual != TypeInfo::String && actual != TypeInfo::Unknown {
                        self.diagnostics.error(
                            Some(path.span()),
                            format!("load_model attend un chemin String, recu {actual}"),
                            Some("exemple: layer: Linear = load_model(\"linear.jkm\")"),
                        );
                    }
                }
                TypeInfo::Unknown
            }
            "load_tensor" | "profile_time" | "profile_memory" => {
                for arg in args {
                    self.infer_expr(arg, env);
                }
                TypeInfo::Unknown
            }
            "save_model" => {
                self.expect_arity(name, args, 2, span);
                if let Some(model) = args.first() {
                    match self.infer_expr(model, env) {
                        TypeInfo::Model(_) | TypeInfo::Class(_) | TypeInfo::Unknown => {}
                        actual => self.diagnostics.error(
                            Some(model.span()),
                            format!("save_model attend une instance model/class, recu {actual}"),
                            Some("exemple: save_model(layer, \"linear.jkm\")"),
                        ),
                    }
                }
                if let Some(path) = args.get(1) {
                    let actual = self.infer_expr(path, env);
                    if actual != TypeInfo::String && actual != TypeInfo::Unknown {
                        self.diagnostics.error(
                            Some(path.span()),
                            format!("save_model attend un chemin String, recu {actual}"),
                            Some("exemple: save_model(layer, \"linear.jkm\")"),
                        );
                    }
                }
                TypeInfo::Void
            }
            _ => {
                if let Some(signature) = self.functions.get(name).cloned() {
                    if args.len() != signature.params.len() {
                        self.diagnostics.error(
                            Some(span),
                            format!(
                                "fonction `{name}` appelee avec {} argument(s), {} attendu(s)",
                                args.len(),
                                signature.params.len()
                            ),
                            Some("verifie la signature de la fonction"),
                        );
                    }

                    for (arg, expected) in args.iter().zip(signature.params.iter()) {
                        let actual = self.infer_expr(arg, env);
                        self.check_assignment(expected, &actual, arg, arg.span());
                    }

                    signature.return_type
                } else if matches!(callee_type, TypeInfo::Layer(_)) {
                    for arg in args {
                        self.infer_expr(arg, env);
                    }
                    TypeInfo::Unknown
                } else {
                    for arg in args {
                        self.infer_expr(arg, env);
                    }
                    self.diagnostics.error(
                        Some(span),
                        format!("fonction `{name}` inconnue"),
                        Some("declare la fonction ou importe-la avant utilisation"),
                    );
                    TypeInfo::Unknown
                }
            }
        }
    }

    fn infer_matmul(&mut self, args: &[Expr], span: Span, env: &mut Environment) -> TypeInfo {
        self.expect_arity("matmul", args, 2, span);
        if args.len() != 2 {
            for arg in args {
                self.infer_expr(arg, env);
            }
            return TypeInfo::Unknown;
        }

        let left = self.infer_expr(&args[0], env);
        let right = self.infer_expr(&args[1], env);

        let (left_element, left_shape) = match tensor_parts(&left) {
            Some(parts) => parts,
            None if left != TypeInfo::Unknown => {
                self.diagnostics.error(
                    Some(args[0].span()),
                    format!("matmul attend un Tensor en premier argument, recu {left}"),
                    None,
                );
                return TypeInfo::Unknown;
            }
            None => return TypeInfo::Unknown,
        };

        let (right_element, right_shape) = match tensor_parts(&right) {
            Some(parts) => parts,
            None if right != TypeInfo::Unknown => {
                self.diagnostics.error(
                    Some(args[1].span()),
                    format!("matmul attend un Tensor en second argument, recu {right}"),
                    None,
                );
                return TypeInfo::Unknown;
            }
            None => return TypeInfo::Unknown,
        };

        if left_shape.len() != 2 || right_shape.len() != 2 {
            self.diagnostics.error(
                Some(span),
                "matmul V1 exige deux tenseurs 2D",
                Some("exemple valide: [m, k] x [k, n] -> [m, n]"),
            );
            return TypeInfo::Unknown;
        }

        if let (Some(left_inner), Some(right_inner)) = (
            shape_dimension_literal(&left_shape[1]),
            shape_dimension_literal(&right_shape[0]),
        ) && left_inner != right_inner
        {
            self.diagnostics.error(
                Some(span),
                format!(
                    "dimensions incompatibles pour matmul: [{}, {}] x [{}, {}]",
                    left_shape[0], left_shape[1], right_shape[0], right_shape[1]
                ),
                Some("la deuxieme dimension du premier tenseur doit egaler la premiere du second"),
            );
        }

        if left_element != right_element {
            self.diagnostics.error(
                Some(span),
                format!(
                    "types numeriques incompatibles pour matmul: {left_element} et {right_element}"
                ),
                Some("convertis explicitement les tenseurs avant matmul"),
            );
            return TypeInfo::Unknown;
        }

        TypeInfo::Tensor {
            element: left_element,
            shape: vec![left_shape[0].clone(), right_shape[1].clone()],
        }
    }

    fn infer_binary(
        &mut self,
        left: &Expr,
        operator: BinaryOp,
        right: &Expr,
        span: Span,
        env: &mut Environment,
    ) -> TypeInfo {
        let left_ty = self.infer_expr(left, env);
        let right_ty = self.infer_expr(right, env);

        match operator {
            BinaryOp::And | BinaryOp::Or => {
                if left_ty != TypeInfo::Unknown && left_ty != TypeInfo::Bool {
                    self.diagnostics.error(
                        Some(left.span()),
                        format!("operande logique de type {left_ty}, Bool attendu"),
                        None,
                    );
                }
                if right_ty != TypeInfo::Unknown && right_ty != TypeInfo::Bool {
                    self.diagnostics.error(
                        Some(right.span()),
                        format!("operande logique de type {right_ty}, Bool attendu"),
                        None,
                    );
                }
                TypeInfo::Bool
            }
            BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Less
            | BinaryOp::Greater
            | BinaryOp::LessEqual
            | BinaryOp::GreaterEqual => {
                if !self.types_compatible_for_comparison(&left_ty, &right_ty, left, right) {
                    self.diagnostics.error(
                        Some(span),
                        format!("comparaison entre types incompatibles: {left_ty} et {right_ty}"),
                        Some("convertis explicitement une des valeurs avant comparaison"),
                    );
                }
                TypeInfo::Bool
            }
            BinaryOp::Add
            | BinaryOp::Subtract
            | BinaryOp::Multiply
            | BinaryOp::Divide
            | BinaryOp::Modulo => self.infer_numeric_binary(&left_ty, &right_ty, span),
        }
    }

    fn infer_numeric_binary(&mut self, left: &TypeInfo, right: &TypeInfo, span: Span) -> TypeInfo {
        match (left, right) {
            (TypeInfo::Numeric(left), TypeInfo::Numeric(right)) if left == right => {
                TypeInfo::Numeric(*left)
            }
            (TypeInfo::Unknown, _) | (_, TypeInfo::Unknown) => TypeInfo::Unknown,
            (TypeInfo::Numeric(left), TypeInfo::Numeric(right)) => {
                self.diagnostics.error(
                    Some(span),
                    format!("operation numerique entre types differents: {left} et {right}"),
                    Some("utilise cast<T>(value) pour une conversion explicite"),
                );
                TypeInfo::Unknown
            }
            _ => {
                self.diagnostics.error(
                    Some(span),
                    format!("operation numerique invalide entre {left} et {right}"),
                    Some("les operateurs arithmetiques V1 attendent des types numeriques"),
                );
                TypeInfo::Unknown
            }
        }
    }

    fn infer_unary(
        &mut self,
        operator: UnaryOp,
        expr: &Expr,
        span: Span,
        env: &mut Environment,
    ) -> TypeInfo {
        let ty = self.infer_expr(expr, env);
        match (operator, ty) {
            (_, TypeInfo::Numeric(kind)) => TypeInfo::Numeric(kind),
            (_, TypeInfo::Unknown) => TypeInfo::Unknown,
            _ => {
                self.diagnostics.error(
                    Some(span),
                    "operateur unaire applique a une valeur non numerique",
                    Some("les operateurs + et - attendent un type numerique"),
                );
                TypeInfo::Unknown
            }
        }
    }

    fn resolve_type(&mut self, ty: &TypeRef) -> TypeInfo {
        match ty {
            TypeRef::Named { name, span } => {
                if let Some(kind) = NumericKind::from_name(name) {
                    TypeInfo::Numeric(kind)
                } else {
                    match name.as_str() {
                        "Bool" => TypeInfo::Bool,
                        "Char" => TypeInfo::Char,
                        "String" => TypeInfo::String,
                        "Void" => TypeInfo::Void,
                        "Model" => TypeInfo::Named("Model".to_string()),
                        "Layer" => TypeInfo::Named("Layer".to_string()),
                        "Device" => TypeInfo::Named("Device".to_string()),
                        "Graph" => TypeInfo::Named("Graph".to_string()),
                        "Optimizer" => TypeInfo::Named("Optimizer".to_string()),
                        name if self.models.contains(name) => TypeInfo::Model(name.to_string()),
                        name if self.classes.contains(name) => TypeInfo::Class(name.to_string()),
                        name => {
                            if name
                                .chars()
                                .next()
                                .is_some_and(|ch| ch.is_ascii_lowercase())
                            {
                                self.diagnostics.error(
                                    Some(*span),
                                    format!("type `{name}` invalide"),
                                    Some("les types Jkatems commencent par une majuscule"),
                                );
                            }
                            TypeInfo::Named(name.to_string())
                        }
                    }
                }
            }
            TypeRef::Generic { name, args, span } => match name.as_str() {
                "Tensor" => self.resolve_tensor_type(args, *span),
                "SparseTensor" => self.resolve_sparse_tensor_type(args, *span),
                "Dense" => {
                    let element = self.resolve_single_numeric_arg(name, args, *span);
                    match element {
                        Some(kind) => TypeInfo::Layer(format!("Dense<{kind}>")),
                        None => TypeInfo::Unknown,
                    }
                }
                "List" | "Map" | "Set" | "Queue" | "Stack" | "Result" => {
                    for arg in args {
                        if let TypeArg::Type(ty) = arg {
                            self.resolve_type(ty);
                        }
                    }
                    TypeInfo::Generic(name.clone())
                }
                _ => {
                    for arg in args {
                        if let TypeArg::Type(ty) = arg {
                            self.resolve_type(ty);
                        }
                    }
                    TypeInfo::Generic(name.clone())
                }
            },
        }
    }

    fn resolve_tensor_type(&mut self, args: &[TypeArg], span: Span) -> TypeInfo {
        let Some(element) = self.first_numeric_type_arg("Tensor", args, span) else {
            return TypeInfo::Unknown;
        };

        let shape = self.extract_shape("Tensor", args, span);
        if args
            .iter()
            .any(|arg| matches!(arg, TypeArg::Pattern { .. }))
        {
            self.diagnostics.error(
                Some(span),
                "pattern interdit sur Tensor dense",
                Some("utilise SparseTensor<T, shape=[...], pattern=\"2:4\"> pour un tenseur epars"),
            );
        }

        match shape {
            Some(shape) => TypeInfo::Tensor { element, shape },
            None => TypeInfo::Unknown,
        }
    }

    fn resolve_sparse_tensor_type(&mut self, args: &[TypeArg], span: Span) -> TypeInfo {
        let Some(element) = self.first_numeric_type_arg("SparseTensor", args, span) else {
            return TypeInfo::Unknown;
        };
        let Some(shape) = self.extract_shape("SparseTensor", args, span) else {
            return TypeInfo::Unknown;
        };
        let pattern = args.iter().find_map(|arg| {
            if let TypeArg::Pattern { value, span } = arg {
                Some((value.clone(), *span))
            } else {
                None
            }
        });

        match pattern {
            Some((pattern, pattern_span)) => {
                if !matches!(pattern.as_str(), "csr" | "coo") {
                    self.diagnostics.error(
                        Some(pattern_span),
                        format!("pattern sparse `{pattern}` non supporte en V1"),
                        Some("patterns acceptes: \"csr\", \"coo\""),
                    );
                }
                TypeInfo::SparseTensor {
                    element,
                    shape,
                    pattern,
                }
            }
            None => {
                self.diagnostics.error(
                    Some(span),
                    "SparseTensor exige un pattern",
                    Some("exemple: SparseTensor<Int8, shape=[1024, 1024], pattern=\"2:4\">"),
                );
                TypeInfo::Unknown
            }
        }
    }

    fn first_numeric_type_arg(
        &mut self,
        generic_name: &str,
        args: &[TypeArg],
        span: Span,
    ) -> Option<NumericKind> {
        let first_type = args.iter().find_map(|arg| {
            if let TypeArg::Type(ty) = arg {
                Some(ty)
            } else {
                None
            }
        });

        let Some(first_type) = first_type else {
            self.diagnostics.error(
                Some(span),
                format!("{generic_name} exige un type numerique"),
                Some("exemple: Tensor<Int8, shape=[1, 784]>"),
            );
            return None;
        };

        match self.resolve_type(first_type) {
            TypeInfo::Numeric(kind) => Some(kind),
            other => {
                self.diagnostics.error(
                    Some(first_type.span()),
                    format!("{generic_name} exige un type numerique, recu {other}"),
                    Some("utilise Int8, Float32 ou un autre type numerique supporte"),
                );
                None
            }
        }
    }

    fn resolve_single_numeric_arg(
        &mut self,
        generic_name: &str,
        args: &[TypeArg],
        span: Span,
    ) -> Option<NumericKind> {
        let numeric = self.first_numeric_type_arg(generic_name, args, span);
        if args.len() != 1 {
            self.diagnostics.error(
                Some(span),
                format!("{generic_name} attend un seul argument de type"),
                Some("exemple: Dense<Int8>"),
            );
        }
        numeric
    }

    fn extract_shape(
        &mut self,
        generic_name: &str,
        args: &[TypeArg],
        span: Span,
    ) -> Option<Vec<ShapeDimension>> {
        let shape = args.iter().find_map(|arg| {
            if let TypeArg::Shape { dimensions, span } = arg {
                Some((dimensions.clone(), *span))
            } else {
                None
            }
        });

        let Some((shape, shape_span)) = shape else {
            self.diagnostics.error(
                Some(span),
                format!("{generic_name} exige shape=[...] en V1"),
                Some("decision actuelle: les dimensions de tenseurs sont obligatoires"),
            );
            return None;
        };

        if shape.is_empty() {
            self.diagnostics.error(
                Some(shape_span),
                "shape vide interdite",
                Some("ajoute au moins une dimension"),
            );
            return None;
        }

        if shape
            .iter()
            .any(|dimension| matches!(dimension, ShapeDimension::Literal(0)))
        {
            self.diagnostics.error(
                Some(shape_span),
                "dimension 0 interdite",
                Some("les dimensions de tenseur doivent etre strictement positives"),
            );
            return None;
        }

        Some(shape)
    }

    fn analyze_annotations(&mut self, annotations: &[Annotation]) {
        for annotation in annotations {
            match annotation.name.as_str() {
                "fuse" | "inline" | "no_gc" | "profile" => {
                    if !annotation.args.is_empty() {
                        self.diagnostics.warning(
                            Some(annotation.span),
                            format!("@{} ignore ses arguments en V1", annotation.name),
                            Some("supprime les arguments pour clarifier l'intention"),
                        );
                    }
                }
                "quantize" => {
                    if annotation.args.len() != 1 {
                        self.diagnostics.error(
                            Some(annotation.span),
                            "@quantize exige exactement un argument",
                            Some("exemple: @quantize(Int8)"),
                        );
                    }
                }
                "target" => {
                    if annotation.args.len() != 1 {
                        self.diagnostics.error(
                            Some(annotation.span),
                            "@target exige exactement un argument",
                            Some("exemple: @target(cpu)"),
                        );
                        continue;
                    }
                    if let Expr::Identifier { name, span } = &annotation.args[0] {
                        match name.as_str() {
                            "cpu" => {}
                            "cuda" | "rocm" | "webgpu" | "wasm" => self.diagnostics.warning(
                                Some(*span),
                                format!("target `{name}` declare mais non implemente en V1"),
                                Some("la V1 valide le code mais cible CPU en priorite"),
                            ),
                            _ => self.diagnostics.error(
                                Some(*span),
                                format!("target `{name}` inconnu"),
                                Some("targets prevus: cpu, cuda, rocm, webgpu, wasm"),
                            ),
                        }
                    } else {
                        self.diagnostics.error(
                            Some(annotation.args[0].span()),
                            "@target attend un identifiant",
                            Some("exemple: @target(cpu)"),
                        );
                    }
                }
                _ => self.diagnostics.warning(
                    Some(annotation.span),
                    format!("annotation @{} inconnue", annotation.name),
                    Some("le compilateur V1 ignore les annotations non reconnues"),
                ),
            }
        }
    }

    fn check_assignment(
        &mut self,
        expected: &TypeInfo,
        actual: &TypeInfo,
        expr: &Expr,
        span: Span,
    ) {
        if self.is_assignable(expected, actual, expr) {
            return;
        }

        self.diagnostics.error(
            Some(span),
            format!("type incompatible: {expected} attendu, {actual} recu"),
            Some("Jkatems refuse les conversions implicites dangereuses"),
        );
    }

    fn check_tensor_initializer_shape(
        &mut self,
        expected: &TypeInfo,
        initializer: &Expr,
        span: Span,
    ) {
        let shape = match expected {
            TypeInfo::Tensor { shape, .. } | TypeInfo::SparseTensor { shape, .. } => shape,
            _ => return,
        };
        let Expr::Call { callee, args, .. } = initializer else {
            return;
        };
        let Expr::Identifier { name, .. } = callee.as_ref() else {
            return;
        };
        if !matches!(
            name.as_str(),
            "tensor" | "sparse_tensor" | "sparse_coo" | "sparse_csr"
        ) {
            return;
        }

        if let Some(expected_len) = static_shape_element_count(shape)
            && args.len() != expected_len
        {
            self.diagnostics.error(
                Some(span),
                format!(
                    "tensor(...) contient {} element(s), {expected_len} attendu(s) par shape {:?}",
                    args.len(),
                    shape
                ),
                Some("le nombre de valeurs doit egaler le produit des dimensions"),
            );
        }
    }

    fn is_assignable(&self, expected: &TypeInfo, actual: &TypeInfo, expr: &Expr) -> bool {
        if matches!(expected, TypeInfo::Unknown) || matches!(actual, TypeInfo::Unknown) {
            return true;
        }

        if expected == actual {
            return true;
        }

        match expected {
            TypeInfo::Tensor {
                element: expected_element,
                shape: expected_shape,
            } => matches!(
                actual,
                TypeInfo::Tensor {
                    element,
                    shape
                } if expected_element == element && shapes_compatible(expected_shape, shape)
            ),
            TypeInfo::SparseTensor {
                element: expected_element,
                shape: expected_shape,
                pattern: expected_pattern,
            } => matches!(
                actual,
                TypeInfo::SparseTensor {
                    element,
                    shape,
                    pattern
                } if expected_element == element
                    && expected_pattern == pattern
                    && shapes_compatible(expected_shape, shape)
            ),
            TypeInfo::Numeric(kind) => self.literal_fits_numeric(kind, expr),
            TypeInfo::Model(expected) => {
                matches!(actual, TypeInfo::Model(actual) if expected == actual)
            }
            TypeInfo::Class(expected) => {
                matches!(actual, TypeInfo::Class(actual) if expected == actual || self.class_inherits(actual, expected))
            }
            TypeInfo::Named(expected) => {
                matches!(actual, TypeInfo::Named(actual) if expected == actual)
            }
            _ => false,
        }
    }

    fn class_inherits(&self, child: &str, parent: &str) -> bool {
        let mut cursor = child;
        let mut visited = HashSet::new();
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

    fn literal_fits_numeric(&self, kind: &NumericKind, expr: &Expr) -> bool {
        if let Some(value) = literal_int_value(expr) {
            return kind
                .integer_range()
                .is_some_and(|(min, max)| value >= min && value <= max)
                || kind.is_float();
        }

        if literal_float_value(expr).is_some() {
            return kind.is_float();
        }

        false
    }

    fn types_compatible_for_comparison(
        &self,
        left_ty: &TypeInfo,
        right_ty: &TypeInfo,
        left: &Expr,
        right: &Expr,
    ) -> bool {
        if left_ty == right_ty || *left_ty == TypeInfo::Unknown || *right_ty == TypeInfo::Unknown {
            return true;
        }

        match (left_ty, right_ty) {
            (TypeInfo::Numeric(kind), _) => self.literal_fits_numeric(kind, right),
            (_, TypeInfo::Numeric(kind)) => self.literal_fits_numeric(kind, left),
            _ => false,
        }
    }

    fn expect_arity(&mut self, name: &str, args: &[Expr], expected: usize, span: Span) {
        if args.len() != expected {
            self.diagnostics.error(
                Some(span),
                format!(
                    "{name} attend {expected} argument(s), {} recu(s)",
                    args.len()
                ),
                Some("verifie la signature dans la specification V1"),
            );
        }
    }
}

#[derive(Clone, Debug)]
struct FunctionSignature {
    params: Vec<TypeInfo>,
    return_type: TypeInfo,
    #[allow(dead_code)]
    span: Span,
}

#[derive(Clone, Debug)]
struct MethodSignature {
    params: Vec<TypeInfo>,
    return_type: TypeInfo,
    #[allow(dead_code)]
    span: Span,
}

#[derive(Default)]
struct Environment {
    scopes: Vec<HashMap<String, ScopeEntry>>,
}

impl Environment {
    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: String, entry: ScopeEntry, diagnostics: &mut DiagnosticBag) {
        if self.scopes.is_empty() {
            self.push_scope();
        }

        let scope = self.scopes.last_mut().expect("scope should exist");
        if let Some(previous) = scope.get(&name) {
            diagnostics.error(
                Some(entry.span),
                format!("symbole `{name}` deja declare dans ce scope"),
                Some(&format!(
                    "premiere declaration ligne {}, colonne {}",
                    previous.span.line, previous.span.column
                )),
            );
        } else {
            scope.insert(name, entry);
        }
    }

    fn lookup(&self, name: &str) -> Option<&ScopeEntry> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }
}

#[derive(Clone, Debug)]
struct ScopeEntry {
    ty: TypeInfo,
    is_const: bool,
    span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum TypeInfo {
    Bool,
    Char,
    String,
    Void,
    Numeric(NumericKind),
    Tensor {
        element: NumericKind,
        shape: Vec<ShapeDimension>,
    },
    SparseTensor {
        element: NumericKind,
        shape: Vec<ShapeDimension>,
        pattern: String,
    },
    Model(String),
    Class(String),
    Layer(String),
    Function(String),
    Generic(String),
    Named(String),
    Unknown,
}

impl fmt::Display for TypeInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeInfo::Bool => f.write_str("Bool"),
            TypeInfo::Char => f.write_str("Char"),
            TypeInfo::String => f.write_str("String"),
            TypeInfo::Void => f.write_str("Void"),
            TypeInfo::Numeric(kind) => write!(f, "{kind}"),
            TypeInfo::Tensor { element, shape } => write!(f, "Tensor<{element}, shape={shape:?}>"),
            TypeInfo::SparseTensor {
                element,
                shape,
                pattern,
            } => write!(
                f,
                "SparseTensor<{element}, shape={shape:?}, pattern=\"{pattern}\">"
            ),
            TypeInfo::Model(name) => f.write_str(name),
            TypeInfo::Class(name) => f.write_str(name),
            TypeInfo::Layer(name) => f.write_str(name),
            TypeInfo::Function(name) => write!(f, "fun {name}"),
            TypeInfo::Generic(name) | TypeInfo::Named(name) => f.write_str(name),
            TypeInfo::Unknown => f.write_str("<inconnu>"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NumericKind {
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

impl NumericKind {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "Int4" => Some(Self::Int4),
            "Int8" => Some(Self::Int8),
            "Int16" => Some(Self::Int16),
            "Int32" => Some(Self::Int32),
            "Int64" => Some(Self::Int64),
            "UInt8" => Some(Self::UInt8),
            "UInt16" => Some(Self::UInt16),
            "UInt32" => Some(Self::UInt32),
            "UInt64" => Some(Self::UInt64),
            "Float4" => Some(Self::Float4),
            "Float8" => Some(Self::Float8),
            "Float16" => Some(Self::Float16),
            "Float32" => Some(Self::Float32),
            "Float64" => Some(Self::Float64),
            _ => None,
        }
    }

    fn integer_range(self) -> Option<(i128, i128)> {
        match self {
            Self::Int4 => Some((-8, 7)),
            Self::Int8 => Some((-128, 127)),
            Self::Int16 => Some((-32768, 32767)),
            Self::Int32 => Some((i32::MIN as i128, i32::MAX as i128)),
            Self::Int64 => Some((i64::MIN as i128, i64::MAX as i128)),
            Self::UInt8 => Some((0, u8::MAX as i128)),
            Self::UInt16 => Some((0, u16::MAX as i128)),
            Self::UInt32 => Some((0, u32::MAX as i128)),
            Self::UInt64 => Some((0, u64::MAX as i128)),
            Self::Float4 | Self::Float8 | Self::Float16 | Self::Float32 | Self::Float64 => None,
        }
    }

    fn is_float(self) -> bool {
        matches!(
            self,
            Self::Float4 | Self::Float8 | Self::Float16 | Self::Float32 | Self::Float64
        )
    }
}

impl fmt::Display for NumericKind {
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

fn tensor_parts(ty: &TypeInfo) -> Option<(NumericKind, Vec<ShapeDimension>)> {
    match ty {
        TypeInfo::Tensor { element, shape } | TypeInfo::SparseTensor { element, shape, .. } => {
            Some((*element, shape.clone()))
        }
        _ => None,
    }
}

fn shape_dimension_literal(dimension: &ShapeDimension) -> Option<usize> {
    match dimension {
        ShapeDimension::Literal(value) => Some(*value),
        ShapeDimension::Named(_) => None,
    }
}

fn static_shape_element_count(shape: &[ShapeDimension]) -> Option<usize> {
    shape
        .iter()
        .map(shape_dimension_literal)
        .try_fold(1usize, |acc, value| value.map(|value| acc * value))
}

fn shapes_compatible(expected: &[ShapeDimension], actual: &[ShapeDimension]) -> bool {
    expected.len() == actual.len()
        && expected
            .iter()
            .zip(actual.iter())
            .all(|(expected, actual)| {
                match (
                    shape_dimension_literal(expected),
                    shape_dimension_literal(actual),
                ) {
                    (Some(expected), Some(actual)) => expected == actual,
                    _ => true,
                }
            })
}

fn literal_int_value(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Literal(Literal::Integer { value, .. }) => Some(*value as i128),
        Expr::Unary {
            operator: UnaryOp::Minus,
            expr,
            ..
        } => literal_int_value(expr).map(|value| -value),
        Expr::Unary {
            operator: UnaryOp::Plus,
            expr,
            ..
        } => literal_int_value(expr),
        _ => None,
    }
}

fn literal_float_value(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Literal(Literal::Float { value, .. }) => Some(*value),
        Expr::Unary {
            operator: UnaryOp::Minus,
            expr,
            ..
        } => literal_float_value(expr).map(|value| -value),
        Expr::Unary {
            operator: UnaryOp::Plus,
            expr,
            ..
        } => literal_float_value(expr),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn analyze(source: &str) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
        let tokens = Lexer::new(source)
            .tokenize()
            .expect("lexing should succeed");
        let program = Parser::new(tokens)
            .parse_program()
            .expect("parsing should succeed");
        SemanticAnalyzer::default().analyze(&program)
    }

    #[test]
    fn accepts_valid_matmul_shape() {
        let source = r#"
        fun main() -> Void {
            a: Tensor<Int8, shape=[2, 3]>
            b: Tensor<Int8, shape=[3, 4]>
            c: Tensor<Int8, shape=[2, 4]> = matmul(a, b)
            print(c)
        }
        "#;

        assert!(analyze(source).is_ok());
    }

    #[test]
    fn rejects_incompatible_matmul_shape() {
        let source = r#"
        fun main() -> Void {
            a: Tensor<Int8, shape=[2, 3]>
            b: Tensor<Int8, shape=[5, 4]>
            c: Tensor<Int8, shape=[2, 4]> = matmul(a, b)
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("dimensions incompatibles"))
        );
    }

    #[test]
    fn rejects_int8_overflow_literal() {
        let source = r#"
        fun main() -> Void {
            x: Int8 = 300
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("type incompatible"))
        );
    }

    #[test]
    fn requires_tensor_shape() {
        let source = r#"
        fun main() -> Void {
            x: Tensor<Int8>
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("exige shape"))
        );
    }

    #[test]
    fn rejects_tensor_constructor_shape_mismatch() {
        let source = r#"
        fun main() -> Void {
            x: Tensor<Int32, shape=[2, 2]> = tensor(1, 2, 3)
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("3 element(s), 4 attendu"))
        );
    }

    #[test]
    fn rejects_unknown_dynamic_shape_dimension() {
        let source = r#"
        fun main() -> Void {
            values: Tensor<Int32, shape=[batch, 2]> = tensor(1, 2, 3, 4)
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("non declaree"))
        );
    }

    #[test]
    fn rejects_non_integer_dynamic_shape_dimension() {
        let source = r#"
        fun main() -> Void {
            batch: Float64 = 2.0
            values: Tensor<Int32, shape=[batch, 2]> = tensor(1, 2, 3, 4)
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("non entiere"))
        );
    }

    #[test]
    fn accepts_dynamic_shape_signature_with_different_local_dimension_name() {
        let source = r#"
        fun echo(batch: Int64, x: Tensor<Int32, shape=[batch, 2]>) -> Tensor<Int32, shape=[batch, 2]> {
            return x
        }

        fun main() -> Void {
            n: Int64 = 2
            values: Tensor<Int32, shape=[n, 2]> = tensor(1, 2, 3, 4)
            copied: Tensor<Int32, shape=[n, 2]> = echo(n, values)
        }
        "#;

        assert!(analyze(source).is_ok());
    }

    #[test]
    fn accepts_class_with_declared_parent() {
        let source = r#"
        class Base () {
            id: Int32
        }

        class Child (Base) {
            score: Float32

            fun value() -> Float32 {
                return score
            }
        }
        "#;

        assert!(analyze(source).is_ok());
    }

    #[test]
    fn rejects_class_with_unknown_parent() {
        let source = r#"
        class Child (Missing) {
            id: Int32
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("classe parente"))
        );
    }

    #[test]
    fn rejects_incompatible_override_signature() {
        let source = r#"
        class Base () {
            fun apply(x: Int32) -> Int32 {
                return x
            }
        }

        class Child (Base) {
            fun apply(x: Float64) -> Int32 {
                return 1
            }
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("override incompatible"))
        );
    }

    #[test]
    fn rejects_inheritance_cycle() {
        let source = r#"
        class A (B) {
            id: Int32
        }

        class B (A) {
            id: Int32
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("cycle d'heritage"))
        );
    }

    #[test]
    fn rejects_inherited_field_shadowing() {
        let source = r#"
        class Base () {
            id: Int32
        }

        class Child (Base) {
            id: Int32
        }
        "#;

        let diagnostics = analyze(source).expect_err("semantic analysis should fail");
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("champ herite"))
        );
    }
}
