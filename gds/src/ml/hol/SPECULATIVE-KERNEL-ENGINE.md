# OpenTheory standard library: kernel and theory reference

Working notes for reading [`stdlib.pdf`](/home/pat/GitHub/archives/stdlib.pdf).
This is a source-guided summary and an evolving reference, not an implementation
contract. We will expand it as we read the paper.

**Layer:** Logic. **Target:** conceptual validity and rationale coherence. Any
future implementation must also address empirical adequacy, reflexive consistency,
and dialectical mediation. The source's account, speculative applications to
Organon, and claims about existing code should remain distinct.

## Articles, packages, and shared logical operations

The shared thing in Figure 1 is a precisely specified logical interface, so a
proof article can be replayed by compatible provers. This does not require those
provers to use the same internal kernel implementation.

An **article** represents an HOL theory as instructions for a stack machine,
including primitive inference and definition operations. A **theory package**
uses a domain-specific language to combine theories—for example, by renaming
symbols and satisfying one theory's assumptions with another's theorems.

- **Article:** how a logical theory and its proof are represented.
- **Package:** how theories are named, connected, and assembled.

The paper defines a theory in this setting as a set of assumption sequents, a
set of theorem sequents, and a proof that the latter derive from the former.
Successful exchange also requires suitable mappings between the provers'
theories; shared instructions alone are not the whole story.

## Reading the notation

A sequent `Γ ⊢ φ` reads: “from assumptions Γ, the proposition φ is
established.”

- `Γ`, `Δ`: sets of assumptions.
- `φ`, `ψ`: propositions.
- `t`, `u`, `f`, `g`, `x`, `y`: terms.
- `⊢` with nothing to its left: no assumptions.
- `Γ ∪ Δ`: combine the assumption sets.
- `λv. t`: a function with parameter `v` and body `t`.

The horizontal line in a rule says: given the theorem or theorems above the
line, the rule produces the theorem below it. If there is nothing above the
line, the rule produces its result directly, subject to its conditions.

## Figure 1: the ten operations

| Operation | Figure 1 | Reading |
| --- | --- | --- |
| `refl t` | `⊢ t = t` | A term equals itself. |
| `assume φ` | `{φ} ⊢ φ` | If we assume φ, we may conclude φ. The assumption remains visible. |
| `eqMp` | From `Γ ⊢ φ = ψ` and `Δ ⊢ φ`, infer `Γ ∪ Δ ⊢ ψ`. | If propositions φ and ψ are equal, and φ holds, then ψ holds. |
| `absThm v` | From `Γ ⊢ t = u`, infer `Γ ⊢ (λv. t) = (λv. u)`. | Lift an equality between bodies to an equality between functions. There is a side condition on v and the assumptions. |
| `appThm` | From `Γ ⊢ f = g` and `Δ ⊢ x = y`, infer `Γ ∪ Δ ⊢ f x = g y`. | Equal functions applied to equal arguments give equal results. |
| `deductAntisym` | From `Γ ⊢ φ` and `Δ ⊢ ψ`, infer `(Γ − {ψ}) ∪ (Δ − {φ}) ⊢ φ = ψ`. | If each proposition can be established using the other as an assumption, conclude that they are equal, discharging those assumptions. |
| `subst σ` | From `Γ ⊢ φ`, infer `Γ[σ] ⊢ φ[σ]`. | Apply substitution σ consistently to assumptions and conclusion. |
| `betaConv` | `⊢ (λv. t) u = t[u/v]`. | Applying a function to u equals its body with u substituted for v. |
| `defineConst c t` | `⊢ c = t`. | Introduce a new constant c defined by an appropriate term t. |
| `defineTypeOp n abs rep vs` | From `⊢ φ t`, produce two theorems about `abs` and `rep`. | Introduce a new type based on values satisfying predicate φ; the premise supplies a witness that such a value exists. |

The last two are **definition principles**: they extend the available vocabulary
under restrictions. They do not permit introducing an arbitrary constant, type,
or theorem without conditions.

For `defineTypeOp`, the two conclusions in Figure 1 are:

```text
⊢ abs (rep a) = a
⊢ φ r = (rep (abs r) = r)
```

Informally, `rep` takes a value of the new type into its representation, while
`abs` takes a representation back toward the new type. The witness `⊢ φ t`
establishes that the representing predicate is inhabited.

The small basis centers on equality, assumptions, functions, substitution, and
disciplined definitions. An article can record uses of these primitives, and a
receiving prover can check them in its own logical context.

## Core theories shared by the HOL family

Section 3 identifies a starting set of theories shared by HOL Light, HOL4, and
ProofPower, arranged in the OpenTheory standard namespace:

| Theory | Subject |
| --- | --- |
| `Data.Bool` | Boolean type |
| `Data.List` | List types |
| `Data.Option` | Option types |
| `Data.Pair` | Product types |
| `Data.Sum` | Sum types |
| `Data.Unit` | Unit type |
| `Function` | Functions |
| `Number.Natural` | Natural numbers |
| `Number.Numeral` | Natural-number numerals |
| `Relation` | Relations |

The paper describes these as a useful starting set, not an exhaustive inventory.
It says all are present in version 1.0 of the standard library, and proposes
integers, reals, sets, characters, and strings as possible future additions.
That is the paper's historical account, not a claim about the current catalog.

These theories are the **shared subject matter** above the primitive kernel:
the kernel supplies basic logical operations; the library supplies reusable
definitions and theorems organized into theories. For example, `Data.Bool` is
a theory of the Boolean type, not another name for the `assume` or `refl`
primitive. `Number.Natural` and `Number.Numeral` are listed separately: the
paper describes the latter specifically as a theory of natural-number numerals.

Section 4 explains that the standard proof articles were extracted by
instrumenting HOL Light, rather than reproving the library from scratch. This
origin does not make the resulting article format HOL Light-specific. The paper
chooses an intermediate article granularity: packages defining things expose a
minimal abstract interface, while other packages group theorems by coherent
topic. We have not yet mapped this list to the status of Organon's translation.

## Section 4: extracting standard articles

The paper extracts proof articles from HOL Light and then makes them suitable
for reuse across the HOL family. Three choices shape the result.

### 4.1 Granularity: how large is a reusable theory?

**The paper:** One article for the whole library would lack a clear topic; one
per theorem would create a large number of packages to store and process. The
authors choose an intermediate granularity. Packages that introduce
definitions export enough theorems to provide a minimal abstract interface;
packages without definitions group theorems by coherent topic. This balances
reuse with processing costs.

HOL Light also proves auxiliary theorems for its own proof tools. The authors
collect those separately and statically link them into generated articles,
keeping the standard library's exposed theorems focused on useful lemmas. The
auxiliary article is also packaged as a special theory for development using
HOL Light proof tools.

**For us to discuss:** What should be a meaningful unit for Oculus to inspect:
an article, a package, a definition together with its interface, or some
combination? A visible logical interface and the proof machinery supporting it
may deserve different views, without discarding the evidence. This is an
exploration of presentation and organization, not an ownership decision for
Corpus or Logic.

### 4.2 Standardization: what must travel between provers?

**The paper:** Extraction includes mapping HOL Light type-operator and constant
names into the OpenTheory standard namespace. It also removes prover-specific
tags. For example, HOL Light marks numerals with `NUMERAL`, an identity-defined
constant useful to its tools but without logical significance. The authors
rename such tags into an `Unwanted` namespace and rewrite generated articles
to remove them. Extraction also led to improvements in HOL Light itself,
including removal of duplicate theorems and simpler numeral definitions.

**For us to discuss:** The distinction between a portable logical expression
and tool-specific markers may matter when Oculus presents an imported theory.
Which names and annotations help a reader, and which belong to a particular
tool's representation? Renaming or hiding details would need a defined meaning
and provenance; the paper does not establish that arbitrary metadata can be
removed safely. The possibility of learning from differences and improving the
source is also part of the story.

### 4.3 Partial functions: total terms, limited guarantees

**The paper:** HOL functions are total, even when a familiar mathematical
operation is partial. Thus `1 div 0` denotes some natural number in the logic.
To avoid prescribing that value, the `div` and `mod` theory exports a theorem
guarded by `n ≠ 0`:

```text
⊢ ∀m, n. n ≠ 0 ⇒ m = (m div n) * n + m mod n ∧ m mod n < n
```

The public interface leaves division by zero unspecified; this is not the
claim that the HOL term has no value. The paper notes an exception: HOL Light
and HOL4 rely on `pre 0 = 0`, so the standard library retains it. It exports
that fact separately from `∀n. pre (suc n) = n`, encouraging clients to use
the standard domain when possible.

**For us to discuss:** An Oculus-facing language may need to make the domain
and guarantees of an operation visible, especially when inspecting or planning
a computation. A returned value, a missing value, an error, and a logically
underspecified value must not be silently identified: the paper establishes
the last case for its HOL example, not the behavior of Organon's DataFrames or
plans. How such distinctions should appear in our descriptive language remains
open.

## Section 5: constructing the standard library

### Construction

**The paper:** First wrap each proof article in a basic theory package. Then
compile basic packages into higher-level topics such as `bool` and `list`.
Finally compile the highest-level packages into `base`, which exports the
theorems clients need. The smaller packages remain the construction scaffolding
for users who need to inspect it. In the version described, the higher-level
packages have a natural acyclic dependency order.

**For us:** This gives Oculus several possible levels of inspection: the
client-facing `base`, a topic, a basic package, and its article. These are
possible views, not an implemented Oculus integration.

### Axioms

**The paper:** The primitive inferences refer to Boolean and function type
operators and equality. The library also explicitly assumes three axioms, each
packaged separately: function extensionality, choice, and infinity. The paper
says their HOL Light formulations can be proved as theorems in HOL4 and
ProofPower. It proposes statically linking a package with `base` to expose
additional axiomatic dependencies, and notes that one can study use of theorems
that do not depend on choice.

**For us:** An inspection of a theorem or package should eventually be able to
ask what it assumes as well as what it proves. An article-level import or local
assumption must not automatically be called a new foundational axiom; package
composition can discharge dependencies.

### Theorems and cost

**The paper's version 1.0:** 450 exported theorems, 64 defined constants, six
defined type operators, and 139 packages: 102 basic, 36 higher-level, and
`base`. Replaying the split library required 211,058 primitive inferences;
compiling it to one article reduced that count to 125,986 and left three axioms.
The paper presents this as evidence of a performance cost for the reusable
hierarchical packaging. These figures describe the paper's snapshot, not today's
catalog or a benchmark of our Rust code.

**For us:** It would be interesting to inspect the same theory both as a
structured collection and as a compiled article, observing what dependencies
and costs each view reveals.

## Section 6: HOL Zero and OpenTheory

**The paper's comparison:** HOL Zero aims for a minimal, trustworthy theorem
prover for checking or consolidating proofs from other HOL-family provers. The
authors distinguish its attention to portability at the proof-source stage
from OpenTheory's primitive-inference object format and theory packaging. They
describe the two approaches as complementary.

HOL Zero is a future source of study here; this paragraph reports the paper's
characterization, not an independent investigation of its implementation or a
proposal to replace the OpenTheory translation.

## Direction: the OpenTheory tool in Rust

The desired direction is an implementation of the OpenTheory tool in Rust,
building on `ml/hol/opentheory`. The SML reference's `src/Tool.sig` exposes a
`main` entry point for processing theory packages. The Rust directory already
contains modules for logical objects, articles, packages, theory graphs,
repositories, and queries; `repository.rs`, for example, provides a local
package catalog. Their presence is not evidence of complete tool or command
parity.

The next useful investigation is to compare the SML tool's actual commands and
their dependencies with the Rust APIs and executable entry points, then choose
a concrete end-to-end slice. Article checking, package management, and theorem
inspection are related capabilities, but each needs its own parity evidence.
