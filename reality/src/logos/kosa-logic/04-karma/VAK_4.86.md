# VAK_4.86 — Wrong Livelihood and the Difficulty of Purifying Greed

## 1. Sanskrit (Devanāgarī)

```sanskrit
लोभजं कायवाक्कर्म मिथ्याजीवः पृथक्कृतः ।
दुःशोधत्वात् परिष्कारलोभोत्थं चेन्न सूत्रतः ॥ ४.८६ ॥
```

## 2. Sanskrit (IAST)

```iast
lobhajaṃ kāya-vāk-karma mithyājīvaḥ pṛthak kṛtaḥ /
duḥśodhatvāt pariṣkāra-lobhotthaṃ cen na sūtrataḥ // 4.86 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `lobha-jam` | neuter nominative singular compound agreeing with `karma` | born from greed |
| `kāya-vāk-karma` | neuter nominative singular collective compound | bodily or verbal action |
| `mithyā-ājīvaḥ` | masculine nominative singular | wrong livelihood; wrong practical sustaining of life |
| `pṛthak` | indeclinable | separately, distinctly |
| `kṛtaḥ` | masculine nominative singular past passive participle of √`kṛ` | made, treated, classified |
| `duḥ-śodhatvāt` | ablative singular abstract compound | because of being difficult to purify |
| `pariṣkāra` | compound member | requisite, equipment, material support of life |
| `lobha-uttham` | neuter nominative singular compound | arisen from greed |
| `cet` | conditional particle | if it is argued |
| `na` | negative particle | no; not so |
| `sūtrataḥ` | ablative used adverbially | according to the sūtra; on scriptural grounds |

**The understood contrast**

The Bhāṣya begins from the three path expressions:

```text
wrong speech
wrong bodily action
wrong livelihood
```

It immediately denies that the third introduces another action-medium.
Wrong livelihood remains bodily or verbal karma, distinguished here by its
greed-root. The later objection tests whether its scope can be restricted to
greed for life's requisites.

```text
# tokens: lobha-jam kāya-vāk-karma mithyā-ājīvaḥ pṛthak kṛtaḥ duḥ-śodhatvāt pariṣkāra-lobha-uttham cet na sūtrataḥ
```

## 4. Grammar

**Definition and separate treatment**

```text
lobhajaṃ kāya-vāk-karma
    mithyājīvaḥ [asti]

[saḥ]
    pṛthak kṛtaḥ
    duḥśodhatvāt
```

> Bodily or verbal action born from greed is wrong livelihood. It is treated
> separately because it is difficult to purify.

`Mithyājīvaḥ` predicates a practical classification of `karma`; the shift in
grammatical gender follows the masculine predicate noun. `Pṛthak kṛtaḥ` does
not assert a separate substance or expressive faculty.

**Objection and rejection**

```text
[mithyājīvaḥ]
    pariṣkāra-lobhottham [eva]
    cet

na
    sūtrataḥ
```

> If it is claimed that wrong livelihood is only what arises from greed for
> requisites—no, not according to the sūtra.

The restrictive `eva` is supplied by the Bhāṣya's formulation of the
objection. `Na sūtrataḥ` rejects the proposed equivalence because the
scriptural extension includes cases beyond acquisitive pursuit of material
necessities.

Separate the definition from the reason for separate treatment. *Cet* introduces a
proposed restriction to requisites. Read *na* as rejecting that restriction on the
authority of the sūtra.

```nltk-fcfg
% start S
# tokens: lobha-jam kāya-vāk-karma mithyā-ājīvaḥ pṛthak kṛtaḥ duḥ-śodhatvāt pariṣkāra-lobha-uttham cet na sūtrataḥ
S[SEM=<(?definition & ?separation & ?objection)>] -> DEFINITION[SEM=?definition, WRONG_LIVELIHOOD=?ref_wrong_livelihood] SEPARATION[SEM=?separation, WRONG_LIVELIHOOD=?ref_wrong_livelihood] OBJECTION[SEM=?objection]
DEFINITION[SEM=<(Medium(?wrong_livelihood,?body) & Medium(?wrong_livelihood,?speech) & Root(?wrong_livelihood,?greed))>, WRONG_LIVELIHOOD=?wrong_livelihood] -> ORIGIN[CASE=nom, NUM=sg, SEM=?greed] MEDIA[CASE=nom, NUM=sg, SEM=?body, SECOND=?speech] LIVELIHOOD[CASE=nom, NUM=sg, SEM=?wrong_livelihood]
ORIGIN[CASE=nom, NUM=sg, SEM=<greed>] -> 'lobha-jam'
MEDIA[CASE=nom, NUM=sg, SEM=<body>, SECOND=<speech>] -> 'kāya-vāk-karma'
LIVELIHOOD[CASE=nom, NUM=sg, SEM=<wrong_livelihood>] -> 'mithyā-ājīvaḥ'
SEPARATION[SEM=<(SeparatedFor(?wrong_livelihood,?difficulty))>, WRONG_LIVELIHOOD=?wrong_livelihood] -> SEPARATE[FORM=adverb] TREATED[CASE=nom, NUM=sg] GROUND[CASE=abl, NUM=sg, SEM=?difficulty]
SEPARATE[FORM=adverb] -> 'pṛthak'
TREATED[CASE=nom, NUM=sg] -> 'kṛtaḥ'
GROUND[CASE=abl, NUM=sg, SEM=<difficulty>] -> 'duḥ-śodhatvāt'
OBJECTION[SEM=<(Rejects(?sutra,?requisites_only))>] -> RESTRICTION[CASE=nom, NUM=sg, SEM=?requisites_only] IF[FORM=particle] REJECT[FORM=particle] SOURCE[FORM=adverb, SEM=?sutra]
RESTRICTION[CASE=nom, NUM=sg, SEM=<requisites_only>] -> 'pariṣkāra-lobha-uttham'
IF[FORM=particle] -> 'cet'
REJECT[FORM=particle] -> 'na'
SOURCE[FORM=adverb, SEM=<sutra>] -> 'sūtrataḥ'
```

```nltk-dep
'mithyā-ājīvaḥ' -> 'lobha-jam' | 'kāya-vāk-karma' | 'kṛtaḥ' | 'na'
'kṛtaḥ' -> 'pṛthak' | 'duḥ-śodhatvāt'
'na' -> 'pariṣkāra-lobha-uttham' | 'cet' | 'sūtrataḥ'
```

## 5. Translation

### Literal Translation
> Bodily or verbal action born from greed is wrong livelihood. It is treated
> separately because it is difficult to purify. If wrong livelihood is said
> to arise only from greed for requisites—no, not according to the sūtra.

### Bhāṣya-informed study translation

> Bodily or verbal action born from greed is wrong livelihood. It is treated
> separately because it is difficult to purify. If it is claimed to arise only
> from greed for requisites—no, not according to the sūtra.

## 6. Philosophical Translation

> Bodily or verbal action born from greed is wrong livelihood. It is treated separately because it is difficult to purify. If wrong livelihood is said to arise only from greed for requisites—no, not according to the sūtra.

## 7. Technical Vocabulary

**`Mithyājīva` — wrong livelihood**

Greed-born bodily or verbal action. The Bhāṣya explicitly rejects limiting
this class to greed for life's requisites. The bodily or verbal medium and
the greed-root determine the definition given here; enjoyment of improper
Conditions supplies a further example, not an additional defining test.

**`Ājīva` — sustaining life**

The means and activity through which life is maintained. The Bhāṣya widens
the field beyond occupational acquisition to include the use and enjoyment of
objects within an economy of support.

**`Lobhaja` — born from greed**

The causal-root determination. Hatred-born and delusion-born bodily or verbal
actions remain wrong bodily or verbal conduct, while greed-born bodily or
verbal action receives the additional classification of wrong
livelihood.

**`Hārī` — carrying, dragging, captivating**

The Bhāṣya's characterization of greed. Actions arising from greed make
Consciousness difficult to guard. This supplies the causal reason
for `duḥśodhatva`.

**`Duḥśodhatva` — difficulty of purification**

The reason for separate treatment. The category is pedagogically prominent
because its operation is persistent, difficult to detect, and difficult to
correct—not because it possesses a separate action-substrate.

**`Ādarotpādana` — generating careful attention**

The Bhāṣya's stated purpose for naming wrong livelihood separately. A
classification can be doctrinally necessary because it directs practice
toward a structurally vulnerable field.

**`Pariṣkāra` — requisite or equipment**

Food, clothing, dwelling, medicine, and other equipment of life. Greed for
such requisites is an important instance of wrong livelihood, especially for a
renunciant dependent on others, but it does not exhaust the category.

**`Mithyā-viṣaya-paribhoga` — enjoyment of an improper Condition**

The Bhāṣya's reason for including activities such as attendance at elephant
fights: they involve enjoyment of an improper `viṣaya`, here rendered
Condition. This scriptural example defeats the proposed restriction to
acquisition of requisites; it does not add a new condition to the verse's
definition of greed-born bodily or verbal action.

**`Sūtrataḥ` — according to the sūtra**

A constraint on conceptual narrowing. A plausible definition must be revised
when it fails to include cases explicitly assigned to the category in the
scriptural teaching.

## 8. Logical Determination

**Cross-classification**

Wrong livelihood cuts across the bodily/verbal division:

```text
Action A
├── expressive medium
│   ├── bodily
│   └── verbal
├── causal root
│   └── greed
└── correction profile
    └── difficult to purify
```

Thus:

```text
separate doctrinal treatment    ≠ separate expressive medium
separate practical category     ≠ separate ontological substrate
surface form of action          ≠ complete ethical determination
wrong livelihood                ≠ merely a socially disapproved job
```

**Root distinction**

```text
body/speech arising from greed
    → wrong livelihood

body/speech arising from hatred or delusion
    → wrong bodily or verbal conduct under those roots
```

The Bhāṣya's contrast concerns bodily or verbal action. It does not classify
greed merely felt without such action as wrong livelihood.

**Rejected restrictive definition**

```text
proposed:
WrongLivelihood
    ↔ greed-driven acquisition of life-requisites

scriptural counter-instance:
enjoyment of an improper Condition, such as viewing an elephant fight,
    is assigned to WrongLivelihood in the cited discourse

therefore:
greed for requisites
    ⊂ wider extension of wrong livelihood
```

**Why separate naming is rational**

```text
greed has dragging efficacy
    → Consciousness becomes difficult to guard
    → livelihood becomes difficult to purify
    → explicit classification generates vigilance
    → disciplined correction becomes possible
```

The classification is consequently teleological: its conceptual difference
is justified by the practical work it enables.

The commentary uses watching a spectacle for enjoyment to test the restriction. A
separate heading for livelihood does not add a fourth medium of action.

```nltk-sem
definition : Medium(wrong_livelihood,body) & Medium(wrong_livelihood,speech) & Root(wrong_livelihood,greed)
separation : SeparatedFor(wrong_livelihood,difficulty)
objection : Rejects(sutra,requisites_only)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Medium(wrong_livelihood,body) & Medium(wrong_livelihood,speech) & Root(wrong_livelihood,greed)) & (SeparatedFor(wrong_livelihood,difficulty)) & (Rejects(sutra,requisites_only))

# THEORY counterexample
# EXPECT counterexample T
WrongLivelihood(spectacle) & -ForRequisites(spectacle)

# THEORY requisites_required
# EXPECT requisites_required F
all x.(WrongLivelihood(x) -> ForRequisites(x))
```

```nltk-valuation
wrong_livelihood => wrong_livelihood_d
body => body_d
speech => speech_d
greed => greed_d
difficulty => difficulty_d
sutra => sutra_d
requisites_only => requisites_only_d
spectacle => spectacle_d
Medium => {(wrong_livelihood_d,body_d), (wrong_livelihood_d,speech_d)}
Root => {(wrong_livelihood_d,greed_d)}
SeparatedFor => {(wrong_livelihood_d,difficulty_d)}
Rejects => {(sutra_d,requisites_only_d)}
WrongLivelihood => {spectacle_d}
ForRequisites => {}
```

## 9. Interpretive Note

**Translation note.** The difficulty of guarding Consciousness when action
arises from greed, the pedagogical reason for separate naming, the verse about
monks dependent on others, and the scriptural counterexample are Bhāṣya
determinations. The kārikā defines wrong livelihood as greed-born bodily or
verbal action. The Bhāṣya rejects limiting it to greed for requisites: the
cited discourse also classifies viewing spectacles such as elephant fights as
wrong livelihood because of enjoyment of improper Conditions.

VAK 4.86 demonstrates that ethical meaning cannot be read directly from an
isolated bodily movement or utterance. The same expressive medium receives
different determination according to its root. The verse's definition joins
body or speech with greed. The Bhāṣya then explains why this category receives
separate attention and why greed for requisites cannot exhaust it.

The renunciant case exposes the contradiction sharply. Dependence on others
for support is not itself a fault; it is an objective condition of that form
of life. Yet precisely because bodily survival is mediated by the recognition
and generosity of others, speech and bodily presentation can become
instruments of greed. The necessary social mediation of livelihood can be
inverted into domination by the supports it was meant to mediate.

This is why “wrong livelihood” cannot be reduced to earning money through a
forbidden occupation. Such a gloss isolates a modern institutional form and
misses the Concept. The Bhāṣya's counterexample includes enjoyment beyond
acquisition of requisites. The monk's dependence on others illustrates why
this class is difficult to purify without narrowing its definition to
monastic economic conduct.

Hegelian Transcendental Philosophy reveals the force of the separate naming.
An abstract taxonomy would object that wrong livelihood adds no new action
medium. Practical Reason answers that a difference can be essential because
it expresses an inversion of mediation and demands a distinct discipline of
correction. The category is not ontologically primitive; it is practically
necessary. Its truth lies in the self-transformation it makes possible.

**Former Philosophical Translation.**
> Wrong livelihood is not recognizable from the visible shape of an act
> alone. Bodily and verbal action take this classification when they arise
> from greed. Its separate name marks no new faculty; it makes explicit
> a contradiction within ordinary self-maintenance. The activity by which the
> agent preserves life can simultaneously place that life under an appetitive
> power that is exceptionally difficult to govern.

The determination is therefore relational:

```text
body or speech
    + greed as governing root
    = wrong livelihood

difficulty of purification
    → reason for separate naming
```

In Hegelian-transcendental terms, livelihood is a necessary mediation between
the individual and its social-objective conditions. Greed converts this
mediation into a relation in which the means of sustaining the subject
dominate the subject. Separate ethical classification makes that inversion
thinkable and therefore practically corrigible.

Within the wider Karman framework, volition (*cetanā*) is distinct from the
causal root: volition enacts the practical determination, while greed
organizes this bodily or verbal action as livelihood. The two must not be
collapsed.
## 10. OWL++ Seed

```text
Class: BodilyOrVerbalAction
Class: GreedBornAction
  SubClassOf: BodilyOrVerbalAction
Class: WrongLivelihood
  SubClassOf: GreedBornAction
Class: LifeRequisite
Class: Condition
Class: ImproperConditionEnjoyment
Class: DifficultToPurifyProfile

ObjectProperty: hasExpressiveMedium
  Domain: Action
  Range: Body or Speech

ObjectProperty: arisesFromRoot
  Domain: Action
  Range: Greed or Hatred or Delusion

ObjectProperty: seeksOrUses
  Domain: Action
  Range: LifeRequisite or Condition

ObjectProperty: hasCorrectionProfile
  Domain: PracticalClassification
  Range: CorrectionProfile

Rule: WrongLivelihoodClassification
  if x instanceOf BodilyOrVerbalAction
     and x arisesFromRoot Greed
  then x instanceOf WrongLivelihood

Rule: SeparateTreatment
  if x instanceOf WrongLivelihood
  then x hasCorrectionProfile DifficultToPurifyProfile
       and x receivesSeparatePedagogicalTreatment true
       and x introducesNewExpressiveMedium false

Rule: RequisiteGreedIsNonExhaustive
  if x instanceOf BodilyOrVerbalAction
     and x arisesFromRoot Greed
     and x seeksOrUses some LifeRequisite
  then x instanceOf WrongLivelihood

Constraint: WrongLivelihood is not EquivalentClass RequisiteGreedAction

Rule: ImproperEnjoymentExtension
  if x instanceOf BodilyOrVerbalAction
     and x arisesFromRoot Greed
     and x instanceOf ImproperConditionEnjoyment
  then x instanceOf WrongLivelihood

Constraint: SurfaceFormDoesNotExhaustEthicalClassification
Constraint: SeparateTreatmentDoesNotEntailSeparateSubstrate
Constraint: WrongLivelihoodIsNotRestrictedToOccupation
```
