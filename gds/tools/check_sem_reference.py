#!/usr/bin/env python3
"""Compare the Rust semantic slice with the checked-in NLTK sources.

Run from any directory: python gds/tools/check_sem_reference.py
Requires rustc and Python's nltk package (for the reference's utility imports).
Compiles the actual sem/inference modules without building Polars or the addon.
"""

import importlib.util
import itertools
import random
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def reference():
    import nltk.sem.logic  # Load NLTK utilities before substituting the reference.

    logic = load("organon_reference_logic", ROOT / "ref/nltk/sem/logic.py")
    installed = sys.modules["nltk.sem.logic"]
    try:
        sys.modules["nltk.sem.logic"] = logic
        evaluate = load("organon_reference_evaluate", ROOT / "ref/nltk/sem/evaluate.py")
    finally:
        sys.modules["nltk.sem.logic"] = installed
    return logic, evaluate


def shape(expr, logic, bound=()):
    if isinstance(expr, logic.AbstractVariableExpression):
        name = expr.variable.name
        if isinstance(expr, logic.ConstantExpression):
            return f"C:{name}"
        return f"B:{bound[::-1].index(name)}" if name in bound else f"V:{name}"
    if isinstance(expr, logic.VariableBinderExpression):
        tag = {logic.LambdaExpression: "L", logic.ExistsExpression: "E",
               logic.AllExpression: "A", logic.IotaExpression: "I"}[type(expr)]
        return f"({tag} {shape(expr.term, logic, (*bound, expr.variable.name))})"
    if isinstance(expr, logic.NegatedExpression):
        return f"(N {shape(expr.term, logic, bound)})"
    if isinstance(expr, logic.ApplicationExpression):
        tag, left, right = "@", expr.function, expr.argument
    else:
        tag = {logic.AndExpression: "&", logic.OrExpression: "|",
               logic.ImpExpression: ">", logic.IffExpression: "~",
               logic.EqualityExpression: "="}[type(expr)]
        left, right = expr.first, expr.second
    return f"({tag} {shape(left, logic, bound)} {shape(right, logic, bound)})"


def value_shape(value):
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, str):
        return f"I:{value}"
    if isinstance(value, set):
        return "R:" + ";".join(",".join(t) for t in sorted(value))
    return "F:" + ";".join(f"{k}={value_shape(v)}" for k, v in sorted(value.items()))


DRIVER = r"""
use std::io::{self, BufRead};
use ml::nlp::sem::logic::{self, Expression as E};
use ml::nlp::sem::evaluate::{Assignment, EvalValue as V, Model, Valuation};
fn shape(e: &E, bound: &mut Vec<String>) -> String {
    match e {
        E::Variable(v) => match bound.iter().rev().position(|n| n == v.name()) {
            Some(i) => format!("B:{i}"), None => format!("V:{}", v.name()),
        },
        E::Constant(c) => format!("C:{c}"),
        E::Lambda(v,b) | E::Exists(v,b) | E::All(v,b) | E::Iota(v,b) => {
            let tag = match e { E::Lambda(..)=>"L", E::Exists(..)=>"E", E::All(..)=>"A", _=>"I" };
            bound.push(v.name().into()); let body=shape(b,bound); bound.pop();
            format!("({tag} {body})")
        },
        E::Negated(b) => format!("(N {})", shape(b,bound)),
        E::Application(a,b) | E::And(a,b) | E::Or(a,b) | E::Imp(a,b) | E::Iff(a,b) | E::Equality(a,b) => {
            let tag=match e { E::Application(..)=>"@", E::And(..)=>"&", E::Or(..)=>"|", E::Imp(..)=>">", E::Iff(..)=>"~", _=>"=" };
            format!("({tag} {} {})", shape(a,bound), shape(b,bound))
        }
    }
}
fn value(v: &V) -> String {
    match v {
        V::Bool(b)=>b.to_string(), V::Individual(i)=>format!("I:{i}"),
        V::Relation(r)=>format!("R:{}",r.iter().map(|t|t.join(",")).collect::<Vec<_>>().join(";")),
        V::Function(f)=>format!("F:{}",f.iter().map(|(k,v)|format!("{k}={}",value(v))).collect::<Vec<_>>().join(";")),
    }
}
fn main() {
    let valuation=Valuation::from_str("alice => one\nbob => two\nperson => {one,two}\nwalks => {one}\nempty => {}\nloves => {(one,two)}\nP => true\nQ => false").unwrap();
    let model=Model::new(valuation.domain(),valuation).unwrap();
    let g=Assignment::from_pairs(model.domain().clone(),[("x".into(),"one".into()),("y".into(),"two".into())]).unwrap();
    for line in io::stdin().lock().lines() {
        let line=line.unwrap(); let (op,text)=line.split_once('\t').unwrap();
        let answer=logic::parse(text).map(|e| match op {
            "E" => model.satisfy(&e,&g).map(|v|value(&v)).unwrap_or("ERROR".into()),
            "W" => model.satisfiers(&e,&logic::Variable::new("x"),&g).map(|v|v.into_iter().collect::<Vec<_>>().join(",")).unwrap_or("ERROR".into()),
            "Q" => {
                let vars=e.variables().iter().map(|v|v.name().to_string()).collect::<Vec<_>>().join(",");
                format!("{}|{}|{}",vars,e.constants().into_iter().collect::<Vec<_>>().join(","),e.predicates().into_iter().collect::<Vec<_>>().join(","))
            },
            "S" => shape(&e.simplify(),&mut Vec::new()),
            "R" => {
                let printed=e.to_string(); let parsed=logic::parse(&printed).unwrap();
                assert_eq!(e,parsed,"roundtrip: {text} -> {printed}");
                shape(&parsed,&mut Vec::new())
            },
            _ => shape(&e,&mut Vec::new()),
        }).unwrap_or("ERROR".into());
        println!("{answer}");
    }
}
"""


def cases():
    atoms = ["P", "Q", "person(x)", "walks(alice)", "x = y", "loves(x,y)"]
    expressions = set(atoms)
    for a, b, op in itertools.product(atoms, atoms, ["&", "|", "->", "<->", "=", "!="]):
        expressions.add(f"{a} {op} {b}")
    for op, op2 in itertools.product(["&", "|", "->", "<->"], repeat=2):
        expressions.add(f"P {op} Q {op2} R")
    bodies = atoms + ["person(x) & walks(x)", "person(x) -> walks(x)", "exists y.loves(x,y)"]
    for binder, body in itertools.product([r"\x.", "all x.", "exists x.", "iota x.", "-"], bodies):
        expressions.add(binder + body)
        expressions.add(binder + "(" + body + ")")
    expressions.update([r"\x(P(x))", "exists x(P(x))", r"\x.x = y",
                        r"\x.P(x)(y)", r"\x.\y.loves(x,y)", r"(\x.walks(x))(alice)",
                        r"(\x.\y.loves(x,y))(alice)(bob)", r"\x.P(x) & Q(x)",
                        "exists x.P(x) & Q(x)", "-x = y", "?pred(@value)", "élan", "123",
                        "P(Q(x))", "P((Q & P))", r"P(\x.Q(x))"])
    expressions.update(["a", "d2", "f", "p12", "e", "e3", "X2", "john"])
    expressions.update(["x(y)", "e(x)", "(x)(y)", "P(x & y)", "P()", r"\john.P(john)",
                        "exists john.P(john)", "exists .P(x)", "P(", "P &", ""])
    rng = random.Random(18)
    def generated(depth):
        if depth == 0:
            return rng.choice(atoms)
        choice = rng.randrange(4)
        if choice == 0:
            return rng.choice(["all x.", "exists y.", r"\x.", "-"]) + generated(depth - 1)
        if choice == 1:
            return "(" + generated(depth - 1) + ")"
        return generated(depth - 1) + rng.choice([" & ", " | ", " -> ", " <-> "]) + generated(depth - 1)
    expressions.update(generated(3) for _ in range(150))
    for text in sorted(expressions):
        for operation in ["P", "R", "Q"]:
            yield operation, text
    for text in [r"(\x.walks(x))(alice)", r"(\x.\y.loves(x,y))(alice)(bob)",
                 r"(\x.\y.loves(x,y))(y)", r"(\P.P(alice))(walks)"]:
        yield "S", text
    for text in ["P", "P & Q", "Q -> unknown", "P | unknown", "P & unknown",
                 "person(alice)", "loves(alice,bob)", "walks(y)", "-empty",
                 "empty & unknown", "empty | person", "person & walks", "person | walks", "person -> walks",
                 "empty <-> walks", "alice <-> bob", "all x.person(x)",
                 "all x.walks(x)", "exists x.walks(x)", "exists x.empty(x)",
                 "iota x.person(x)", "iota x.empty(x)", r"\x.walks(x)",
                 r"(\x.walks(x))(alice)", r"(\x.\y.loves(x,y))(alice)(bob)"]:
        yield "E", text
    for text in ["person(x)", "walks(x)", "loves(x,bob)", "walks(x) & loves(x,bob)",
                 "all x.person(x)", "walks(y)", "unknown(x)"]:
        yield "W", text


def main():
    logic, evaluate = reference()
    valuation = evaluate.Valuation([
        ("alice", "one"), ("bob", "two"), ("person", {"one", "two"}),
        ("walks", {"one"}), ("empty", set()), ("loves", {("one", "two")}),
        ("P", True), ("Q", False),
    ])
    model = evaluate.Model(valuation.domain, valuation)
    checks = list(cases())
    expected = []
    for op, text in checks:
        try:
            expr = logic.Expression.fromstring(text)
            if op == "E":
                g = evaluate.Assignment(valuation.domain, [("x", "one"), ("y", "two")])
                answer = value_shape(model.satisfy(expr, g))
            elif op == "W":
                g = evaluate.Assignment(valuation.domain, [("x", "one"), ("y", "two")])
                answer = ",".join(sorted(model.satisfiers(expr, "x", g)))
            elif op == "Q":
                answer = "|".join(",".join(sorted(v.name for v in query()))
                                  for query in [expr.variables, expr.constants, expr.predicates])
            else:
                answer = shape(expr.simplify() if op == "S" else expr, logic)
        except (logic.LogicalExpressionException, evaluate.Undefined):
            answer = "ERROR"
        expected.append(answer)
    with tempfile.TemporaryDirectory(prefix="organon-sem-") as tmp:
        tmp = Path(tmp)
        modules = ("#![allow(dead_code)]\npub mod ml { pub mod nlp {\n"
                   f'#[path = "{ROOT}/gds/src/ml/nlp/sem/mod.rs"] pub mod sem;\n'
                   f'#[path = "{ROOT}/gds/src/ml/nlp/inference/mod.rs"] pub mod inference;\n'
                   "}}\n")
        source = tmp / "check.rs"
        source.write_text(modules + DRIVER)
        binary = tmp / "check"
        subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(binary)], check=True)
        result = subprocess.run([str(binary)], input="".join(f"{op}\t{text}\n" for op, text in checks),
                                text=True, capture_output=True, check=True)
        actual = result.stdout.splitlines()
        if len(actual) != len(expected):
            raise AssertionError(f"Expected {len(expected)} results; received {len(actual)}")
        failures = [(case, want, got) for case, want, got in zip(checks, expected, actual) if want != got]
        for (op, text), want, got in failures[:20]:
            print(f"{op} {text!r}\n  NLTK: {want}\n  Rust: {got}")
        if failures:
            raise AssertionError(f"{len(failures)} reference mismatches")
        print(f"{len(checks)} reference comparisons passed (parse, roundtrip, queries, reduction, evaluation, satisfiers).")
        subprocess.run(["rustc", "--edition=2021", "--test", str(source), "-o", str(binary)], check=True)
        subprocess.run([str(binary), "--quiet"], check=True)


if __name__ == "__main__":
    main()
