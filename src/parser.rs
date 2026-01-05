use std::{iter::Peekable, marker::PhantomData};

pub trait Parser {
    type Input: Clone;
    type Output;
    type Error;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error>;

    fn filter<CB>(self, cb: CB) -> Filter<Self, CB>
    where
        Self: Sized,
        CB: Fn(&Self::Output) -> bool,
    {
        Filter(self, cb)
    }

    fn parse<It>(
        &self,
        input: Peekable<It>,
    ) -> impl Iterator<Item = Result<Self::Output, Self::Error>> + Clone
    where
        It: Iterator<Item = Self::Input> + Clone,
    {
        let mut i = input.clone();

        let it = std::iter::from_fn(move || {
            if i.peek().is_none() {
                return None;
            }

            let res = self.read(&mut i);

            Some(res)
        });

        it
    }
}

#[derive(Clone)]
pub struct Seq<P1: Parser, P2: Parser<Input = P1::Input>>(pub P1, pub P2);

impl<P1: Parser, P2: Parser<Input = P1::Input, Error = P1::Error>> Parser for Seq<P1, P2> {
    type Input = P1::Input;
    type Output = (P1::Output, P2::Output);
    type Error = P1::Error;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        Ok((self.0.read(i)?, self.1.read(i)?))
    }
}

#[derive(Clone)]
pub struct Filter<P: Parser, CB: Fn(&P::Output) -> bool>(pub P, pub CB);

impl<P: Parser, CB: Fn(&P::Output) -> bool> Parser for Filter<P, CB> {
    type Input = P::Input;
    type Output = P::Output;
    type Error = P::Error;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        let v = self.0.read(i)?;

        if self.1(&v) { Ok(v) } else { self.read(i) }
    }
}

#[derive(Clone)]
pub struct Value<T: Copy + PartialEq, E: Copy>(pub T, pub E);
impl<T: Copy + PartialEq, E: Copy> Parser for Value<T, E> {
    type Input = T;
    type Output = T;
    type Error = E;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        match i.next() {
            Some(v) if v == self.0 => Ok(self.0),
            _ => Err(self.1),
        }
    }
}

#[derive(Clone)]
pub struct TransformToken<T: Copy, O, E, CB: Fn(Option<T>) -> Result<O, E>>(
    pub CB,
    pub PhantomData<T>,
);
impl<T: Copy, O, E, CB: Fn(Option<T>) -> Result<O, E>> Parser for TransformToken<T, O, E, CB> {
    type Input = T;
    type Output = O;
    type Error = E;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        self.0(i.next())
    }
}

#[derive(Clone)]
pub struct Apply<P: Parser, O, CB: Fn(P::Output) -> O>(pub P, pub CB);

impl<P: Parser, O, CB: Fn(P::Output) -> O> Parser for Apply<P, O, CB> {
    type Input = P::Input;
    type Output = O;
    type Error = P::Error;

    fn read<It: Iterator<Item = Self::Input> + Clone>(
        &self,
        i: &mut Peekable<It>,
    ) -> Result<Self::Output, Self::Error> {
        self.0.read(i).map(|v| self.1(v))
    }
}
