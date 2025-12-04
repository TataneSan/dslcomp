use crate::diagnostic::Diagnostic;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Ident(String),
    UnaryMinus(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Index {
        base: Box<Expr>,
        indices: Vec<Expr>,
    },
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

pub fn parse_expression(source: &str, line: usize) -> Result<Expr, Diagnostic> {
    let mut parser = Parser::new(source, line)?;
    let expr = parser.parse_expr()?;
    if parser.current().kind != TokenKind::Eof {
        return Err(parser.error("unexpected trailing tokens in expression"));
    }
    Ok(expr)
}

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    pos: usize,
}

struct Lexer<'a> {
    source: &'a str,
    chars: Vec<char>,
    pos: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.chars().collect(),
            pos: 0,
        }
    }

    fn tokenize(mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c.is_whitespace() {
                self.pos += 1;
                continue;
            }

            let start = self.pos;
            let kind = match c {
                '+' => {
                    self.pos += 1;
                    TokenKind::Plus
                }
                '-' => {
                    self.pos += 1;
                    TokenKind::Minus
                }
                '*' => {
                    self.pos += 1;
                    TokenKind::Star
                }
                '/' => {
                    self.pos += 1;
                    TokenKind::Slash
                }
                '(' => {
                    self.pos += 1;
                    TokenKind::LParen
                }
                ')' => {
                    self.pos += 1;
                    TokenKind::RParen
                }
                '[' => {
                    self.pos += 1;
                    TokenKind::LBracket
                }
                ']' => {
                    self.pos += 1;
                    TokenKind::RBracket
                }
                ',' => {
                    self.pos += 1;
                    TokenKind::Comma
                }
                _ if c.is_ascii_digit() || c == '.' => self.lex_number()?,
                _ if is_ident_start(c) => self.lex_ident(),
                _ => {
                    return Err(format!(
                        "invalid token '{}' at position {} in expression '{}': only numbers, identifiers and + - * / () [] , are supported",
                        c, start, self.source
                    ));
                }
            };

            tokens.push(Token { kind, pos: start });
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            pos: self.chars.len(),
        });

        Ok(tokens)
    }

    fn lex_number(&mut self) -> Result<TokenKind, String> {
        let start = self.pos;
        let mut saw_dot = false;

        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c == '.' {
                if saw_dot {
                    break;
                }
                saw_dot = true;
                self.pos += 1;
                continue;
            }
            if !c.is_ascii_digit() {
                break;
            }
            self.pos += 1;
        }

        if self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c == 'e' || c == 'E' {
                self.pos += 1;
                if self.pos < self.chars.len()
                    && (self.chars[self.pos] == '+' || self.chars[self.pos] == '-')
                {
                    self.pos += 1;
                }
                let exp_start = self.pos;
                while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
                if exp_start == self.pos {
                    return Err(format!("invalid scientific notation at position {start}"));
                }
            }
        }

        let raw: String = self.chars[start..self.pos].iter().collect();
        let value = raw
            .parse::<f64>()
            .map_err(|_| format!("invalid number literal '{raw}' at position {start}"))?;
        Ok(TokenKind::Number(value))
    }

    fn lex_ident(&mut self) -> TokenKind {
        let start = self.pos;
        self.pos += 1;
        while self.pos < self.chars.len() && is_ident_continue(self.chars[self.pos]) {
            self.pos += 1;
        }
        let ident: String = self.chars[start..self.pos].iter().collect();
        TokenKind::Ident(ident)
    }
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

struct Parser {
    line: usize,
    tokens: Vec<Token>,
    idx: usize,
}

impl Parser {
    fn new(source: &str, line: usize) -> Result<Self, Diagnostic> {
        let tokens = Lexer::new(source)
            .tokenize()
            .map_err(|msg| Diagnostic::new(line, msg))?;
        Ok(Self {
            line,
            tokens,
            idx: 0,
        })
    }

    fn current(&self) -> &Token {
        &self.tokens[self.idx]
    }

    fn bump(&mut self) {
        if self.idx + 1 < self.tokens.len() {
            self.idx += 1;
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_add_sub()
    }

    fn parse_add_sub(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_mul_div()?;

        loop {
            let op = match self.current().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let right = self.parse_mul_div()?;
            expr = Expr::Binary {
                op,
                left: Box::new(expr),
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_mul_div(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_unary()?;

        loop {
            let op = match self.current().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.bump();
            let right = self.parse_unary()?;
            expr = Expr::Binary {
                op,
                left: Box::new(expr),
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        if self.current().kind == TokenKind::Minus {
            self.bump();
            let inner = self.parse_unary()?;
            return Ok(Expr::UnaryMinus(Box::new(inner)));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_primary()?;

        loop {
            match &self.current().kind {
                TokenKind::LParen => {
                    self.bump();
                    let mut args = Vec::new();
                    if self.current().kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.current().kind == TokenKind::Comma {
                                self.bump();
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "expected ')' after function call")?;

                    let name = match expr {
                        Expr::Ident(name) => name,
                        _ => {
                            return Err(self.error(
                                "function call must be applied to an identifier (e.g. laplacian(T))",
                            ))
                        }
                    };

                    expr = Expr::Call { name, args };
                }
                TokenKind::LBracket => {
                    self.bump();
                    let mut indices = Vec::new();
                    if self.current().kind != TokenKind::RBracket {
                        loop {
                            indices.push(self.parse_expr()?);
                            if self.current().kind == TokenKind::Comma {
                                self.bump();
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect(TokenKind::RBracket, "expected ']' after indexing")?;
                    expr = Expr::Index {
                        base: Box::new(expr),
                        indices,
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Number(value) => {
                self.bump();
                Ok(Expr::Number(value))
            }
            TokenKind::Ident(name) => {
                self.bump();
                Ok(Expr::Ident(name))
            }
            TokenKind::LParen => {
                self.bump();
                let inner = self.parse_expr()?;
                self.expect(TokenKind::RParen, "expected ')' after parenthesized expression")?;
                Ok(inner)
            }
            _ => Err(self.error(&format!(
                "unexpected token '{}' in expression",
                self.describe_token(&token.kind)
            ))),
        }
    }

    fn expect(&mut self, expected: TokenKind, msg: &str) -> Result<(), Diagnostic> {
        if self.current().kind == expected {
            self.bump();
            Ok(())
        } else {
            Err(self.error(msg))
        }
    }

    fn describe_token(&self, kind: &TokenKind) -> String {
        match kind {
            TokenKind::Number(v) => format!("number({v})"),
            TokenKind::Ident(s) => format!("identifier({s})"),
            TokenKind::Plus => "+".to_string(),
            TokenKind::Minus => "-".to_string(),
            TokenKind::Star => "*".to_string(),
            TokenKind::Slash => "/".to_string(),
            TokenKind::LParen => "(".to_string(),
            TokenKind::RParen => ")".to_string(),
            TokenKind::LBracket => "[".to_string(),
            TokenKind::RBracket => "]".to_string(),
            TokenKind::Comma => ",".to_string(),
            TokenKind::Eof => "<eof>".to_string(),
        }
    }

    fn error(&self, msg: &str) -> Diagnostic {
        let pos = self.current().pos;
        Diagnostic::new(self.line, format!("{msg} at column {}", pos + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_expression, BinOp, Expr};

    #[test]
    fn parses_nested_expression() {
        let expr = parse_expression("T[x+1, y] + dt * alpha", 12).expect("must parse");
        match expr {
            Expr::Binary { op: BinOp::Add, .. } => {}
            _ => panic!("unexpected root expression"),
        }
    }

    #[test]
    fn parses_call_and_index() {
        let expr = parse_expression("laplacian(T)[x, y]", 1).expect("must parse");
        match expr {
            Expr::Index { .. } => {}
            _ => panic!("expected indexed expression"),
        }
    }
}
