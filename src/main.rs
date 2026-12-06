use std::fmt;


fn main()
{
	run("?*&:".to_string());
}

fn run(source: String)
{
	let mut scanner = Scanner::new(source);
	let tokens = scanner.scan_tokens();

	for token in tokens
	{
		println!("{token}");
	}
}

#[derive(Debug, Clone)]
pub struct Token
{
	pub token_type	: TokenType,
	pub lexeme		: String, 
	pub literal		: Option<Literal>,
	pub line		: usize,
}

struct Scanner
{
	source	: String,
	tokens	: Vec<Token>,
	current	: usize,
	line 	: usize,
	start	: usize,
}

#[derive(Debug, Clone)]
pub enum Literal
{
	Number(f64),
	Str(String),
	Boolean(bool),
	Nil,
}


#[derive(Debug, Clone)]
enum TokenType
{
	QUESTION, STAR, AMPER, COLON, EOF
}

impl Scanner
{
	fn new(source: String) -> Self
	{
		Scanner
		{
			source,
			tokens: Vec::new(),
			current	: 0,
			line	: 1,
			start	: 0,
		}
	}
	fn scan_tokens(&mut self) -> Vec<Token>
	{
		while !self.is_at_end()
		{
			self.start = self.current;
			self.scan_token();
		}
		self.tokens.push(Token::new(TokenType::EOF, "".to_string(), None, self.line));
		std::mem::take(&mut self.tokens)
	}
	fn scan_token(&mut self)
	{
		let c = self.advance();
		match c 
		{
			'?' => self.add_token(TokenType::QUESTION, None),
			'*' => self.add_token(TokenType::STAR, None),
			'&' => self.add_token(TokenType::AMPER, None),
			':' => self.add_token(TokenType::COLON, None),
			_ => {}
		}
	}
	fn advance(&mut self) -> char 
	{
		let c = self.source.as_bytes()[self.current] as char;
		self.current += 1;
		c
	}
	fn add_token(&mut self, token_type: TokenType, literal: Option<Literal>)
	{
		let text = &self.source[self.start..self.current];
		self.tokens.push(Token::new(token_type, text.to_string(), literal, self.line));
	}
	fn is_at_end(&self) -> bool
	{
		self.current >= self.source.len()
	}

}
impl Token
{
	fn new(token_type: TokenType, lexeme: String, literal: Option<Literal>, line: usize) -> Self
	{
		Token
		{
			token_type, lexeme, literal, line,
		}
	}

}
impl fmt::Display for Token
{
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
	{
		write!(f, "{:?} {} {:?}", self.token_type, self.lexeme, self.literal)
	}
}
