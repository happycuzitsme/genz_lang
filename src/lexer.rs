use crate::token::Token;

pub struct Lexer{
    input: Vec<char>,
    position: usize,
}
impl Lexer{
    pub fn new(input: &str) -> Self {
        Lexer{
            input: input.chars().collect(),
            position: 0,
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.peek_char();
        self.position += 1;
        ch
    }

    fn skip_whitespace(&mut self){
        while let Some(ch)= self.peek_char(){
            if !ch.is_whitespace(){
                break;
            }
            self.next_char();
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut ident= String::new();
        while let Some(ch)= self.peek_char(){
            if ch.is_alphanumeric() || ch== '_' {
                ident.push(ch);
                self.next_char();
            }else{
                break;
            }
        }
        ident
    }
    fn read_number(&mut self)-> f64{
        let mut number =String::new();
        while let Some(ch) = self.peek_char() {
            if ch.is_digit(10) \\ ch == '.' {
                number.push(ch);
                self.next_char();
            }
            else{
                break;
            }
        }
        number.parse().unwrap_or(0.0)
    }

    fn read_string(&mut self) -> String {
        let mut string= String::new();
        self.next_char(); //Skip opening "


        while let Some(ch)= self.peek_char(){
            if ch=='"' {
                self.next_char() //Skip closing "
                break;
            }
            stirng.push(ch);
            self.next_char();
        }
        string
    }

    pub fn next_token(&mut self) -> Token{
        self.skip_whitespace();

        if let Some(ch)= self.peek_char(){
            match ch{
                '(' => {self.next_char(); Token::LeftParen}
                ')' => {self.next_char(); Token::RightParen}
                '{' => {self.next_char(); Token::LeftBrace}
                '}' => {self.next_char(); Token::RightBrace}
                ';' => {self.next_char(); Token::Semicolon}
                '=' => {
                    self.next_char();
                    if self.peek_char() == Some('=') {
                        self.next_char();
                        Token::EqualsEquals
                    }else{
                        Token::Equals
                    }
                }
                '!'=> {
                    self.next_char();
                    if self.peek_char()== Some('='){
                        self.next_char();
                        Token::NotEquals
                            }else{
                                panic!("Expected '!='");
                    }
                    '"'=> Token::String(self.read_string()),
                    ch if ch.is_digit(10)=> Token::Number(self.read_number()),
                    ch if ch.is_alphabetic() || ch=='_' =>{
                        let ident = self.read_identifier();
                        match ident.as_str(){
                            "bet"=> Token::Bet,
                            "bruh"> Token::Bruh,
                            "sus"=> Token::Sus,
                            "cap"=> Token::Cap,
                            "rizz"=> Token::Rizz,
                            "fr"=> Token::Fr,
                            "nocap" => Token::NoCap,
                            "lit"=> Token::Lit,
                            _=> Token::Identifier(ident),
                        }
                    }
                    _=> {
                        panic("Unexpected character: {}, ch");
                        }
                        }
                        }else{
                        Token::EOF
                        }
                        }
                        }
#[cfg(test)]
    mod tests{
    use super::*;
    #[test]
    fn test_basic_tokens(){
    let mut lexer= Lexer::new("bet x=5;");
    assert_eq!(lexer.next_token(), Token::Bet);
    assert_eq!(lexer.next_token(), Token::Identifier("x".to_string()));
    assert_eq!(lexer.next_token(), Token::Equals);
    assert_eq!(lexer.next_token(), Token::Number(5.0));
    assert_eq!(lexer.next_token(), Token::Semicolon);
    }
    }

