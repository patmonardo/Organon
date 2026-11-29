# ADR: GDSL as an External Language for Frame Applications

- Date: 2026-11-24
- Status: speculative sketch, deliberately non-binding; no implementation accepted
- Scope: an imagined external surface over the current internal DSLs
- Layer: Kernel execution, Agent orchestration, and Logic interpretation, with their boundaries explicit
- Target: conceptual validity and rationale coherence, grounded by inspectable execution

## Invitation

What if an Oculus application could be read as a small book of executable
definitions: here is the evidence, here are the Features, here is the Process,
and here is what we can establish about its result?

GDSL could give that book three cooperating semantic regions:

| Region | Its work | Its proposed surface |
|---|---|---|
| GQL | Graph structures, patterns, relationships, queries | `gql` blocks with named graph views |
| ML, meaning our MetaLanguage | Model–Feature definitions and execution through Plan | typed declarations, functions, bindings, composition |
| OL | Interpretation, satisfaction, consequence | `ol` formulas and explicit evaluation/proof operations |

The application is a LogicFrame supported by the BaseFrame–MetaFrame Dyad.
`application` below is proposed syntax for that relationship. It introduces no
fourth root Frame. The nine Components keep ownership of their Objects and
their `frames.rs` adapters.

**Every GDSL code block in this document is invented syntax. None is a runnable
example or a claim of parser support.** Tomorrow's internal GDSL v0 specification
remains a separate task.

## Context: the machinery beneath the fantasy

The current Rust examples already expose useful ingredients:

- [`dataset_mf_plan_gql`](../examples/dataset_mf_plan_gql.rs) shows authored Plan Objects,
  their graph view, and the resulting Path's optimized execution explanation.
- [`dataset_lf_corpus_gql`](../examples/dataset_lf_corpus_gql.rs) distinguishes Document
  occurrences, Source witnesses, annotation spans and provenance.
- [`dataset_lf_language_gql`](../examples/dataset_lf_language_gql.rs) fits modules,
  inspects their records and runs a restored tagger payload.
- [`dataset_lf_logic_gql`](../examples/dataset_lf_logic_gql.rs) builds a LogicFrame,
  queries its three Components, and demonstrates admission, satisfaction, proof
  attempts and replay.

These are internal Rust APIs and macros. An external language would need a
parser, name resolution, typing rules, source locations and explicit lowering
into those operations. The existing GQL views are read-only. They do not supply
a general inverse mapping from graph mutations into validated Component state.

The older [GDSL definition draft](GDSL-DEFINITION-DESIGN.md),
[Plan language proposal](GDSL-PLAN-LANGUAGE-PROPOSAL.md), and
[enterprise ingress vision](ENTERPRISE-GDSL-INTERNAL-EXTERNAL-VISION.md) provide
design context with different scopes and assumptions. This sketch explores the
current Frame application surface; it does not supersede their contracts or
settle enterprise transport and gateway policy.

## Fantasy A: the application is the readable unit

Imagine opening this in Oculus:

```gdsl
application NounStudy {
  corpus Evidence = texts {
    "doc/0" = "dog barks";
    "doc/1" = "dog sleeps";
  };

  form POS {
    sorts {
      word;
      N   below word;
      NN  below N;
      V   below word;
      VBZ below V;
    }
    license pos : word;
    read pos after "/";
  }

  corpus Tagged = annotate Evidence.pos under POS using lookup {
    "dog"    => NN;
    "barks"  => VBZ;
    "sleeps" => VBZ;
  } provenance {
    annotator = "dictionary";
    derivation = "authored lookup";
  };

  model DocumentShape {
    input view Document = { fileid : Text, text : Text };
    output view Measured = Document + { chars : Nat };

    feature chars = fn row => length_chars(row.text);
  }

  plan Describe =
    from Tagged.documents
    |> derive DocumentShape.chars
    |> retain [fileid, text, chars];

  let frame = run Describe on Tagged;

  language Tagger = fit unigram
    from frame.corpus.pos
    under POS;

  let admitted = admit [Tagger] into frame;
  let words = interpret admitted.corpus.pos under POS;

  let noun_is_word = ol words {
    forall x. NN(x) -> word(x)
  };

  let observed = evaluate noun_is_word in words;
  let attempt = prove noun_is_word
    from words.premises
    using resolution;

  let final = record into admitted {
    formulas = [noun_is_word];
    proof_attempts = [attempt];
  };

  report Proofs = gql view(final, Logic.judgments) {
    MATCH (p:ProofAttempt)
    RETURN p.goal AS goal, p.proved AS proved;
  };

  show final.appearance;
  show observed;
  show Proofs;
  checkpoint final into folder "./noun-study";
}
```

The interesting part is the sequence of meanings. Source text becomes witnessed
Corpus content. A Form gives an annotation its licensed reading. Features define
deferred work; a Plan realizes it. Language modules retain the evidence from
which they were fitted. An explicit interpretation supplies predicates and
individuals for OL. Evaluation and proof produce different answers, each with
its own grounds. GQL makes the resulting records inspectable.

The ML-shaped notation is a design experiment. In particular, view extension
with `+`, external function typing and the `run`/`record` forms are proposals,
not descriptions of current `ModelSpec` fields. Standard ML is a possible study
source; this sketch promises no Standard ML syntax or semantic compatibility.

## The crossings are the language design

The three regions share named values, with explicit interpretations at their
boundaries. A candidate account of those crossings would be:

| Operation | Meaning of the result |
|---|---|
| `gql view(frame, Component.view)` | A query result with a row schema, source snapshot and execution Path |
| `run Plan on Corpus` | A realized LogicFrame application stage with its supporting Dyad and admission records |
| `fit ... from ...` | A Language module pinned to selected witnesses and layer guidelines |
| `admit ... into frame` | A frame value retaining all submissions and their admission/refusal judgments |
| `interpret layer under Form` | An explicit logical reading with a domain, denotations and premises |
| `evaluate formula in reading` | Satisfaction under that reading, or an interpretation/evaluation error |
| `prove formula from premises` | A proof attempt with its calculus, bounds, premises identity and trace |
| `checkpoint frame into folder` | An explicit request to persist the application state through existing folder services |

These would be language-level meanings requiring specification. For example,
whether `record` changes an uncheckpointed frame value or creates another
numbered stage remains open. A parser cannot decide that lifecycle policy for us.

Three rules would make the surface trustworthy:

1. A returned table becomes a logical relation only through an interpretation
   defining its domain, keys, null handling and predicate meaning.
2. A module port states a requirement or provision. Its name alone does not
   introduce a predicate into a first-order reading.
3. A proof receipt records an attempt. Reading it through GQL does not rerun the
   prover or establish that its premises are still current.

Likewise, `NotProved` would preserve whether search exhausted its available work
or stopped at a limit. It would not silently turn into `False`. Unknown symbols
would produce interpretation errors rather than being treated as falsehoods.

## Fantasy B: the same application in a compact ML notebook

The declarations could be reusable modules, leaving an application almost as
small as this:

```gdsl
let evidence = Corpus.texts ["dog barks", "dog sleeps"];
let tagged   = POS.annotate evidence;
let frame    = DocumentShape.describe tagged;
let words    = OL.interpret frame.corpus.pos under POS;

let law = ol words { forall x. NN(x) -> word(x) };

show {
  observed = OL.evaluate law in words;
  derived  = OL.prove law from words.premises using resolution;
  work     = gql view(frame, Feature.dependencies) {
    MATCH (f:Feature)-[:DEPENDS_ON]->(d:Feature)
    RETURN f.name, d.name;
  };
};
```

Here `POS.annotate` and `DocumentShape.describe` stand for explicitly defined
library functions. `Feature.dependencies` would navigate to the supporting
MetaFrame's Component view. Today the LogicFrame convenience query API exposes
its own Corpus, Language and Logic members; that additional navigation is an
external-language proposal.

GQL's `$parameters` could be bound through an explicit `using` clause. OL's
quantified variables would have their own scope. ML bindings would be resolved
before lowering. None of those boundaries should be implemented by pasting one
region's text into another.

## Fantasy C: Oculus opens the program as a graph

Imagine a notebook with linked views of the same application:

- **Source:** the GDSL text, with a location for every diagnostic.
- **Program graph:** authored Models, Features, Plans and their dependencies.
- **Execution:** the lowered Path and optimizer explanation.
- **Evidence:** Documents, witnesses, annotations and fitted module selections.
- **Judgment:** admissions, refusals, formulas and proof attempts.

Selecting `DocumentShape.chars` could highlight its definition, the Plan steps
that use it, its computed column, and the recorded grounds on which it ran.
Selecting a proof could reveal exactly which layer and guideline it used.
Selecting an outdated witness could reveal the dependent work that needs review.

The program-as-graph direction would require a typed semantic IR. A program's
definition graph and its Corpus evidence graph would remain distinct named
graphs. An editor could eventually propose a change through either source or
graph UI, validate the resulting program and display the revised source before
execution. Source preservation, graph identity and editing semantics are open
design work, not existing round-trip guarantees.

One imagined diagnostic is more valuable than a clever keyword:

```text
NounStudy.gdsl:44:18
  requirement pos : N is not met by provider pos : word

  required at: Language.Syntax.requires[0]
  offered by:  Language.Tagger.provides[0]
  reading:     POS at its recorded guideline

  ground: word is not at or below N in this taxonomy
  outcome: Syntax is retained as refused
```

## How an external program might reach the current engine

```text
GDSL source
    -> parsed regions with source locations
    -> name resolution and typed boundary checks
    -> semantic program graph
    -> Component-owned operations and existing internal DSLs
    -> Plan preparation and lowering
    -> BaseFrame execution / LogicFrame application
    -> queryable results, judgments and receipts
```

An early implementation could lower only a tiny subset. The external compiler
would construct the same typed objects that RustScript macros construct. The
existing Components would continue to own their checks. GQL, Polars, taggers and
provers would retain their distinct execution responsibilities.

This leaves enterprise backend selection as a separate architectural question.
The syntax above does not establish portability of query features, transactions
or execution plans across providers. It does not require a new storage engine
to make an introductory application readable.

## Reflection is a further horizon

A future reflective application could inspect a judgment's grounds, propose a
revised Form or interpretation, and show the consequences of accepting it.
That provides material for a Reflection engine. It does not define Reflection
as merely reading metadata or rerunning an operation.

The mutual movement between Reflection and Determination needs its own account
of negation and mediation. No operator in this sketch translates that movement
into Boolean negation. No `reflect` keyword is assigned executable semantics.

## Invariants for any prototype

- **Empirical adequacy:** sample programs must lower into inspectable operations
  whose inputs and results can be checked against their internal counterparts.
- **Reflexive consistency:** declarations, rejected proposals, interpretations
  and runtime receipts must retain their owners and grounds.
- **Dialectical mediation:** revising a Form, witness or reading must expose the
  affected judgments and the proposed successor state without erasing the prior
  determination.

## What remains deliberately undecided

Grammar, type inference, function/module boundaries, graph identity, scope,
nulls, failure propagation, supported GQL expressions, OL quantifier domains,
effects, stage transitions and mutation semantics all need specification.
Effectful operations must become recognizable in source; authoring a definition
should not unexpectedly execute it or write files.

The next practical step remains the internal GDSL v0 specification and a small
executable example for each accepted form. This ADR gives that work a possible
reader-facing destination: **a LogicFrame application whose graph, Process and
logical reading can all be followed from one program.**
