use std::collections::HashMap;
use crate::ast::{Expr, Stmt, BinaryOp};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

pub struct Interpreter {
    environment: HashMap<String, Value>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            environment: HashMap::new(),
        }
    }
    
    pub fn eval_expr(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::Number(n) => Value::Number(*n),
            Expr::String(s) => Value::String(s.clone()),
            Expr::Boolean(b) => Value::Boolean(*b),
            Expr::Variable(name) => {
                self.environment
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Nil)
            }
            Expr::BinaryOp(left, op, right) => {
                let left_val = self.eval_expr(left);
                let right_val = self.eval_expr(right);
                
                match (left_val, right_val) {
                    (Value::Number(l), Value::Number(r)) => {
                        match op {
                            BinaryOp::Equal => Value::Boolean(l == r),
                            BinaryOp::NotEqual => Value::Boolean(l != r),
                            BinaryOp::LessThan => Value::Boolean(l < r),
                            BinaryOp::GreaterThan => Value::Boolean(l > r),
                            BinaryOp::Add => Value::Number(l + r),
                            BinaryOp::Subtract => Value::Number(l - r),
                            BinaryOp::Multiply => Value::Number(l * r),
                            BinaryOp::Divide => Value::Number(l / r),
                        }
                    }
                    (Value::String(l), Value::String(r)) => {
                        match op {
                            BinaryOp::Equal => Value::Boolean(l == r),
                            BinaryOp::NotEqual => Value::Boolean(l != r),
                            BinaryOp::Add => Value::String(format!("{}{}", l, r)),
                            _ => panic!("Cannot perform arithmetic on strings"),
                        }
                    }
                    (Value::String(l), Value::Number(r)) => {
                        match op {
                            BinaryOp::Add => Value::String(format!("{}{}", l, r)),
                            _ => panic!("Cannot perform this operation on string and number"),
                        }
                    }
                    (Value::Number(l), Value::String(r)) => {
                        match op {
                            BinaryOp::Add => Value::String(format!("{}{}", l, r)),
                            _ => panic!("Cannot perform this operation on number and string"),
                        }
                    }
                    _ => panic!("Cannot compare different types"),
                }
            }
        }
    }
    
    fn is_truthy(value: &Value) -> bool {
        match value {
            Value::Boolean(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::Nil => false,
        }
    }
    
    pub fn execute(&mut self, stmt: &Stmt) -> Option<Value> {
        match stmt {
            Stmt::Let(name, expr) => {
                let value = self.eval_expr(expr);
                self.environment.insert(name.clone(), value);
                None
            }
            Stmt::Print(expr) => {
                let value = self.eval_expr(expr);
                match value {
                    Value::Number(n) => println!("{}", n),
                    Value::String(s) => println!("{}", s),
                    Value::Boolean(b) => println!("{}", b),
                    Value::Nil => println!("nil"),
                }
                None
            }
            Stmt::If(condition, then_block, else_block) => {
                let condition_val = self.eval_expr(condition);
                let block = if Self::is_truthy(&condition_val) {
                    then_block
                } else if let Some(else_block) = else_block {
                    else_block
                } else {
                    &vec![]
                };
                
                for stmt in block {
                    self.execute(stmt);
                }
                None
            }
            Stmt::While(condition, block) => {
                while Self::is_truthy(&self.eval_expr(condition)) {
                    for stmt in block {
                        self.execute(stmt);
                    }
                }
                None
            }
            Stmt::Block(block) => {
                for stmt in block {
                    self.execute(stmt);
                }
                None
            }
            Stmt::Expression(expr) => {
                self.eval_expr(expr);
                None
            }
        }
    }
}
