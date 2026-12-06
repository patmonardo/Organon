//! Record kernel inferences for a Rust derivation and recover their article Objects.

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap, HashSet},
    error::Error,
    fmt,
    sync::Arc,
};

use super::{
    command::Command,
    object_data::ObjectData as Data,
    object_read::{construct_object, construct_objects, ArticleObject, TheoremExport},
    object_store::{ObjectStore, StoreError},
    object_thms::ObjectThms,
    term_subst::TermSubst,
    theorem::Theorem,
};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

thread_local! {
    static RECORDING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn recording() -> bool {
    RECORDING.get()
}

pub(super) struct ProofStep {
    pub(super) command: Command,
    pub(super) arguments: Vec<Data>,
}

impl fmt::Debug for ProofStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProofStep")
            .field("command", &self.command)
            .finish_non_exhaustive()
    }
}

pub(super) fn substitution_data(substitution: &TermSubst) -> Data {
    let types = substitution
        .type_subst()
        .replacements()
        .iter()
        .map(|(name, ty)| Data::List(vec![Data::Name(name.clone()), Data::Type(ty.clone())]))
        .collect();
    let terms = substitution
        .replacements()
        .iter()
        .map(|(var, term)| Data::List(vec![Data::Var(var.clone()), Data::Term(term.clone())]))
        .collect();
    Data::List(vec![Data::List(types), Data::List(terms)])
}

pub(super) fn derive(
    imports: &ObjectThms,
    derive: impl FnOnce() -> Result<Theorem>,
) -> Result<TheoremExport> {
    struct RestoreRecording(bool);
    impl Drop for RestoreRecording {
        fn drop(&mut self) {
            RECORDING.set(self.0);
        }
    }

    let theorem = {
        let _restore = RestoreRecording(RECORDING.replace(true));
        derive()?
    };
    // Replaying a recorded step already produces an Object. Suspend tracing
    // here even when an outer derivation is active.
    let _restore = RestoreRecording(RECORDING.replace(false));
    let mut replay = Replay {
        imports,
        root: &theorem,
        objects: ObjectStore::term_builder(),
        proofs: HashMap::new(),
        loaded_symbols: BTreeSet::new(),
    };
    replay.steps(&theorem)?;
    let proof = replay.theorem(&theorem)?;
    let [hypotheses, conclusion] = replay.statement(&theorem)?;
    Ok(TheoremExport {
        proof,
        hypotheses,
        conclusion,
        theorem,
    })
}

struct Replay<'a> {
    imports: &'a ObjectThms,
    root: &'a Theorem,
    objects: ObjectStore,
    proofs: HashMap<*const ProofStep, ArticleObject>,
    loaded_symbols: BTreeSet<super::name::Name>,
}

impl Replay<'_> {
    fn steps(&mut self, theorem: &Theorem) -> Result<()> {
        let mut pending = vec![(theorem, false)];
        while let Some((theorem, ready)) = pending.pop() {
            let Some(step) = &theorem.proof else { continue };
            let key = Arc::as_ptr(step);
            if self.proofs.contains_key(&key) {
                continue;
            }
            if !ready {
                pending.push((theorem, true));
                for argument in step.arguments.iter().rev() {
                    if let Data::Thm(premise) = argument {
                        pending.push((premise, false));
                    }
                }
                continue;
            }
            let arguments = step
                .arguments
                .iter()
                .map(|argument| match argument {
                    Data::Thm(premise) => self.theorem(premise),
                    data => self.value(data),
                })
                .collect::<Result<Vec<_>>>()?;
            let proof = if step.command == Command::DefineConst {
                let [constant, proof] = construct_objects(&step.command, arguments)?;
                self.objects.add(&constant);
                proof
            } else {
                construct_object(&step.command, arguments)?
            };
            let replayed = proof.data().theorem()?;
            if replayed.sequent() != theorem.sequent() || replayed.axioms() != theorem.axioms() {
                return Err("recorded inference replays to a different theorem".into());
            }
            self.proofs.insert(key, proof);
        }
        Ok(())
    }

    fn theorem(&mut self, theorem: &Theorem) -> Result<ArticleObject> {
        if let Some(step) = &theorem.proof {
            return self
                .proofs
                .get(&Arc::as_ptr(step))
                .cloned()
                .ok_or_else(|| "missing recorded inference".into());
        }
        if let Some(proof) = self.imports.peek_thm(theorem.sequent()) {
            if proof.data().theorem()?.axioms() == theorem.axioms() {
                return Ok(proof.clone());
            }
        }
        if theorem.axioms().len() == 1 && theorem.axioms().contains(theorem.sequent()) {
            let arguments = self.statement(theorem)?;
            return construct_object(&Command::Axiom, Vec::from(arguments));
        }
        Err("cannot serialize a theorem without its recorded proof".into())
    }

    fn value(&mut self, data: &Data) -> Result<ArticleObject> {
        loop {
            match self.objects.build(data) {
                Ok(object) => return Ok(object),
                Err(StoreError::MissingDefinition(name))
                    if self.loaded_symbols.insert(name.clone()) =>
                {
                    let constant = self.imports.peek_const(&name);
                    let operator = self.imports.peek_type_op(&name);
                    if constant.is_some() || operator.is_some() {
                        self.objects.add_all(constant.into_iter().chain(operator));
                    } else if let Some(definition) = find_definition(self.root, &name) {
                        // A term argument may mention a local constant before
                        // traversal reaches the premise proving its definition.
                        self.steps(definition)?;
                    } else {
                        return Err(StoreError::MissingDefinition(name).into());
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    fn statement(&mut self, theorem: &Theorem) -> Result<[ArticleObject; 2]> {
        let hypotheses = Data::List(
            theorem
                .hypotheses()
                .iter()
                .cloned()
                .map(Data::Term)
                .collect(),
        );
        let conclusion = Data::Term(theorem.conclusion().clone());
        Ok([self.value(&hypotheses)?, self.value(&conclusion)?])
    }
}

fn find_definition<'a>(root: &'a Theorem, name: &super::name::Name) -> Option<&'a Theorem> {
    let mut pending = vec![root];
    let mut visited = HashSet::new();
    while let Some(theorem) = pending.pop() {
        let Some(step) = &theorem.proof else { continue };
        if !visited.insert(Arc::as_ptr(step)) {
            continue;
        }
        if step.command == Command::DefineConst
            && matches!(step.arguments.first(), Some(Data::Name(defined)) if defined == name)
        {
            return Some(theorem);
        }
        pending.extend(step.arguments.iter().filter_map(|argument| match argument {
            Data::Thm(premise) => Some(premise),
            _ => None,
        }));
    }
    None
}
