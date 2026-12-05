# A speculative logic engine for Oculus

This is a working notebook, not a LogicFrame design or an implementation
contract. We are learning HOL and OpenTheory while exploring what a potentially
standalone `ml/hol` logic engine could offer Oculus, our primary use case.

**Layer:** Logic. **Target:** conceptual validity, with empirical adequacy
tested through future Oculus examples and rationale coherence kept visible in
the interpretation. The charter's three invariants remain questions for any
eventual implementation: empirical adequacy, reflexive consistency, and
dialectical mediation.

## A language that grows from Oculus

The speculative starting point is a Level 2 descriptive language for asking
Oculus questions: descriptions of concepts, relations, restrictions, and paths.
Its development may be informed by GQL and by Organon's Path and Plan. We have
called it **DL**: an internal descriptive language in an HOL setting, our
genetic plaything. It is not a public claim to implement a particular standard
description logic or to possess its decidability or other properties.

The imagined ML middle layer sits above both BaseFrame and DataFrame, with
MetaFrame likewise above them in this working picture. Our present question is
what the middle layer can describe and reason about, not how BaseFrame processing
becomes DataFrame processing. This is a speculative placement, not a statement
of existing execution or ownership.

These are internal IRs and DSLs, so their working names can be playful. “GQL”
is a convenient name in our conversation even where OpenCypher is the concrete
reference; it does not claim standards conformance. “SML” might name a middle
language internally, but in this notebook **Standard ML** means the actual
programming language and its HOL ecosystem. No middle-language name is settled.

Level 3 names the richer HOL horizon we are studying in relation to LogicFrame.
One possibility is to express Level 2 descriptions in HOL and examine properties
of them there. Whether and how any particular description, path, or plan can be
represented or proved correct remains open. Executing a query and proving a
theorem are distinct activities; a result from one is not automatically a result
from the other.

The Kośa **Base–Essence–Principle** pattern is a guide for this inquiry. Oculus
and its concrete questions give us a place to begin; relations among descriptions
and their interpretation invite reflection; principles become an object of study.
This is a working interpretation, not a fixed assignment of components to the
three terms.

## HOL4: patterns as something we can reason about

HOL4's `src/pattern_matches/README` describes a formalization of pattern
matching in which case expressions stay close to their input syntax and the more
complex pattern compilation can be performed inside the logic. Its tools include
support for guards, views, simplification, and exhaustiveness checks. The source
distinguishes this from ordinary HOL4 parsing, which compiles pattern matches to
decision trees outside the logic.

This suggests a question for Oculus: could a pattern remain an identifiable
description while we study its transformation into an executable plan? If so,
we might ask whether a transformation preserves the meaning of the original
description. This is an analogy and research question, not a claim that Organon's
planner presently has HOL semantics or proof-producing transformations.

For a first thought experiment, describe a starting node, a relation to follow,
and a condition on the reached node. The Oculus question is which matches are
found in a given dataset. The logical question is what the description means,
and under what assumptions a proposed plan returns those matches. Working out
the data model, path semantics, and evidence for such a claim is future work.

## SML and little languages

SML offers a practical way to study small languages: datatypes can represent
alternatives in a syntax, and `case` or function clauses can distinguish their
forms. Signatures and structures let us separate an interface from an
implementation. HOL4 adds its own theory syntax and tools; it is not simply
plain SML. These are ideas to study, not a commitment to build an SML compiler
or to reproduce the entire HOL4 environment in Rust.

A possible line of inquiry is to give a small Oculus description an explicit
representation, inspect it by pattern matching, and separately explore its
interpretation and possible lowering to a plan. The representation, meaning,
execution, and any proof about them should each remain distinguishable.

## HOL4 study: Script, Theory, Syntax, and Lib

The pattern-matching sources give us a concrete way to study how HOL4 builds
and works with a little language:

1. **Script:** `patternMatchesScript.sml` declares the `patternMatches` theory
   and gives definitions and theorems. Its `PMATCH_ROW_COND` says when a
   pattern and guard match an input; `PMATCH_ROW` gives a row's result, and
   `PMATCH` describes the succession of rows. These are definitions in logic,
   not just an SML datatype for an interpreter.
2. **Theory:** the script builds a theory whose logical constants and theorems
   can be used elsewhere. The neighboring SML modules open
   `patternMatchesTheory` to work with those results.
3. **Syntax:** `patternMatchesSyntax.sig` exposes operations on HOL terms.
   For example, `mk_PMATCH_ROW` constructs a term from pattern, guard, and
   right-hand-side terms; `dest_PMATCH_ROW` takes such a term apart; and
   `is_PMATCH_ROW` recognizes the form. This Syntax module is a programmatic
   interface to terms, not simply a grammar or a pretty printer. Its interface
   also includes conversions that produce theorems, so its responsibilities
   are not confined to constructors and destructors.
4. **Lib:** `patternMatchesLib.sml` opens both the theory and the Syntax module
   and supplies further tools for working with pattern matches. The library's
   README describes simplification, evaluation, exhaustiveness checks, and
   other transformations.

The signature (`.sig`) states the SML interface; the structure (`.sml`)
implements it. The Script uses HOL4's extended theory notation, whereas the
Syntax and Lib are SML modules using HOL's APIs. These roles are a way to read
this example, not a rule that all HOL libraries must have identical boundaries.

For our speculation, the useful movement is: **state a domain in logic; make
its terms constructible and inspectable; develop tools that work on those
terms**. An Oculus pattern could eventually invite a similar study. We have not
yet specified its logical theory or decided that its syntax and tools should
be organized into corresponding Organon modules.

## The OpenTheory article and its roots

OpenTheory articles provide another kind of little language: commands construct
logical objects and record inference steps. Packages organize theory material
and dependencies. An article is not merely prose or an annotation; its logical
interpretation matters.

The existing [`opentheory/article.rs`](opentheory/article.rs) identifies itself
as a speculative translation of OpenTheory's Article interface and delegates
operations such as reading and writing to backend interfaces. Its presence does
not establish a Corpus or LogicFrame integration.

Where an article belongs in Organon is deliberately open. Does the Logic
Component hold or interpret it? Is it rooted in Corpus documents and
annotations, or should Corpus instead reference it as a distinct artifact? What
is the relationship between the source article, its provenance, its imported
theories, and the logical objects obtained by interpreting it? Those questions
need examples before they become an ownership decision.

Oculus might eventually inspect an article's definitions, theorems, assumptions,
and dependencies. That possibility motivates the inquiry without deciding the
storage model or asserting that such inspection is already implemented.

## Next questions

1. What is the smallest useful Oculus pattern we can describe and inspect?
2. Which parts of its meaning belong to the description, the dataset, and the
   plan that evaluates it?
3. What does HOL4's pattern representation teach us about preserving a pattern
   through transformations?
4. What does an actual OpenTheory article expose to a reader, and which of its
   relationships would Oculus want to explore?
5. How might Base–Essence–Principle illuminate these examples without assigning
   the Components or designing LogicFrame in advance?

## Sources to continue studying

- HOL4: `src/pattern_matches/README`, `patternMatchesScript.sml`,
  `patternMatchesSyntax.sml`, and `patternMatchesLib.sml` in the local HOL
  checkout.
- Organon: [`opentheory/article.rs`](opentheory/article.rs),
  [`opentheory/object_read.rs`](opentheory/object_read.rs), and
  [`opentheory/command.rs`](opentheory/command.rs).
- Organon Path and Plan: `gds/src/collections/dataset/path/` and
  `gds/src/collections/dataset/plan/`; these are sources for investigation,
  not evidence of the proposed HOL integration.
