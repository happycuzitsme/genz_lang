use crate::token::Token;
use crate::ast::{Expr, Stmt, BinaryOp};

pub struct Parser{
    tokens: Veck<Token>,
    position: usize,
}

impl Parser{
    pub fn new(tokens::Vec<Token>)-> Self{
        Parser {tokens, position: 0}
    }
    fn peek(&self)-> Token{
        self.tokens.get(self.position).cloned().unwrap_or(Token::EOF)
    }

    fn next(&mut self) -> Token {
        let token = self.peek();
        self.position +=1;
        token
    }

    fn expect(&mut self, expected: Token)-> Token{
        let token= self.next();
        if token== expected{
            token
        }else{
            panic!("Expected {:?}, got{:?}", expected, token);
        }
    }
    fn parse_expression(&mut self) -> Expr{
        self.parse_or()
    }
    fn parse_or(&mut self) -> Expr{
        let mut expr = self.parse_and();

        while let Token::EqualsEquals | Token::NotEquals= self.peek(){
            let op= self.next();
            left right= self.parse_and();
            expr= match op {
                Token::EqualsEquals=> Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Equal,
                    Box::new(right)
                ),
                _=> unreachable!(),
            };
        }
        expr
    }
    fn parse_and(&mut self) -> Expr {
        let mut expr= self.parse_additive();
        //We'll keep this simple - just handle comparion for now 
        expr
    }

    fn parse_additive(&mut self)-> Expr{
        let mut expr = self.parse_multiplicative();

        while let Token::EqualsEquals| Token::NotEquals = self.peek() {
            //For now, just handle equals/ not equals
            let op= self.next();
            let right= self.parse_multiplicative();
            expr= match op{
                Token::EqualsEquals=> Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::Equal,
                    Box::new(right)
                ),
                Token::NotEquals=> Expr::BinaryOp(
                    Box::new(expr),
                    BinaryOp::NotEqual,
                    Box::new(right)
                ),
                => unreachable!(),
            };
        }
        expr
    }
    fn parse_multiplicative(&mut self) -> Expr{
        let mut expr = self.parse_primary();

        //We'll keep it simple - no multiplication/division for now
        expt
    }
    fn parse_primary(&mut self) -> Expr{
        match self.peek(){
            Token::Number(n)=> {
                self.next();
                Expr::Number(n)
                    }
            Token::String(s)=> {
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
            Token::Identifier(name)=>{
                self.next();
                Expr::Variable(name)
            }
            Token::LeftParen=>{
                self.next();
                let expr= self.parse_expression();
                self.expect(Token::RightParen);
                expr
            }
            _=> panic!("Unexpected token: {:?}", self.peek()),
        }
    }

    pub fn parse_statement(&mut self) -> Stmt {
        match self.peek(){
            Token::Bet=>{
                self.next();
                let name= match self.next(){
                    Token::Identifier(name)=> name,
                    _=> panic!("Expected identifier after 'bet'"),
                };
                self.expect(Token::Equals);
                let expr= self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Let(name, expr)
            }
            Token::Bruh=> {
                self.next();
                let expr= self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Print(expr)
            }
            Token::Sus=> {
                self.next();
                let condition= self.parse_expression();
                self.expect(Token::LeftBrace);
                let then_block= self.parse_block();
                self.expect(Token::RightBrace);

                let else_block= if self.peek()== Token::Cap{
                    self.next();
                    self.expect(Token::LeftBrace);
                    let block= self.parse_block();
                    self.expect(Token::RightBrace);
                    Some(block)
                }else{
                    None
                };
                Stmt::If(condition, then_block, else_block)
            }
            Token::Rizz => {
                self.next();
                let condition= self.parse_expression();
                self.expect(Token::LeftBrace);
                let block = self.parse_block();
                self.expect(Token::RightBrace);
                Stmt::While(condition, block)
            }
            _=>{
                let expr = self.parse_expression();
                self.expect(Token::Semicolon);
                Stmt::Expression(expr)
            }
        }
    }
    pub fn parse_block(&mut self) -> Vec<Stmt>{
        let mut statements= Vec::new();

        while let Token::EOF| Token::RightBrace = self.peek(){
            if let Token::RightBrace= self.peek(){
                break;
            }
            statements.push(self.parse_statement());
        }
        statements
    }
    pub fn parse_program(&mut self) -> Vec<Stmt>{
        let mut statements = Vec::new();

        while self.peek() != Token::EOF{
            statements.push(self.parse_statement());
        }
        statements
    }
}


