mod parser;

use std::{iter::Peekable, marker::PhantomData};

use itertools::Itertools;
use parser::Parser;

use crate::parser::{Apply, Seq, TransformToken, Value};

#[derive(Debug, PartialEq, Clone, Copy)]
enum CalculatorToken {
    Number(i32),
    Add,
    Subtract,
    Multiply,
    Divide,
    LParen,
    RParen,
    Whitespace,
    Semicolon,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum CalculatorTokenizerError {
    UnexpectedToken(char),
    UnexpectedEof,
}

struct CalculatorTokenizer {}
impl Parser for CalculatorTokenizer {
    type Input = char;
    type Output = CalculatorToken;
    type Error = CalculatorTokenizerError;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        use CalculatorToken as T;
        let tok = match i.next().ok_or(CalculatorTokenizerError::UnexpectedEof)? {
            '+' => T::Add,
            '-' => T::Subtract,
            '*' => T::Multiply,
            '/' => T::Divide,
            '(' => T::LParen,
            ')' => T::RParen,
            ' ' => T::Whitespace,
            ';' => T::Semicolon,
            c if c.is_ascii_digit() => {
                let mut s = String::new();
                s.push(c);
                s.extend(i.peeking_take_while(|p| p.is_ascii_digit()));

                return Ok(T::Number(s.parse().unwrap()));
            }
            t => return Err(CalculatorTokenizerError::UnexpectedToken(t)),
        };

        Ok(tok)
    }
}

#[derive(Debug, Clone, Copy)]
enum CalculatorParserError {
    TokenizerError(CalculatorTokenizerError),
    ExpectedToken(CalculatorToken),
}

fn main() {
    let calculator_tokenizer = CalculatorTokenizer {}.filter(|i| *i != CalculatorToken::Whitespace);

    let number_parser = TransformToken(
        |tok: Option<Result<CalculatorToken, CalculatorTokenizerError>>| match tok {
            Some(Ok(CalculatorToken::Number(n))) => Ok(n),
            _ => Err(CalculatorParserError::ExpectedToken(
                CalculatorToken::Number(0),
            )),
        },
        PhantomData {},
    );

    let semicolon_parser = Value(
        Ok(CalculatorToken::Semicolon),
        CalculatorParserError::ExpectedToken(CalculatorToken::Semicolon),
    );

    let statement_parser = Apply(Seq(number_parser, semicolon_parser), |v| v.0);

    let calculator_parser = statement_parser;

    let tokenized = calculator_tokenizer
        .parse("4;".chars().peekable())
        .peekable();

    let parsed = calculator_parser.parse(tokenized);

    println!("{:?}", parsed.collect::<Vec<_>>());
}
