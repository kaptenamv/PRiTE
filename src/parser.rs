use crate::ast::{BinOp, Expr, Stmt, UnOp};
use crate::error::PriteError;
use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, PriteError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        while !self.is_eof() {
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(stmts)
    }

    fn statement(&mut self) -> Result<Stmt, PriteError> {
        match self.peek().cloned() {
            Some(Token::Let) => {
                self.advance();
                let name = match self.advance() {
                    Token::Ident(n) => n,
                    _ => {
                        return Err(PriteError::new(
                            "expected variable name after 'let'",
                            "write 'let name = value'",
                        ))
                    }
                };
                if !matches!(self.peek(), Some(Token::Assign)) {
                    return Err(PriteError::new(
                        "expected '=' after variable name",
                        "write 'let name = value'",
                    ));
                }
                self.advance();
                let value = self.expr()?;
                Ok(Stmt::Let { name, value })
            }
            Some(Token::Print) => {
                self.advance();
                let e = self.expr()?;
                Ok(Stmt::Print(e))
            }
            Some(Token::If) => {
                self.advance();
                let cond = self.expr()?;
                self.expect_lbrace("if condition", "write 'if cond { ... }'")?;
                let then_branch = self.block()?;
                let else_branch = if matches!(self.peek(), Some(Token::Else)) {
                    self.advance();
                    self.expect_lbrace("else", "write 'else { ... }'")?;
                    Some(self.block()?)
                } else {
                    None
                };
                Ok(Stmt::If {
                    cond,
                    then_branch,
                    else_branch,
                })
            }
            Some(Token::While) => {
                self.advance();
                let cond = self.expr()?;
                self.expect_lbrace("while condition", "write 'while cond { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::While { cond, body })
            }
            Some(Token::For) => {
                self.advance();
                let var = match self.advance() {
                    Token::Ident(n) => n,
                    _ => {
                        return Err(PriteError::new(
                            "expected variable name after 'for'",
                            "write 'for i in range(5) { ... }'",
                        ))
                    }
                };
                match self.advance() {
                    Token::In => {}
                    _ => {
                        return Err(PriteError::new(
                            "expected 'in' after loop variable",
                            "write 'for i in range(5) { ... }'",
                        ))
                    }
                }
                let iter = self.expr()?;
                self.expect_lbrace("for loop", "write 'for i in range(5) { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::For { var, iter, body })
            }
            Some(Token::Play) => {
                self.advance();
                if matches!(self.peek(), Some(Token::Sound)) {
                    self.advance();
                }
                let sound = self.expr()?;
                Ok(Stmt::Play { sound })
            }
            Some(Token::Spawn) => {
                self.advance();
                if matches!(self.peek(), Some(Token::Particles)) {
                    self.advance();
                }
                let count = self.expr()?;
                if matches!(self.peek(), Some(Token::At)) {
                    self.advance();
                }
                let x = self.expr()?;
                let y = self.expr()?;
                let effect = if matches!(self.peek(), Some(Token::Str(_))) {
                    Some(self.expr()?)
                } else {
                    None
                };
                Ok(Stmt::Particles { count, x, y, effect })
            }
            Some(Token::Window) => {
                self.advance();
                let width = self.expr()?;
                let height = self.expr()?;
                let title = if matches!(self.peek(), Some(Token::Str(_))) {
                    Some(self.expr()?)
                } else {
                    None
                };
                self.expect_lbrace("window", "write 'window w h { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Window { width, height, title, body })
            }
            Some(Token::Clear) => {
                self.advance();
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Clear { r, g, b })
            }
            Some(Token::Rect) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let w = self.expr()?;
                let h = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Rect { x, y, w, h, r, g, b })
            }
            Some(Token::Circle) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let radius = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Circle { x, y, radius, r, g, b })
            }
            Some(Token::Line) => {
                self.advance();
                let x1 = self.expr()?;
                let y1 = self.expr()?;
                let x2 = self.expr()?;
                let y2 = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Line { x1, y1, x2, y2, r, g, b })
            }
            Some(Token::Pixel) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Pixel { x, y, r, g, b })
            }
            Some(Token::Make) => {
                self.advance();
                match self.peek().cloned() {
                    Some(Token::Website) => {
                        self.advance();
                        let title = self.expr()?;
                        self.expect_lbrace("website", "write 'make website \"Title\" { ... }'")?;
                        let body = self.block()?;
                        Ok(Stmt::Website { title, body })
                    }
                    Some(Token::Shop) => {
                        self.advance();
                        self.expect_lbrace("shop", "write 'make shop { ... }'")?;
                        let body = self.block()?;
                        Ok(Stmt::Shop { body })
                    }
                    Some(Token::Blog) => {
                        self.advance();
                        self.expect_lbrace("blog", "write 'make blog { ... }'")?;
                        let body = self.block()?;
                        Ok(Stmt::Blog { body })
                    }
                    Some(Token::Portfolio) => {
                        self.advance();
                        self.expect_lbrace("portfolio", "write 'make portfolio { ... }'")?;
                        let body = self.block()?;
                        Ok(Stmt::Portfolio { body })
                    }
                    Some(Token::App) => {
                        self.advance();
                        match self.peek().cloned() {
                            Some(Token::Mobile) => {
                                self.advance();
                                self.expect_lbrace("app", "write 'make app mobile { ... }'")?;
                                let body = self.block()?;
                                Ok(Stmt::MobileApp { body })
                            }
                            Some(Token::Desktop) => {
                                self.advance();
                                self.expect_lbrace("app", "write 'make app desktop { ... }'")?;
                                let body = self.block()?;
                                Ok(Stmt::DesktopApp { body })
                            }
                            _ => Err(PriteError::new("expected mobile or desktop after app", "write 'make app mobile { ... }'")),
                        }
                    }
                    _ => Err(PriteError::new("expected website, shop, blog, or portfolio after make", "write 'make website \"Title\" { ... }'")),
                }
            }
            Some(Token::Website) => {
                self.advance();
                let title = self.expr()?;
                self.expect_lbrace("website", "write 'website \"Title\" { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Website { title, body })
            }
            Some(Token::Page) => {
                self.advance();
                let name = self.expr()?;
                self.expect_lbrace("page", "write 'page \"Home\" { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Page { name, body })
            }
            Some(Token::Text) => {
                self.advance();
                let content = self.expr()?;
                Ok(Stmt::Text { content })
            }
            Some(Token::Model3D) => {
                self.advance();
                let name = self.expr()?;
                let color = if matches!(self.peek(), Some(Token::Str(_))) {
                    Some(self.expr()?)
                } else { None };
                Ok(Stmt::Model3D { name, color })
            }
            Some(Token::Button) => {
                self.advance();
                let label = self.expr()?;
                let url = if matches!(self.peek(), Some(Token::Str(_)) | Some(Token::Ident(_)) | Some(Token::LParen) | Some(Token::Number(_))) && !matches!(self.peek(), Some(Token::Newline) | Some(Token::RBrace) | Some(Token::Eof)) {
                    Some(self.expr()?)
                } else {
                    None
                };
                Ok(Stmt::Button { label, url })
            }
            Some(Token::Image) => {
                self.advance();
                let src = self.expr()?;
                let alt = if matches!(self.peek(), Some(Token::Str(_)) | Some(Token::Ident(_)) | Some(Token::LParen) | Some(Token::Number(_))) && !matches!(self.peek(), Some(Token::Newline) | Some(Token::RBrace) | Some(Token::Eof)) {
                    Some(self.expr()?)
                } else {
                    None
                };
                Ok(Stmt::Image { src, alt })
            }
            Some(Token::Link) => {
                self.advance();
                let label = self.expr()?;
                let url = self.expr()?;
                Ok(Stmt::Link { label, url })
            }
            Some(Token::Shop) => {
                self.advance();
                self.expect_lbrace("shop", "write 'shop { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Shop { body })
            }
            Some(Token::Product) => {
                self.advance();
                let name = self.expr()?;
                // optional price
                let price = if matches!(self.peek(), Some(Token::Price)) {
                    self.advance();
                    self.expr()?
                } else {
                    self.expr()?
                };
                Ok(Stmt::Product { name, price })
            }
            Some(Token::Cart) => {
                self.advance();
                Ok(Stmt::Cart)
            }
            Some(Token::Buy) => {
                self.advance();
                let label = if matches!(self.peek(), Some(Token::Str(_)) | Some(Token::Ident(_)) | Some(Token::LParen) | Some(Token::Number(_))) && !matches!(self.peek(), Some(Token::Newline) | Some(Token::RBrace) | Some(Token::Eof)) {
                    Some(self.expr()?)
                } else {
                    None
                };
                Ok(Stmt::Buy { label })
            }
            Some(Token::Blog) => {
                self.advance();
                self.expect_lbrace("blog", "write 'blog { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Blog { body })
            }
            Some(Token::Post) => {
                self.advance();
                let title = self.expr()?;
                let content = self.expr()?;
                Ok(Stmt::Post { title, content })
            }
            Some(Token::Portfolio) => {
                self.advance();
                self.expect_lbrace("portfolio", "write 'portfolio { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Portfolio { body })
            }
            Some(Token::Gallery) => {
                self.advance();
                self.expect_lbrace("gallery", "write 'gallery { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Gallery { body })
            }
            Some(Token::Color) => {
                self.advance();
                let value = self.expr()?;
                Ok(Stmt::Color { value })
            }
            Some(Token::Background) => {
                self.advance();
                let value = self.expr()?;
                Ok(Stmt::Background { value })
            }
            Some(Token::Font) => {
                self.advance();
                let value = self.expr()?;
                Ok(Stmt::Font { value })
            }
            Some(Token::Style) => {
                self.advance();
                self.expect_lbrace("style", "write 'style { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Style { body })
            }
            Some(Token::Serve) | Some(Token::Server) => {
                self.advance();
                let port = if matches!(self.peek(), Some(Token::Number(_))) {
                    self.expr()?
                } else {
                    Expr::Number(8080.0)
                };
                Ok(Stmt::Serve { port })
            }
            Some(Token::World3D) => {
                self.advance();
                let width = self.expr()?;
                let height = self.expr()?;
                self.expect_lbrace("world3d", "write 'world3d w h { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::World3D { width, height, body })
            }
            Some(Token::Cube) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let z = self.expr()?;
                let size = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Cube3D { x, y, z, size, r, g, b })
            }
            Some(Token::Sphere) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let z = self.expr()?;
                let radius = self.expr()?;
                let r = self.expr()?;
                let g = self.expr()?;
                let b = self.expr()?;
                Ok(Stmt::Sphere3D { x, y, z, radius, r, g, b })
            }
            Some(Token::Ground) => {
                self.advance();
                Ok(Stmt::Ground3D)
            }
            Some(Token::Place) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let z = self.expr()?;
                Ok(Stmt::Place3D { x, y, z })
            }
            Some(Token::Break) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let z = self.expr()?;
                Ok(Stmt::Break3D { x, y, z })
            }
            Some(Token::Player3D) => {
                self.advance();
                let x = self.expr()?;
                let y = self.expr()?;
                let z = self.expr()?;
                Ok(Stmt::Player3D { x, y, z })
            }
            Some(Token::Move3D) => {
                self.advance();
                let speed = self.expr()?;
                Ok(Stmt::Move3D { speed })
            }
            Some(Token::Jump) => {
                self.advance();
                let strength = self.expr()?;
                Ok(Stmt::Jump3D { strength })
            }
            Some(Token::Alert) => {
                self.advance();
                let message = self.expr()?;
                Ok(Stmt::AlertWeb { message })
            }
            Some(Token::Toggle) => {
                self.advance();
                let target = self.expr()?;
                Ok(Stmt::ToggleWeb { target })
            }
            Some(Token::OnClick) => {
                self.advance();
                let target = self.expr()?;
                let code = self.expr()?;
                Ok(Stmt::OnClickWeb { target, code })
            }
            Some(Token::OnHover) => {
                self.advance();
                let target = self.expr()?;
                let color = self.expr()?;
                Ok(Stmt::OnHoverWeb { target, color })
            }
            Some(Token::Field) => {
                self.advance();
                let placeholder = self.expr()?;
                let target = if matches!(self.peek(), Some(Token::Str(_)) | Some(Token::Ident(_)) | Some(Token::LParen) | Some(Token::Number(_))) && !matches!(self.peek(), Some(Token::Newline) | Some(Token::RBrace) | Some(Token::Eof)) {
                    Some(self.expr()?)
                } else {
                    None
                };
                Ok(Stmt::FieldWeb { placeholder, target })
            }
            Some(Token::Ai) => {
                self.advance();
                match self.peek() {
                    Some(Token::Ident(s)) if s == "chat" => {
                        self.advance();
                        let prompt = self.expr()?;
                        Ok(Stmt::AiChat { prompt })
                    }
                    Some(Token::Ident(s)) if s == "generate" => {
                        self.advance();
                        let topic = self.expr()?;
                        Ok(Stmt::AiGenerate { topic })
                    }
                    Some(Token::Ident(s)) if s == "help" => {
                        self.advance();
                        let code = self.expr()?;
                        Ok(Stmt::AiHelp { code })
                    }
                    _ => Err(PriteError::new("expected ai chat, generate, or help", "write 'ai chat \"...\"'")),
                }
            }
            Some(Token::Save) => {
                // save data key value  (save data ...)
                self.advance();
                if matches!(self.peek(), Some(Token::Data)) {
                    self.advance();
                    let key = self.expr()?;
                    let value = self.expr()?;
                    Ok(Stmt::SaveData { key, value })
                } else {
                    let path = self.expr()?;
                    Ok(Stmt::Save { path })
                }
            }
            Some(Token::Load) => {
                self.advance();
                if matches!(self.peek(), Some(Token::Data)) {
                    self.advance();
                    let key = self.expr()?;
                    Ok(Stmt::LoadData { key })
                } else {
                    let path = self.expr()?;
                    Ok(Stmt::Load { path })
                }
            }
            Some(Token::Table) => {
                self.advance();
                let name = self.expr()?;
                Ok(Stmt::Table { name })
            }
            Some(Token::Host) => {
                self.advance();
                let port = self.expr()?;
                Ok(Stmt::HostNet { port })
            }
            Some(Token::Join) => {
                self.advance();
                let ip = self.expr()?;
                let port = self.expr()?;
                Ok(Stmt::JoinNet { ip, port })
            }
            Some(Token::Send) => {
                self.advance();
                let message = self.expr()?;
                Ok(Stmt::SendNet { message })
            }
            Some(Token::Gamepad) => {
                self.advance();
                Ok(Stmt::Gamepad {})
            }
            Some(Token::Video) => {
                self.advance();
                let path = self.expr()?;
                Ok(Stmt::Video { path })
            }
            Some(Token::Camera) => {
                self.advance();
                Ok(Stmt::Camera {})
            }
            Some(Token::Func) => {
                self.advance();
                let name = match self.advance() {
                    Token::Ident(n) => n,
                    _ => {
                        return Err(PriteError::new(
                            "expected function name after 'func'",
                            "write 'func name { ... }'",
                        ))
                    }
                };
                // optional params
                let mut params = Vec::new();
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.advance();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            match self.advance() {
                                Token::Ident(p) => params.push(p),
                                _ => {
                                    return Err(PriteError::new(
                                        "expected parameter name",
                                        "write 'func name(a, b) { ... }'",
                                    ))
                                }
                            }
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.advance();
                                continue;
                            }
                            break;
                        }
                    }
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        return Err(PriteError::new(
                            "expected ')' after parameters",
                            "close the parameter list",
                        ));
                    }
                    self.advance();
                }
                self.expect_lbrace("function", "write 'func name { ... }'")?;
                let body = self.block()?;
                Ok(Stmt::Func { name, params, body })
            }
            _ => {
                let e = self.expr()?;
                Ok(Stmt::Expr(e))
            }
        }
    }

    fn block(&mut self) -> Result<Vec<Stmt>, PriteError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek(), Some(Token::RBrace) | Some(Token::Eof)) {
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        if !matches!(self.peek(), Some(Token::RBrace)) {
            return Err(PriteError::new(
                "expected '}' to close block",
                "add a closing '}'",
            ));
        }
        self.advance();
        Ok(stmts)
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Some(Token::Newline)) {
            self.advance();
        }
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek(), Some(Token::Eof))
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Token {
        let t = self.tokens.get(self.pos).cloned().unwrap_or(Token::Eof);
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn expect_lbrace(&mut self, ctx: &str, hint: &str) -> Result<(), PriteError> {
        if matches!(self.peek(), Some(Token::LBrace)) {
            self.advance();
            Ok(())
        } else {
            Err(PriteError::new(
                format!("expected '{{' after {}", ctx),
                hint.to_string(),
            ))
        }
    }

    fn expr(&mut self) -> Result<Expr, PriteError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expr, PriteError> {
        let mut left = self.comparison()?;
        loop {
            let op = match self.peek() {
                Some(Token::EqEq) => BinOp::Eq,
                Some(Token::NotEq) => BinOp::Ne,
                _ => break,
            };
            self.advance();
            let right = self.comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, PriteError> {
        let mut left = self.additive()?;
        loop {
            let op = match self.peek() {
                Some(Token::Lt) => BinOp::Lt,
                Some(Token::Gt) => BinOp::Gt,
                Some(Token::LtEq) => BinOp::Le,
                Some(Token::GtEq) => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.additive()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn additive(&mut self) -> Result<Expr, PriteError> {
        let mut left = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => BinOp::Add,
                Some(Token::Minus) => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.multiplicative()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> Result<Expr, PriteError> {
        let mut left = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => BinOp::Mul,
                Some(Token::Slash) => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, PriteError> {
        match self.peek().cloned() {
            Some(Token::Minus) => {
                self.advance();
                let e = self.unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(e),
                })
            }
            Some(Token::Ident(s)) if s == "not" => {
                self.advance();
                let e = self.unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Not,
                    expr: Box::new(e),
                })
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<Expr, PriteError> {
        let mut base = match self.advance() {
            Token::Number(n) => Expr::Number(n),
            Token::Str(s) => Expr::Str(s),
            Token::True => Expr::Bool(true),
            Token::False => Expr::Bool(false),
            Token::Input => {
                let prompt = if matches!(
                    self.peek(),
                    Some(Token::Newline)
                        | Some(Token::RParen)
                        | Some(Token::RBrace)
                        | Some(Token::RBracket)
                        | Some(Token::Comma)
                        | Some(Token::Eof)
                ) {
                    None
                } else {
                    Some(Box::new(self.expr()?))
                };
                Expr::Input(prompt)
            }
            Token::Ident(name) => Expr::Var(name),
            Token::LParen => {
                let e = self.expr()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err(PriteError::new(
                        "expected ')' after expression",
                        "close the parenthesis",
                    ));
                }
                self.advance();
                e
            }
            Token::LBracket => {
                self.skip_newlines();
                let mut items = Vec::new();
                while !matches!(self.peek(), Some(Token::RBracket) | Some(Token::Eof)) {
                    items.push(self.expr()?);
                    self.skip_newlines();
                    while matches!(self.peek(), Some(Token::Comma) | Some(Token::Newline)) {
                        self.advance();
                        self.skip_newlines();
                    }
                }
                if !matches!(self.peek(), Some(Token::RBracket)) {
                    return Err(PriteError::new(
                        "expected ']' to close list",
                        "add a closing ']'",
                    ));
                }
                self.advance();
                Expr::List(items)
            }
            other => {
                return Err(PriteError::new(
                    format!("unexpected token {:?}", other),
                    "check the expression syntax",
                ))
            }
        };

        // postfix: calls and indexing
        loop {
            if matches!(self.peek(), Some(Token::LParen)) {
                if let Expr::Var(name) = base {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.expr()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.advance();
                                continue;
                            }
                            break;
                        }
                    }
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        return Err(PriteError::new(
                            "expected ')' after arguments",
                            "close the call",
                        ));
                    }
                    self.advance();
                    base = Expr::Call { name, args };
                } else {
                    break;
                }
            } else if matches!(self.peek(), Some(Token::LBracket)) {
                self.advance();
                let idx = self.expr()?;
                if !matches!(self.peek(), Some(Token::RBracket)) {
                    return Err(PriteError::new(
                        "expected ']' after index",
                        "close the brackets",
                    ));
                }
                self.advance();
                base = Expr::Index {
                    list: Box::new(base),
                    index: Box::new(idx),
                };
            } else {
                break;
            }
        }
        Ok(base)
    }
}
