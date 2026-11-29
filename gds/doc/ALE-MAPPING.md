# ALE and Organon: a mapping

**Historical reading notes.** The ALE runtime was removed on 2026-11-15.
The *built* labels below describe the abandoned experiment and are not current
API claims. See [ALE-ABORT-PLAN.md](ALE-ABORT-PLAN.md) for the retained
NLTK-style `FeatStruct`, Model judgment, Taxonomy, Plan, and graph boundaries.

Status: reading notes and a proposal, 2026-11-12. Nothing here is built except what is marked *built*.
Source: the ALE User's Guide (Carpenter and Penn; `ref/ale/files/guide.tex`, chapter "Feature
Structures, Types and Descriptions") and `ref/ale/files/ale.pl` (LGPL: we take the ideas and the
algorithms, not the code). The underlying theory is Carpenter, *The Logic of Typed Feature
Structures* (1992), which the guide summarizes (chapters 1-10).

Layer: Logic (with the Model's Form). Target: conceptual validity. Invariants: reflexive
consistency (the signature checks itself), dialectical mediation (Model constrains Feature, Feature
evidences Model).

Terminology for the Model–Feature–Plan architecture: a **Mark** is the relation by which a
Model takes a named Feature as an extension of its Concept. The Feature's name addresses
that relation; a `FeatStruct` or the most general satisfier of a Description supplies
partial structural content for the judgment. Some lower-level APIs still use `mark`
for that structure; those names do not define the architectural Mark.

## 1. The correspondence

| ALE | Organon | State |
|---|---|---|
| `T sub [S1, S2]`: immediate subtypes; transitive closure computed by the compiler | Historical `Taxonomy` over `Dag`; current graph is `core::graph::Graph`, with derived closure in `core::dag` | *built* |
| `bot`, the unique most general type | `BOT`, added implicitly as the root; nothing may be above it | *built* |
| bounded completeness: two types with a common subtype have a unique most general one | `Taxonomy::from_dag` refuses otherwise, naming the candidates | *built* |
| patch a violation by adding a join type (`e` below `a` and `b`, above `c` and `d`) | the error names the join; `repair_edges` writes the edges | *built* |
| type unification, `unify_type` | `Taxonomy::unify` = `Dag::greatest_common_below` | *built* |
| `T intro [F:V, ...]`: appropriateness, features with value restrictions | `core::signature::Signature` (`intro_frame`); `MeaningSchema` is still the flat predecessor | *built* as a Signature; `MeaningSchema` not yet a view of it |
| `approp(F, T)`: the restrictions from every supertype, unified; "incompatible restrictions" is an error | `Signature::approp`, derived by joins and a fold of rounds against the unify table; `IncompatibleRestrictions` | *built* |
| each feature introduced at a unique most general type, else "multiply introduced" | `SignatureError::MultiplyIntroduced`, by joins | *built* |
| acyclicity of appropriateness: no type may require a value of its own or a more specific type | `SignatureError::CyclicAppropriateness`, by `Dag` | *built* |
| totally well-typed structure: every appropriate feature present, every value of the restricted type | `MeaningSchema::check` is *partial*: structural content is appropriate if it embeds | see section 3 |
| type inference: the most general satisfier fills in the type and the missing features | `core::structure::Workspace` (unify by forwarding, then infer); `Description::mgsat` | *built* |
| descriptions: `type \| variable \| f:d \| d,d \| d;d \| =\= d \| p==p` | `core::description::Description` with a parser (variables are NLTK's `?x`); no inequations | *built* |
| satisfiable / entails / equivalent between descriptions | `Description::satisfiable`, `entails`, `equivalent`, `satisfied_by`; Box 1 does not use them yet | *built*, not wired |
| `T cons Desc goal Goal`: a constraint every structure of the type satisfies, enforced once | `Signature::with_constraints` (`Type cons Description`, no `goal`, no disjunction); enforced by the `Workspace` | *built* (F) |
| `bot` structure is the identity of unification; subsumption order on structures | `FeatStruct` (NLTK) unify and subsumes, untyped | *built* (untyped) |
| the compiler precomputes `sub_type`, `unify_type`, `approp` as tables | closure table and `Taxonomy::unify_table` are built (and the completeness check is a join over the closure); the approp table is not | partial (G) |

## 2. What the guide teaches that we had not seen

1. **A rooted hierarchy.** ALE requires a single top, `bot`, and adds it implicitly to any type
   that has no supertype. `bot` is the identity of unification and subsumes everything. Our
   `Taxonomy` should be rooted the same way (A); it also gives the `Description` `bot` a meaning.
2. **Bounded completeness has a repair.** The guide shows the fix: add a type `e` below the two
   offenders and above their common subtypes. `NotBoundedComplete` could name that join (B).
3. **Appropriateness is a second hierarchy over the first.** `approp(F, T)` is the unification of
   the value restrictions that `F` has at every supertype of `T`; a subtype may only narrow. In our
   terms it is the closure table joined to a `(type, feature, restriction)` table, reduced by
   `Taxonomy::unify` (C). Two more checks come with it (D): a feature must be introduced at one
   unique most general type, and the graph with an edge from each type to its supertypes and to the
   types in its value restrictions must have no cycle (the guide's `person / father:male` example:
   a person would need a father who is a person). Both checks are `Dag` operations.
4. **The description language and its guarantee.** Kasper-Rounds descriptions, with Smolka's
   variables for sharing. The property that matters: every *non-disjunctive* description has a
   unique most general satisfier. So a Feature written as a description has one least satisfying
   structure (`mgsat` in `ale.pl`) for its judgment. Disjunction breaks this: satisfiability
   with disjunction is NP-complete and a description can have up to `2^n` minimal satisfiers (E).
5. **Vagueness over ambiguity.** The guide's gender example: with `gender sub [masc, fem, neut]`
   the animate genders can only be said as `masc ; fem` (two satisfiers); with an explicit
   `animate sub [masc, fem]` one vague description does it. Design the Taxonomy so that what a
   Feature needs to say is one sort, not a disjunction.
6. **Put information in types.** "Type information is processed much more efficiently than feature
   value information", at the cost of memory proportional to the number of *consistent pairs* of
   types, O(n^2) worst case (G). That is a table: `(a, b, unifier)` for every pair with a common
   subtype. Our closure table already holds what it needs; the unify table is one more join, built
   once per signature and persisted with the Model.
7. **Type constraints.** `Type cons Description` is enforced once per structure, and must be
   finitely resolvable (the guide warns that depth-first evaluation hangs on `a cons f:b`,
   `b cons g:c` when `a` subsumes `c`). Appropriateness is the cheap form of a constraint, `cons`
   the general one, so state what you can as appropriateness (F).
8. **A structure is a record.** Internally ALE keeps a totally well-typed structure as
   `Tag-Sort(V1..Vn)`, the features implicit in alphabetical order. That is a row of a table whose
   columns are the type's appropriate features. A DataFrame whose rows are totally well-typed
   structures of one sort is a feature structure collection; a `sort` column plus one column per
   appropriate feature path is the whole representation.

## 3. Where our MeaningSchema stands

`MeaningSchema` is a nested record schema: each attribute holds a set of atoms, a number, a flag,
or a node with its own schema; relations (`Agree`) say two paths must carry compatible meaning.
Read against ALE, it is a signature in which every type is a record with its own features and every
atomic value is a maximal type under a flat sort (`Atoms{a,b,c}` is `s sub [a,b,c]`). It has no
inheritance and no `bot`, so it cannot say that one value is a kind of another.

It is also **partial** where ALE is **total**. Structural content is appropriate when it embeds in the schema,
which is the right test for a Feature: a Feature says something about *some* paths. ALE's total
well-typedness says every structure carries *every* appropriate feature. These are two levels:

- the **structural content** of a Feature is partial (a description's most general satisfier, with the type and
  missing features inferred only as far as appropriateness forces them);
- the **Valuation** of a frame is total (every row has every appropriate column; a missing one is
  `unrealizable`, which is what `realized_in` and `violations_of` already report).

That split is how we keep Box 1 (the Mark's structural content checked against the essence) and Box 3 (the data) distinct.

## 4. Proposed order

Each slice is small, tested, and leaves the earlier ones working.

1. **Taxonomy, finished** (A, B, G): *built*. Implicit `bot`; `NotBoundedComplete` names the
   repairing join; the unify table `(a, b, unifier)` is a frame, and the completeness check is
   the same join, tested against a pair loop on random hierarchies.
2. **Signature** (C, D): *built* as `core::signature::Signature`: `Taxonomy` plus `intro`
   declarations, `approp(F, T)` by join and a fold of rounds, and the three checks (incompatible
   restrictions, unique introduction, appropriateness acyclicity), each tested against a plain
   loop on random signatures. Still to do: `MeaningSchema` as a view of a Signature, not a
   parallel structure.
3. **Description** (E): *built* as `core::description` and `core::structure`: `type`, `f:d`,
   `d,d`, `d;d`, variables, `p==p`, a parser, `mgsat`/`mgsats`, `satisfiable`, `entails`,
   `equivalent`. A structure is totally well-typed by construction (`is_total` is the definition,
   tested) and exports to NLTK's `FeatStruct` (`to_featstruct`). Disjunction gives a set of
   satisfiers (capped at 1024 alternatives). Inequations are left out.
4. **Type constraints** (F): *built*. `Signature::with_constraints` attaches a `Description` to a sort;
   every structure of the sort, and of any sort below it, must satisfy it. The `Workspace`
   enforces them whenever a node comes to have the sort (created there, narrowed to it, or merged
   into it), after totalizing the node, once per node and constraint, and cascading (a constraint
   can narrow values that bring their own constraints). Checked as declared: no `bot`, no
   disjunction (a constraint is vague, not ambiguous), names must exist, and each constrained sort
   must be inhabited: `UnsatisfiableConstraint` when a sort's constraints clash with those it
   inherits, and `ConstraintsDiverge` where ALE's guide says the system would hang (`a cons f:b`,
   `b cons g:a`): a depth and node budget in the Workspace turns it into an error. Not built:
   `goal` procedural attachments, disjunctive constraints (they would need a Workspace that
   branches), and constraints on a Form (`MeaningSchema::signature` makes none).
5. **Sort-aware Box 1** (the Form with a hierarchy): *built*, by a different route than first
   proposed. `MeaningSchema` is a finite, non-recursive record schema, and a Signature is not
   (lists contain lists), so it cannot be a *view* of a Signature. Instead the Form gains
   `Meaning::Sort(S)` (the attribute holds `S` or any sort below it) and holds a `Taxonomy` by
   value, with a checked serde form so it persists with the Persistent Model. Then
   `check`, `issues`, `propagate`, `realized_in` / `violations_of` are sort-aware, and
   `unify_marks` brings each pair of sort leaves to the sort that is both and lets NLTK's
   unifier do the rest. Every place that folds structural content into an essence goes through
   `unify_under`. In Box 1 content `pos='NNP'` refines an essence `pos='N'`, `pos='V'`
   contradicts it, and `pos='N'` is entailed by `pos='NNP'`; the refined essence persists.
   `MeaningSchema::reflect` is hierarchical reflection of the Valuation: the sorts the data
   realizes and every sort above them up to the licensed one.
6. **Judgment content from Descriptions** (E, applied): *built*. `MeaningSchema::signature()` writes the Form
   as a Signature: the root is the sort `record`, a node `record.<attribute>`; an atom attribute's
   value is a domain sort (`<path>`) with each atom below it (overlapping atoms get a join, by
   `Taxonomy`'s repair); a flag is `flag` over `true`/`false`; a number is `number`; a `Sort` is
   that sort of the Taxonomy. Because a feature name can repeat in unrelated records the
   Signature uses `Introduction::Contextual` (no unique introducer, nothing refused). Then
   `MeaningSchema::mark` / `marks` / `mark_from` run a `Description` from the `record` sort and
   export the most general satisfier as an NLTK `FeatStruct`: what the description *determined*
   (an atom or flag picked, a sort narrower than licensed, structure sharing as reentrances or a
   shared variable where nothing is picked). What the Form already forces is left out; numbers
   cannot be said by a description. `JudgmentInput::described` pairs a named Feature with this
   content; Box 1 and the MetaFrame treat it like hand-written structural content. `examples/dataset_lf_language_form.rs`
   runs it.

## 4b. ALE's own signatures load (and what they cost)

`language::ale::AleSignature` reads the `sub` and `intro` statements of an ALE grammar (everything
else is skipped; ALE's implicit rules are applied: a type nobody is a subtype of is below `bot`,
a type only mentioned has no subtypes) and builds the `Taxonomy` and `Signature`. ALE's shipped
`hpsg.pl` (132 sorts, 147 subtype edges, 83 feature declarations) is accepted by our bounded-complete
and appropriateness checks, and `approp` comes out as the guide says (`ne_list_synsem` narrows `hd` to
`synsem` and `tl` to `list_synsem`; the lists' `e_list` is the unifier of the list sorts).

`examples/ale_signature_timing.rs` (release, this machine):

| | HPSG (132 sorts) | 4 copies (525) | 16 copies (2,097) | 64 copies (8,385) |
|---|---|---|---|---|
| Taxonomy (closure + completeness join) | 5.6-9.7 ms | 8.5 ms | 11.2 ms | 31 ms |
| the pair loop it replaced | 7.6-8.6 ms | 147 ms | (not run) | (not run) |
| unify table | 4.2-4.6 ms (474 pairs) | 6.7 ms | 8.8 ms | 20 ms (30,273 rows) |
| Signature (approp, introducers, acyclicity) | 12-14 ms | 12.8 ms | 22.4 ms | 73.8 ms |

At ALE's real size the join and the loop tie; the loop is quadratic and the joins grow roughly
linearly, so the join is 17x ahead by 525 sorts. Type inference over HPSG is cheap: `sign` makes a
34-node structure in 0.08 ms, `word, synsem:loc:cat:subcat:ne_list_synsem` 66 nodes in 0.09 ms.
Caveats: copies are disjoint, which is the easy case (consistent pairs grow linearly); a deeply
multiply-inherited hierarchy has more consistent pairs and a bigger unify table. The first call in a
process pays Polars' start-up (the 9.7 ms vs 5.6 ms Taxonomy figures).

## 5. Open decisions

- Is the root implicit (as in ALE) or declared? Proposed: implicit `bot`, as in ALE.
- Do we carry ALE's extensionality (token identity of structures) and inequations? Proposed: not
  yet; they are about structure identity in a chart, and we have rows.
- `FeatStruct` is NLTK's untyped unifier. Proposed: wrap it, do not replace it (NLTK stays the
  host; typing is the layer above, as Carpenter's theory adds it to untyped structures).
