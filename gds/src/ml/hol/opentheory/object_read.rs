// Original ObjectRead source copyright (c) 2004 Joe Leslie-Hurd.
// Translated from OpenTheory, distributed under the MIT license.
// Copyright (c) 2012 Joe Leslie-Hurd
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

//! Execute OpenTheory articles with explicit imports and name interpretation.

use std::collections::{btree_map::Entry, BTreeMap};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{
    article_version::ArticleVersion,
    command::{self, Command, LocatedCommand},
    interpretation::Interpretation,
    object::{Object, Provenance},
    object_data::ObjectData::{self as Data, *},
    object_dict::ObjectDict,
    object_stack::ObjectStack,
    object_thms::ObjectThms,
    rule,
    sequent::Sequent,
    term::{Constant, Term as HolTerm, Variable},
    term_subst::TermSubst,
    theorem::{Theorem, TypeDefinition},
    type_subst::TypeSubst,
    types::Type as HolType,
};

pub type ArticleObject = Object<Data, Command>;
type ExecutionError = Box<dyn Error + Send + Sync>;

#[derive(Clone)]
pub struct TheoremExport {
    pub proof: ArticleObject,
    pub hypotheses: ArticleObject,
    pub conclusion: ArticleObject,
    pub theorem: Theorem,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ArticleDiagnostic {
    ExplicitDefaultVersion,
    UnsupportedCommand {
        line: usize,
        command: Command,
    },
    RedundantTheorem {
        line: usize,
    },
    DebugPragma {
        line: usize,
        stack: usize,
        dictionary: usize,
    },
}

pub struct ReadArticle {
    pub version: ArticleVersion,
    pub stack_remaining: usize,
    pub dictionary_remaining: usize,
    pub exports: BTreeMap<Sequent, TheoremExport>,
    pub inferences: BTreeMap<Command, usize>,
    pub diagnostics: Vec<ArticleDiagnostic>,
}

#[derive(Debug)]
pub struct ArticleReadError {
    pub file: Option<PathBuf>,
    pub line: Option<usize>,
    pub command: Option<Command>,
    cause: ExecutionError,
}

impl fmt::Display for ArticleReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{}: ", file.display())?;
        }
        if let Some(line) = self.line {
            write!(f, "line {line}: ")?;
        }
        if let Some(command) = &self.command {
            write!(f, "{command}: ")?;
        }
        self.cause.fmt(f)
    }
}

impl Error for ArticleReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

pub fn read_file(path: impl AsRef<Path>) -> Result<ReadArticle, ArticleReadError> {
    read_file_with_imports(path, &ObjectThms::default())
}

pub fn read_file_with_imports(
    path: impl AsRef<Path>,
    imports: &ObjectThms,
) -> Result<ReadArticle, ArticleReadError> {
    read_file_with_context(path, imports, &Interpretation::natural())
}

pub fn read_file_with_context(
    path: impl AsRef<Path>,
    imports: &ObjectThms,
    interpretation: &Interpretation,
) -> Result<ReadArticle, ArticleReadError> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|cause| ArticleReadError {
        file: Some(path.to_owned()),
        line: None,
        command: None,
        cause: cause.into(),
    })?;
    read_text_with_context(&text, imports, interpretation).map_err(|mut error| {
        error.file = Some(path.to_owned());
        error
    })
}

pub fn read_text(text: &str) -> Result<ReadArticle, ArticleReadError> {
    read_text_with_imports(text, &ObjectThms::default())
}

pub fn read_text_with_imports(
    text: &str,
    imports: &ObjectThms,
) -> Result<ReadArticle, ArticleReadError> {
    read_text_with_context(text, imports, &Interpretation::natural())
}

pub fn read_text_with_context(
    text: &str,
    imports: &ObjectThms,
    interpretation: &Interpretation,
) -> Result<ReadArticle, ArticleReadError> {
    let commands = command::parse(text).map_err(|cause| ArticleReadError {
        file: None,
        line: None,
        command: None,
        cause: cause.into(),
    })?;
    let mut commands = commands.into_iter();
    let mut version = ArticleVersion::default();
    let mut diagnostics = Vec::new();

    if let [LocatedCommand {
        command: Command::Num(number),
        ..
    }, LocatedCommand {
        line,
        command: Command::Version,
    }, ..] = commands.as_slice()
    {
        version = ArticleVersion::try_from(*number).map_err(|cause| ArticleReadError {
            file: None,
            line: Some(*line),
            command: Some(Command::Version),
            cause: cause.into(),
        })?;
        commands.next();
        commands.next();
        if version == ArticleVersion::default() {
            diagnostics.push(ArticleDiagnostic::ExplicitDefaultVersion);
        }
    }

    let mut state = State {
        diagnostics,
        ..State::default()
    };
    for LocatedCommand { line, command } in commands {
        let command = version.interpret(command);
        if !version.supports(&command) {
            state
                .diagnostics
                .push(ArticleDiagnostic::UnsupportedCommand {
                    line,
                    command: command.clone(),
                });
        }
        state
            .execute(&command, line, imports, interpretation)
            .map_err(|cause| ArticleReadError {
                file: None,
                line: Some(line),
                command: Some(command.clone()),
                cause,
            })?;
        if command.is_inference() {
            *state.inferences.entry(command).or_default() += 1;
        }
    }
    Ok(ReadArticle {
        version,
        stack_remaining: state.stack.len(),
        dictionary_remaining: state.dictionary.len(),
        exports: state.exports,
        inferences: state.inferences,
        diagnostics: state.diagnostics,
    })
}

// Execute a value constructor with the same semantics as the article reader.
pub(crate) fn construct_object(
    command: &Command,
    arguments: Vec<ArticleObject>,
) -> Result<ArticleObject, Box<dyn Error + Send + Sync>> {
    let [object] = construct_objects(command, arguments)?;
    Ok(object)
}

pub(crate) fn construct_objects<const N: usize>(
    command: &Command,
    arguments: impl IntoIterator<Item = ArticleObject>,
) -> Result<[ArticleObject; N], Box<dyn Error + Send + Sync>> {
    let mut state = State::default();
    for argument in arguments {
        state.stack.push(argument);
    }
    state.execute(
        command,
        0,
        &ObjectThms::default(),
        &Interpretation::natural(),
    )?;
    if state.stack.len() != N {
        return Err(format!("Object constructor must produce {N} results").into());
    }
    Ok(state.stack.pop_many()?)
}

#[derive(Default)]
struct State {
    stack: ObjectStack<Data, Command>,
    dictionary: ObjectDict<Data, Command>,
    exports: BTreeMap<Sequent, TheoremExport>,
    inferences: BTreeMap<Command, usize>,
    diagnostics: Vec<ArticleDiagnostic>,
}

impl State {
    fn execute(
        &mut self,
        command: &Command,
        line: usize,
        imports: &ObjectThms,
        interpretation: &Interpretation,
    ) -> Result<(), ExecutionError> {
        use Command as C;
        match command {
            C::Num(value) => self.stack.push(Object::from_data(Num(*value))),
            C::Name(value) => self.stack.push(Object::from_data(Name(value.clone()))),
            C::Nil => self.stack.push(Object::from_data(List(Vec::new()))),
            C::Pop => {
                self.stack.pop()?;
            }
            C::Def => {
                let key = *self.stack.pop()?.data().number()?;
                self.dictionary.define(key, self.stack.peek()?.clone());
            }
            C::Ref => {
                let key = *self.stack.pop()?.data().number()?;
                self.stack.push(self.dictionary.refer(key)?.clone());
            }
            C::Remove => {
                let key = *self.stack.pop()?.data().number()?;
                self.stack.push(self.dictionary.remove(key)?);
            }
            C::Pragma => {
                let object = self.stack.pop()?;
                if matches!(object.data(), Name(name) if name.namespace().is_empty() && name.component() == "debug")
                    || matches!(object.data(), List(items) if matches!(items.as_slice(), [Name(name)] if name.namespace().is_empty() && name.component() == "debug"))
                {
                    self.diagnostics.push(ArticleDiagnostic::DebugPragma {
                        line,
                        stack: self.stack.len(),
                        dictionary: self.dictionary.len(),
                    });
                }
            }
            C::Version => return Err("version marker must be at the start of the article".into()),
            C::Thm => self.export_theorem(line)?,
            C::Const => {
                let name = self.stack.pop()?;
                let name = interpretation.interpret_const(name.data().name()?);
                let constant = imports
                    .peek_const(name)
                    .cloned()
                    .unwrap_or_else(|| Object::from_data(Const(Constant::undefined(name.clone()))));
                self.stack.push(constant);
            }
            C::TypeOp => {
                let name = self.stack.pop()?;
                let name = interpretation.interpret_type_op(name.data().name()?);
                let operator = imports.peek_type_op(name).cloned().unwrap_or_else(|| {
                    Object::from_data(TypeOp(super::types::TypeOp::undefined(name.clone())))
                });
                self.stack.push(operator);
            }
            C::Axiom => {
                let [hypotheses, conclusion] = self.stack.pop_many()?;
                let sequent = decode_sequent(hypotheses.data(), conclusion.data())?;
                let proof = match imports.peek_thm(&sequent) {
                    Some(proof) => proof.clone(),
                    None => make_result(
                        command,
                        vec![hypotheses, conclusion],
                        Thm(Theorem::axiom(sequent)),
                        true,
                    )?,
                };
                self.stack.push(proof);
            }
            C::HdTl => {
                let list = self.stack.pop()?;
                self.stack.push_many(split_list(list)?);
            }
            C::DefineConst | C::DefineConstList => self.define_constant(command, interpretation)?,
            C::DefineTypeOp | C::DefineTypeOpLegacy => {
                self.define_type_operator(command, interpretation)?;
            }
            C::VarType | C::VarTerm | C::Assume | C::Refl | C::BetaConv | C::Sym => {
                let object = self.stack.pop()?;
                let value = object.data();
                let result = match command {
                    C::VarType => Type(HolType::variable(value.global_name()?.clone())),
                    C::VarTerm => Term(HolTerm::variable(value.variable()?.clone())),
                    C::Assume => Thm(Theorem::assume(value.term()?.clone())?),
                    C::Refl => Thm(Theorem::refl(value.term()?.clone())?),
                    C::BetaConv => Thm(Theorem::beta_conv(value.term()?.clone())?),
                    C::Sym => Thm(rule::sym(value.theorem()?)?),
                    _ => unreachable!("unary command group"),
                };
                let keep =
                    command.is_inference() || matches!(command, C::VarTerm) && !object.is_default();
                self.stack
                    .push(make_result(command, vec![object], result, keep)?);
            }
            C::Cons => {
                let [head, tail] = self.stack.pop_many()?;
                self.stack.push(cons_objects(head, tail)?);
            }
            C::AbsTerm
            | C::AppTerm
            | C::AbsThm
            | C::AppThm
            | C::ConstTerm
            | C::DeductAntisym
            | C::EqMp
            | C::OpType
            | C::ProveHyp
            | C::Subst
            | C::Trans
            | C::Var => {
                let [left, right] = self.stack.pop_many()?;
                let (l, r) = (left.data(), right.data());
                let result = match command {
                    C::AbsTerm => Term(HolTerm::abstract_over(
                        l.variable()?.clone(),
                        r.term()?.clone(),
                    )),
                    C::AppTerm => Term(HolTerm::apply(l.term()?.clone(), r.term()?.clone())?),
                    C::AbsThm => Thm(Theorem::abs(l.variable()?.clone(), r.theorem()?)?),
                    C::AppThm => Thm(Theorem::app(l.theorem()?, r.theorem()?)?),
                    C::ConstTerm => Term(HolTerm::constant(l.constant()?.clone(), r.ty()?.clone())),
                    C::DeductAntisym => Thm(Theorem::deduct_antisym(l.theorem()?, r.theorem()?)?),
                    C::EqMp => Thm(Theorem::eq_mp(l.theorem()?, r.theorem()?)?),
                    C::OpType => Type(HolType::operator(
                        l.type_operator()?.clone(),
                        decode_list(r, Data::ty)?,
                    )),
                    C::ProveHyp => Thm(rule::prove_hyp(l.theorem()?, r.theorem()?)?),
                    C::Subst => Thm(r.theorem()?.subst(&decode_subst(l)?)?),
                    C::Trans => Thm(rule::trans(l.theorem()?, r.theorem()?)?),
                    C::Var => Var(Variable::new(l.global_name()?.clone(), r.ty()?.clone())),
                    _ => unreachable!("binary command group"),
                };
                let keep = command.is_inference() || !left.is_default() || !right.is_default();
                self.stack
                    .push(make_result(command, vec![left, right], result, keep)?);
            }
        }
        Ok(())
    }

    fn define_constant(
        &mut self,
        command: &Command,
        interpretation: &Interpretation,
    ) -> Result<(), ExecutionError> {
        let [name, value] = self.stack.pop_many()?;
        let name = if *command == Command::DefineConst {
            Object::from_data(Name(
                interpretation.interpret_const(name.data().name()?).clone(),
            ))
        } else {
            interpret_constant_list(name, interpretation)?
        };
        let result = if *command == Command::DefineConst {
            let (constant, theorem) =
                Theorem::define_const(name.data().name()?.clone(), value.data().term()?.clone())?;
            [Const(constant), Thm(theorem)]
        } else {
            let names = name
                .data()
                .list()?
                .iter()
                .map(|value| {
                    let (name, variable) = value.pair()?;
                    Ok((name.name()?.clone(), variable.variable()?.clone()))
                })
                .collect::<Result<Vec<_>, super::object_data::ObjectShapeError>>()?;
            let (constants, theorem) = rule::define_const_list(names, value.data().theorem()?)?;
            [
                List(constants.into_iter().map(Const).collect()),
                Thm(theorem),
            ]
        };

        let args = vec![name, value];
        let values = Arc::from(result);
        let constant = Object::command_result(
            command.clone(),
            args.clone(),
            vec![],
            Arc::clone(&values),
            0,
        )?;
        let definitions = if *command == Command::DefineConst {
            vec![constant.clone()]
        } else {
            let mut list = constant.clone();
            let mut definitions = Vec::new();
            while !list.data().list()?.is_empty() {
                let [head, tail] = split_list(list)?;
                definitions.push(head);
                list = tail;
            }
            definitions
        };
        let theorem = Object::command_result(command.clone(), args, definitions, values, 1)?;
        self.stack.push_many([constant, theorem]);
        Ok(())
    }

    fn define_type_operator(
        &mut self,
        command: &Command,
        interpretation: &Interpretation,
    ) -> Result<(), ExecutionError> {
        let [name, abs, rep, vars, proof] = self.stack.pop_many::<5>()?;
        let args = [
            Object::from_data(Name(
                interpretation
                    .interpret_type_op(name.data().name()?)
                    .clone(),
            )),
            Object::from_data(Name(
                interpretation.interpret_const(abs.data().name()?).clone(),
            )),
            Object::from_data(Name(
                interpretation.interpret_const(rep.data().name()?).clone(),
            )),
            vars,
            proof,
        ];
        let [name, abs, rep, vars, proof] = &args;
        let define = if *command == Command::DefineTypeOpLegacy {
            |name, abs, rep, vars, proof: &Theorem| -> Result<_, ExecutionError> {
                Ok(rule::define_type_op_legacy(name, abs, rep, vars, proof)?)
            }
        } else {
            |name, abs, rep, vars, proof: &Theorem| -> Result<_, ExecutionError> {
                Ok(Theorem::define_type_op(name, abs, rep, vars, proof)?)
            }
        };
        let TypeDefinition {
            operator,
            abs,
            rep,
            abs_rep,
            rep_abs,
        } = define(
            name.data().name()?.clone(),
            abs.data().name()?.clone(),
            rep.data().name()?.clone(),
            decode_list(vars.data(), Data::name)?,
            proof.data().theorem()?,
        )?;
        let args = Vec::from(args);
        let generated: Arc<[Data]> = Arc::from([
            TypeOp(operator),
            Const(abs),
            Const(rep),
            Thm(abs_rep),
            Thm(rep_abs),
        ]);
        let result = |index, definitions| {
            Object::command_result(
                command.clone(),
                args.clone(),
                definitions,
                Arc::clone(&generated),
                index,
            )
        };
        let operator = result(0, vec![])?;
        let abs = result(1, vec![operator.clone()])?;
        let rep = result(2, vec![operator.clone()])?;
        let definitions = vec![rep.clone(), abs.clone(), operator.clone()];
        let abs_rep = result(3, definitions.clone())?;
        let rep_abs = result(4, definitions)?;
        self.stack.push_many([operator, abs, rep, abs_rep, rep_abs]);
        Ok(())
    }

    fn export_theorem(&mut self, line: usize) -> Result<(), ExecutionError> {
        let [proof, hypotheses, conclusion] = self.stack.pop_many()?;
        let theorem = check_export(&proof, &hypotheses, &conclusion)?;
        match self.exports.entry(theorem.sequent().clone()) {
            Entry::Vacant(entry) => {
                entry.insert(TheoremExport {
                    proof,
                    hypotheses,
                    conclusion,
                    theorem,
                });
            }
            Entry::Occupied(mut entry) => {
                self.diagnostics
                    .push(ArticleDiagnostic::RedundantTheorem { line });
                let existing = entry.get();
                let proof = proof.min(existing.proof.clone());
                let hypotheses = hypotheses.min(existing.hypotheses.clone());
                let conclusion = conclusion.min(existing.conclusion.clone());
                let theorem = check_export(&proof, &hypotheses, &conclusion)?;
                entry.insert(TheoremExport {
                    proof,
                    hypotheses,
                    conclusion,
                    theorem,
                });
            }
        }
        Ok(())
    }
}

fn decode_list<T: Clone>(
    value: &Data,
    element: impl Fn(&Data) -> Result<&T, super::object_data::ObjectShapeError>,
) -> Result<Vec<T>, super::object_data::ObjectShapeError> {
    value
        .list()?
        .iter()
        .map(|item| element(item).cloned())
        .collect()
}

fn make_result(
    command: &Command,
    arguments: Vec<ArticleObject>,
    value: Data,
    keep: bool,
) -> Result<ArticleObject, ExecutionError> {
    if keep {
        Ok(Object::command_result(
            command.clone(),
            arguments,
            vec![],
            Arc::from([value]),
            0,
        )?)
    } else {
        Ok(Object::from_data(value))
    }
}

fn cons_objects(head: ArticleObject, tail: ArticleObject) -> Result<ArticleObject, ExecutionError> {
    let data = List(
        std::iter::once(head.data().clone())
            .chain(tail.data().list()?.iter().cloned())
            .collect(),
    );
    let keep = !head.is_default() || !tail.is_default();
    make_result(&Command::Cons, vec![head, tail], data, keep)
}

/// Rename names in the definition list while retaining the variable Objects.
fn interpret_constant_list(
    mut list: ArticleObject,
    interpretation: &Interpretation,
) -> Result<ArticleObject, ExecutionError> {
    let mut definitions = Vec::new();
    while !list.data().list()?.is_empty() {
        let [pair, tail] = split_list(list)?;
        pair.data().pair()?;
        let [name, variable_tail] = split_list(pair)?;
        let name = Object::from_data(Name(
            interpretation.interpret_const(name.data().name()?).clone(),
        ));
        definitions.push(cons_objects(name, variable_tail)?);
        list = tail;
    }
    for definition in definitions.into_iter().rev() {
        list = cons_objects(definition, list)?;
    }
    Ok(list)
}

fn split_list(list: ArticleObject) -> Result<[ArticleObject; 2], ExecutionError> {
    if let Provenance::Special {
        command: Command::Cons,
        arguments,
        ..
    } = list.provenance()
    {
        if let [head, tail] = arguments.as_slice() {
            return Ok([head.clone(), tail.clone()]);
        }
    }
    let (head, tail) = list
        .data()
        .list()?
        .split_first()
        .ok_or("cannot split an empty list")?;
    let head = head.clone();
    let tail = List(tail.to_vec());
    if list.is_default() {
        return Ok([Object::from_data(head), Object::from_data(tail)]);
    }
    let values = Arc::from([head, tail]);
    let head = Object::command_result(
        Command::HdTl,
        vec![list.clone()],
        vec![],
        Arc::clone(&values),
        0,
    )?;
    let tail = Object::command_result(Command::HdTl, vec![list], vec![], values, 1)?;
    Ok([head, tail])
}

fn decode_sequent(hypotheses: &Data, conclusion: &Data) -> Result<Sequent, ExecutionError> {
    let hypotheses = decode_list(hypotheses, Data::term)?;
    let count = hypotheses.len();
    let sequent = Sequent::new(hypotheses, conclusion.term()?.clone())?;
    if sequent.hypotheses().len() != count {
        return Err("alpha-equivalent hypotheses in sequent".into());
    }
    Ok(sequent)
}

fn check_export(
    proof: &ArticleObject,
    hypotheses: &ArticleObject,
    conclusion: &ArticleObject,
) -> Result<Theorem, ExecutionError> {
    let sequent = decode_sequent(hypotheses.data(), conclusion.data())?;
    Ok(rule::alpha(&sequent, proof.data().theorem()?)?)
}

fn decode_subst(data: &Data) -> Result<TermSubst, ExecutionError> {
    let (types, terms) = data.pair()?;
    let types = types
        .list()?
        .iter()
        .map(|value| {
            let (name, ty) = value.pair()?;
            Ok((name.name()?.clone(), ty.ty()?.clone()))
        })
        .collect::<Result<Vec<_>, super::object_data::ObjectShapeError>>()?;
    let terms = terms
        .list()?
        .iter()
        .map(|value| {
            let (variable, term) = value.pair()?;
            Ok((variable.variable()?.clone(), term.term()?.clone()))
        })
        .collect::<Result<Vec<_>, super::object_data::ObjectShapeError>>()?;
    Ok(TermSubst::new(TypeSubst::new(types), terms)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::types::Type;

    #[test]
    fn reads_a_reflexivity_proof_and_resolves_dictionary_references() {
        let result = read_text(
            r#"
            # Construct a Boolean variable and prove reflexivity.
            6 version
            "bool" typeOp nil opType 0 def pop
            "x" 0 ref var varTerm 1 def refl
            nil
            "=" const "->" typeOp 2 def
            0 ref
            2 ref 0 ref 0 ref nil cons cons opType
            nil cons cons opType
            constTerm
            1 ref appTerm
            1 remove appTerm
            thm
            0 remove pop 2 remove pop
        "#,
        )
        .unwrap();

        assert_eq!(result.version, ArticleVersion::V6);
        assert_eq!(result.stack_remaining, 0);
        assert_eq!(result.dictionary_remaining, 0);
        assert_eq!(result.inferences, BTreeMap::from([(Command::Refl, 1)]));
        let export = result.exports.values().next().unwrap();
        let (left, right) = export.theorem.conclusion().as_equality().unwrap();
        assert_eq!(left, right);
        assert_eq!(left.ty(), &Type::bool());
        assert!(export.theorem.axioms().is_empty());
        assert!(matches!(
            export.proof.provenance(),
            Provenance::Special {
                command: Command::Refl,
                ..
            }
        ));
    }

    #[test]
    fn an_axiom_command_can_reuse_the_exact_imported_proof_object() {
        let proof = read_text(
            r#"
            "bool" typeOp nil opType 0 def pop
            "x" 0 ref var varTerm 1 def refl
            nil
            "=" const "->" typeOp 2 def
            0 ref
            2 ref 0 ref 0 ref nil cons cons opType
            nil cons cons opType
            constTerm
            1 ref appTerm
            1 remove appTerm
            thm
            0 remove pop 2 remove pop
        "#,
        )
        .unwrap();
        let imports = ObjectThms::from_exports(proof.exports.values()).unwrap();

        let dependent = r#"
            nil
            "bool" typeOp nil opType 0 def pop
            "x" 0 ref var varTerm 1 def pop
            "=" const "->" typeOp 2 def
            0 ref
            2 ref 0 ref 0 ref nil cons cons opType
            nil cons cons opType
            constTerm
            1 ref appTerm
            1 remove appTerm
            3 def axiom
            nil 3 remove thm
            0 remove pop 2 remove pop
        "#;
        let standalone = read_text(dependent).unwrap();
        let dependent = read_text_with_imports(dependent, &imports).unwrap();

        let original = proof.exports.values().next().unwrap();
        let standalone = standalone.exports.values().next().unwrap();
        let imported = dependent.exports.values().next().unwrap();

        assert_eq!(standalone.theorem.axioms().len(), 1);
        assert!(imported.theorem.axioms().is_empty());
        assert_eq!(imported.proof.id(), original.proof.id());
        assert_eq!(imported.theorem.sequent(), original.theorem.sequent());
    }

    #[test]
    fn interpretation_maps_symbol_names_before_import_lookup() {
        let defined = read_text(concat!(
            r#"nil "P" const "bool" typeOp nil opType constTerm 0 def axiom "#,
            "nil 0 remove thm",
        ))
        .unwrap();
        let imports = ObjectThms::from_exports(defined.exports.values()).unwrap();
        let interpretation = r#"
            const "Foreign.P" as "P"
            type "Foreign.bool" as "bool"
        "#
        .parse()
        .unwrap();
        let alias = concat!(
            r#"nil "Foreign.P" const "Foreign.bool" typeOp nil opType constTerm 0 def axiom "#,
            "nil 0 remove thm",
        );
        let replay = read_text_with_context(alias, &imports, &interpretation).unwrap();
        let original = defined.exports.values().next().unwrap();
        let export = replay.exports.values().next().unwrap();
        assert_eq!(export.proof.id(), original.proof.id());
        assert_eq!(interpretation.restrict(&imports), Interpretation::natural());
    }

    #[test]
    fn refuses_to_export_a_conclusion_different_from_the_proof() {
        let result = read_text(concat!(
            "nil \"P\" const \"bool\" typeOp nil opType constTerm axiom\n",
            "nil \"Q\" const \"bool\" typeOp nil opType constTerm thm",
        ));
        let error = result.err().unwrap();
        assert_eq!(error.line, Some(2));
        assert_eq!(error.command, Some(Command::Thm));
        assert!(error.to_string().contains("not alpha-equivalent"));
    }

    #[test]
    fn legacy_default_and_version_checks_match_the_article_format() {
        assert_eq!(read_text("").unwrap().version, ArticleVersion::V5);
        let explicit_default = read_text("5 version").unwrap();
        assert_eq!(
            explicit_default.diagnostics,
            [ArticleDiagnostic::ExplicitDefaultVersion]
        );
        assert!(read_text("7 version").is_err());
        assert!(read_text("nil 6 version").is_err());
        assert_eq!(
            ArticleVersion::V5.interpret(Command::DefineTypeOp),
            Command::DefineTypeOpLegacy
        );
    }
}
