use crate::ast::*;
use crate::diagnostic::{Diagnostic, DiagnosticBag, Span};
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    diagnostics: DiagnosticBag,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            diagnostics: DiagnosticBag::new(),
        }
    }

    pub fn parse_program(mut self) -> Result<Program, Vec<Diagnostic>> {
        let mut items = Vec::new();

        while !self.is_at_end() {
            self.consume_optional_semicolons();
            if self.is_at_end() {
                break;
            }

            match self.parse_item() {
                Some(item) => items.push(item),
                None => self.synchronize(),
            }
        }

        if self.diagnostics.has_errors() {
            Err(self.diagnostics.into_vec())
        } else {
            Ok(Program { items })
        }
    }

    fn parse_item(&mut self) -> Option<Item> {
        let annotations = self.parse_annotations()?;

        match &self.peek().kind {
            TokenKind::Module => {
                self.reject_annotations(&annotations, "un module");
                self.advance();
                Some(Item::Module(self.parse_qualified_name()?))
            }
            TokenKind::Import => {
                self.reject_annotations(&annotations, "un import");
                self.advance();
                Some(Item::Import(self.parse_qualified_name()?))
            }
            TokenKind::Fun => {
                let function = self.parse_function_decl(annotations)?;
                Some(Item::Declaration(Declaration::Function(function)))
            }
            TokenKind::Class => {
                self.reject_annotations(&annotations, "une classe");
                let class = self.parse_class_decl()?;
                Some(Item::Declaration(Declaration::Class(class)))
            }
            TokenKind::Model => {
                let model = self.parse_model_decl(annotations)?;
                Some(Item::Declaration(Declaration::Model(model)))
            }
            TokenKind::Const => {
                self.reject_annotations(&annotations, "une constante");
                let decl = self.parse_const_decl()?;
                self.consume_optional_semicolon();
                Some(Item::Declaration(Declaration::Const(decl)))
            }
            TokenKind::Identifier(_) if self.check_next(&TokenKind::Colon) => {
                self.reject_annotations(&annotations, "une variable");
                let decl = self.parse_var_decl()?;
                self.consume_optional_semicolon();
                Some(Item::Declaration(Declaration::Var(decl)))
            }
            _ => {
                self.reject_annotations(&annotations, "une instruction");
                let stmt = self.parse_statement()?;
                self.consume_optional_semicolon();
                Some(Item::Statement(stmt))
            }
        }
    }

    fn parse_annotations(&mut self) -> Option<Vec<Annotation>> {
        let mut annotations = Vec::new();

        while self.matches(&TokenKind::At) {
            let at_span = self.previous().span;
            let (name, name_span) = self.expect_identifier("nom d'annotation attendu apres @")?;
            let mut args = Vec::new();

            if self.matches(&TokenKind::LParen) {
                if !self.check(&TokenKind::RParen) {
                    loop {
                        args.push(self.parse_expression()?);
                        if !self.matches(&TokenKind::Comma) {
                            break;
                        }
                    }
                }
                self.consume(
                    &TokenKind::RParen,
                    "parenthese fermante attendue apres les arguments d'annotation",
                )?;
            }

            annotations.push(Annotation {
                name,
                args,
                span: at_span.merge(name_span),
            });
        }

        Some(annotations)
    }

    fn parse_qualified_name(&mut self) -> Option<QualifiedName> {
        let (first, first_span) = self.expect_identifier("identifiant attendu")?;
        let mut parts = vec![first];
        let mut span = first_span;

        while self.matches(&TokenKind::Dot) {
            let (part, part_span) = self.expect_identifier("identifiant attendu apres `.`")?;
            span = span.merge(part_span);
            parts.push(part);
        }

        Some(QualifiedName { parts, span })
    }

    fn parse_const_decl(&mut self) -> Option<ConstDecl> {
        let start = self
            .consume(&TokenKind::Const, "mot-cle const attendu")?
            .span;
        let (name, name_span) = self.expect_identifier("nom de constante attendu")?;
        self.consume(&TokenKind::Colon, "`:` attendu apres le nom de constante")?;
        let ty = self.parse_type_ref()?;
        self.consume(
            &TokenKind::Assign,
            "`=` attendu apres le type d'une constante",
        )?;
        let value = self.parse_expression()?;

        Some(ConstDecl {
            name,
            ty,
            span: start.merge(value.span()).merge(name_span),
            value,
        })
    }

    fn parse_var_decl(&mut self) -> Option<VarDecl> {
        let (name, name_span) = self.expect_identifier("nom de variable attendu")?;
        self.consume(&TokenKind::Colon, "`:` attendu apres le nom de variable")?;
        let ty = self.parse_type_ref()?;
        let initializer = if self.matches(&TokenKind::Assign) {
            Some(self.parse_expression()?)
        } else {
            None
        };
        let end_span = initializer
            .as_ref()
            .map(Expr::span)
            .unwrap_or_else(|| ty.span());

        Some(VarDecl {
            name,
            ty,
            initializer,
            span: name_span.merge(end_span),
        })
    }

    fn parse_function_decl(&mut self, annotations: Vec<Annotation>) -> Option<FunctionDecl> {
        let fun_span = self.consume(&TokenKind::Fun, "mot-cle fun attendu")?.span;
        let (name, name_span) = self.expect_identifier("nom de fonction attendu")?;
        self.consume(&TokenKind::LParen, "`(` attendu apres le nom de fonction")?;

        let mut params = Vec::new();
        if !self.check(&TokenKind::RParen) {
            loop {
                params.push(self.parse_parameter()?);
                if !self.matches(&TokenKind::Comma) {
                    break;
                }
            }
        }

        self.consume(&TokenKind::RParen, "`)` attendu apres les parametres")?;
        self.consume(&TokenKind::Arrow, "`->` attendu avant le type de retour")?;
        let return_type = self.parse_type_ref()?;
        let body = self.parse_block()?;

        Some(FunctionDecl {
            annotations,
            name,
            params,
            return_type,
            span: fun_span.merge(body.span).merge(name_span),
            body,
        })
    }

    fn parse_parameter(&mut self) -> Option<Parameter> {
        let (name, name_span) = self.expect_identifier("nom de parametre attendu")?;
        self.consume(&TokenKind::Colon, "`:` attendu apres le nom de parametre")?;
        let ty = self.parse_type_ref()?;

        Some(Parameter {
            name,
            span: name_span.merge(ty.span()),
            ty,
        })
    }

    fn parse_model_decl(&mut self, annotations: Vec<Annotation>) -> Option<ModelDecl> {
        let model_span = self
            .consume(&TokenKind::Model, "mot-cle model attendu")?
            .span;
        let (name, name_span) = self.expect_identifier("nom de modele attendu")?;
        self.consume(&TokenKind::LBrace, "`{` attendu apres le nom de modele")?;

        let mut members = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            let member_annotations = self.parse_annotations()?;

            match &self.peek().kind {
                TokenKind::Fun => {
                    let function = self.parse_function_decl(member_annotations)?;
                    members.push(ModelMember::Function(function));
                }
                TokenKind::Identifier(_) if self.check_next(&TokenKind::Colon) => {
                    self.reject_annotations(&member_annotations, "un champ de modele");
                    let var = self.parse_var_decl()?;
                    self.consume_optional_semicolon();
                    members.push(ModelMember::Var(var));
                }
                _ => {
                    self.error_here(
                        "membre de modele invalide",
                        Some("un modele accepte des champs types ou des fonctions fun"),
                    );
                    self.synchronize();
                }
            }
        }

        let end = self
            .consume(&TokenKind::RBrace, "`}` attendu pour fermer le modele")?
            .span;

        Some(ModelDecl {
            annotations,
            name,
            members,
            span: model_span.merge(end).merge(name_span),
        })
    }

    fn parse_class_decl(&mut self) -> Option<ClassDecl> {
        let class_span = self
            .consume(&TokenKind::Class, "mot-cle class attendu")?
            .span;
        let (name, name_span) = self.expect_identifier("nom de classe attendu")?;
        self.consume(&TokenKind::LParen, "`(` attendu apres le nom de classe")?;
        let parent = if self.check(&TokenKind::RParen) {
            None
        } else {
            let (parent, _) = self.expect_identifier("nom de classe parente attendu")?;
            Some(parent)
        };
        self.consume(&TokenKind::RParen, "`)` attendu apres la classe parente")?;
        self.consume(&TokenKind::LBrace, "`{` attendu apres la classe")?;

        let mut members = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            let member_annotations = self.parse_annotations()?;

            match &self.peek().kind {
                TokenKind::Const => {
                    self.reject_annotations(&member_annotations, "une constante de classe");
                    let constant = self.parse_const_decl()?;
                    self.consume_optional_semicolon();
                    members.push(ClassMember::Const(constant));
                }
                TokenKind::Fun => {
                    let function = self.parse_function_decl(member_annotations)?;
                    members.push(ClassMember::Function(function));
                }
                TokenKind::Identifier(_) if self.check_next(&TokenKind::Colon) => {
                    self.reject_annotations(&member_annotations, "un champ de classe");
                    let var = self.parse_var_decl()?;
                    self.consume_optional_semicolon();
                    members.push(ClassMember::Var(var));
                }
                _ => {
                    self.error_here(
                        "membre de classe invalide",
                        Some("une classe V0 accepte des constantes, champs types ou fonctions fun"),
                    );
                    self.synchronize();
                }
            }
        }

        let end = self
            .consume(&TokenKind::RBrace, "`}` attendu pour fermer la classe")?
            .span;

        Some(ClassDecl {
            name,
            parent,
            members,
            span: class_span.merge(end).merge(name_span),
        })
    }

    fn parse_statement(&mut self) -> Option<Statement> {
        match &self.peek().kind {
            TokenKind::Const => self.parse_const_decl().map(Statement::Const),
            TokenKind::Identifier(_) if self.check_next(&TokenKind::Colon) => {
                self.parse_var_decl().map(Statement::Var)
            }
            TokenKind::Identifier(_)
                if self.check_next(&TokenKind::Assign) || self.check_next(&TokenKind::Dot) =>
            {
                self.parse_assignment().map(Statement::Assignment)
            }
            TokenKind::If => self.parse_if_stmt(),
            TokenKind::For => self.parse_for_stmt(),
            TokenKind::While => self.parse_while_stmt(),
            TokenKind::Break => self.parse_break_stmt(),
            TokenKind::Continue => self.parse_continue_stmt(),
            TokenKind::Return => self.parse_return_stmt(),
            TokenKind::Try => self.parse_try_stmt(),
            TokenKind::Profile => self.parse_profile_stmt(),
            _ => self.parse_expression().map(Statement::Expr),
        }
    }

    fn parse_assignment(&mut self) -> Option<Assignment> {
        let (target, target_span) = self.expect_identifier("nom de variable attendu")?;
        let (target, target_span) = if self.matches(&TokenKind::Dot) {
            let (field, field_span) = self.expect_identifier("nom de champ attendu apres `.`")?;
            (format!("{target}.{field}"), target_span.merge(field_span))
        } else {
            (target, target_span)
        };
        self.consume(&TokenKind::Assign, "`=` attendu dans l'assignation")?;
        let value = self.parse_expression()?;

        Some(Assignment {
            target,
            span: target_span.merge(value.span()),
            value,
        })
    }

    fn parse_if_stmt(&mut self) -> Option<Statement> {
        let start = self.consume(&TokenKind::If, "mot-cle if attendu")?.span;
        let condition = self.parse_expression()?;
        let then_branch = self.parse_block()?;
        let else_branch = if self.matches(&TokenKind::Else) {
            Some(self.parse_block()?)
        } else {
            None
        };

        let end_span = else_branch
            .as_ref()
            .map(|block| block.span)
            .unwrap_or(then_branch.span);
        Some(Statement::If {
            condition,
            then_branch,
            else_branch,
            span: start.merge(end_span),
        })
    }

    fn parse_for_stmt(&mut self) -> Option<Statement> {
        let start = self.consume(&TokenKind::For, "mot-cle for attendu")?.span;
        self.consume(&TokenKind::LParen, "`(` attendu apres for")?;
        let initializer = self.parse_var_decl()?;
        self.consume(
            &TokenKind::Semicolon,
            "`;` attendu apres l'initialisation du for",
        )?;
        let condition = self.parse_expression()?;
        self.consume(
            &TokenKind::Semicolon,
            "`;` attendu apres la condition du for",
        )?;
        let update = self.parse_assignment()?;
        self.consume(&TokenKind::RParen, "`)` attendu apres l'iteration du for")?;
        let body = self.parse_block()?;

        Some(Statement::For {
            initializer,
            condition,
            update,
            span: start.merge(body.span),
            body,
        })
    }

    fn parse_while_stmt(&mut self) -> Option<Statement> {
        let start = self
            .consume(&TokenKind::While, "mot-cle while attendu")?
            .span;
        let condition = self.parse_expression()?;
        let body = self.parse_block()?;

        Some(Statement::While {
            condition,
            span: start.merge(body.span),
            body,
        })
    }

    fn parse_break_stmt(&mut self) -> Option<Statement> {
        let span = self
            .consume(&TokenKind::Break, "mot-cle break attendu")?
            .span;
        Some(Statement::Break { span })
    }

    fn parse_continue_stmt(&mut self) -> Option<Statement> {
        let span = self
            .consume(&TokenKind::Continue, "mot-cle continue attendu")?
            .span;
        Some(Statement::Continue { span })
    }

    fn parse_return_stmt(&mut self) -> Option<Statement> {
        let start = self
            .consume(&TokenKind::Return, "mot-cle return attendu")?
            .span;
        let value = if self.is_return_boundary() {
            None
        } else {
            Some(self.parse_expression()?)
        };
        let end = value.as_ref().map(Expr::span).unwrap_or(start);

        Some(Statement::Return {
            value,
            span: start.merge(end),
        })
    }

    fn parse_try_stmt(&mut self) -> Option<Statement> {
        let start = self.consume(&TokenKind::Try, "mot-cle try attendu")?.span;
        let body = self.parse_block()?;
        self.consume(&TokenKind::Catch, "mot-cle catch attendu apres try")?;
        let (error_name, error_span) =
            self.expect_identifier("nom d'erreur attendu apres catch")?;
        let catch_body = self.parse_block()?;

        Some(Statement::Try {
            body,
            error_name,
            catch_body: catch_body.clone(),
            span: start.merge(catch_body.span).merge(error_span),
        })
    }

    fn parse_profile_stmt(&mut self) -> Option<Statement> {
        let start = self
            .consume(&TokenKind::Profile, "mot-cle profile attendu")?
            .span;
        let body = self.parse_block()?;

        Some(Statement::Profile {
            span: start.merge(body.span),
            body,
        })
    }

    fn parse_block(&mut self) -> Option<Block> {
        let start = self.consume(&TokenKind::LBrace, "`{` attendu")?.span;
        let mut statements = Vec::new();

        while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
            self.consume_optional_semicolons();
            if self.check(&TokenKind::RBrace) {
                break;
            }

            match self.parse_statement() {
                Some(statement) => {
                    statements.push(statement);
                    self.consume_optional_semicolon();
                }
                None => self.synchronize(),
            }
        }

        let end = self.consume(&TokenKind::RBrace, "`}` attendu")?.span;
        Some(Block {
            statements,
            span: start.merge(end),
        })
    }

    fn parse_type_ref(&mut self) -> Option<TypeRef> {
        let (name, name_span) = self.expect_identifier("nom de type attendu")?;

        if self.matches(&TokenKind::Less) {
            let mut args = Vec::new();
            if !self.check(&TokenKind::Greater) {
                loop {
                    args.push(self.parse_type_arg()?);
                    if !self.matches(&TokenKind::Comma) {
                        break;
                    }
                }
            }
            let end = self
                .consume(
                    &TokenKind::Greater,
                    "`>` attendu apres les arguments de type",
                )?
                .span;

            Some(TypeRef::Generic {
                name,
                args,
                span: name_span.merge(end),
            })
        } else {
            Some(TypeRef::Named {
                name,
                span: name_span,
            })
        }
    }

    fn parse_type_arg(&mut self) -> Option<TypeArg> {
        if let TokenKind::Identifier(name) = &self.peek().kind {
            if name == "shape" && self.check_next(&TokenKind::Assign) {
                return self.parse_shape_arg();
            }
            if name == "pattern" && self.check_next(&TokenKind::Assign) {
                return self.parse_pattern_arg();
            }
        }

        self.parse_type_ref().map(TypeArg::Type)
    }

    fn parse_shape_arg(&mut self) -> Option<TypeArg> {
        let (_, start) = self.expect_identifier("shape attendu")?;
        self.consume(&TokenKind::Assign, "`=` attendu apres shape")?;
        self.consume(&TokenKind::LBracket, "`[` attendu apres shape=")?;

        let mut dimensions = Vec::new();
        if !self.check(&TokenKind::RBracket) {
            loop {
                let token = self.advance().clone();
                match token.kind {
                    TokenKind::Integer(value) if value >= 0 => {
                        dimensions.push(ShapeDimension::Literal(value as usize));
                    }
                    TokenKind::Identifier(name) => {
                        dimensions.push(ShapeDimension::Named(name));
                    }
                    TokenKind::Integer(_) => self.diagnostics.error(
                        Some(token.span),
                        "dimension negative interdite",
                        Some("les dimensions de tenseur doivent etre positives"),
                    ),
                    _ => {
                        self.diagnostics.error(
                            Some(token.span),
                            "dimension de shape attendue",
                            Some("exemples: shape=[1, 784] ou shape=[batch, 784]"),
                        );
                        return None;
                    }
                }

                if !self.matches(&TokenKind::Comma) {
                    break;
                }
            }
        }

        let end = self
            .consume(&TokenKind::RBracket, "`]` attendu apres shape")?
            .span;

        Some(TypeArg::Shape {
            dimensions,
            span: start.merge(end),
        })
    }

    fn parse_pattern_arg(&mut self) -> Option<TypeArg> {
        let (_, start) = self.expect_identifier("pattern attendu")?;
        self.consume(&TokenKind::Assign, "`=` attendu apres pattern")?;
        let token = self.advance().clone();
        match token.kind {
            TokenKind::String(value) => Some(TypeArg::Pattern {
                value,
                span: start.merge(token.span),
            }),
            _ => {
                self.diagnostics.error(
                    Some(token.span),
                    "chaine attendue pour pattern",
                    Some("exemple: pattern=\"2:4\""),
                );
                None
            }
        }
    }

    fn parse_expression(&mut self) -> Option<Expr> {
        self.parse_precedence(1)
    }

    fn parse_precedence(&mut self, min_precedence: u8) -> Option<Expr> {
        let mut left = self.parse_unary()?;

        while let Some((operator, precedence)) = self.current_binary_op() {
            if precedence < min_precedence {
                break;
            }

            self.advance();
            let right = self.parse_precedence(precedence + 1)?;
            let span = left.span().merge(right.span());
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span,
            };
        }

        Some(left)
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        let operator = match self.peek().kind {
            TokenKind::Plus => Some(UnaryOp::Plus),
            TokenKind::Minus => Some(UnaryOp::Minus),
            _ => None,
        };

        if let Some(operator) = operator {
            let start = self.advance().span;
            let expr = self.parse_precedence(7)?;
            let span = start.merge(expr.span());
            Some(Expr::Unary {
                operator,
                expr: Box::new(expr),
                span,
            })
        } else {
            self.parse_postfix()
        }
    }

    fn parse_postfix(&mut self) -> Option<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.matches(&TokenKind::Dot) {
                let (field, field_span) =
                    self.expect_identifier("nom de membre attendu apres `.`")?;
                let span = expr.span().merge(field_span);
                expr = Expr::Member {
                    object: Box::new(expr),
                    field,
                    span,
                };
                continue;
            }

            if self.looks_like_generic_call() {
                self.consume(&TokenKind::Less, "`<` attendu")?;
                let mut type_args = Vec::new();
                if !self.check(&TokenKind::Greater) {
                    loop {
                        type_args.push(self.parse_type_ref()?);
                        if !self.matches(&TokenKind::Comma) {
                            break;
                        }
                    }
                }
                self.consume(&TokenKind::Greater, "`>` attendu")?;
                let (args, end_span) = self.parse_call_args()?;
                let span = expr.span().merge(end_span);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    type_args,
                    args,
                    span,
                };
                continue;
            }

            if self.check(&TokenKind::LParen) {
                let (args, end_span) = self.parse_call_args()?;
                let span = expr.span().merge(end_span);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    type_args: Vec::new(),
                    args,
                    span,
                };
                continue;
            }

            break;
        }

        Some(expr)
    }

    fn parse_call_args(&mut self) -> Option<(Vec<Expr>, Span)> {
        self.consume(&TokenKind::LParen, "`(` attendu pour l'appel")?;
        let mut args = Vec::new();

        if !self.check(&TokenKind::RParen) {
            loop {
                args.push(self.parse_expression()?);
                if !self.matches(&TokenKind::Comma) {
                    break;
                }
            }
        }

        let end_span = self
            .consume(&TokenKind::RParen, "`)` attendu apres l'appel")?
            .span;
        Some((args, end_span))
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        let token = self.advance().clone();
        match token.kind {
            TokenKind::Integer(value) => Some(Expr::Literal(Literal::Integer {
                value,
                span: token.span,
            })),
            TokenKind::Float(value) => Some(Expr::Literal(Literal::Float {
                value,
                span: token.span,
            })),
            TokenKind::String(value) => Some(Expr::Literal(Literal::String {
                value,
                span: token.span,
            })),
            TokenKind::Char(value) => Some(Expr::Literal(Literal::Char {
                value,
                span: token.span,
            })),
            TokenKind::True => Some(Expr::Literal(Literal::Bool {
                value: true,
                span: token.span,
            })),
            TokenKind::False => Some(Expr::Literal(Literal::Bool {
                value: false,
                span: token.span,
            })),
            TokenKind::Identifier(name) => Some(Expr::Identifier {
                name,
                span: token.span,
            }),
            TokenKind::LParen => {
                let expr = self.parse_expression()?;
                self.consume(&TokenKind::RParen, "`)` attendu apres l'expression")?;
                Some(expr)
            }
            _ => {
                self.diagnostics.error(
                    Some(token.span),
                    "expression attendue",
                    Some("utilise un litteral, un identifiant ou un appel de fonction"),
                );
                None
            }
        }
    }

    fn current_binary_op(&self) -> Option<(BinaryOp, u8)> {
        match self.peek().kind {
            TokenKind::Or => Some((BinaryOp::Or, 1)),
            TokenKind::And => Some((BinaryOp::And, 2)),
            TokenKind::EqualEqual => Some((BinaryOp::Equal, 3)),
            TokenKind::BangEqual => Some((BinaryOp::NotEqual, 3)),
            TokenKind::Less => Some((BinaryOp::Less, 4)),
            TokenKind::Greater => Some((BinaryOp::Greater, 4)),
            TokenKind::LessEqual => Some((BinaryOp::LessEqual, 4)),
            TokenKind::GreaterEqual => Some((BinaryOp::GreaterEqual, 4)),
            TokenKind::Plus => Some((BinaryOp::Add, 5)),
            TokenKind::Minus => Some((BinaryOp::Subtract, 5)),
            TokenKind::Star => Some((BinaryOp::Multiply, 6)),
            TokenKind::Slash => Some((BinaryOp::Divide, 6)),
            TokenKind::Percent => Some((BinaryOp::Modulo, 6)),
            _ => None,
        }
    }

    fn looks_like_generic_call(&self) -> bool {
        if !self.check(&TokenKind::Less) {
            return false;
        }

        let mut angle_depth = 0usize;
        let mut bracket_depth = 0usize;
        let mut index = self.current;

        while let Some(token) = self.tokens.get(index) {
            match token.kind {
                TokenKind::Less => angle_depth += 1,
                TokenKind::Greater => {
                    if angle_depth == 0 {
                        return false;
                    }
                    angle_depth -= 1;
                    if angle_depth == 0 && bracket_depth == 0 {
                        return self
                            .tokens
                            .get(index + 1)
                            .is_some_and(|next| next.kind.same_variant(&TokenKind::LParen));
                    }
                }
                TokenKind::LBracket => bracket_depth += 1,
                TokenKind::RBracket => {
                    if bracket_depth == 0 {
                        return false;
                    }
                    bracket_depth -= 1;
                }
                TokenKind::Eof | TokenKind::LBrace | TokenKind::RBrace | TokenKind::Semicolon => {
                    return false;
                }
                _ => {}
            }

            index += 1;
        }

        false
    }

    fn reject_annotations(&mut self, annotations: &[Annotation], target: &str) {
        for annotation in annotations {
            self.diagnostics.error(
                Some(annotation.span),
                format!("annotation interdite sur {target}"),
                Some("les annotations V0 s'appliquent aux fonctions et aux modeles"),
            );
        }
    }

    fn is_return_boundary(&self) -> bool {
        self.check(&TokenKind::Semicolon)
            || self.check(&TokenKind::RBrace)
            || self.check(&TokenKind::Eof)
    }

    fn consume_optional_semicolon(&mut self) {
        self.matches(&TokenKind::Semicolon);
    }

    fn consume_optional_semicolons(&mut self) {
        while self.matches(&TokenKind::Semicolon) {}
    }

    fn synchronize(&mut self) {
        if !self.is_at_end() {
            self.advance();
        }

        while !self.is_at_end() {
            if self.previous().kind.same_variant(&TokenKind::Semicolon) {
                return;
            }

            match self.peek().kind {
                TokenKind::Const
                | TokenKind::Fun
                | TokenKind::Class
                | TokenKind::Model
                | TokenKind::If
                | TokenKind::For
                | TokenKind::While
                | TokenKind::Break
                | TokenKind::Continue
                | TokenKind::Return
                | TokenKind::Try
                | TokenKind::Profile
                | TokenKind::RBrace => return,
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn consume(&mut self, kind: &TokenKind, message: &str) -> Option<Token> {
        if self.check(kind) {
            Some(self.advance().clone())
        } else {
            self.error_here(message, Some(&format!("token attendu: {}", kind.label())));
            None
        }
    }

    fn expect_identifier(&mut self, message: &str) -> Option<(String, Span)> {
        let token = self.advance().clone();
        match token.kind {
            TokenKind::Identifier(name) => Some((name, token.span)),
            _ => {
                self.diagnostics.error(
                    Some(token.span),
                    message,
                    Some("un identifiant est requis ici"),
                );
                None
            }
        }
    }

    fn matches(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        self.peek().kind.same_variant(kind)
    }

    fn check_next(&self, kind: &TokenKind) -> bool {
        self.tokens
            .get(self.current + 1)
            .is_some_and(|token| token.kind.same_variant(kind))
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.peek().kind.same_variant(&TokenKind::Eof)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn error_here(&mut self, message: impl Into<String>, hint: Option<&str>) {
        self.diagnostics
            .error(Some(self.peek().span), message.into(), hint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(source: &str) -> Program {
        let tokens = Lexer::new(source)
            .tokenize()
            .expect("lexing should succeed");
        Parser::new(tokens)
            .parse_program()
            .expect("parsing should succeed")
    }

    #[test]
    fn parses_function_with_typed_return() {
        let program = parse(
            r#"
            fun add(a: Int32, b: Int32) -> Int32 {
                return a + b
            }
            "#,
        );

        assert_eq!(program.items.len(), 1);
        assert!(matches!(
            &program.items[0],
            Item::Declaration(Declaration::Function(function)) if function.name == "add"
        ));
    }

    #[test]
    fn parses_model_and_tensor_shape() {
        let program = parse(
            r#"
            model Tiny {
                weights: Tensor<Int8, shape=[784, 10]>

                fun forward(x: Tensor<Int8, shape=[1, 784]>) -> Tensor<Int8, shape=[1, 10]> {
                    return matmul(x, weights)
                }
            }
            "#,
        );

        assert!(matches!(
            &program.items[0],
            Item::Declaration(Declaration::Model(model)) if model.name == "Tiny"
        ));
    }

    #[test]
    fn parses_simple_class_with_empty_parent_slot() {
        let program = parse(
            r#"
            class Point () {
                x: Float32
                y: Float32

                fun norm() -> Float32 {
                    return x * x + y * y
                }
            }
            "#,
        );

        assert!(matches!(
            &program.items[0],
            Item::Declaration(Declaration::Class(class)) if class.name == "Point" && class.parent.is_none()
        ));
    }

    #[test]
    fn parses_class_with_parent() {
        let program = parse(
            r#"
            class TensorLayer (LayerBase) {
                name: String
            }
            "#,
        );

        assert!(matches!(
            &program.items[0],
            Item::Declaration(Declaration::Class(class)) if class.parent.as_deref() == Some("LayerBase")
        ));
    }

    #[test]
    fn parses_generic_call_expression() {
        let program = parse(
            r#"
            fun main() -> Void {
                x: Int8 = cast<Int8>(10)
            }
            "#,
        );

        assert_eq!(program.items.len(), 1);
    }
}
