use crate::token::Token;
use crate::ast::{Expr, Stmt, BinaryOp};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, position: 0 }
    }
    
    fn peek(&self) -> Token {
        self.tokens.get(self.position).cloned().unwrap_or(Token::EOF)
    }
    
    fn next(&mut self) -> Token {
        let token = self.peek();
        self.position += 1;
        token
    }
    
    fn expect(&mut self, expected: Token) -> Token {
        let token = self.next();
        if token == expected {
            token
        } else {
            panic!("Expected {:?}, got {:?}", expected, token);
        }
    }
    
    pub fn parse_expression(&mut self) -> Expr {
        self.parse_or()
    }
    
    fn parse_or(&mut self) -> Expr {
        let mut expr = self.parse_and();
        
        while let Token::EqualsEquals | Token::NotEquals = self.peek() {
            let op = self.next();
            let right = self.parse_and();
            expr = match op {
                Token::EqualsEquals => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Equal,
                    Box::new(right)
                ),
                Token::NotEquals => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::NotEqual,
                    Box::new(right)
                ),
                _ => unreachable!(),
            };
        }
        expr
    }
    
    fn parse_and(&mut self) -> Expr {
        let mut expr = self.parse_comparison();
        
        while let Token::LessThan | Token::GreaterThan = self.peek() {
            let op = self.next();
            let right = self.parse_comparison();
            expr = match op {
                Token::LessThan => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::LessThan,
                    Box::new(right)
                ),
                Token::GreaterThan => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::GreaterThan,
                    Box::new(right)
                ),
                _ => unreachable!(),
            };
        }
        expr
    }
    
    fn parse_comparison(&mut self) -> Expr {
        self.parse_additive()
    }
    
    fn parse_additive(&mut self) -> Expr {
        let mut expr = self.parse_multiplicative();
        
        while let Token::Plus | Token::Minus = self.peek() {
            let op = self.next();
            let right = self.parse_multiplicative();
            expr = match op {
                Token::Plus => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Add,
                    Box::new(right)
                ),
                Token::Minus => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Subtract,
                    Box::new(right)
                ),
                _ => unreachable!(),
            };
        }
        expr
    }
    
    fn parse_multiplicative(&mut self) -> Expr {
        let mut expr = self.parse_primary();
        
        while let Token::Star | Token::Slash = self.peek() {
            let op = self.next();
            let right = self.parse_primary();
            expr = match op {
                Token::Star => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Multiply,
                    Box::new(right)
                ),
                Token::Slash => Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Divide,
                    Box::new(right)
                ),
                _ => unreachable!(),
            };
        }
        expr
    }
    
    fn parse_primary(&mut self) -> Expr {
        match self.peek() {
            Token::Number(n) => {
                self.next();
                Expr::Number(n)
            }
            Token::String(s) => {
                self.next();
                Expr::String(s)
            }
            Token::Fr => {
                self.next();
                Expr::Boolean(true)
            }
            Token::NoCap => {
                self.next();
                Expr::Boolean(false)
            }
            Token::Identifier(name) => {
                self.next();
                Expr::Variable(name)
            }
            Token::LeftParen => {
                self.next();
                let expr = self.parse_expression();
                self.expect(Token::RightParen);
                expr
            }
            _ => panic!("Unexpected token: {:?}", self.peek()),
        }
    }
    
    pub fn parse_statement(&mut self) -> Stmt {
        match self.peek() {
            Token::Bet => {
                self.next();
                let name = match self.next() {
                    Token::Identifier(name) => name,
                    _ => panic!("Expected identifier after 'bet'"),
                };
                self.expect(Token::Equals);
                let expr = self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Let(name, expr)
            }
            Token::Bruh => {
                self.next();
                let expr = self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Print(expr)
            }
            Token::Sus => {
                self.next();
                let condition = self.parse_expression();
                self.expect(Token::LeftBrace);
                let then_block = self.parse_block();
                self.expect(Token::RightBrace);
                
                let else_block = if self.peek() == Token::Cap {
                    self.next();
                    self.expect(Token::LeftBrace);
                    let block = self.parse_block();
                    self.expect(Token::RightBrace);
                    Some(block)
                } else {
                    None
                };
                
                Stmt::If(condition, then_block, else_block)
            }
            Token::Rizz => {
                self.next();
                let condition = self.parse_expression();
                self.expect(Token::LeftBrace);
                let block = self.parse_block();
                self.expect(Token::RightBrace);
                Stmt::While(condition, block)
            }
            Token::LeftBrace => {
                self.next();
                let block = self.parse_block();
                self.expect(Token::RightBrace);
                Stmt::Block(block)
            }
            _ => {
                let expr = self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Expression(expr)
            }
        }
    }
    
    pub fn parse_block(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();
        
        while self.peek() != Token::RightBrace && self.peek() != Token::EOF {
            statements.push(self.parse_statement());
        }
        
        statements
    }
    
    pub fn parse_program(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();
        
        while self.peek() != Token::EOF {
            statements.push(self.parse_statement());
        }
        
        statements
    }
}
