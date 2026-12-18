# VAK_4.95 — Projecting and Completing a Birth

## 1. Sanskrit (Devanāgarī)

```sanskrit
एकं जन्माक्षिपत्येकमनेकं परिपूरकम् ।
नाक्षेपिके समापत्ती अचित्ते प्राप्तयो न च ॥ ४.९५ ॥
```

## 2. Sanskrit (IAST)

```iast
ekaṃ janmākṣipaty ekam anekaṃ paripūrakam /
nākṣepike samāpattī acitte prāptayo na ca // 4.95 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ekam` | nominative neuter singular, with `karma` understood | one action as projector |
| `janma` | accusative neuter singular | one birth; specified by the Bhāṣya as `nikāyasabhāga` |
| `ākṣipati` | third-person singular present | projects or determines |
| `ekam` | accusative neuter singular | one, agreeing with `janma` |
| `anekam` | nominative neuter singular | multiple; the completing action is many |
| `paripūrakam` | nominative neuter singular | completing, filling out |
| `na` | negative particle | not |
| `ākṣepike` | nominative feminine dual | projectors |
| `samāpattī` | nominative feminine dual | the two attainments |
| `acitte` | nominative feminine dual adjective | non-mental; qualifying the two attainments |
| `prāptayaḥ` | nominative feminine plural | acquisitions or possession-relations |
| `na ca` | negative coordination | nor are they |

In the first half, the verse contrasts one projecting action with multiple
completing actions. In the second, the two non-mental attainments and
acquisitions are separately excluded as projectors. The Bhāṣya defines the
projected “birth” as membership in a `nikāyasabhāga`, a common class of
beings.

```text
# tokens: ekam janma ākṣipati ekam anekam paripūrakam na ākṣepike samāpattī acitte prāptayaḥ na ca
```

## 4. Grammar

**Projection and completion**

```text
ekam [karma]
    ekam janma
    ākṣipati

paripūrakam [karma]
    anekam
```

> One action projects one birth; the completing action is multiple.

The Bhāṣya clarifies both limits of this numerical claim: one action does
not project many births, and many actions do not jointly project one birth,
which would divide the projection of `nikāyasabhāga` into parts.

**What is not a projector**

```text
acitte samāpattī
    na ākṣepike

prāptayaḥ
    na [ākṣepikāḥ] ca
```

> The two non-mental attainments are not projectors, nor are acquisitions.

The prose confirms that `acitte` qualifies the two attainments. Acquisitions
are excluded separately, not described as “non-mental acquisitions.”

The two occurrences of *ekam* have different jobs. The first supplies a single
projecting action and the second agrees with the birth projected. Restore birth as
the object of completion. Keep both duals within the first exclusion.

```nltk-fcfg
% start S
# tokens: ekam janma ākṣipati ekam anekam paripūrakam na ākṣepike samāpattī acitte prāptayaḥ na ca
S[SEM=<(?projection & ?completion & ?exclusion & ?acquisitions)>] -> PROJECTION[SEM=?projection, BIRTH=?ref_birth] COMPLETION[SEM=?completion, BIRTH=?ref_birth] EXCLUSION[SEM=?exclusion, BIRTH=?ref_birth] ACQUISITIONS[SEM=?acquisitions, BIRTH=?ref_birth]
PROJECTION[SEM=<(Projects(?projector,?birth) & BirthCount(?projector,?one))>, BIRTH=?birth] -> AGENT[CASE=nom, NUM=sg, SEM=?projector] OBJECT[CASE=acc, NUM=sg, SEM=?birth] PROJECTS[FORM=finite] BOUND[CASE=acc, NUM=sg, SEM=?one]
AGENT[CASE=nom, NUM=sg, SEM=<projector>] -> 'ekam'
OBJECT[CASE=acc, NUM=sg, SEM=<birth>] -> 'janma'
PROJECTS[FORM=finite] -> 'ākṣipati'
BOUND[CASE=acc, NUM=sg, SEM=<one>] -> 'ekam'
COMPLETION[SEM=<(CompleterCount(?birth,?many))>, BIRTH=?birth] -> MULTIPLE[CASE=nom, NUM=sg, SEM=?many] COMPLETING[CASE=nom, NUM=sg]
MULTIPLE[CASE=nom, NUM=sg, SEM=<many>] -> 'anekam'
COMPLETING[CASE=nom, NUM=sg] -> 'paripūrakam'
EXCLUSION[SEM=<(-Projects(?nonperception,?birth) & -Projects(?cessation,?birth))>, BIRTH=?birth] -> NEG[FORM=particle] PROJECTORS[CASE=nom, NUM=dual] ATTAINMENTS[CASE=nom, NUM=dual, SEM=?nonperception, SECOND=?cessation] QUALIFIER[CASE=nom, NUM=dual]
NEG[FORM=particle] -> 'na'
PROJECTORS[CASE=nom, NUM=dual] -> 'ākṣepike'
ATTAINMENTS[CASE=nom, NUM=dual, SEM=<nonperception>, SECOND=<cessation>] -> 'samāpattī'
QUALIFIER[CASE=nom, NUM=dual] -> 'acitte'
ACQUISITIONS[SEM=<(-Projects(?acquisitions,?birth))>, BIRTH=?birth] -> POSSESSIONS[CASE=nom, NUM=pl, SEM=?acquisitions] AGAIN[FORM=particle] AND[FORM=particle]
POSSESSIONS[CASE=nom, NUM=pl, SEM=<acquisitions>] -> 'prāptayaḥ'
AGAIN[FORM=particle] -> 'na'
AND[FORM=particle] -> 'ca'
```

```nltk-dep
'ākṣipati' -> 'ekam' | 'janma' | 'paripūrakam' | 'ākṣepike' | 'prāptayaḥ'
'janma' -> 'ekam'
'paripūrakam' -> 'anekam'
'ākṣepike' -> 'na' | 'samāpattī'
'samāpattī' -> 'acitte'
'prāptayaḥ' -> 'na' | 'ca'
```

## 5. Translation

### Literal Translation
> One action projects one birth; the completing action is multiple. The two
> non-mental attainments are not projectors, nor are acquisitions.

### Bhāṣya-informed study translation

> One action projects one birth; many actions complete it. The two non-mental
> attainments do not project birth, nor do acquisitions.

## 6. Philosophical Translation

> One action projects one birth; the completing action is multiple. The two non-mental attainments are not projectors, nor are acquisitions.

## 7. Technical Vocabulary

- **Projecting action** (*ākṣepaka-karma*) — action that projects a birth-class.
- **Completing action** (*paripūraka-karma*) — the multiple actions that fill
  out the particular features of that birth.
- **Birth** (*janma*) — here, the Bhāṣya's designation for acquisition of a
  `nikāyasabhāga`, not a claim that every feature of a life has one projector.
- **Common class of beings** (*nikāyasabhāga*) — the class-membership whose
  acquisition is called being born in that class.
- **Non-mental attainments** (*acitta-samāpattī*) — the two attainments named
  in the prose; they are not projectors.
- **Acquisition** (*prāpti*) — a possession-relation, distinct from the
  operation that projects class-membership.
- **Volition** (*cetanā*) — present in the alternative account as a stream of
  giving-intentions; it is not inserted as a synonym for every action.

## 8. Logical Determination

Let `J` be one `nikāyasabhāga`, `Kp` a projecting action, and `Kcᵢ` the
multiple completing actions.

```text
Kp → J
Kp ↛ many distinct J
{Kp₁, Kp₂, ...} ↛ one J by joint projection
{Kc₁, Kc₂, ...} → particular features of J are completed
```

Thus the Bhāṣya rejects both one-to-many and many-to-one projection by
actions. This does not make action the sole cause of birth: the commentary
also admits other factors with maturation as projectors.

```text
Projects(non-mental attainment, J) = false
Projects(prāpti, J) = false
```

On the emended `savipākābhyām` reading, the attainments have maturation but
are not coexistent with action. The Bhāṣya separately excludes acquisitions,
with the compressed rationale
`karmaṇo 'nekaphalatvāt`; that explanation is retained without expanding it
beyond what the passage states.

Use the painter’s outline and subsequent strokes. Hold one birth fixed while two
actions complete it. Then test the reverse inference from maturation. The two
non-mental attainments are counterexamples.

```nltk-sem
projection : Projects(projector,birth) & BirthCount(projector,one)
completion : CompleterCount(birth,many)
exclusion : -Projects(nonperception,birth) & -Projects(cessation,birth)
acquisitions : -Projects(acquisitions,birth)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Projects(projector,birth) & BirthCount(projector,one)) & (CompleterCount(birth,many)) & (-Projects(nonperception,birth) & -Projects(cessation,birth)) & (-Projects(acquisitions,birth))

# THEORY one_birth
# EXPECT one_birth T
all x y.((Projects(projector,x) & Projects(projector,y)) -> (x = y))

# THEORY one_outline
# EXPECT one_outline T
all x y.((Projects(x,birth) & Projects(y,birth)) -> (x = y))

# THEORY many_strokes
# EXPECT many_strokes T
exists x y.(Completes(x,birth) & Completes(y,birth) & -(x = y))

# THEORY maturation_suffices
# EXPECT maturation_suffices F
all x.(HasMaturation(x) -> Projects(x,birth))
```

```nltk-valuation
projector => projector_d
birth => birth_d
one => one_d
many => many_d
first => first_d
second => second_d
nonperception => nonperception_d
cessation => cessation_d
acquisitions => acquisitions_d
Projects => {(projector_d,birth_d)}
BirthCount => {(projector_d,one_d)}
CompleterCount => {(birth_d,many_d)}
Completes => {(first_d,birth_d), (second_d,birth_d)}
HasMaturation => {nonperception_d, cessation_d, projector_d}
```

## 9. Interpretive Note

**Translation note.** The Aniruddha example, the two explanations of his remembered births, the
painter analogy, and the stated grounds for excluding attainments and
acquisitions belong to the Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: One action projects one `nikāyasabhāga`, one common class of beings, and does not project many such births. Many actions do not jointly project one class, since that would divide its projection into parts. Many completing actions fill out that birth's particular features. The two non-mental attainments do not project a birth-class, nor do acquisitions.

The painter example distinguishes unity of projected class from multiplicity
of completed features: one brush outlines a figure, then many brushes
differentiate it. The Aniruddha exchange similarly distinguishes a singular
reported occasion from a causal history that may include further action or a
stream of volitions. The Bhāṣya's own qualifications prevent the formula
"one action, one birth" from becoming a claim that action alone causes birth.

**Former Philosophical Translation.**
> Projection establishes the unity of a birth-class; completion differentiates
> its particular features. The unity is not a one-cause/one-life arithmetic:
> one projecting action does not extend to many births, and multiple actions
> do not jointly project one class-membership. Many actions instead complete
> that birth's particular features. Neither the two non-mental attainments
> nor acquisition as a possession-relation performs
> this projecting function.

This reading stays with the Bhāṣya's claim about `nikāyasabhāga`; it does not
reduce the full constitution of a life to a single cause or infer that
projecting and completing exhaust every causal contribution.

## 10. OWL++ Seed

```text
Class: Action
Class: BirthClass
Class: ProjectingAction
  SubClassOf: Action
Class: CompletingAction
  SubClassOf: Action
Class: NonMentalAttainment
Class: Acquisition

ObjectProperty: projectsBirthClass
  Domain: Action
  Range: BirthClass

ObjectProperty: completesBirthFeatures
  Domain: Action
  Range: BirthClass

Rule: OneActionDoesNotProjectManyBirthClasses
Rule: MultipleActionsDoNotJointlyProjectOneBirthClass
Rule: MultipleCompletingActionsMayCompleteBirthFeatures

Constraint: NonMentalAttainmentsAreNotProjectors
Constraint: AcquisitionIsNotProjection
Constraint: ProjectionAndCompletionAreDistinctCausalRoles
```
