// Original ObjectWrite source copyright (c) 2004 Joe Leslie-Hurd.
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

//! Generate OpenTheory article commands from exported proof Objects.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use super::{
    article::Article,
    article_version::ArticleVersion,
    command::Command,
    name::Name,
    object::Provenance,
    object_data::ObjectData,
    object_read::{ArticleObject, ReadArticle, TheoremExport},
    object_thms::ObjectThms,
    proof,
    sequent::Sequent,
    term::ConstantProvenance,
    theorem::Theorem,
    theory_graph::NativeTheoryBackend,
};

/// Emit explicit dictionary definitions for repeated payloads and remove each
/// reference when its final use is reached.
pub fn to_commands(
    version: ArticleVersion,
    exports: &BTreeMap<Sequent, TheoremExport>,
) -> Result<Vec<Command>, ArticleWriteError> {
    let mut dictionary = Dictionary {
        references: count_references(exports)?,
        keys: BTreeMap::new(),
        next_key: 0,
    };
    let mut commands = Vec::new();
    if version == ArticleVersion::V6 {
        commands.extend([Command::Num(6), Command::Version]);
    }

    let mut tasks = export_tasks(exports);
    while let Some(task) = tasks.pop() {
        match task {
            Task::Value(value) => {
                if !dictionary.use_key(value.data(), &mut commands) {
                    value.schedule(&mut tasks)?;
                }
            }
            Task::Command(command) => {
                if !version.supports(&command) {
                    return Err(ArticleWriteError::UnsupportedCommand { version, command });
                }
                commands.push(command);
            }
            Task::Generated { values, result } => {
                // Multi-result commands push their final result on top.
                // Leave result zero on the stack, or recover the requested
                // result from the dictionary after popping all outputs.
                for value in values.iter().skip(usize::from(result == 0)).rev() {
                    dictionary.add_key(value, &mut commands)?;
                    commands.push(Command::Pop);
                }
                if result == 0 {
                    dictionary.add_key(&values[0], &mut commands)?;
                } else if !dictionary.use_key(&values[result], &mut commands) {
                    return Err(ArticleWriteError::MissingResult(result));
                }
            }
        }
    }

    if !dictionary.references.is_empty() || !dictionary.keys.is_empty() {
        return Err(ArticleWriteError::UnconsumedReferences);
    }
    Ok(commands)
}

pub(crate) fn exports_to_text(
    version: ArticleVersion,
    exports: &BTreeMap<Sequent, TheoremExport>,
) -> Result<String, ArticleWriteError> {
    let mut text = String::new();
    for command in to_commands(version, exports)? {
        writeln!(text, "{command}").expect("writing to a String");
    }
    Ok(text)
}

pub fn to_text(article: &ReadArticle) -> Result<String, ArticleWriteError> {
    exports_to_text(article.version, &article.exports)
}

pub fn write_file(path: impl AsRef<Path>, article: &ReadArticle) -> Result<(), ArticleWriteError> {
    let text = to_text(article)?;
    fs::write(path, text).map_err(ArticleWriteError::Io)
}

/// Export a realized theory's article with the recorded proofs of its theorems.
/// The target version must support all commands used by those proofs.
pub fn write_article(
    path: impl AsRef<Path>,
    version: ArticleVersion,
    article: &Article<NativeTheoryBackend>,
) -> Result<(), ArticleWriteError> {
    let text = exports_to_text(version, article.thms(&NativeTheoryBackend).exports())?;
    fs::write(path, text).map_err(ArticleWriteError::Io)
}

/// Record a Rust derivation and export it as a standalone OpenTheory article.
/// Previously derived premises must have matching recorded proofs in `imports`.
pub fn derive_article(
    version: ArticleVersion,
    imports: &ObjectThms,
    derive: impl FnOnce() -> Result<Theorem, Box<dyn Error + Send + Sync>>,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let export = proof::derive(imports, derive)?;
    let exports = BTreeMap::from([(export.theorem.sequent().clone(), export)]);
    Ok(exports_to_text(version, &exports)?)
}

enum Task<'a> {
    Value(Value<'a>),
    Command(Command),
    Generated {
        values: Arc<[ObjectData]>,
        result: usize,
    },
}

enum Value<'a> {
    Object(&'a ArticleObject),
    Data(ObjectData),
}

impl<'a> Value<'a> {
    fn data(&self) -> &ObjectData {
        match self {
            Self::Object(object) => object.data(),
            Self::Data(data) => data,
        }
    }

    fn schedule(self, tasks: &mut Vec<Task<'a>>) -> Result<(), ArticleWriteError> {
        if let Self::Object(object) = &self {
            // Numbers, names, and empty lists can always be emitted directly.
            if object.data().in_dictionary() {
                if let Provenance::Special {
                    command,
                    arguments,
                    generated,
                    result,
                    ..
                } = object.provenance()
                {
                    tasks.push(Task::Generated {
                        values: Arc::clone(generated),
                        result: *result,
                    });
                    tasks.push(Task::Command(command.clone()));
                    tasks.extend(
                        arguments
                            .iter()
                            .rev()
                            .map(|arg| Task::Value(Self::Object(arg))),
                    );
                    return Ok(());
                }
            }
        }

        let data = match self {
            Self::Object(object) => object.data().clone(),
            Self::Data(data) => data,
        };
        match &data {
            ObjectData::Const(c) if !matches!(c.provenance(), ConstantProvenance::Undefined) => {
                return Err(ArticleWriteError::MissingDefinition(c.name().clone()));
            }
            ObjectData::TypeOp(op) if op.definition().is_some() => {
                return Err(ArticleWriteError::MissingDefinition(op.name().clone()));
            }
            ObjectData::Thm(theorem)
                if theorem.axioms().len() != 1 || !theorem.axioms().contains(theorem.sequent()) =>
            {
                return Err(ArticleWriteError::MissingProof);
            }
            _ => {}
        }
        let (command, arguments) = data.command();
        tasks.push(Task::Generated {
            values: Arc::from([data]),
            result: 0,
        });
        tasks.push(Task::Command(command));
        tasks.extend(
            arguments
                .into_iter()
                .rev()
                .map(|arg| Task::Value(Self::Data(arg))),
        );
        Ok(())
    }
}

fn export_tasks(exports: &BTreeMap<Sequent, TheoremExport>) -> Vec<Task<'_>> {
    let mut tasks = Vec::new();
    for export in exports.values().rev() {
        tasks.push(Task::Command(Command::Thm));
        tasks.push(Task::Value(Value::Object(&export.conclusion)));
        tasks.push(Task::Value(Value::Object(&export.hypotheses)));
        tasks.push(Task::Value(Value::Object(&export.proof)));
    }
    tasks
}

fn count_references(
    exports: &BTreeMap<Sequent, TheoremExport>,
) -> Result<BTreeMap<DictionaryValue, usize>, ArticleWriteError> {
    let mut references = BTreeMap::new();
    let mut tasks = export_tasks(exports);
    while let Some(task) = tasks.pop() {
        match task {
            Task::Value(value) => {
                if value.data().in_dictionary() {
                    if let Some(count) = references.get_mut(&DictionaryValue(value.data().clone()))
                    {
                        *count += 1;
                    } else {
                        value.schedule(&mut tasks)?;
                    }
                }
            }
            Task::Generated { values, result } => {
                for value in values.iter().filter(|value| value.in_dictionary()) {
                    references
                        .entry(DictionaryValue(value.clone()))
                        .or_insert(0);
                }
                if result != 0 {
                    *references
                        .entry(DictionaryValue(values[result].clone()))
                        .or_insert(0) += 1;
                }
            }
            Task::Command(_) => {}
        }
    }
    references.retain(|_, count| *count > 0);
    Ok(references)
}

// ObjectData compares theorems by sequent alone. The writer also needs
// their axiom dependencies so that dictionary reuse preserves the proof's
// basis, including when a theorem occurs inside a list.
struct DictionaryValue(ObjectData);

impl Ord for DictionaryValue {
    fn cmp(&self, other: &Self) -> Ordering {
        fn compare_axioms(left: &ObjectData, right: &ObjectData) -> Ordering {
            match (left, right) {
                (ObjectData::Thm(left), ObjectData::Thm(right)) => {
                    left.axioms().cmp(right.axioms())
                }
                (ObjectData::List(left), ObjectData::List(right)) => left
                    .iter()
                    .zip(right)
                    .map(|(left, right)| compare_axioms(left, right))
                    .find(|order| !order.is_eq())
                    .unwrap_or(Ordering::Equal),
                _ => Ordering::Equal,
            }
        }
        self.0
            .cmp(&other.0)
            .then_with(|| compare_axioms(&self.0, &other.0))
    }
}

impl PartialOrd for DictionaryValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for DictionaryValue {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for DictionaryValue {}

struct Dictionary {
    references: BTreeMap<DictionaryValue, usize>,
    keys: BTreeMap<DictionaryValue, i64>,
    next_key: i64,
}

impl Dictionary {
    fn add_key(
        &mut self,
        value: &ObjectData,
        commands: &mut Vec<Command>,
    ) -> Result<(), ArticleWriteError> {
        if !value.in_dictionary() {
            return Ok(());
        }
        let value = DictionaryValue(value.clone());
        if self.references.contains_key(&value) && !self.keys.contains_key(&value) {
            let key = self.next_key;
            self.next_key = key
                .checked_add(1)
                .ok_or(ArticleWriteError::DictionaryOverflow)?;
            self.keys.insert(value, key);
            commands.extend([Command::Num(key), Command::Def]);
        }
        Ok(())
    }

    fn use_key(&mut self, value: &ObjectData, commands: &mut Vec<Command>) -> bool {
        if !value.in_dictionary() {
            return false;
        }
        let value = DictionaryValue(value.clone());
        let Some(&key) = self.keys.get(&value) else {
            return false;
        };
        let count = self
            .references
            .get_mut(&value)
            .expect("dictionary keys have remaining references");
        *count -= 1;
        let command = if *count == 0 {
            self.references.remove(&value);
            self.keys.remove(&value);
            Command::Remove
        } else {
            Command::Ref
        };
        commands.extend([Command::Num(key), command]);
        true
    }
}

#[derive(Debug)]
pub enum ArticleWriteError {
    UnsupportedCommand {
        version: ArticleVersion,
        command: Command,
    },
    MissingDefinition(Name),
    MissingProof,
    MissingResult(usize),
    UnconsumedReferences,
    DictionaryOverflow,
    Io(io::Error),
}

impl fmt::Display for ArticleWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedCommand { version, command } => {
                write!(f, "{command} is unavailable in article version {version}")
            }
            Self::MissingDefinition(name) => write!(f, "no recorded definition for {name}"),
            Self::MissingProof => {
                f.write_str("cannot serialize a theorem without its recorded proof")
            }
            Self::MissingResult(index) => write!(f, "cannot retrieve generated result {index}"),
            Self::UnconsumedReferences => {
                f.write_str("article writer left unused dictionary references")
            }
            Self::DictionaryOverflow => f.write_str("article dictionary key space exhausted"),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ArticleWriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::{
        name::Name,
        object::Object,
        object_read::{read_text, ReadArticle},
        object_thms::ObjectThms,
        term::{Term, Variable},
        theorem::Theorem,
        types::Type,
    };

    fn export(theorem: Theorem, proof: ArticleObject) -> TheoremExport {
        let hypotheses = Object::from_data(ObjectData::List(
            theorem
                .hypotheses()
                .iter()
                .cloned()
                .map(ObjectData::Term)
                .collect(),
        ));
        let conclusion = Object::from_data(ObjectData::Term(theorem.conclusion().clone()));
        TheoremExport {
            proof,
            hypotheses,
            conclusion,
            theorem,
        }
    }

    fn object(command: Command, arguments: Vec<ArticleObject>, theorem: &Theorem) -> ArticleObject {
        Object::command_result(
            command,
            arguments,
            vec![],
            Arc::from([ObjectData::Thm(theorem.clone())]),
            0,
        )
        .unwrap()
    }

    fn article(exports: impl IntoIterator<Item = TheoremExport>) -> ReadArticle {
        let mut article = read_text("6 version").unwrap();
        article.exports = exports
            .into_iter()
            .map(|entry| (entry.theorem.sequent().clone(), entry))
            .collect();
        article
    }

    #[test]
    fn emits_shared_dictionary_entries_and_releases_the_last_reference() {
        let x = Term::variable(Variable::new(Name::global("x"), Type::bool()));
        let theorem = Theorem::refl(x.clone()).unwrap();
        let argument = Object::from_data(ObjectData::Term(x));
        let proof = object(Command::Refl, vec![argument], &theorem);
        let article = article([export(theorem, proof)]);
        let commands = to_commands(article.version, &article.exports).unwrap();

        assert!(commands.contains(&Command::Def));
        assert!(commands.contains(&Command::Remove));
        let replay = read_text(&to_text(&article).unwrap()).unwrap();
        assert_eq!(
            replay.exports.keys().collect::<Vec<_>>(),
            article.exports.keys().collect::<Vec<_>>()
        );
        assert!(replay
            .exports
            .values()
            .all(|entry| entry.theorem.axioms().is_empty()));
        assert_eq!(
            (0, 0),
            (replay.stack_remaining, replay.dictionary_remaining)
        );
    }

    #[test]
    fn realized_article_serializes_the_proof_selected_by_union() {
        let x = Term::variable(Variable::new(Name::global("x"), Type::bool()));
        let theorem = Theorem::refl(x.clone()).unwrap();
        let proof = object(
            Command::Refl,
            vec![Object::from_data(ObjectData::Term(x))],
            &theorem,
        );
        let proved = ObjectThms::from_exports([&export(theorem.clone(), proof)]).unwrap();
        let axiom = Theorem::axiom(theorem.sequent().clone());
        let proof = Object::from_data(ObjectData::Thm(axiom.clone()));
        let assumed = ObjectThms::from_exports([&export(axiom, proof)]).unwrap();

        let union = assumed.union(&proved);
        let text = exports_to_text(ArticleVersion::V6, union.exports()).unwrap();
        let replay = read_text(&text).unwrap();
        assert_eq!(replay.exports.len(), 1);
        assert!(replay.exports[theorem.sequent()]
            .theorem
            .axioms()
            .is_empty());
        assert_eq!(replay.inferences.get(&Command::Refl), Some(&1));
    }

    #[test]
    fn dictionary_distinguishes_proofs_of_one_sequent_with_different_axioms() {
        let x = Term::variable(Variable::new(Name::global("x"), Type::bool()));
        let first = Theorem::refl(x.clone()).unwrap();
        let first_proof = object(
            Command::Refl,
            vec![Object::from_data(ObjectData::Term(x))],
            &first,
        );
        let first = export(first, first_proof);
        let assumed = Theorem::axiom(first.theorem.sequent().clone());
        let assumed_object = object(
            Command::Axiom,
            vec![first.hypotheses.clone(), first.conclusion.clone()],
            &assumed,
        );
        let second = Theorem::deduct_antisym(&assumed, &assumed).unwrap();
        let second_proof = object(
            Command::DeductAntisym,
            vec![assumed_object.clone(), assumed_object],
            &second,
        );
        let article = article([first, export(second, second_proof)]);

        let replay = read_text(&to_text(&article).unwrap()).unwrap();
        for (sequent, entry) in &article.exports {
            assert_eq!(
                replay.exports[sequent].theorem.axioms(),
                entry.theorem.axioms()
            );
        }
    }

    #[test]
    fn refuses_to_turn_an_unrecorded_proof_into_an_axiom() {
        let x = Term::variable(Variable::new(Name::global("x"), Type::bool()));
        let theorem = Theorem::refl(x).unwrap();
        let proof = Object::from_data(ObjectData::Thm(theorem.clone()));
        let article = article([export(theorem, proof)]);
        assert!(matches!(
            to_text(&article),
            Err(ArticleWriteError::MissingProof)
        ));
    }
}
