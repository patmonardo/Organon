# VAK_4.73 — Killing and Appropriation

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्राणातिपातः संचिन्त्य परस्याभ्रान्तिमारणम् ।
अदत्तादानमन्यस्वस्वीकृया बलचौर्यतः ॥ ४.७३ ॥
```

## 2. Sanskrit (IAST)

```iast
prāṇātipātaḥ saṃcintya parasyābhrāntimāraṇam /
adattādānamanyasvasvīkriyā balacauryataḥ // 4.73 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `prāṇa-atipātaḥ` | nominative masculine singular compound | destruction of life; killing-course |
| `saṃcintya` | absolutive of `sam-√cint` | having deliberately considered; intentionally |
| `parasya` | genitive singular | of another |
| `a-bhrānti-māraṇam` | nominative neuter singular compound | non-mistaken killing |
| `adatta-ādānam` | nominative neuter singular compound | taking what has not been given |
| `anya-sva` | compound member | another's possession |
| `svīkriyā` | nominative feminine singular | making one's own; appropriation |
| `bala-cauryataḥ` | ablatival compound | by force or stealth |

**Two bodily courses**

The verse begins the formal definition (`lakṣaṇa`) of the ten karmapathas with
the first two bodily courses:

```text
prāṇātipāta
    destruction of life

adattādāna
    taking what is not given
```

**`Abhrānti` carries forward**

The Bhāṣya explicitly states that the non-mistake condition also governs the
definition of taking what is not given. The compact verse voices it in the
first half; the commentary extends its syntactic force into the second.

```text
# tokens: prāṇa-atipātaḥ saṃcintya parasya a-bhrānti-māraṇam adatta-ādānam anya-sva-svīkriyā bala-cauryataḥ
```

## 4. Grammar

**Definition of destruction of life**

```text
parasya
    saṃcintya
    abhrānti-māraṇam
        prāṇa-atipātaḥ [bhavati]
```

> Destruction of life is the deliberate, non-mistaken killing of another.

`Saṃcintya` makes prior intentional determination constitutive. `Abhrānti`
requires continuity between the being lethally intended and the being
actually killed.

**Definition of taking what is not given**

```text
anya-svasya
    [abhrānti]
    bala-cauryataḥ
    svīkriyā
        adatta-ādānam [bhavati]
```

> Taking what is not given is the non-mistaken appropriation of another's
> possession by force or stealth.

`Bala-cauryataḥ` gives alternative modes of taking. `Svīkriyā`, rather than
mere movement of an item, supplies the defining act of making another's
possession one's own.

The absolutive supplies deliberation. The genitive identifies another being.
Carry the absence of error from killing into taking by sharing the same
`RECOGNITION` feature. In the first case the intended being matters. In the
second it is the intended possession.

```nltk-fcfg
% start S
# tokens: prāṇa-atipātaḥ saṃcintya parasya a-bhrānti-māraṇam adatta-ādānam anya-sva-svīkriyā bala-cauryataḥ
S[SEM=<(?killing & ?taking)>] -> KILLING[SEM=?killing, RECOGNITION=?condition] TAKING[SEM=?taking, RECOGNITION=?condition]
KILLING[SEM=<(Requires(?killing,?intention) & Requires(?killing,?another) & Requires(?killing,?unmistaken))>, RECOGNITION=?unmistaken] -> COURSE[CASE=nom, NUM=sg, SEM=?killing] DELIBERATE[FORM=absolutive, SEM=?intention] OTHER[CASE=gen, NUM=sg, SEM=?another] DEATH[CASE=nom, NUM=sg, SEM=?unmistaken]
COURSE[CASE=nom, NUM=sg, SEM=<killing>] -> 'prāṇa-atipātaḥ'
DELIBERATE[FORM=absolutive, SEM=<intention>] -> 'saṃcintya'
OTHER[CASE=gen, NUM=sg, SEM=<another>] -> 'parasya'
DEATH[CASE=nom, NUM=sg, SEM=<unmistaken>] -> 'a-bhrānti-māraṇam'
TAKING[SEM=<(Appropriates(?theft,?another_property) & Means(?theft,?force) & Means(?theft,?stealth) & Requires(?theft,?unmistaken))>, RECOGNITION=?unmistaken] -> THEFT[CASE=nom, NUM=sg, SEM=?theft] APPROPRIATION[CASE=nom, NUM=sg, SEM=?another_property] MEANS[FORM=adverb, SEM=?force, SECOND=?stealth]
THEFT[CASE=nom, NUM=sg, SEM=<theft>] -> 'adatta-ādānam'
APPROPRIATION[CASE=nom, NUM=sg, SEM=<another_property>] -> 'anya-sva-svīkriyā'
MEANS[FORM=adverb, SEM=<force>, SECOND=<stealth>] -> 'bala-cauryataḥ'
```

```nltk-dep
'a-bhrānti-māraṇam' -> 'prāṇa-atipātaḥ' | 'saṃcintya' | 'parasya' | 'anya-sva-svīkriyā'
'anya-sva-svīkriyā' -> 'adatta-ādānam' | 'bala-cauryataḥ'
```

## 5. Translation

### Literal Translation
> Destruction of life is the deliberate, non-mistaken killing of another.
> Taking what is not given is the non-mistaken appropriation of another's
> possession by force or stealth.

### Bhāṣya-informed study translation

> Killing is the deliberate, non-mistaken killing of another. Taking what is
> not given is the appropriation of another's possession by force or stealth.

## 6. Philosophical Translation

> Destruction of life is the deliberate, non-mistaken killing of another. Taking what is not given is the non-mistaken appropriation of another's possession by force or stealth.

## 7. Technical Vocabulary

**`Prāṇa` — life**

Within `prāṇātipāta`, life or living vitality, not physiological breath alone.
The Bhāṣya offers a vital wind dependent on body and Consciousness as one
formulation, or `jīvitendriya`, the Life Faculty, as another.

**`Atipāta` — striking down or destruction**

The interruption of living continuation. VAK 4.72 already located principal
completion at the death of the victim.

**`Saṃcintya` — deliberately**

Having formed the lethal representation, “I shall kill this one.” It excludes
purely accidental causal production of death from the completed karmapatha.

**`Abhrānti` — non-mistake in the objective relation**

The being or possession intended must be the one actually affected. This is
more precise than generic absence of error: it preserves the linkage between
intended basis and completed result.

**`Tyāgacitta` — relinquishing Consciousness**

Bhāṣya terminology explaining the doubtful case. A person initially unsure
whether the target is alive or which being it is can nevertheless settle upon
“whoever it is” and strike with a formed willingness to relinquish or destroy
that life.

**`Jīvitendriya` and `jīvitakṣaṇa`**

The Life Faculty and a moment of life. The Bhāṣya states that obstructing
even one life-moment that otherwise would arise incurs the fault of
destruction of life.

**`Adatta-ādāna` — taking what is not given**

The compound retains the relational condition: no giving or legitimate
transfer has occurred.

**`Anya-sva` — another's possession**

What stands in a recognized possessive relation to another. The Bhāṣya's
special cases concerning stūpa property and treasure show that determining
whose possession is violated matters to classification.

**`Svīkriyā` — appropriation**

Making another's possession one's own. It is the practical center of the
theft-definition.

**`Bala` and `caurya` — force and stealth**

Open coercive seizure and concealed taking are alternative modes realizing
the same appropriative course.

## 8. Logical Determination

**Constitutive conditions of killing**

```text
living other
    + deliberate lethal determination
    + non-mistaken target relation
    + causal interruption of life
    + death as completion
        = prāṇātipāta
```

Accordingly:

```text
intention without death
    ≠ completed killing-course

death without deliberate lethal determination
    ≠ completed killing-course

mere causal contribution
    ≠ karmic authorship
```

**Life under momentariness**

The Bhāṣya asks how killing is possible if the Bases are momentary. Its
answer does not posit a permanent living substance:

```text
conditioned life-moment would arise
    ↓ deliberate obstruction
that moment does not arise
    ↓
fault of prāṇātipāta
```

The ordinary genitive question “whose life?” is explicitly postponed to the
later discussion of the person. It should not be used here to smuggle a
permanent subject into the definition.

**The Nirgrantha dispute**

The Bhāṣya reports a Nirgrantha position according to which unintended killing
produces demerit through mere causation, as contact with fire produces burning.
Vasubandhu rejects the analogy: if physical causation alone sufficed, even
insentient objects could become bearers of moral fault.

```text
physical causation
    necessary in the completed event
    but not sufficient for karmic authorship
```

**Constitutive conditions of theft**

```text
possession belonging to another
    + absence of giving
    + non-mistaken object relation
    + appropriative determination
    + taking by force or stealth
        = adattādāna
```

Movement and appropriation remain distinct:

```text
moving an item
    ≠ necessarily theft

making another's ungiven possession one's own
    = defining relational transformation
```

For the definite target in the opening example, let one name recur in both
relations. The case of a resolve directed at whoever it may be needs separate
treatment.

```nltk-sem
killing : Requires(killing,intention) & Requires(killing,another) & Requires(killing,unmistaken)
taking : Appropriates(theft,another_property) & Means(theft,force) & Means(theft,stealth) & Requires(theft,unmistaken)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Requires(killing,intention) & Requires(killing,another) & Requires(killing,unmistaken)) & (Appropriates(theft,another_property) & Means(theft,force) & Means(theft,stealth) & Requires(theft,unmistaken))

# THEORY same_target
# EXPECT same_target T
exists x.(Intends(first_case,x) & Kills(first_case,x))

# THEORY wrong_target
# EXPECT wrong_target F
exists x.(Intends(error,x) & Kills(error,x))
```

```nltk-valuation
killing => killing_d
intention => intention_d
another => another_d
unmistaken => unmistaken_d
theft => theft_d
another_property => another_property_d
force => force_d
stealth => stealth_d
first_case => first_case_d
target => target_d
error => error_d
other => other_d
Requires => {(killing_d,intention_d), (killing_d,another_d), (killing_d,unmistaken_d), (theft_d,unmistaken_d)}
Appropriates => {(theft_d,another_property_d)}
Means => {(theft_d,force_d), (theft_d,stealth_d)}
Intends => {(first_case_d,target_d), (error_d,target_d)}
Kills => {(first_case_d,target_d), (error_d,other_d)}
```

## 9. Interpretive Note

**Translation note.** The doubtful-target case, the extension of `abhrānti` to
theft, and the distinction between physical causation and karmic authorship
are supplied by the Bhāṣya. The Bhāṣya specifies that killing is completed
when one resolves to kill a particular being and kills that very being. Even
initial uncertainty does not prevent completion if one settles on “whoever it
is” and strikes with that resolve. Taking what is not given is completed when
one non-mistakenly makes another's possession one's own by force or stealth.
Mere production of death or displacement of property does not by itself
establish either course.

**From event to action to karmapatha**

```text
causal event
    becomes intentional action
    through practical determination and object-reference

intentional action
    becomes completed karmapatha
    through realization of its constitutive result
```

This is not the addition of a moral predicate after the event. The intention,
recognized basis, mode of execution, and completion-event constitute what the
action is.

**Two violated relations**

```text
prāṇātipāta
    intentional interruption of living continuation

adattādāna
    appropriation that negates another's possessive relation
```

The objective basis of VAK 4.71 now receives exact practical determination.
`Sattva` is not a generic object but another living continuum whose life is
interrupted; `bhoga` is not an isolated thing but a possession whose relation
to another is knowingly overridden.

**Textual restraint**

The Bhāṣya uses ordinary possessive grammar and postpones the
question of the person. Which determinations already suffice to hold
a deed to be killing or theft? What further argument would take us
from the attribution of life or possession to the nature of the person?

This is the project's interpretive synthesis. The constitutive definitions, momentary-life
analysis, Nirgrantha dispute, property cases, and postponed person-question
belong to the Bhāṣya; the event-action-karmapatha sequence is the project
synthesis.

**Former Philosophical Translation.**
> A bodily event becomes a determinate karmic course through the unity of
> intentional direction, objective relation, execution, and fulfilled result.
> Killing is not death considered merely as a physical occurrence; it is the
> deliberate interruption of another conditioned life-series under a
> non-mistaken lethal determination. Theft is not an object's spatial
> displacement; it is the practical transformation of another's ungiven
> possession into what the taker treats as their own. Moral form lies in the
> complete relation, not in the visible movement alone.

The Bhāṣya joins this intentional account to momentariness without requiring
the annihilation of an enduring life-substance.

## 10. OWL++ Seed

```text
Class: BodilyUnwholesomeKarmicCourse
Class: DestructionOfLife
Class: TakingWhatIsNotGiven
Class: LivingContinuum
Class: DeliberateLethalDetermination
Class: NonMistakenObjectRelation
Class: LifeInterruption
Class: DeathEvent
Class: AnotherPersonsPossession
Class: AbsenceOfGiving
Class: Appropriation
Class: ForcefulTaking
Class: StealthyTaking

ObjectProperty: intendsToward
ObjectProperty: correctlyTargets
ObjectProperty: interruptsLifeOf
ObjectProperty: hasCompletionEvent
ObjectProperty: belongsTo
ObjectProperty: appropriates
ObjectProperty: usesMethod

DestructionOfLife SubClassOf BodilyUnwholesomeKarmicCourse
TakingWhatIsNotGiven SubClassOf BodilyUnwholesomeKarmicCourse

Rule: ConstitutiveConditionsOfKilling
    LivingContinuum(?victim)
    and DeliberateLethalDetermination(?intention)
    and intendsToward(?intention, ?victim)
    and correctlyTargets(?act, ?victim)
    and interruptsLifeOf(?act, ?victim)
    and hasCompletionEvent(?act, DeathEvent)
    -> DestructionOfLife(?act)

Rule: ConstitutiveConditionsOfTheft
    AnotherPersonsPossession(?object)
    and AbsenceOfGiving(?object)
    and NonMistakenObjectRelation(?recognition)
    and appropriates(?agent, ?object)
    and usesMethod(?agent, ForcefulTakingOrStealthyTaking)
    -> TakingWhatIsNotGiven(?act)

Constraint: CausationAloneIsInsufficientForKarmicAuthorship
    CausesDeath(?x, ?death)
    does not by itself imply
    DestructionOfLife(?x)

Constraint: DisplacementAloneIsInsufficientForTheft
    MovesObject(?x, ?object)
    does not by itself imply
    TakingWhatIsNotGiven(?x)

Constraint: OrdinaryPossessiveGrammarDoesNotSettlePersonOntology
    practical attribution of life or possession
    does not establish
    a permanent metaphysical subject
```
