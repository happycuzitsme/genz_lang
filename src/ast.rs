#[derive(Debug, Clone, PartialEq)]
pub enum Expr{
    Number(f64),
    String(String),
    Boolean(bool),
    Variable(String),
    BinaryOp(Box<Expr>, BinaryOp, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp{
    Add,
    Subtract,
    Multiply,
    Divide,
    Equal,
    NotEqual,
    LessThan,
    GreaterThan,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let(String, Expr),
    Print(Expr),
    If(Expr, Vec<Stmt>, Option<Vec<Stmt>>),
    While(Expr, Vec<Stmt>),
    Block(Vec<Stmt>),
    Expression(Expr),
}

