# VAK_4.85 — The Three Results of a Course of Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वेऽधिपतिनिष्यन्दविपाकफलदा मताः ।
दुःखनान्मारणादोजोनाशनात्त्रिविधं फलम् ॥ ४.८५ ॥
```

## 2. Sanskrit (IAST)

```iast
sarve 'dhipati-niṣyanda-vipāka-phaladā matāḥ /
duḥkhanān māraṇād ojo-nāśanāt trividhaṃ phalam // 4.85 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarve` | nominative masculine plural | all the wholesome and unwholesome Courses of Action |
| `adhipati-phala` | determinative compound | dominant result; conditioning of the broader field |
| `niṣyanda-phala` | determinative compound | corresponding result |
| `vipāka-phala` | determinative compound | maturation result |
| `-dāḥ` | nominative masculine plural from `-da` | giving, productive of |
| `matāḥ` | nominative masculine plural past passive participle of √`man` | held, recognized, understood |
| `duḥkhanāt` | ablative singular action noun | from causing suffering |
| `māraṇāt` | ablative singular action noun | from killing or causing death |
| `ojas-nāśanāt` | ablative singular compound | from destroying vitality |
| `trividham` | nominative/accusative neuter singular, predicative here | threefold |
| `phalam` | nominative/accusative neuter singular, subject here | result |

**Sandhi in the second pāda**

The transmitted forms are resolved as:

```text
duḥkhanāt + māraṇāt
    → duḥkhanān māraṇāt

māraṇāt + ojas-nāśanāt
    → māraṇād ojo-nāśanāt
```

The apparently anomalous `duḥkhanān` is therefore not treated as a separate
lexeme. The Bhāṣya confirms three coordinated causal ablatives and assigns one
to each result.

**Scope of “all”**

The Bhāṣya expands the understood subject:

```text
ten unwholesome Courses of Action
and
ten wholesome Courses of Action
```

The second half uses killing as the explanatory model; the same differentiated
result-structure is then extended to the other Courses of Action.

```text
# tokens: sarve adhipati-niṣyanda-vipāka-phaladāḥ matāḥ duḥkhanāt māraṇāt ojas-nāśanāt trividham phalam
```

## 4. Grammar

**General predication**

```text
sarve [karmapathāḥ]
    adhipati-phala-dāḥ
    niṣyanda-phala-dāḥ
    vipāka-phala-dāḥ
    matāḥ
```

> All Courses of Action are held to give dominant, corresponding, and
> maturation results.

The long compound coordinates three result types governed by `-dāḥ`. It does not name one
undifferentiated composite fruit. `Matāḥ` marks the received doctrinal
determination.

**Three causal ablatives**

```text
duḥkhanāt
māraṇāt
ojas-nāśanāt
    trividhaṃ phalam [bhavati]
```

> From causing suffering, killing, and destroying vitality, the result
> is threefold.

The Bhāṣya fixes the one-to-one construal:

```text
causing suffering       → maturation result
killing                 → corresponding result
destroying vitality     → dominant result
```

This mapping is commentary-dependent. The kārikā gives the coordinated
grounds; the Bhāṣya identifies their exact result-relations through the
example of killing.

The first compound names the three relations. The three ablatives then explain
them through killing. The commentary pairs the first cause with the last result
and the last cause with the first.

```nltk-fcfg
% start S
# tokens: sarve adhipati-niṣyanda-vipāka-phaladāḥ matāḥ duḥkhanāt māraṇāt ojas-nāśanāt trividham phalam
S[SEM=<(?results & ?reasons)>] -> RESULTS[SEM=?results] REASONS[SEM=?reasons]
RESULTS[SEM=<(Gives(?courses,?dominant) & Gives(?courses,?corresponding) & Gives(?courses,?maturation))>] -> ALL[CASE=nom, NUM=pl, SEM=?courses] FRUITS[CASE=nom, NUM=pl, SEM=?dominant, SECOND=?corresponding, THIRD=?maturation] HELD[CASE=nom, NUM=pl]
ALL[CASE=nom, NUM=pl, SEM=<courses>] -> 'sarve'
FRUITS[CASE=nom, NUM=pl, SEM=<dominant>, SECOND=<corresponding>, THIRD=<maturation>] -> 'adhipati-niṣyanda-vipāka-phaladāḥ'
HELD[CASE=nom, NUM=pl] -> 'matāḥ'
REASONS[SEM=<(Count(?fruit,?three) & Ground(maturation,?causing_pain) & Ground(corresponding,?killing) & Ground(dominant,?loss_of_vitality))>] -> SUFFERING[CASE=abl, NUM=sg, SEM=?causing_pain] DEATH[CASE=abl, NUM=sg, SEM=?killing] LOSS[CASE=abl, NUM=sg, SEM=?loss_of_vitality] COUNT[CASE=nom, NUM=sg, SEM=?three] RESULT[CASE=nom, NUM=sg, SEM=?fruit]
SUFFERING[CASE=abl, NUM=sg, SEM=<causing_pain>] -> 'duḥkhanāt'
DEATH[CASE=abl, NUM=sg, SEM=<killing>] -> 'māraṇāt'
LOSS[CASE=abl, NUM=sg, SEM=<loss_of_vitality>] -> 'ojas-nāśanāt'
COUNT[CASE=nom, NUM=sg, SEM=<three>] -> 'trividham'
RESULT[CASE=nom, NUM=sg, SEM=<fruit>] -> 'phalam'
```

```nltk-dep
'matāḥ' -> 'sarve' | 'adhipati-niṣyanda-vipāka-phaladāḥ' | 'trividham'
'trividham' -> 'duḥkhanāt' | 'māraṇāt' | 'ojas-nāśanāt' | 'phalam'
```

## 5. Translation

### Literal Translation
> All Courses of Action are held to give dominant, corresponding, and
> maturation results. From causing suffering, killing, and destroying
> vitality, the result is threefold.

### Bhāṣya-informed study translation

> All wholesome and unwholesome Courses of Action are held to give dominant,
> corresponding, and maturation results. The result is threefold: from causing
> suffering, from killing, and from destroying vitality.

## 6. Philosophical Translation

> All Courses of Action are held to give dominant, corresponding, and maturation results. From causing suffering, killing, and destroying vitality, the result is threefold.

## 7. Technical Vocabulary

**`Vipāka-phala` — maturation result**

Result at the level of a future mode of existence. For unwholesome Courses of
Action that have been practiced, cultivated, and made abundant, the Bhāṣya gives
rebirth in hell as the maturation result. For wholesome Courses of Action it
gives the
contrary direction, exemplified by divine rebirth after cultivated abstention
from killing.

**`Niṣyanda-phala` — corresponding result**

A later determination specially corresponding to the qualitative form of the
Course of Action: killing with the agent's later shortness of life,
taking what is not given with loss
of possessions, divisive speech with broken friendships, and so forth. The
correspondence denotes qualitative similarity, not numerical transmission of
an entity.

**`Sādṛśya-viśeṣa` — special relation of similarity**

The Bhāṣya's reason for calling the later determination a `niṣyanda-phala`.
This distinctive correspondence differentiates the result conceptually even
though it does not constitute an entirely separate causal universe beyond the
broader classes of maturation and dominant result.

**`Adhipati-phala` — dominant result**

The conditioning of the external or shared field. Repeated Courses of Action deform or
sustain the efficacy of surroundings: vitality, terrain, seasons, fruits,
medicinal supports, and other conditions of embodied life. `Adhipati` here
names governing causal efficacy, not a sovereign entity standing behind the
field.

**`Āsevita`, `bhāvita`, `bahulīkṛta` — practiced, cultivated, made abundant**

The Bhāṣya stresses repetition and stabilization. Strong fruition is not
explained by an isolated physical occurrence alone but by a karmic
determination repeatedly made effective in a continuum.

**`Antarāya-hetu` — ground of obstruction**

The decisive clarification concerning short life. Killing does not directly
produce the very wholesome lifespan later lived by a human. It operates as an
obstruction-ground relative to that lifespan, limiting a result that has its
own productive karmic grounds.

**`Duḥkhana` — causing suffering**

In the killing analysis, injury to sentient experience corresponds to the
agent's later suffering through maturation.

**`Māraṇa` — causing death**

Interruption of another's life corresponds to the agent's later shortness of
life. The correspondence is causally mediated and not numerical identity.

**`Ojas-nāśana` — destruction of vitality**

The deed's impairment of operative vitality corresponds to diminished
vitality in the environmental field and its supports.

**Wholesome reversal**

The Bhāṣya directs that the wholesome results be understood by reversal of
the unwholesome pattern. Abstention from killing, for example, leads toward a
favorable maturation, long life, and strengthened supporting conditions.
Reversal is systematic determination, not the arbitrary attachment of an
opposite reward.

## 8. Logical Determination

**Three registers of efficacy**

| Result | Primary register | Killing example | Logical relation |
|---|---|---|---|
| `vipāka-phala` | mode of existence | suffering in hell | maturation of the agent |
| `niṣyanda-phala` | corresponding later life | short life | special causal correspondence |
| `adhipati-phala` | broader objective field | supports with little vitality | dominant conditioning |

The three are not merely consecutive times. They discriminate what the same
completed determination does in different relations.

**The full unwholesome correspondence supplied by the Bhāṣya**

| Course of Action | Corresponding result | Dominant field-result |
|---|---|---|
| killing | being short-lived | external things have little vitality |
| taking what is not given | loss of possessions | destructive environmental disturbances |
| sexual misconduct | unsatisfactory partner relations | polluted or dusty surroundings |
| false speech | frequent false accusation | foul-smelling conditions |
| divisive speech | broken friendships | uneven and broken terrain |
| harsh speech | disagreeable sounds | barren and hostile ground |
| disordered speech | words without authority | irregular seasons |
| covetousness | intense greed | dried-up fruits |
| ill will | intense hatred | bitter fruits |
| false view | intense delusion | meager or fruitless yields |

These correspondences express the deed's qualitative form across subjective,
relational, and environmental registers. The historically described field is
retained as the Bhāṣya's causal exposition rather than reduced to modern
physical causation.

**Obstruction is not sole production**

```text
karma producing a human lifespan
    → productive ground of that lifespan

past killing
    → obstruction-ground relative to that lifespan
    → shortness of the lifespan
```

Therefore:

```text
causal contribution             ≠ sole productive ground
corresponding result             ≠ numerically identical prior result
qualitative similarity           ≠ unmediated repetition
one deed                         ≠ one undifferentiated consequence
```

**Internal rationale of threefold result**

```text
killing
├── negates sentient well-being
│   └── vipāka: suffering of the agent
├── negates the victim's life
│   └── niṣyanda: obstruction and short life
└── negates operative vitality
    └── adhipati: weakened vitality of the field
```

The deed is universal in consequence because its determinate negativity is
not confined to the victim at the instant of action. The same form returns
through the agent, its subsequent relations, and its world.

Follow the examples from the action to the result. Short life is singled out for
its resemblance. The potency of medicines concerns the surrounding world.

```nltk-sem
results : Gives(courses,dominant) & Gives(courses,corresponding) & Gives(courses,maturation)
reasons : Count(fruit,three) & Ground(maturation,causing_pain) & Ground(corresponding,killing) & Ground(dominant,loss_of_vitality)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Gives(courses,dominant) & Gives(courses,corresponding) & Gives(courses,maturation)) & (Count(fruit,three) & Ground(maturation,causing_pain) & Ground(corresponding,killing) & Ground(dominant,loss_of_vitality))

# THEORY vitality
# EXPECT vitality T
exists x.(Ground(x,loss_of_vitality) & Example(x,weak_medicines))

# THEORY pair_by_position
# EXPECT pair_by_position F
Ground(dominant,causing_pain) & Ground(maturation,loss_of_vitality)
```

```nltk-valuation
courses => courses_d
dominant => dominant_d
corresponding => corresponding_d
maturation => maturation_d
fruit => fruit_d
three => three_d
causing_pain => causing_pain_d
killing => killing_d
loss_of_vitality => loss_of_vitality_d
hell_suffering => hell_suffering_d
short_life => short_life_d
weak_medicines => weak_medicines_d
Gives => {(courses_d,dominant_d), (courses_d,corresponding_d), (courses_d,maturation_d)}
Count => {(fruit_d,three_d)}
Ground => {(maturation_d,causing_pain_d), (corresponding_d,killing_d), (dominant_d,loss_of_vitality_d)}
Example => {(maturation_d,hell_suffering_d), (corresponding_d,short_life_d), (dominant_d,weak_medicines_d)}
```

## 9. Interpretive Note

**Translation note.** The rebirth, human, environmental, obstruction-ground, and wholesome-reversal
details belong to the Bhāṣya's explanation. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: All Courses of Action are held to give dominant, corresponding, and maturation results. From causing suffering, killing, and destroying vitality, the result is threefold. The Bhāṣya specifies that this includes all ten unwholesome and ten wholesome Courses of Action. It demonstrates the three relations through killing: causing suffering corresponds to maturation in hell, killing to a later short life, and destroying vitality to weakened external conditions. It extends the same threefold structure to the other Courses of Action and says wholesome results follow by reversal. The short-life case is not simple production: killing is analyzed as an obstruction-ground relative to human lifespan.

VAK 4.85 gives a rational articulation of karmic consequence rather than a
catalogue of supernatural rewards and punishments. The Bhāṣya asks what aspect
of the deed is actualized in each result. Causing suffering, ending life, and
destroying vitality are distinguishable determinations within killing; each
establishes a correspondingly distinct causal relation. Karma is intelligible
because the result preserves the deed's form through transformation, not
because an invisible object travels unchanged across time.

The objection concerning short human life is philosophically decisive. Human
life is itself a wholesome result, so killing cannot simply be declared
the producer of that very life. Vasubandhu instead determines killing as an
`antarāya-hetu`: it obstructs and qualifies a life produced through other
grounds. This is a sophisticated account of conditioned causality in which
several determinations cooperate without being collapsed into one total
cause.

Hegelian Transcendental Philosophy makes the architecture explicit. In action,
subjective purpose passes into objectivity; once objectified, the deed acquires
relations and consequences that exceed the agent's private intention. Yet
those consequences are not alien accidents. They are the truth of what the
action was. `Vipāka` shows the deed forming the actuality of the agent;
`niṣyanda` shows its determinate form returning within later life; `adhipati`
shows it constituting the objective field of agency.

This gives the Karma chapter its systematic station. Loka is not a finished
world merely encountered by subjects. Through Karma, practical activity
continually produces both the character of the world and the conditions under
which subjects reappear within it. Objective Logic therefore reaches its
completion when objectivity reveals itself as the result of action and returns
as the presupposition of the acting subject. Anuśaya can then begin from that
result as inwardly sedimented conditioning.

**Former Philosophical Translation.**
> A deed does not vanish into the past when its visible performance ends. Its
> determination becomes objective in several irreducible relations: it forms
> the agent's future actuality, returns as a corresponding determination of
> the agent's life, and conditions the world in which agency must operate. The
> consequence is neither a detached reward nor the mechanical persistence of
> an identical thing. It is the differentiated actuality of the deed itself,
> propagated according to the aspect of life that the deed negated or
> sustained.

The Hegelian-transcendental comprehension of the passage is:

```text
subjective purpose enacted
    → objective deed
    → differentiated consequence
        ├── actuality of the agent
        ├── corresponding determination of its life
        └── constitution of its objective field
    → objectivity returns into the constitution of subjectivity
```

Karma therefore completes neither as a vanished event nor as a ledger entry.
It completes as a world-producing and agent-producing determination. This is
why the Karma chapter can conclude Objective Logic and prepare the transition
to Anuśaya: what action has produced objectively will appear next as the
conditioned interior organization of the agent.
## 10. OWL++ Seed

```text
Class: CourseOfAction
Class: WholesomeCourseOfAction
  SubClassOf: CourseOfAction
Class: UnwholesomeCourseOfAction
  SubClassOf: CourseOfAction

Class: KarmicResult
Class: MaturationResult
  SubClassOf: KarmicResult
Class: CorrespondingResult
  SubClassOf: KarmicResult
Class: DominantResult
  SubClassOf: KarmicResult

Class: AgentModeOfExistence
Class: LaterLifeDetermination
Class: ConditionedField
Class: ObstructionGround
Class: SpecialSimilarityRelation

ObjectProperty: givesResult
  Domain: CourseOfAction
  Range: KarmicResult

ObjectProperty: maturesAs
  Domain: CourseOfAction
  Range: AgentModeOfExistence

ObjectProperty: correspondsAs
  Domain: CourseOfAction
  Range: LaterLifeDetermination

ObjectProperty: conditionsFieldAs
  Domain: CourseOfAction
  Range: ConditionedField

ObjectProperty: obstructs
  Domain: ObstructionGround
  Range: KarmicallyProducedResult

ObjectProperty: relatedBySpecialSimilarity
  Domain: CorrespondingResult
  Range: CourseOfAction

Rule: ThreefoldResult
  if x instanceOf CourseOfAction
  then x givesResult some MaturationResult
       and x givesResult some CorrespondingResult
       and x givesResult some DominantResult

Rule: KillingResultRationale
  if x instanceOf Killing
  then causingSuffering(x) grounds MaturationResult
       and causingDeath(x) grounds CorrespondingResult
       and destroyingVitality(x) grounds DominantResult

Rule: KillingAsObstruction
  if x instanceOf PastKilling
     and y instanceOf LaterHumanLifespan
  then x functionsAs ObstructionGround
       and x obstructs y
       and not solelyProduces(x, y)

Rule: WholesomeReversal
  if x instanceOf WholesomeCourseOfAction
     and x isContraryOf y
     and y instanceOf UnwholesomeCourseOfAction
  then resultsOf(x) areSystematicReversalOf resultsOf(y)

Constraint: CorrespondenceDoesNotEntailNumericalIdentity
Constraint: CausalContributionDoesNotEntailSoleProduction
Constraint: OneCourseOfActionHasDifferentiatedResultRelations
```
