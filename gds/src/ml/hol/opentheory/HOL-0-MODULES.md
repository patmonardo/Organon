# HOL₀ Modules

HOL₀ is our first pass through HOL. HZ is the reference for the operations we
want to study and use from Rust. OpenTheory supplies the types, terms, theorem
representation, inference rules, and theory packages those operations work
with. The module names below follow HZ's source map and mark units of study.
Rust code can stay with the existing modules that own the corresponding
operations. [HZ source map](../../../../../ref/holzero-0.6.3/src/FILES) ·
[HZ load order](../../../../../ref/holzero-0.6.3/src/holzero.ml)

## Bundled OpenTheory library

The [theories directory](hol_zero/theories/) is a snapshot of
`ref/opentheory/data/theories` at OpenTheory commit
`7a51b621eacd1bfa75600dac3827f1a1f6a89978`. It preserves the package
manifests, proof articles, and symbol interpretations, together with the
[OpenTheory](hol_zero/theories/LICENSE.OpenTheory) and
[HOL Light](hol_zero/theories/LICENSE.HOLLight) license notices.

Open the directory with [`Repository::open_source`](repository.rs) and
import packages through `Repository::import` to replay their articles.
[`base`](hol_zero/theories/base/base.thy) composes the standard library.
The remaining source packages are available from the same catalog.

**Layer** Logic. **Target** conceptual validity. For each operation we take
from HZ, compare the resulting sequent in HZ and HOL₀, including side conditions.
Trace the Rust derivation to its OpenTheory definitions and axiom dependencies.
This matters where HZ takes a rule as primitive and OpenTheory derives it.

## Type, Term, and Thm

| HZ module | Place in HOL₀ |
| --- | --- |
| [`type.ml`](../../../../../ref/holzero-0.6.3/src/type.mli) | Type variables, type operators, and function types. Reuse [`types.rs`](types.rs) and [`type_subst.rs`](type_subst.rs). Study how HZ handles the arity of declared type operators. |
| [`term.ml`](../../../../../ref/holzero-0.6.3/src/term.mli) | Typed variables, constants, applications, and abstractions. Reuse [`term.rs`](term.rs) and [`term_subst.rs`](term_subst.rs) for term construction, alpha-equivalence, and capture-avoiding substitution. |
| [`thm.ml`](../../../../../ref/holzero-0.6.3/src/thm.mli) | The theorem boundary, assumptions, conclusion, primitive inference, and theory extension. Reuse [`sequent.rs`](sequent.rs) and [`theorem.rs`](theorem.rs). HZ's primitive `disch` and `mp` are derived over OpenTheory in [`hol_zero.rs`](hol_zero.rs). |

## Utils1 and Utils2

These are worth reading with the core. They let us build and inspect HOL terms
directly. For instance, `mk_forall` constructs a quantified term from a
variable and a body, and `dest_forall` takes it apart. Either operation makes
sense with Rust-built terms.

| HZ module | Place in HOL₀ |
| --- | --- |
| [`utils1.ml`](../../../../../ref/holzero-0.6.3/src/utils1.mli) | Reuse `TypeSubst::match_type`, `Term::alpha_eq`, and `Term::free_variables`. [`Term::apply_many`](term.rs) corresponds to `list_mk_comb`, and `Term::as_binary_application` is the structural counterpart of `dest_bin`. |
| [`utils2.ml`](../../../../../ref/holzero-0.6.3/src/utils2.mli) | [`term_match.rs`](term_match.rs) finds a substitution over typed terms. [`term.rs`](term.rs) has `strip_applications`, `abstract_many`, and `strip_abstractions`, corresponding to `strip_comb`, `list_mk_abs`, and `strip_abs`. |

In HZ, match the pattern `λx:'a. p` against the target `λy:bool. q`.
Type matching gives `'a ↦ bool` and term matching gives `p:bool ↦ q:bool`.
The binder names `x` and `y` may differ. Change the target to
`λy:bool. y` and matching fails because the replacement for the free
`p` would refer to the surrounding binder. Rust returns a `TermSubst` that
applies the type assignments before the term assignments.

For `λp q. p ⇒ q`, `strip_abstractions` gives the binders `[p, q]` and
the body `p ⇒ q`. `strip_applications` then gives the implication
constant and the arguments `[p, q]`. Rebuild the body by applying the
constant to `p` and then `q`. Rebuild the whole term by abstracting over
`q` first, then `p`, so `p` ends up outermost. When studying this
in HZ, the corresponding operations are
[`list_mk_comb`](../../../../../ref/holzero-0.6.3/src/utils1.ml#L152) and
[`strip_comb`, `list_mk_abs`, `strip_abs`](../../../../../ref/holzero-0.6.3/src/utils2.ml#L45).

For `∀p q. p ⇒ q`, [`UniversalRules::strip_forall`](hol_zero.rs)
returns the same list of binders and the same body. Each step recognizes
the imported OpenTheory universal quantifier applied to an abstraction.
`dest_forall` takes one such step. `spec` uses the same recognition when
it specializes a theorem, then uses the defining equation to prove the
result. [HZ `dest_forall` and `strip_forall`](../../../../../ref/holzero-0.6.3/src/utils2.ml#L93)

## CoreThry and Wrap

| HZ module | Place in HOL₀ |
| --- | --- |
| [`corethry.ml`](../../../../../ref/holzero-0.6.3/src/corethry.mli) | [`CoreTheory`](hol_zero.rs) loads the Boolean definitions, gives access to the corresponding HOL₀ rules, and derives truth and implication antisymmetry. The rest of the source map is below. |
| [`wrap.ml`](../../../../../ref/holzero-0.6.3/src/wrap.mli) | Use it as a checklist for the basic inference and theory-extension calls a user needs. The current `hol_zero.rs` supplies `disch`, `mp`, and witness-based constant specification. The latter uses an imported existential-choice theorem and defines fresh constants in its context. OpenTheory supplies the primitive definition operations and article replay. |

### CoreThry in OpenTheory

| HZ | HOL₀ and OpenTheory |
| --- | --- |
| `bool_ty`, function types, equality, and selection | `Type::bool`, `Type::function`, and `Term::equality` are in the existing Rust kernel. HZ's `@` corresponds to OpenTheory's `select`. [HL interpretation](../../../../../ref/hol-light-ot/opentheory/base/base.int) |
| `true_tm`, `true_def`, `conj_def`, `forall_def`, and `exists_def` | Read the defining equations from [`bool-def`](../../../../../ref/opentheory/data/theories/bool-def/bool-def.thy). `CoreTheory::truth` gives the theorem `⊢ T`. HZ defines existence via selection. HL's `bool-def` defines it via universal quantification, and [`bool-class`](../../../../../ref/hol-light-ot/class.ml#L165) proves the selection equation used by HOL₀ constant specification. |
| Primitive implication and `imp_antisym_ax` | OpenTheory imports HL's implication definition. `CoreTheory::implication_antisymmetry` derives `⊢ ∀p q. (p ⇒ q) ⇒ (q ⇒ p) ⇒ (p = q)` with no axiom dependencies. |
| `eta_ax` and `select_ax` | The corresponding HL theorems are exported by [`axiom-extensionality`](../../../../../ref/opentheory/data/theories/axiom-extensionality/axiom-extensionality.thy) and [`axiom-choice`](../../../../../ref/opentheory/data/theories/axiom-choice/axiom-choice.thy). Import those articles when studying the axioms and their consequences. |
| `one_one_def` | [`function-def`](../../../../../ref/opentheory/data/theories/function-def/function-def.thy) exports a statement about `Function.injective` applied to a function. `CoreTheory::injective_definition` recovers the original defining equation from the article's recorded `defineConst` step. |
| `type_definition_def` | HZ uses the named predicate `TYPE_DEFINITION`. The corresponding OpenTheory construction is [`Theorem::define_type_op`](theorem.rs), which takes a witness proof and returns the new type operator, abstraction and representation constants, and their theorems. |

### Eta conversion

Given `λx. f x`, [`CoreTheory::eta_conv`](hol_zero.rs) checks that the
argument is the bound variable and that the variable is absent from the
free variables of `f`. It specializes the eta theorem from
`axiom-extensionality` at the type and term for `f`, then proves
`⊢ (λx. f x) = f`. The result keeps the input binder spelling and the
imported theorem's axiom dependencies. For `λx. (g x) x`, the conversion
fails because `x` occurs free in the function part `g x`.
[`Bool.eta_conv` in HZ](../../../../../ref/holzero-0.6.3/src/bool.ml#L589)

## Equal, EqCong, and Bool

| HZ module | Place in HOL₀ |
| --- | --- |
| [`equal.ml`](../../../../../ref/holzero-0.6.3/src/equal.mli) | The inference and conversion interface is covered by [`rule.rs`](rule.rs) and [`hol_zero.rs`](hol_zero.rs). HOL₀ uses direct lambda application for local bindings. |
| [`eqcong.ml`](../../../../../ref/holzero-0.6.3/src/eqcong.mli) | HOL₀ has `mk_bin_rule` for a curried binary operator and `UniversalRules::mk_forall_rule` for `∀`. Both reuse OpenTheory congruence. |
| [`bool.ml`](../../../../../ref/holzero-0.6.3/src/bool.mli) | Forward rules for assumptions, implication, conjunction, disjunction, negation, and quantifiers. HOL₀ has `undisch`, `add_asm`, `gen`, and `spec`. `ConjunctionRules` supplies `conj`, `conjunct1`, and `conjunct2`, which the implication derivations also call. |
| [`boolalg.ml`](../../../../../ref/holzero-0.6.3/src/boolalg.mli) | Read the Boolean identities as theorems we can use in conversions. Draw the laws HOL₀ needs from the OpenTheory Boolean packages. |
| [`boolclass.ml`](../../../../../ref/holzero-0.6.3/src/boolclass.mli) | Study excluded middle, classical contradiction, existential introduction, and selection. Keep the dependencies visible when translating these rules. The current constant specification code already uses a theorem from [`bool-class`](../../../../../ref/opentheory/data/theories/bool-class/bool-class.thy). |

### What Equal already gets from OpenTheory

| HZ operation | Rust OpenTheory and HOL₀ |
| --- | --- |
| `mk_comb1_rule`, `mk_comb2_rule` | `rule::rator` and `rule::rand` specialise `Theorem::app` by reflexivity on one side. |
| `eq_sym_rule`, `eq_trans_rule`, `list_eq_trans_rule` | `rule::sym` and `rule::trans` supply the binary steps. `list_eq_trans_rule` chains a nonempty list with the same transitivity rule. |
| `alpha_link_conv`, `alpha_conv` | `alpha_link_conv` proves equality between two alpha-equivalent terms. `alpha_conv` renames the outer binder using capture-avoiding substitution, then proves the resulting equality. |
| `app_beta_rule`, `app_beta_rhs_rule`, and their list variants | Apply arguments using congruence and beta-reduce both sides or just the right side. OpenTheory checks the type of each argument. The right-side list rule is used to expand binary definitions. |
| `subs_conv`, `subs_rule`, `conv_rule` | `subs_conv` proves the equation connecting the old and new conclusions. `subs_rule` uses `conv_rule` and equality modus ponens to carry a proof across that equation. |
| `subst_conv`, `subst_rule` | `subst_conv` uses template variables to mark the replacement sites. `subst_rule` applies that conversion to a theorem by equality modus ponens. |
| `EqCong` | Application and abstraction congruence supply the proof steps. The named HZ helpers select the operator or binder through which to lift an equality. |
| `onto_def`, `let_def`, `mk_let`, `dest_let`, `is_let` | `surjective_definition` recovers the defining theorem for `Function.surjective` from `function-def`. The internal term for a local binding can use ordinary application `(λx. t) s`. HZ's named `LET` constant and its surface syntax stay with the HZ frontend. [HL interpretation](../../../../../ref/hol-light-ot/opentheory/base/base.int#L112) |

With `x = y ⊢ x = y`, `subs_conv` applied to the term `P x` proves
`x = y ⊢ P x = P y`. Give `subs_rule` that input equality and a proof
`P x ⊢ P x`, and it returns `x = y, P x ⊢ P y`. The kernel checks the
conversion's equality against the original conclusion and carries forward
both sets of hypotheses. [HZ `subs_rule`](../../../../../ref/holzero-0.6.3/src/equal.ml#L333)

To rewrite only the first `x` in `x = x`, use the template `u = x`
and bind `u` to a proof of `x = y`. The equality's left side fills the
template as `x = x`, which must agree with the input modulo
alpha-equivalence. Its right side fills the template as `y = x`.
The conversion proves `(x = x) = (y = x)` under the assumptions of the
supplied equality. HZ 0.6.3's implementation makes the last duplicate
binding innermost, even though the source comment says the first wins.
HOL₀ follows the executable rule and preserves the dependencies from
every supplied equality. [HZ `subst_conv`](../../../../../ref/holzero-0.6.3/src/equal.ml#L349)

For alpha renaming, change the outer binder of `λx. λy. x` to `y`.
The inner binder must move to a fresh name, so the resulting body has
the shape `λy. λz. y`. Reflexivity and transitivity then prove the
equality with the original term. [HZ `alpha_conv`](../../../../../ref/holzero-0.6.3/src/equal.ml#L250)

### Equality through operators and binders

`mk_bin_rule` takes a typed binary function `f` and proofs of
`a = b` and `c = d`. It builds a proof of `f a c = f b d` by applying
congruence twice. The Rust conjunction derivation uses this same rule.

`mk_forall_rule` takes a proof of `P = Q` for Boolean bodies and derives
`(∀x. P) = (∀x. Q)`. OpenTheory first abstracts both sides over `x`,
which requires `x` to be absent from the free variables of the hypotheses.
Then it applies the imported universal-quantifier constant at the type of
the predicates. The conclusion is an equality between two propositions.
[HZ `mk_bin_rule`](../../../../../ref/holzero-0.6.3/src/eqcong.ml#L33) ·
[HZ `mk_forall_rule`](../../../../../ref/holzero-0.6.3/src/eqcong.ml#L396)

## Definitions, pairs, and natural numbers

| HZ module | Place in HOL₀ |
| --- | --- |
| [`def1.ml`](../../../../../ref/holzero-0.6.3/src/def1.mli) | Study how HZ gets abstraction and representation functions from a type definition. OpenTheory's `define_type_op` already returns the functions and their theorems together with the new type operator. |
| [`pair.ml`](../../../../../ref/holzero-0.6.3/src/pair.mli) | [`PairRules`](hol_zero/pair.rs) uses the product type, pair constructor, and projection laws from OpenTheory's [pair-def article](../../../../../ref/opentheory/data/theories/pair-def/pair-def.thy). |
| [`def2.ml`](../../../../../ref/holzero-0.6.3/src/def2.mli) | [`CoreTheory::new_fun_definition`](hol_zero.rs) covers ordinary equations with variables and nested pair patterns. [`CoreTheory::new_recursive_fun_definition`](hol_zero/recursion.rs) takes a first primitive-recursion slice, one natural-number argument with zero and successor equations. |
| [`ind.ml`](../../../../../ref/holzero-0.6.3/src/ind.mli) | [`NaturalLaws::infinity`](hol_zero/natural_laws.rs) retrieves the axiom from [`axiom-infinity`](hol_zero/theories/axiom-infinity/axiom-infinity.thy). The construction of naturals that uses it is already carried by `natural-def`. |
| [`nat.ml`](../../../../../ref/holzero-0.6.3/src/nat.mli) | [`NaturalNumbers`](hol_zero/natural.rs) supplies the type, zero, and successor. [`NaturalLaws`](hol_zero/natural_laws.rs) retrieves cases, induction, recursion, successor injectivity, and successor nonzero. |
| [`natnumrl.ml`](../../../../../ref/holzero-0.6.3/src/natnumrl.mli) | [`NaturalNumerals`](hol_zero/natural.rs) constructs and reads arbitrary-width binary numerals with the OpenTheory bit constants. `mk_nat` and `dest_nat` remain the `u64` convenience methods. |
| [`natarith.ml`](../../../../../ref/holzero-0.6.3/src/natarith.mli) | [`NaturalOperations`](hol_zero/natural.rs) supplies term operations for predecessor, addition, subtraction, multiplication, exponentiation, and parity. The general theorems are available through the replayed OpenTheory packages. |
| [`natrel.ml`](../../../../../ref/holzero-0.6.3/src/natrel.mli) | `NaturalOperations` also supplies `<`, `≤`, `>`, and `≥`. Their laws come from [`natural-order`](hol_zero/theories/natural-order/natural-order.thy) and the arithmetic packages. |
| [`nateval.ml`](../../../../../ref/holzero-0.6.3/src/nateval.mli) | [`NaturalEvaluation::eval`](hol_zero/natural_eval.rs) covers all thirteen conversion forms through one entry point. It returns an equality theorem whose right side is a canonical numeral or an OpenTheory truth value. |

### Ordinary function definition

Read `first x y = x` as a typed equation whose head `first` is a
variable standing for a fresh constant. HOL₀ abstracts the right side
over `x` and `y`, then uses OpenTheory's `define_const` to prove
`⊢ first = (λx y. x)`. Application congruence and beta conversion give
the applied equation, and generalization gives `⊢ ∀x y. first x y = x`.
The types come from the input equation. The caller supplies the current
symbol context for the freshness check.
[`Def2.new_fun_definition` in HZ](../../../../../ref/holzero-0.6.3/src/def2.ml#L154)

### Pair-pattern function definition

`first (x, y) = x` takes one product argument. HOL₀ introduces a fresh
parameter `p` for the whole pair and replaces `x` and `y` in the right
side by `fst p` and `snd p`. This gives the constant definition
`⊢ first = (λp. fst p)`. Apply it to `(x, y)` and use the imported
projection theorem `fst (x, y) = x` to recover
`⊢ ∀x y. first (x, y) = x`.

For a nested pattern `((x, y), z)`, the replacement for `y` is
`snd (fst p)`. The proof follows the same path through the projection
theorems, and template substitution puts the reductions back at the
original parameter occurrences. [HZ pattern lowering](../../../../../ref/holzero-0.6.3/src/def2.ml#L124) ·
[HL projection laws](../../../../../ref/hol-light-ot/pair.ml#L119)

### Primitive recursion on natural numbers

For `f 0 = 0` and `∀n. f (suc n) = suc (f n)`, the successor
clause compiles to the step function `λprevious n. suc previous`.
HOL₀ specializes the theorem from [`natural-thm`](../../../../../ref/opentheory/data/theories/natural-thm/natural-thm.thy)
with the base and step. It unfolds unique existence using the imported
Boolean definition, then uses constant specification to introduce `f`.
Beta conversion recovers the original equations, with the dependencies
from the recursion and choice proofs.

The supported recursive calls use the immediate predecessor. HZ's
general command also handles constructor families and other function
arguments. [HZ recursive definition](../../../../../ref/holzero-0.6.3/src/def2.ml#L243) ·
[HL recursion theorem](../../../../../ref/hol-light-ot/nums.ml#L240)

### Zero, successor, and numerals

`NaturalNumbers::mk_suc` uses the imported `suc` constant and the
ordinary checked application constructor. `dest_suc` recognizes that
same constant and reads its argument. The construction of the type and
the basic successor and induction theorems come from
[`natural-def`](../../../../../ref/opentheory/data/theories/natural-def/natural-def.thy).
Cases and recursion come from
[`natural-thm`](../../../../../ref/opentheory/data/theories/natural-thm/natural-thm.thy).

`NaturalNumerals::mk_nat(13)` builds
`bit1 (bit0 (bit1 (bit1 zero)))`, using the definitions from
[`natural-numeral-def`](../../../../../ref/opentheory/data/theories/natural-numeral-def/natural-numeral-def.thy).
This is the binary numeral body HZ builds before it adds its `NUMERAL`
tag. A successor chain and a binary numeral give different term shapes.
Reading a numeral inspects its syntax. Proving equality with a successor
chain uses the imported numeral laws.
[`NatNumrl.mk_nat_big_int0`](../../../../../ref/holzero-0.6.3/src/natnumrl.ml#L89)

### Arithmetic and comparison conversions

Replay [`base`](hol_zero/theories/base/base.thy) and take the
`ObjectThms` from its article. Pass those exports to
`CoreTheory::from_theorems`, `NaturalOperations::from_theorems`, and
`NaturalEvaluation::from_theorems`. Build `2 + 3` with
`NaturalOperations::apply` and run `eval` with a proof step budget.
The result is `⊢ 2 + 3 = 5`. A comparison such as `2 < 3` gives
`⊢ (2 < 3) = T`.

To export a fresh calculation, use the replayed `base` exports as
`imports` and construct the evaluator inside the derivation closure.
The resulting version 6 article includes the recorded proof steps
and the OpenTheory proofs they depend on.
[`derive_article`](object_write.rs)

```rust
let operations = NaturalOperations::from_theorems(imports)?;
let numerals = NaturalNumerals::from_theorems(imports)?;
let sum = operations.apply(NaturalOp::Add, &[numerals.mk_nat(2)?, numerals.mk_nat(3)?])?;
let article = object_write::derive_article(ArticleVersion::V6, imports, || {
    let core = CoreTheory::from_theorems(imports)?;
    NaturalEvaluation::from_theorems(&core, imports)?.eval(&sum, 10_000)
})?;
```

The converter uses successor equations to build the proof and returns
to binary syntax for the result. HZ's conversions operate directly on
binary numerals. HOL₀'s successor implementation is suitable for small
proofs and has a recursion depth limit in addition to the caller's
step budget. Arbitrary-width numeral syntax is available independently.

The catalog exports `pre (suc n) = n` and subtraction cancellation.
The recorded choice definitions have fuller equations. HOL₀ constructs
witnesses with the natural recursion theorem, uses the imported choice
theorem to recover the equations of those same constants, and evaluates
`pre 0 = 0` and `1 - 2 = 0` from those proofs.
[`natural-dest-def`](hol_zero/theories/natural-dest-def/natural-dest-def.thy) ·
[`natural-add-sub-def`](hol_zero/theories/natural-add-sub-def/natural-add-sub-def.thy) ·
[`natural_laws.rs`](hol_zero/natural_laws.rs)

Open Logic's zero-and-successor account shows why the recursion rule
defines a function at every natural number. The OpenTheory article
carries the proof that HOL₀ uses to introduce such a function.
[Open Logic, Primitive Recursion](../../../../../reality/src/logos/open-logic/content/computability/recursive-functions/primitive-recursion.tex)

## Theory storage and HZ infrastructure

| HZ files | Scope |
| --- | --- |
| `store.ml` | HZ's named theorem and lemma tables. Use OpenTheory's [theory graph](theory_graph.rs) and [sequent-indexed imports](object_thms.rs). A named lookup API can wait for a concrete use. |
| `commonhol.ml` | Common HOL compatibility. Outside the HOL₀ scope. |
| `reader.ml`, `names.ml`, `lexer.ml`, `preterm.ml`, `typeanal.ml`, `typeannot.ml`, `parser.ml`, `printer.ml`, `dmodes.ml` | Quotation and display frontend. `TypeAnal` resolves preterms. HOL₀ works with typed terms and keeps their construction and checking in scope. |
| `lib.ml`, `dltree.ml`, `exn.ml`, `holzero.ml`, `system.ml`, `help.ml`, `banner.ml` | OCaml utilities, build and session support. Read `holzero.ml` for the dependency order. |

## First rules to work through

Start with `assume` in `Thm`, then use `disch` to turn `p ⊢ p` into
`⊢ p ⇒ p`. Follow the Rust derivation through conjunction and equality.
Then read [`Bool.conj_rule`, `Bool.conjunct1_rule`, and
`Bool.conjunct2_rule`](../../../../../ref/holzero-0.6.3/src/bool.ml#L767) in
HZ alongside `ConjunctionRules` in Rust. From `p ⊢ p` and `q ⊢ q`,
`conj` derives `p, q ⊢ p ∧ q`. The projections derive `p, q ⊢ p`
and `p, q ⊢ q`, preserving the hypotheses in each case.

The current HOL₀ rules return in-memory theorems. For article exchange, the
writer needs the recorded inference steps. The first replay example can be
the same `⊢ p ⇒ p`. [HOL₀ rules](hol_zero.rs) ·
[OpenTheory article writer](object_write.rs)
