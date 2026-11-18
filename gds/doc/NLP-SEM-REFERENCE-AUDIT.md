# Semantic logic and evaluation reference audit

Date: 2026-11-18. Sources: `ref/nltk/sem/logic.py` and
`ref/nltk/sem/evaluate.py`. Implementations: `gds/src/ml/nlp/sem/logic.rs`
and `gds/src/ml/nlp/sem/evaluate.rs`.

Layer: Kernel. Targets: conceptual validity and empirical adequacy.
The invariants are checked through source comparison, explicit implementation
boundaries, scope-preserving expression operations, and semantic/inference
regression tests. This audit concerns the NLTK semantic calculus; it does not
establish an implementation of philosophical Reflection.

## Corrections and additions

| Area | Finding and resulting behavior |
| --- | --- |
| Individual variables | NLTK accepts every single lowercase ASCII letter except `e`, optionally followed by digits. The previous implementation accepted only `u` through `z`. Names such as `a`, `f2`, and `p` now classify as variables. |
| Binder scope | Quantifiers bind more tightly than Boolean connectives; lambdas bind more tightly than equality. `exists x.P(x) & Q(x)` leaves the second `x` free. Use `exists x.(P(x) & Q(x))` to bind both occurrences. |
| Associativity | NLTK associates implication and biconditional to the left. `P -> Q -> R` now parses as `(P -> Q) -> R`. Explicit parentheses select the other reading. |
| Binder syntax | Optional dots and multiple bound variables are supported. Binding a constant is rejected. |
| Application syntax | Individual/event variables and non-function expressions cannot take arguments. Unparenthesized Boolean argument expressions are rejected, as in NLTK. |
| Identifier coverage | Numeric constants, Unicode alphanumeric constants, and `?`/`@` substitution symbols are accepted. |
| Printing | Predicate arguments print in one argument group. Applied lambdas and complex lambda bodies receive parentheses so printing preserves scope and the application tree. Exact whitespace/grouping need not match NLTK's printer. |
| Expression queries | `constants()` excludes predicate heads; `predicates()` supplies those heads. `variables()` returns free variables plus `?`/`@` constants and predicates. `all_variables()` retains the separate bound-and-free query needed for hygienic substitution. |
| Substitution | Named constants and predicates can be replaced, as in NLTK. Fresh binder names avoid all bound and free names in the body. |
| Alpha operations | `alpha_equivalent()` compares binding structure, including shadowing. `alpha_convert()` refuses a target that would capture an existing free variable. |
| Application decomposition | Public `uncurry()` is shared with the evaluator and printer. |
| Truthiness and connectives | Empty relations, empty function tables, and empty individual strings are falsey. `and`, `or`, and implication preserve the selected operand, following Python/NLTK for non-Boolean operands. Boolean operands retain their usual results. |
| Biconditional | Compares semantic values directly, as NLTK does, instead of comparing only their truthiness. |
| Satisfiers | `Model::satisfiers` enumerates domain members for a free individual variable and rejects a variable absent from the free-variable set. The caller's assignment is preserved. |
| Assignments | `purge(Some(name))` removes one binding; `purge(None)` removes all bindings while retaining the domain. |
| Valuation literals | Accepts NLTK's `==>` separator as well as `=>`. Rejects empty symbols/values, unbalanced braces/tuples, empty tuples, malformed tuple contents, and inconsistent tuple arities. |

## Deliberate differences and remaining incompleteness

- **Iota is inherited from NLTK, not corrected into a different logic.**
  NLTK's evaluator implements `iota x.P(x)` with the same existential Boolean
  rule as `exists`. It neither enforces uniqueness nor returns the described
  individual. The Rust evaluator preserves that behavior, with an explicit
  warning in its module documentation and a regression test with two witnesses.
- **The full type system remains absent.** There is no `Type`/`ComplexType`,
  signature inference, `findtype`, or typed-parser/typecheck mode. This remains
  an untyped lambda/FOL representation slice.
- Rust `Eq`, `Ord`, and `Hash` remain structural, preserving their consistency
  for inference collections. NLTK binder equality uses alphabetic variance;
  callers wanting that comparison must use `alpha_equivalent()` explicitly.
- Alpha conversion rejects capture of free variables and respects inner
  shadowing; this is a hygiene guarantee rather than a literal reproduction
  of NLTK's unrestricted `replace_bound=True` operation.
- Generic visitors, `normalize`, bulk `substitute_bindings`, configurable
  `replace_bound`/`alpha_convert` replacement flags, parser subclass hooks,
  custom quote rules, and multiline `read_logic` remain unported.
- Variable suffixes use ASCII digits. NLTK's Python regular expressions also
  accept Unicode decimal digits. Arbitrary punctuation inside an identifier
  is not supported; the Rust identifier alphabet is alphanumeric plus `_?@`.
- There is no prover-backed `Expression.equiv` convenience method. Existing
  inference modules remain separate consumers of the expression AST.
- Evaluation uses `Result` errors rather than NLTK's top-level string
  `"Undefined"` return; tracing/pretty-printing hooks are not ported.
- Rust preserves the incoming assignment across lambda evaluation. NLTK's
  lambda branch mutates it; Rust deliberately avoids that side effect.
- Function tables range over domain individuals. This does not add general
  higher-order assignments. Event variables exist in the syntax, but
  `Assignment` accepts only individual-variable names, as NLTK's public
  assignment API does.
- Valuation text parsing recognizes Boolean literals and treats `{}` as a
  genuinely empty relation. These are existing useful Rust behaviors beyond
  NLTK's literal text reader. Malformed relation text is rejected more strictly
  than NLTK's regular-expression tuple extraction. Programmatic `Relation`
  construction remains an unchecked set of tuples.

## Reproducible validation

Run from the repository root:

```sh
python gds/tools/check_sem_reference.py
cargo test -p gds --lib ml::nlp --offline --no-default-features
```

The Python check loads both checked-in reference files directly. An installed
`nltk` package supplies their utility imports. It compiles the actual Rust
semantic and inference modules using `rustc`, without the Polars/addon build,
then compares parsed binding structure, print/parse round trips, expression
queries, beta reduction, model evaluation, and satisfier enumeration. Generated
nested formulas use a fixed seed. Fresh bound names are compared modulo alpha
renaming. It also runs all unit tests in the semantic and inference modules.

The current corpus contains 1,569 reference comparisons and 126 Rust unit
tests, including inference soundness regressions. These checks cover the
listed slice; they do not establish full NLTK parity or philosophical validity.
