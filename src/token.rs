#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    //Keywords (Gen-Z slang)
    Bet, //let
    Bruh, //print
    Sus, //if
    Cap, // else
    Rizz, //while
    Fr, //true
    NoCap, //false
    Lit, //return
         
    //Symbols
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Equals,
    EqualsEquals,
    NotEquals,
    Semicolon,
    Plus,
    Minus,
    Star,
    Slash,
    LessThan,
    GreaterThan,

    //Literal
    Identifier(String),
    Number(f64),
    String(String),
    //End of file
    EOF,
}

