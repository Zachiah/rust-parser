mod parser;

use std::{iter::Peekable, marker::PhantomData};

use itertools::Itertools;
use parser::Parser;

use crate::parser::{Apply, Seq, TransformToken, Value};

#[derive(Debug, PartialEq, Clone, Copy)]
enum CalculatorToken {
    Number(f32),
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
    ExpectedNumber,
    ExpectedOperator,
}

#[derive(Debug, Clone, Copy)]
enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone)]
enum Expression {
    Number(f32),
    Operation(Box<Expression>, Operator, Box<Expression>),
}

impl Expression {
    fn evaluate(self) -> f32 {
        match self {
            Expression::Number(n) => n,
            Expression::Operation(a, op, b) => {
                let ae = a.evaluate();
                let be = b.evaluate();

                match op {
                    Operator::Add => ae + be,
                    Operator::Subtract => ae - be,
                    Operator::Multiply => ae * be,
                    Operator::Divide => ae / be,
                }
            }
        }
    }
}

fn calculator_tokenizer()
-> impl Parser<Input = char, Output = CalculatorToken, Error = CalculatorTokenizerError> {
    CalculatorTokenizer {}.filter(|i| *i != CalculatorToken::Whitespace)
}

fn calculator_parser() -> impl Parser<
    Input = Result<CalculatorToken, CalculatorTokenizerError>,
    Output = Expression,
    Error = CalculatorParserError,
> {
    let number_parser = TransformToken(
        |tok: Option<Result<CalculatorToken, CalculatorTokenizerError>>| match tok {
            Some(Ok(CalculatorToken::Number(n))) => Ok(n),
            _ => Err(CalculatorParserError::ExpectedNumber),
        },
        PhantomData {},
    );

    let operator_parser = TransformToken(
        |tok: Option<Result<CalculatorToken, CalculatorTokenizerError>>| match tok {
            Some(Ok(CalculatorToken::Add)) => Ok(Operator::Add),
            Some(Ok(CalculatorToken::Subtract)) => Ok(Operator::Subtract),
            Some(Ok(CalculatorToken::Multiply)) => Ok(Operator::Multiply),
            Some(Ok(CalculatorToken::Divide)) => Ok(Operator::Divide),
            _ => Err(CalculatorParserError::ExpectedOperator),
        },
        PhantomData {},
    );

    let operation_parser = Apply(
        Seq(
            Seq(number_parser.clone(), operator_parser),
            number_parser.clone(),
        ),
        |v| {
            Expression::Operation(
                Box::new(Expression::Number(v.0.0)),
                v.0.1,
                Box::new(Expression::Number(v.1)),
            )
        },
    );

    let semicolon_parser = Value(
        Ok(CalculatorToken::Semicolon),
        CalculatorParserError::ExpectedToken(CalculatorToken::Semicolon),
    );

    let statement_parser = Apply(Seq(operation_parser, semicolon_parser), |v| v.0);

    statement_parser
}

fn main() {
    let tokenizer = calculator_tokenizer();
    let parser = calculator_parser();

    let tokenized = tokenizer.parse("4 / 5;".chars().peekable()).peekable();

    let parsed = parser
        .parse(tokenized)
        .map(|exp| exp.and_then(|e| Ok(e.evaluate())))
        .collect::<Vec<_>>();

    println!("{:?}", parsed);
}
