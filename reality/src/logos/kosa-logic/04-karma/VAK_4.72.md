# VAK_4.72 — Continuity and Collective Agency

## 1. Sanskrit (Devanāgarī)

```sanskrit
समं प्राक् च मृतस्यास्ति न मौलोऽन्याश्रयोदयात् ।
सेनादिष्वेककार्यत्वात् सर्वे कर्तृवदन्विताः ॥ ४.७२ ॥
```

## 2. Sanskrit (IAST)

```iast
samaṃ prāk ca mṛtasyāsti na maulo 'nyāśrayodayāt /
senādiṣvekakāryatvāt sarve kartṛvadanvitāḥ // 4.72 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `samam` | accusative singular used adverbially | simultaneously; at the same time |
| `prāk` | indeclinable | beforehand; earlier |
| `mṛtasya` | genitive masculine singular past participle of `√mṛ` | for one who has died |
| `asti na` | third-person singular plus negation | there is not |
| `maulaḥ` | nominative masculine singular | the principal karmic course |
| `anya-āśraya-udayāt` | ablative compound | because another Basis arises |
| `senā-ādiṣu` | locative masculine plural compound | in armies and similar collectives |
| `eka-kāryatvāt` | ablative abstract compound | because of having one common undertaking |
| `sarve` | nominative masculine plural | all participants |
| `kartṛ-vat` | comparative suffix `-vat` | like the immediate doer |
| `anvitāḥ` | nominative masculine plural past participle | connected with; karmically implicated |

**The two attribution problems**

```text
one lethal project across a transition of Basis
    diachronic attribution

one lethal project distributed across many participants
    collective attribution
```

The first half contracts attribution across time; the second extends it across
participants united in one undertaking.

```text
# tokens: samam prāk ca mṛtasya asti na maulaḥ anya-āśraya-udayāt senā-ādiṣu eka-kāryatvāt sarve kartṛ-vat anvitāḥ
```

## 4. Grammar

**Death before or simultaneously with the victim**

```text
samam [mṛtasya]
prāk ca mṛtasya
    asti na maulaḥ
```

> For one who has died simultaneously or beforehand, there is no principal
> karmic course.

The Bhāṣya controls the placement of the negation: `asti na maulaḥ` must be
read “there is no principal course,” not “the principal course exists.” The
comparison is with the victim's death: the instigator dies at the same time as
the victim or before the victim.

**Reason from a change of Basis**

```text
anya-āśraya-udayāt
    [maulaḥ na asti]
```

> There is no principal course because another Basis arises.

The ablative gives the reason. The Basis that undertook preparation has
ceased; a later Basis was not the preparatory instigator.

**Collective implication**

```text
senā-ādiṣu
    eka-kāryatvāt
    sarve
    kartṛ-vat anvitāḥ [bhavanti]
```

> In armies and similar collectives, because there is one common undertaking,
> all are connected with the act like the immediate doer.

The locative establishes the collective case; the ablative states the ground
of shared attribution.

*Samam* and *prāk* qualify the instigator’s death. The first ablative explains a
break in the Basis. The second explains a shared undertaking. Limit *sarve* to
participants in that undertaking.

```nltk-fcfg
% start S
# tokens: samam prāk ca mṛtasya asti na maulaḥ anya-āśraya-udayāt senā-ādiṣu eka-kāryatvāt sarve kartṛ-vat anvitāḥ
S[SEM=<(?timing & ?sharing)>] -> TIMING[SEM=?timing] SHARING[SEM=?sharing]
TIMING[SEM=<(-Principal(?instigator,?together) & -Principal(?instigator,?earlier) & Ground(exclusion,?new_basis))>] -> SAME[FORM=adverb, SEM=?together] BEFORE[FORM=adverb, SEM=?earlier] AND[FORM=particle] DECEASED[CASE=gen, NUM=sg, SEM=?instigator] IS[FORM=finite] NEG[FORM=particle] PRINCIPAL[CASE=nom, NUM=sg] CAUSE[CASE=abl, NUM=sg, SEM=?new_basis]
SAME[FORM=adverb, SEM=<together>] -> 'samam'
BEFORE[FORM=adverb, SEM=<earlier>] -> 'prāk'
AND[FORM=particle] -> 'ca'
DECEASED[CASE=gen, NUM=sg, SEM=<instigator>] -> 'mṛtasya'
IS[FORM=finite] -> 'asti'
NEG[FORM=particle] -> 'na'
PRINCIPAL[CASE=nom, NUM=sg] -> 'maulaḥ'
CAUSE[CASE=abl, NUM=sg, SEM=<new_basis>] -> 'anya-āśraya-udayāt'
SHARING[SEM=<(Ground(?army,?shared_work) & Like(participants,?doer))>] -> SETTING[CASE=loc, NUM=pl, SEM=?army] REASON[CASE=abl, NUM=sg, SEM=?shared_work] ALL[CASE=nom, NUM=pl] COMPARISON[FORM=adverb, SEM=?doer] CONNECTED[CASE=nom, NUM=pl]
SETTING[CASE=loc, NUM=pl, SEM=<army>] -> 'senā-ādiṣu'
REASON[CASE=abl, NUM=sg, SEM=<shared_work>] -> 'eka-kāryatvāt'
ALL[CASE=nom, NUM=pl] -> 'sarve'
COMPARISON[FORM=adverb, SEM=<doer>] -> 'kartṛ-vat'
CONNECTED[CASE=nom, NUM=pl] -> 'anvitāḥ'
```

```nltk-dep
'asti' -> 'samam' | 'prāk' | 'ca' | 'mṛtasya' | 'na' | 'maulaḥ' | 'anya-āśraya-udayāt' | 'anvitāḥ'
'anvitāḥ' -> 'senā-ādiṣu' | 'eka-kāryatvāt' | 'sarve' | 'kartṛ-vat'
```

## 5. Translation

### Literal Translation
> For one who has died simultaneously or beforehand, there is no principal
> course, because another Basis arises. In armies and similar collectives,
> because there is one common undertaking, all are connected like the doer.

### Bhāṣya-informed study translation

> For one who dies simultaneously with the victim or beforehand, there is no
> principal course, because another Basis arises. In an army and similar
> undertakings, all are connected with the course like the doer because they
> participate in one common operation.

## 6. Philosophical Translation

> For one who has died simultaneously or beforehand, there is no principal course, because another Basis arises. In armies and similar collectives, because there is one common undertaking, all are connected like the doer.

## 7. Technical Vocabulary

**`Maula karmapatha` — principal karmic course**

The completed course distinguished from preparation and aftermath. For
killing, the Bhāṣya locates principal completion at the victim's death, not at
the prior intention, command, assault, or other causal preparation.

**`Āśraya` — Basis**

The psycho-physical Basis through which the karmic process is undertaken and
borne. It should not be reduced to a permanent agent or merely to the physical
body. This is the bearer of the action, distinct from 4.71's `adhiṣṭhāna`,
the objective basis on which a course operates.

**`Anyāśraya` — another Basis**

The Basis arising after the former Basis has ceased. The Bhāṣya describes
it as belonging to another `nikāyasabhāga`; it is not the Basis that carried
out the preparation.

**`Nikāyasabhāga` — class-membership**

The class-continuity belonging to a particular form of rebirth. Its mention
marks the difference between the Basis that initiated the lethal project
and the later Basis arising after death.

**`Ekakāryatva` — unity of undertaking**

Having one common practical operation. `Kārya` here should not be flattened
into a merely external result: the participants jointly set out for the
purpose of killing.

**`Kartṛ` — doer**

The person who immediately performs the lethal action. VAK 4.72 denies that
immediate physical performance exhausts the field of responsible agency.

**`Prayoktṛ` — instigator**

One who sets the action in motion or causes it to be undertaken. In the
collective case, the Bhāṣya says the participants are effectively mutual
instigators.

**`Samanvāgata` / `anvita` — connected with**

Karmically possessing or being connected with the determination. It states
who bears the principal course without requiring that each person execute the
same bodily movement.

## 8. Logical Determination

**Completion condition for killing**

```text
intention / arrangement / assault
    = preparation

victim remains alive
    = no principal killing-course yet

victim dies
    = defining completion-event
```

The result-event is necessary, but it does not alone settle attribution.

**Diachronic restriction**

```text
Basis A
    undertakes preparation
        ↓
Basis A ceases before or with victim's death
        ↓
Basis B arises
        ↓
Basis B did not undertake the preparation
        ↓
principal killing-course is not transferred to Basis B
```

Thus:

```text
continuation of causal result
    ≠
continuation of the bearer of principal completion
```

The Bhāṣya explicitly allows the result to be fulfilled even though the former
instigator is not touched by the completed fault of killing.

**Synchronic extension**

```text
many participants
    + shared intention toward killing
    + one common undertaking
    + one immediate executor
        ↓
all connected like the executor
```

The collective is not posited as a separate super-agent. Attribution is
distributed through reciprocal practical instigation.

**The coercion qualification**

The Bhāṣya says that someone forcibly taken along is ordinarily connected with
the undertaking. It recognizes an exception for one who goes with the firm
resolution not to kill a living being even to save their own life. This is a
commentarial determination of practical non-participation, not wording in the
Kārikā.

```text
physical presence under force
    does not by itself prove practical refusal

settled refusal of the killing-project
    breaks unity with that undertaking
```

The Bhāṣya treats participants as mutual instigators. Compare the person taken
along by force who maintains a settled refusal to kill even at the cost of life.
Mere presence cannot decide the case.

```nltk-sem
timing : -Principal(instigator,together) & -Principal(instigator,earlier) & Ground(exclusion,new_basis)
sharing : Ground(army,shared_work) & Like(participants,doer)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-Principal(instigator,together) & -Principal(instigator,earlier) & Ground(exclusion,new_basis)) & (Ground(army,shared_work) & Like(participants,doer))

# THEORY common_work
# EXPECT common_work T
all x.(Participates(x) -> Connected(x))

# THEORY presence_alone
# EXPECT presence_alone F
all x.(Present(x) -> Connected(x))

# THEORY settled_refusal
# EXPECT settled_refusal T
Present(refuser) & Refuses(refuser) & -Connected(refuser)
```

```nltk-valuation
doer => doer_d
completion => completion_d
exclusion => exclusion_d
new_basis => new_basis_d
army => army_d
shared_work => shared_work_d
participants => participants_d
partner => partner_d
refuser => refuser_d
instigator => instigator_d
together => together_d
earlier => earlier_d
Principal => {(doer_d,completion_d)}
Ground => {(exclusion_d,new_basis_d), (army_d,shared_work_d)}
Like => {(participants_d,doer_d)}
Present => {doer_d, partner_d, refuser_d}
Participates => {doer_d, partner_d}
Connected => {doer_d, partner_d}
Refuses => {refuser_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains that the later Basis did not undertake the preparation,
so the completed course is not transferred to it. By contrast, participants
in a common killing-project are connected with the course like its immediate
performer because they function as mutual instigators.

The arranged-killing scenario, the reasoning about the later Basis, the collective
examples, and mutual-instigation analysis are supplied by the Bhāṣya.

**Agency is not identical with physical execution**

The verse refuses a “whose hand did it?” reduction. In a shared operation,
planning, authorization, coordination, and mutual instigation can unite many
participants with the completed course even when one supplies the fatal
movement.

**Causation and attribution remain distinct**

The death of the initiating Basis does not erase the causal efficacy of the
arrangement: the victim may still die. Yet the principal course does not
simply migrate along the causal chain into a new Basis. The system therefore
records both:

```text
what caused the result
who bears the completed karmapatha
```

These questions intersect without being identical.

**Two forms of practical unity**

```text
unity through time
    depends upon continuity of the relevant Basis through completion

unity across persons
    depends upon participation in one common undertaking
```

This yields distributed responsibility without introducing a permanent agent
or substantial collective self.

This is the Organon contact. The temporal rule, Basis analysis, army and
related examples, mutual instigation, and stringent refusal exception belong
to the Bhāṣya; the formulation in terms of two forms of Practical Unity is the
project synthesis.

**Former Philosophical Translation.**
> Causal efficacy by itself does not determine who bears the principal karmic
> completion. Across time, attribution is restricted when the Basis that
> initiated the project has ceased before the defining result occurs. Across
> persons, attribution is extended when multiple participants constitute one
> common undertaking. Practical unity is therefore neither permanent
> substance nor isolated bodily execution: it is the determinate relation of
> a bearer or participants to the process that reaches completion.

The verse coordinates two apparently opposed results:

```text
change of Basis
    can break attribution

unity of undertaking
    can extend attribution
```

## 10. OWL++ Seed

```text
Class: KarmicProcess
Class: PreparatoryPhase
Class: PrincipalKillingCourse
Class: CompletionEvent
Class: PsychoPhysicalBasis
Class: LaterBasis
Class: CollectiveUndertaking
Class: ImmediateDoer
Class: CollectiveParticipant
Class: Instigator
Class: SettledRefusal

ObjectProperty: undertakesPreparationThrough
ObjectProperty: hasCompletionEvent
ObjectProperty: arisesAfter
ObjectProperty: bearsPrincipalCourse
ObjectProperty: participatesIn
ObjectProperty: sharesUndertakingWith
ObjectProperty: mutuallyInstigates
ObjectProperty: refusesParticipationIn

Rule: KillingCompletesAtVictimDeath
    PrincipalKillingCourse(?c)
    -> hasCompletionEvent(?c, DeathOfVictim)

Rule: BasisTransitionBlocksTransfer
    undertakesPreparationThrough(?p, ?basisA)
    and CeasesBeforeOrWithCompletion(?basisA, ?p)
    and LaterBasis(?basisB)
    and arisesAfter(?basisB, ?basisA)
    -> not bearsPrincipalCourse(?basisB, ?p)

Rule: CommonUndertakingDistributesAttribution
    CollectiveParticipant(?x)
    and participatesIn(?x, ?operation)
    and CollectiveUndertaking(?operation)
    and OneKillingProject(?operation)
    -> bearsPrincipalCourse(?x, PrincipalKillingCourse)

Rule: SettledRefusalBreaksPracticalUnity
    SettledRefusal(?r)
    and refusesParticipationIn(?x, ?operation)
    -> not participatesIn(?x, ?operation)

Constraint: CausalEfficacyAndPrincipalAttributionRemainDistinct
    causing a completion-event
    does not by itself determine
    the bearer of its principal karmic course

Constraint: ImmediateExecutionDoesNotExhaustAgency
    ImmediateDoer
    is not the only possible bearer
    of a collectively undertaken principal course
```
