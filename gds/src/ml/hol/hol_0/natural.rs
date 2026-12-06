//! HOL Zero-style natural-number syntax over imported OpenTheory constants.

use super::{bool::binary_operands, RuleResult};
use crate::ml::hol::{
    name::Name,
    object_thms::ObjectThms,
    term::{Term, TermKind},
    types::Type,
};

/// The natural type and constructors from OpenTheory's natural-def article.
pub struct NaturalNumbers {
    zero: Term,
    successor: Term,
}

impl NaturalNumbers {
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        let operator = imports
            .peek_type_op(&natural_name("natural"))
            .ok_or("missing Number.Natural.natural")?
            .data()
            .type_operator()?
            .clone();
        let ty = Type::operator(operator, vec![]);
        Ok(Self {
            zero: natural_constant(imports, "zero", ty.clone())?,
            successor: natural_constant(imports, "suc", Type::function(ty.clone(), ty))?,
        })
    }

    pub fn ty(&self) -> &Type {
        self.zero.ty()
    }

    pub fn zero(&self) -> &Term {
        &self.zero
    }

    pub fn successor(&self) -> &Term {
        &self.successor
    }

    pub fn mk_suc(&self, predecessor: Term) -> RuleResult<Term> {
        Ok(Term::apply(self.successor.clone(), predecessor)?)
    }

    pub fn dest_suc<'a>(&self, term: &'a Term) -> Option<&'a Term> {
        let TermKind::Application(operator, predecessor) = term.kind() else {
            return None;
        };
        (operator == &self.successor).then_some(predecessor)
    }

    pub fn is_suc(&self, term: &Term) -> bool {
        self.dest_suc(term).is_some()
    }
}

/// Construct and read binary numeral terms using natural-numeral-def.
pub struct NaturalNumerals {
    natural: NaturalNumbers,
    bit0: Term,
    bit1: Term,
}

impl NaturalNumerals {
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        let natural = NaturalNumbers::from_theorems(imports)?;
        let operator_type = natural.successor().ty();
        let bit0 = natural_constant(imports, "bit0", operator_type.clone())?;
        let bit1 = natural_constant(imports, "bit1", operator_type.clone())?;
        Ok(Self {
            natural,
            bit0,
            bit1,
        })
    }

    /// Encode a Rust value as a canonical binary numeral, without a tag.
    pub fn mk_nat(&self, value: u64) -> RuleResult<Term> {
        let width = u64::BITS - value.leading_zeros();
        let bits: Vec<_> = (0..width).map(|bit| value & (1 << bit) != 0).collect();
        self.mk_bits(&bits)
    }

    /// Read a binary numeral if its value fits in a Rust u64.
    pub fn dest_nat(&self, term: &Term) -> Option<u64> {
        self.dest_bits(term)?
            .into_iter()
            .rev()
            .try_fold(0u64, |value, digit| {
                value.checked_mul(2)?.checked_add(u64::from(digit))
            })
    }

    /// Construct an arbitrary-width numeral from least-significant-bit-first digits.
    pub fn mk_bits(&self, bits: &[bool]) -> RuleResult<Term> {
        let significant = bits.iter().rposition(|&bit| bit).map_or(0, |i| i + 1);
        Ok(bits[..significant]
            .iter()
            .rev()
            .try_fold(self.natural.zero.clone(), |term, bit| {
                Term::apply(self.bit_operator(*bit).clone(), term)
            })?)
    }

    /// Read digits in least-significant-bit-first order, omitting leading zeroes.
    pub fn dest_bits(&self, mut term: &Term) -> Option<Vec<bool>> {
        let mut digits = Vec::new();
        while term != self.natural.zero() {
            let (digit, tail) = self.dest_bit(term)?;
            digits.push(digit);
            term = tail;
        }
        digits.truncate(digits.iter().rposition(|&bit| bit).map_or(0, |i| i + 1));
        Some(digits)
    }

    pub fn is_nat(&self, term: &Term) -> bool {
        self.dest_bits(term).is_some()
    }

    pub fn bit_operator(&self, bit: bool) -> &Term {
        if bit {
            &self.bit1
        } else {
            &self.bit0
        }
    }

    pub fn dest_bit<'a>(&self, term: &'a Term) -> Option<(bool, &'a Term)> {
        let TermKind::Application(operator, tail) = term.kind() else {
            return None;
        };
        if operator == &self.bit0 {
            Some((false, tail))
        } else if operator == &self.bit1 {
            Some((true, tail))
        } else {
            None
        }
    }
}

/// Operators shared by HOL Zero arithmetic and the OpenTheory natural-number library.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NaturalOp {
    Predecessor,
    Add,
    Subtract,
    Multiply,
    Power,
    Even,
    Odd,
    Lt,
    Le,
    Gt,
    Ge,
}

impl NaturalOp {
    const ALL: [Self; 11] = [
        Self::Predecessor,
        Self::Add,
        Self::Subtract,
        Self::Multiply,
        Self::Power,
        Self::Even,
        Self::Odd,
        Self::Lt,
        Self::Le,
        Self::Gt,
        Self::Ge,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Predecessor => "pre",
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Power => "^",
            Self::Even => "even",
            Self::Odd => "odd",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }

    fn arity(self) -> usize {
        match self {
            Self::Predecessor | Self::Even | Self::Odd => 1,
            _ => 2,
        }
    }
}

/// Typed constructors and destructors over the imported arithmetic constants.
pub struct NaturalOperations {
    operators: std::collections::BTreeMap<NaturalOp, Term>,
}

impl NaturalOperations {
    pub fn from_theorems(imports: &ObjectThms) -> RuleResult<Self> {
        let natural = NaturalNumbers::from_theorems(imports)?;
        let nat = natural.ty();
        let mut operators = std::collections::BTreeMap::new();
        for op in NaturalOp::ALL {
            let result = match op {
                NaturalOp::Predecessor
                | NaturalOp::Add
                | NaturalOp::Subtract
                | NaturalOp::Multiply
                | NaturalOp::Power => nat.clone(),
                _ => Type::bool(),
            };
            let ty = (0..op.arity()).fold(result, |ty, _| Type::function(nat.clone(), ty));
            operators.insert(op, natural_constant(imports, op.name(), ty)?);
        }
        Ok(Self { operators })
    }

    pub fn operator(&self, op: NaturalOp) -> &Term {
        &self.operators[&op]
    }

    pub fn apply(&self, op: NaturalOp, operands: &[Term]) -> RuleResult<Term> {
        if operands.len() != op.arity() {
            return Err(format!("expected {} operands for {}", op.arity(), op.name()).into());
        }
        Ok(Term::apply_many(
            self.operator(op).clone(),
            operands.iter().cloned(),
        )?)
    }

    pub fn operands<'a>(&self, op: NaturalOp, term: &'a Term) -> Option<Vec<&'a Term>> {
        let operator = self.operator(op);
        match term.kind() {
            TermKind::Application(f, x) if op.arity() == 1 && f == operator => Some(vec![x]),
            _ if op.arity() == 2 => {
                let (x, y) = binary_operands(term, operator)?;
                Some(vec![x, y])
            }
            _ => None,
        }
    }
}

fn natural_name(component: &str) -> Name {
    Name::new(vec!["Number".into(), "Natural".into()], component)
}

fn natural_constant(imports: &ObjectThms, component: &str, ty: Type) -> RuleResult<Term> {
    let name = natural_name(component);
    let constant = imports
        .peek_const(&name)
        .ok_or_else(|| format!("missing {name}"))?;
    Ok(Term::constant(constant.data().constant()?.clone(), ty))
}
