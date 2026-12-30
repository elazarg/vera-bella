//! Formulas of map position for scenario files (docs/11): ground height and where vegetation
//! grows, as text such as `"0.004 * y + 0.6 * sin(x / 110) * cos(y / 190)"` or
//! `"620 <= y && y < 820"`.
//!
//! Evaluated in exactly the order written, with Rust's `f64` operations: a formula copied from
//! a Rust terrain builder, with its grouping, gives the same bits (numbers parse as Rust
//! literals do, `a^n` is `powi`, every function is the `f64` method of that name).
//!
//! Grammar, loosest first: `||`; `&&`; one comparison `< <= > >= == !=`; `+ -`; `* / %`;
//! unary `-` and `!`; `a^n` (n an integer literal, binding tighter than unary minus: `-a^2` is
//! `-(a^2)`); atoms: numbers, `x`, `y` (the point, m), `pi`, `( … )` and functions `sin cos tan
//! exp ln sqrt abs floor ceil` (one argument), `min max hypot atan2` (two). A comparison or
//! logical operator gives 1 or 0; a condition holds when its value is not 0.
use rb_core::V2;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Expr(Node);

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Num(f64),
    X,
    Y,
    Neg(Box<Node>),
    Not(Box<Node>),
    Powi(Box<Node>, i32),
    Bin(Op, Box<Node>, Box<Node>),
    F1(F1, Box<Node>),
    F2(F2, Box<Node>, Box<Node>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op { Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge, Eq, Ne, And, Or }
#[derive(Clone, Copy, Debug, PartialEq)]
enum F1 { Sin, Cos, Tan, Exp, Ln, Sqrt, Abs, Floor, Ceil }
#[derive(Clone, Copy, Debug, PartialEq)]
enum F2 { Min, Max, Hypot, Atan2 }

/// A formula that does not parse: what and where (byte offset in the text).
#[derive(Clone, Debug, PartialEq)]
pub struct ExprError { pub at: usize, pub msg: String }
impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{} (at character {})", self.msg, self.at + 1) }
}

impl Expr {
    pub fn parse(src: &str) -> Result<Expr, ExprError> {
        let mut p = P { s: src.as_bytes(), src, i: 0 };
        let n = p.or()?;
        p.ws();
        if p.i < p.s.len() { return Err(p.err("unexpected text")) }
        Ok(Expr(n))
    }
    /// The value at map point (x, y).
    pub fn eval(&self, x: f64, y: f64) -> f64 { ev(&self.0, x, y) }
    /// Whether the condition holds at (x, y) (value not 0).
    pub fn holds(&self, x: f64, y: f64) -> bool { self.eval(x, y) != 0.0 }

    /// Conservative, inclusive bounds for use before `holds`. A map imported
    /// from vector data can have hundreds of long formulas, each guarded by
    /// comparisons with a small rectangle. Only a comparison required by the
    /// entire condition may exclude a point. Leave every other term (including
    /// disjunctions, negation and arithmetic) to the ordinary evaluator.
    pub(crate) fn bounds(&self) -> (V2, V2) {
        fn clip(node: &Node, lo: &mut V2, hi: &mut V2) {
            let Node::Bin(op, a, b) = node else { return };
            if *op == Op::And {
                clip(a, lo, hi);
                clip(b, lo, hi);
                return
            }
            let (axis, value, reversed) = match (&**a, &**b) {
                (axis, Node::Num(v)) => (axis, *v, false),
                (Node::Num(v), axis) => (axis, *v, true),
                _ => return,
            };
            let (min, max) = match axis {
                Node::X => (&mut lo.x, &mut hi.x),
                Node::Y => (&mut lo.y, &mut hi.y),
                _ => return,
            };
            match (op, reversed) {
                (Op::Lt | Op::Le, false) | (Op::Gt | Op::Ge, true) => *max = max.min(value),
                (Op::Gt | Op::Ge, false) | (Op::Lt | Op::Le, true) => *min = min.max(value),
                (Op::Eq, _) => { *min = min.max(value); *max = max.min(value); }
                _ => {}
            }
        }
        let mut lo = V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut hi = V2::new(f64::INFINITY, f64::INFINITY);
        clip(&self.0, &mut lo, &mut hi);
        (lo, hi)
    }
}

fn b(v: bool) -> f64 { if v { 1.0 } else { 0.0 } }

fn ev(n: &Node, x: f64, y: f64) -> f64 {
    match n {
        Node::Num(v) => *v,
        Node::X => x,
        Node::Y => y,
        Node::Neg(a) => -ev(a, x, y),
        Node::Not(a) => b(ev(a, x, y) == 0.0),
        Node::Powi(a, k) => ev(a, x, y).powi(*k),
        Node::Bin(op, l, r) => {
            let a = ev(l, x, y);
            match op {
                Op::And => return b(a != 0.0 && ev(r, x, y) != 0.0),
                Op::Or => return b(a != 0.0 || ev(r, x, y) != 0.0),
                _ => {}
            }
            let c = ev(r, x, y);
            match op {
                Op::Add => a + c, Op::Sub => a - c, Op::Mul => a * c, Op::Div => a / c, Op::Rem => a % c,
                Op::Lt => b(a < c), Op::Le => b(a <= c), Op::Gt => b(a > c), Op::Ge => b(a >= c), Op::Eq => b(a == c), Op::Ne => b(a != c),
                Op::And | Op::Or => unreachable!(),
            }
        }
        Node::F1(f, a) => {
            let a = ev(a, x, y);
            match f { F1::Sin => a.sin(), F1::Cos => a.cos(), F1::Tan => a.tan(), F1::Exp => a.exp(), F1::Ln => a.ln(), F1::Sqrt => a.sqrt(), F1::Abs => a.abs(), F1::Floor => a.floor(), F1::Ceil => a.ceil() }
        }
        Node::F2(f, a, c) => {
            let (a, c) = (ev(a, x, y), ev(c, x, y));
            match f { F2::Min => a.min(c), F2::Max => a.max(c), F2::Hypot => a.hypot(c), F2::Atan2 => a.atan2(c) }
        }
    }
}

struct P<'a> { s: &'a [u8], src: &'a str, i: usize }

impl P<'_> {
    fn err(&self, msg: &str) -> ExprError { ExprError { at: self.i, msg: msg.to_string() } }
    fn ws(&mut self) { while matches!(self.s.get(self.i), Some(b' ' | b'\t')) { self.i += 1; } }
    /// Eat `tok` (after spaces) if it is next.
    fn eat(&mut self, tok: &str) -> bool {
        self.ws();
        if self.src[self.i..].starts_with(tok) { self.i += tok.len(); true } else { false }
    }
    fn bin(&mut self, ops: &[(&str, Op)], next: fn(&mut Self) -> Result<Node, ExprError>, once: bool) -> Result<Node, ExprError> {
        let mut l = next(self)?;
        'outer: loop {
            for (t, op) in ops {
                // (`<` must not take the `<` of `<=`, nor `!` the one of `!=`: longer tokens are listed first)
                if self.eat(t) {
                    let r = next(self)?;
                    l = Node::Bin(*op, Box::new(l), Box::new(r));
                    if once { break 'outer }
                    continue 'outer;
                }
            }
            break
        }
        Ok(l)
    }
    fn or(&mut self) -> Result<Node, ExprError> { self.bin(&[("||", Op::Or)], Self::and, false) }
    fn and(&mut self) -> Result<Node, ExprError> { self.bin(&[("&&", Op::And)], Self::cmp, false) }
    fn cmp(&mut self) -> Result<Node, ExprError> {
        self.bin(&[("<=", Op::Le), (">=", Op::Ge), ("==", Op::Eq), ("!=", Op::Ne), ("<", Op::Lt), (">", Op::Gt)], Self::add, true)
    }
    fn add(&mut self) -> Result<Node, ExprError> { self.bin(&[("+", Op::Add), ("-", Op::Sub)], Self::mul, false) }
    fn mul(&mut self) -> Result<Node, ExprError> { self.bin(&[("*", Op::Mul), ("/", Op::Div), ("%", Op::Rem)], Self::unary, false) }
    fn unary(&mut self) -> Result<Node, ExprError> {
        if self.eat("-") { return Ok(Node::Neg(Box::new(self.unary()?))) }
        self.ws();
        if self.s.get(self.i) == Some(&b'!') && self.s.get(self.i + 1) != Some(&b'=') { self.i += 1; return Ok(Node::Not(Box::new(self.unary()?))) }
        let a = self.atom()?;
        if self.eat("^") {
            self.ws();
            let neg = self.eat("-");
            let start = self.i;
            while self.s.get(self.i).is_some_and(u8::is_ascii_digit) { self.i += 1; }
            let k: i32 = self.src[start..self.i].parse().map_err(|_| self.err("expected an integer exponent after ^"))?;
            return Ok(Node::Powi(Box::new(a), if neg { -k } else { k }))
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<Node, ExprError> {
        self.ws();
        let start = self.i;
        match self.s.get(self.i) {
            None => Err(self.err("expected a value, found the end")),
            Some(b'(') => {
                self.i += 1;
                let n = self.or()?;
                if !self.eat(")") { return Err(self.err("expected )")) }
                Ok(n)
            }
            Some(c) if c.is_ascii_digit() || *c == b'.' => {
                while self.s.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == b'.' || *c == b'_') { self.i += 1; }
                if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
                    self.i += 1;
                    if matches!(self.s.get(self.i), Some(b'+' | b'-')) { self.i += 1; }
                    while self.s.get(self.i).is_some_and(u8::is_ascii_digit) { self.i += 1; }
                }
                let text: String = self.src[start..self.i].chars().filter(|c| *c != '_').collect();
                text.parse().map(Node::Num).map_err(|_| ExprError { at: start, msg: format!("bad number {text:?}") })
            }
            Some(c) if c.is_ascii_alphabetic() => {
                while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') { self.i += 1; }
                let name = &self.src[start..self.i];
                match name {
                    "x" => return Ok(Node::X),
                    "y" => return Ok(Node::Y),
                    "pi" => return Ok(Node::Num(std::f64::consts::PI)),
                    _ => {}
                }
                let f1 = match name { "sin" => Some(F1::Sin), "cos" => Some(F1::Cos), "tan" => Some(F1::Tan), "exp" => Some(F1::Exp), "ln" => Some(F1::Ln), "sqrt" => Some(F1::Sqrt), "abs" => Some(F1::Abs), "floor" => Some(F1::Floor), "ceil" => Some(F1::Ceil), _ => None };
                let f2 = match name { "min" => Some(F2::Min), "max" => Some(F2::Max), "hypot" => Some(F2::Hypot), "atan2" => Some(F2::Atan2), _ => None };
                if f1.is_none() && f2.is_none() { return Err(ExprError { at: start, msg: format!("unknown name {name:?} (variables x, y, pi; functions sin cos tan exp ln sqrt abs floor ceil min max hypot atan2)") }) }
                if !self.eat("(") { return Err(self.err(&format!("expected ( after {name}"))) }
                let a = self.or()?;
                let n = match (f1, f2) {
                    (Some(f), _) => Node::F1(f, Box::new(a)),
                    (_, Some(f)) => {
                        if !self.eat(",") { return Err(self.err(&format!("{name} takes two arguments"))) }
                        Node::F2(f, Box::new(a), Box::new(self.or()?))
                    }
                    _ => unreachable!(),
                };
                if !self.eat(")") { return Err(self.err(&format!("expected ) closing {name}("))) }
                Ok(n)
            }
            Some(_) => Err(self.err("expected a number, x, y, a function or (")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_keep_every_matching_point_including_exact_edges() {
        let first = "3 <= x && x < 8 && 4 > y && y >= 1 && (x == 4 || y < 2)";
        assert_eq!(Expr::parse(first).unwrap().bounds(), (V2::new(3., 1.), V2::new(8., 4.)));
        for src in [first, "2 < x && 7 >= x && y <= 3", "x == 5 && 3 == y", "x != 4",
            "x >= 8 || y == 1", "!(x < 4)", "x > y", "x >= 3 && x > 1 && 8 > x && x < 10",
            "sin(x) < 0 || x > 7", "(x < 5) + (y < 3)", "x < 2 && 4 < x", "0 / 0"] {
            let e = Expr::parse(src).unwrap();
            let (lo, hi) = e.bounds();
            for i in -6..=20 { for j in -6..=20 {
                let (x, y) = (i as f64 / 2., j as f64 / 2.);
                assert!(!e.holds(x, y) || (x >= lo.x && x <= hi.x && y >= lo.y && y <= hi.y),
                    "{src} at ({x}, {y})");
            }}
        }
    }

    /// The same bits as the Rust it was copied from (crates/sim terrain builders).
    #[test]
    fn same_bits_as_rust() {
        let e = Expr::parse("7 * exp(-((y - 380) / 90)^2) + (0.006 * y + 1.5 * (sin(x / 120) * cos(y / 210)))").unwrap();
        let f = Expr::parse("0.004 * y + 0.6 * sin(x / 110) * cos(y / 190)").unwrap();
        for (x, y) in [(0.0, 0.0), (4.0, 380.0), (123.0, 977.0), (596.0, 1596.0)] {
            let ridge: f64 = 7.0 * (-((y - 380.0) / 90.0f64).powi(2)).exp();
            let rise = 0.006 * y + 1.5 * ((x / 120.0f64).sin() * (y / 210.0f64).cos());
            assert_eq!(e.eval(x, y).to_bits(), (ridge + rise).to_bits());
            assert_eq!(f.eval(x, y).to_bits(), (0.004 * y + 0.6 * (x / 110.0f64).sin() * (y / 190.0f64).cos()).to_bits());
        }
    }

    #[test]
    fn conditions_and_errors() {
        let c = Expr::parse("620 <= y && y < 820 || hypot(x - 330, y - 330) < 45").unwrap();
        assert!(c.holds(0.0, 620.0) && !c.holds(0.0, 820.0) && c.holds(330.0, 360.0) && !c.holds(0.0, 0.0));
        assert!(Expr::parse("!(x > 1)").unwrap().holds(0.0, 0.0));
        assert!(Expr::parse("x != 1").unwrap().holds(0.0, 0.0));
        assert_eq!(Expr::parse("-2^2").unwrap().eval(0.0, 0.0), -4.0);
        assert_eq!(Expr::parse("10 - 4 - 3").unwrap().eval(0.0, 0.0), 3.0);
        for bad in ["", "x +", "sinx", "foo(x)", "min(x)", "(x", "x y", "x ^ 1.5"] { assert!(Expr::parse(bad).is_err(), "{bad:?}"); }
    }
}
