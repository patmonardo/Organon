# VAK_4.81 — Volition and Simultaneous Courses of Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
युगपद्यावदष्टाभिरशुभैः सह वर्तते ।
चेतना दशभिर्यावच्छुभैर्नैकाष्टपञ्चभिः ॥ ४.८१ ॥
```

## 2. Sanskrit (IAST)

```iast
yugapad yāvad aṣṭābhir aśubhaiḥ saha vartate /
cetanā daśabhir yāvac chubhair naikāṣṭapañcabhiḥ // 4.81 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `yugapat` | indeclinable | simultaneously; in one occurrence |
| `yāvat` | indeclinable correlative | as many as; up to |
| `aṣṭābhiḥ` | instrumental plural numeral | with eight |
| `aśubhaiḥ` | instrumental masculine plural | with unwholesome Courses of Action |
| `saha vartate` | preposition plus third-person singular | occurs together with |
| `cetanā` | nominative feminine singular | volition |
| `daśabhiḥ` | instrumental plural numeral | with ten |
| `śubhaiḥ` | instrumental masculine plural | with wholesome Courses of Action |
| `na` | negative particle | not |
| `eka-aṣṭa-pañcabhiḥ` | compressed instrumental numerical compound | with one, eight, or five |

**The question is event-level**

The Bhāṣya asks:

```text
With how many Courses of Action can one volition arise and occur
simultaneously?
```

This is not a count of Courses of Action with which a continuum remains endowed over
time. It concerns actual co-presence in one volitional event.

```text
# tokens: yugapat yāvat aṣṭābhiḥ aśubhaiḥ saha vartate cetanā daśabhiḥ yāvat śubhaiḥ na eka-aṣṭa-pañcabhiḥ
```

## 4. Grammar

**Unwholesome co-presence**

```text
cetanā
    aśubhaiḥ [karmapathaiḥ]
    yugapat
    yāvat aṣṭābhiḥ
    saha vartate
```

> Volition occurs simultaneously with as many as eight unwholesome Courses of
> Action.

`Yāvat` establishes a maximum. The Bhāṣya fills the range continuously from
one through eight rather than stating only the upper bound.

**Wholesome co-presence**

```text
cetanā
    śubhaiḥ [karmapathaiḥ]
    yāvat daśabhiḥ
    saha vartate

na tu
    ekena
    aṣṭābhiḥ
    pañcabhiḥ [ca]
```

> With wholesome Courses of Action, volition occurs with as many as ten, but
> not with one, eight, or five.

The Bhāṣya treats the tenfold statement as a general rule (`utsarga`) and the
three excluded totals as its exception (`apavāda`) within the principal scheme
under discussion. Its final qualification prevents the exception from being
universalized beyond that context.

One *cetanā* governs both instrumental groups. *Yāvat* supplies upper bounds. The
final negation applies to the wholesome count, with the scope clarified at the end
of the commentary.

```nltk-fcfg
% start S
# tokens: yugapat yāvat aṣṭābhiḥ aśubhaiḥ saha vartate cetanā daśabhiḥ yāvat śubhaiḥ na eka-aṣṭa-pañcabhiḥ
S[SEM=<(?bad & ?good & ?exclusions)>] -> BAD[SEM=?bad, VOLITION=?ref_volition, EIGHT=?ref_eight] GOOD[SEM=?good, VOLITION=?ref_volition] EXCLUSIONS[SEM=?exclusions, EIGHT=?ref_eight]
BAD[SEM=<(Maximum(?volition,?bad,?eight))>, VOLITION=?volition, EIGHT=?eight] -> TOGETHER[FORM=adverb] LIMIT[FORM=particle] MAXIMUM[CASE=ins, NUM=pl, SEM=?eight] QUALITY[CASE=ins, NUM=pl, SEM=?bad] WITH[FORM=particle] OCCURS[FORM=finite] SUBJECT[CASE=nom, NUM=sg, SEM=?volition]
TOGETHER[FORM=adverb] -> 'yugapat'
LIMIT[FORM=particle] -> 'yāvat'
MAXIMUM[CASE=ins, NUM=pl, SEM=<eight>] -> 'aṣṭābhiḥ'
QUALITY[CASE=ins, NUM=pl, SEM=<bad>] -> 'aśubhaiḥ'
WITH[FORM=particle] -> 'saha'
OCCURS[FORM=finite] -> 'vartate'
SUBJECT[CASE=nom, NUM=sg, SEM=<volition>] -> 'cetanā'
GOOD[SEM=<(Maximum(?volition,?good,?ten))>, VOLITION=?volition] -> TEN[CASE=ins, NUM=pl, SEM=?ten] BOUND[FORM=particle] WHOLESOME[CASE=ins, NUM=pl, SEM=?good]
TEN[CASE=ins, NUM=pl, SEM=<ten>] -> 'daśabhiḥ'
BOUND[FORM=particle] -> 'yāvat'
WHOLESOME[CASE=ins, NUM=pl, SEM=<good>] -> 'śubhaiḥ'
EXCLUSIONS[SEM=<(-Allowed(standard,?one) & -Allowed(standard,?eight) & -Allowed(standard,?five))>, EIGHT=?eight] -> NEG[FORM=particle] EXCLUDED[CASE=ins, NUM=pl, SEM=?one, SECOND=?eight, THIRD=?five]
NEG[FORM=particle] -> 'na'
EXCLUDED[CASE=ins, NUM=pl, SEM=<one>, SECOND=<eight>, THIRD=<five>] -> 'eka-aṣṭa-pañcabhiḥ'
```

```nltk-dep
'vartate' -> 'yugapat' | 'yāvat' | 'aṣṭābhiḥ' | 'aśubhaiḥ' | 'saha' | 'cetanā' | 'śubhaiḥ' | 'eka-aṣṭa-pañcabhiḥ'
'śubhaiḥ' -> 'daśabhiḥ' | 'yāvat'
'eka-aṣṭa-pañcabhiḥ' -> 'na'
```

## 5. Translation

### Literal Translation
> Volition occurs simultaneously with as many as eight unwholesome [Courses
> of Action]; [it occurs] with as many as ten wholesome [Courses of Action],
> but not with one, eight, or five.

### Bhāṣya-informed study translation

> Volition occurs simultaneously with up to eight unwholesome Courses of
> Action; with up to ten wholesome Courses of Action, but not with one, eight,
> or five.

## 6. Philosophical Translation

> Volition occurs simultaneously with up to eight unwholesome Courses of Action; with up to ten wholesome Courses of Action, but not with one, eight, or five.

## 7. Technical Vocabulary

**`Yugapat` — simultaneously**

Co-presence within one event governed by one volition (`cetanā`). It does not
mean only that the Courses of Action belong to the same person or continuum
at different times.

**`Cetanā` — volition**

The karmic determination that directs and organizes the event. VAK 4.78 showed
that the mental Courses of Action channel associated volition; VAK 4.81 now
asks how many determinate Courses of Action can occur with that volition at
once.

**`Saṃmukhībhāva` — manifestation or presence**

Actual occurrence of a Course of Action in the event, as opposed to continuing
endowment (`samanvāgama`) within the continuum.

**`Utsarga` — general rule**

The default wholesome statement: volition may occur with as many as ten
wholesome Courses of Action.

**`Apavāda` — exception**

The exclusion of totals one, eight, and five in the specific principal scheme.
The same word-family here means exception to a rule, not the denial or
repudiation expressed by `phala-hetv-apavādin` in VAK 4.79; contextual function
controls translation.

**`Saṃvara-samādāna` — undertaking restraint**

The explicit assumption of a restraint. Different kinds and numbers of
undertaken restraints generate many of the wholesome conjunction totals.

**`Ekaṅga-virati` — one-factor abstention**

The Bhāṣya's counterexample showing that one wholesome Course of Action can occur
outside the principal enumeration.

## 8. Logical Determination

**Unwholesome range**

```text
one volition-event
    can include
1, 2, 3, 4, 5, 6, 7, or 8
simultaneously manifest unwholesome Courses of Action
```

Examples supplied by the Bhāṣya include:

```text
vyāpāda + prāṇātipāta
    = 2

one mental Course of Action
    + divisive speech
    + disordered speech (inferred from the broad 4.76 account)
    + false speech or harsh speech
    = 4

preparation concerning six Courses of Action
    + personally completed sexual misconduct
    + simultaneous completion
    = maximum 8
```

The examples establish possible structures, not a universal recipe for every
event of that cardinality.

The third verbal member in the fourfold example is inferred from the broad
4.76 definition of disordered speech. The 4.81 Bhāṣya states the count and
says “false speech or harsh speech,” but does not name all three verbal
members separately.

**Completion-root rule preserved**

The Bhāṣya raises an apparent contradiction: if taking what is not given can
co-occur with a hostile mind, how can VAK 4.70 say that it completes through
greed? The answer restricts the earlier rule:

```text
characteristic completion-root
    governs the case
    where the completing Consciousness is not otherwise determined

complex co-presence
    may contain additional mental determinants
```

Therefore:

```text
formal completion classification
    ≠ exhaustive description of every co-present determination
```

**Principal wholesome scheme**

```text
allowed totals:
    2, 3, 4, 6, 7, 9, 10

excluded within this scheme:
    1, 5, 8
```

The Bhāṣya derives these from combinations involving wholesome sensory
Cognitions, Mind-Cognition, right view, different undertakings of restraint,
dhyāna restraint, without-Influx restraint, and the knowledges of exhaustion and
non-arising.

**Contextual qualification**

```text
outside the principal restraint-combination scheme:

one-factor abstention
    → total 1 can occur

other simultaneous abstention configurations
    → totals 5 or 8 can occur
```

Thus:

```text
verse-level exception
    ≠ context-free impossibility
```

**Constrained compossibility**

Let `C(e)` be the set of Courses of Action co-present in event `e` under one
volition. Then membership of `a` and `b` in the general Course of Action inventory
does not imply that `{a,b}` is realizable in every context:

```text
Possible(a)
and Possible(b)
    does not imply
JointlyPossible(a, b, context)
```

Root, phase, objective basis, restraint, knowledge-mode, and completion
conditions govern joint possibility.

The example of four unwholesome courses takes a lie intended to divide others
under the broad reading of IV.76. The final cases outside complete restraint
recover the three excluded wholesome counts. Compare abstention from a single limb
with the simultaneous undertaking of two or five limbs in wholesome
Mind-Cognition.

```nltk-sem
bad : Maximum(volition,bad,eight)
good : Maximum(volition,good,ten)
exclusions : -Allowed(standard,one) & -Allowed(standard,eight) & -Allowed(standard,five)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Maximum(volition,bad,eight)) & (Maximum(volition,good,ten)) & (-Allowed(standard,one) & -Allowed(standard,eight) & -Allowed(standard,five))

# THEORY one_utterance
# EXPECT one_utterance T
Together(dividing_lie,mental) & Together(dividing_lie,false_speech) & Together(dividing_lie,divisive) & Together(dividing_lie,disordered)

# THEORY partial_cases
# EXPECT partial_cases T
Allowed(partial,one) & Allowed(partial,five) & Allowed(partial,eight)

# THEORY unqualified_exclusion
# EXPECT unqualified_exclusion F
all x.(-Allowed(x,one) & -Allowed(x,five) & -Allowed(x,eight))
```

```nltk-valuation
volition => volition_d
bad => bad_d
eight => eight_d
good => good_d
ten => ten_d
standard => standard_d
two => two_d
three => three_d
four => four_d
six => six_d
seven => seven_d
nine => nine_d
partial => partial_d
one => one_d
five => five_d
dividing_lie => dividing_lie_d
mental => mental_d
false_speech => false_speech_d
divisive => divisive_d
disordered => disordered_d
Maximum => {(volition_d,bad_d,eight_d), (volition_d,good_d,ten_d)}
Allowed => {(standard_d,two_d), (standard_d,three_d), (standard_d,four_d), (standard_d,six_d), (standard_d,seven_d), (standard_d,nine_d), (standard_d,ten_d), (partial_d,one_d), (partial_d,five_d), (partial_d,eight_d)}
Together => {(dividing_lie_d,mental_d), (dividing_lie_d,false_speech_d), (dividing_lie_d,divisive_d), (dividing_lie_d,disordered_d)}
```

## 9. Interpretive Note

**Translation note.** The constructed numerical cases, general-rule/exception
analysis, and final contextual qualification are supplied by the Bhāṣya. The
Bhāṣya specifies that the unwholesome count ranges from one to eight,
depending on which mental Course of Action is manifest and which bodily or
verbal Courses of Action reach completion together. In the principal wholesome
conjunction scheme, one volition can accompany two, three, four, six, seven,
nine, or ten wholesome Courses of Action; totals of one, five, and eight are
excluded there. Outside that restraint-based scheme, however, the Bhāṣya
explicitly permits one, five, or eight through other configurations of
undertaken abstention.

**One event, many determinations**

The verse prevents the equation:

```text
one volition
    = one isolated moral predicate
```

A concrete practical event is a unity of several determinations. Its unity
comes from their shared volitional and causal organization, not from reducing
them to one undifferentiated label.

**Cardinality expresses structure**

The numbers are doctrinally meaningful only through the cases that generate
them. Eight is not a mystical property of unwholesomeness, nor are one, five,
and eight abstractly incompatible with wholesomeness. They record possible or
excluded conjunctions under specified conditions.

**General rule mediated by context**

The Bhāṣya's movement is itself instructive:

```text
general rule
    → stated exception
    → concrete case enumeration
    → qualification of the exception
```

The concept is not complete until its apparent universal form has been
determined through the field of its application.

This is the Organon contact. The numerical cases, completion-root objection,
restraint configurations, and qualification of the exclusions belong to the
Bhāṣya; the explicit constrained-compossibility formulation is the project
synthesis.

**Former Philosophical Translation.**
> One volition can organize several determinate Courses of Action at once. Yet
> individually possible Courses of Action do not thereby form an arbitrary
> possible whole: their co-presence depends upon mental orientation, Form-based
> completion, restraint, mode of knowledge, and practical context. The numbers
> express structures of joint realization, not an accidental heap of moral
> predicates. General rule, exception, and contextual qualification together
> determine the actual field of compossibility.

The central distinction is:

```text
individual possibility
    ≠ joint possibility
```

## 10. OWL++ Seed

```text
Class: VolitionalEvent
Class: CourseOfActionConjunction
Class: UnwholesomeConjunction
Class: WholesomeConjunction
Class: PrincipalRestraintScheme
Class: AlternativeAbstentionContext
Class: GeneralRule
Class: ContextualException

ObjectProperty: governedByVolition
ObjectProperty: hasCoPresentCourseOfAction
ObjectProperty: validInContext
ObjectProperty: hasCardinality
ObjectProperty: hasMaximumCardinality
ObjectProperty: excludesCardinality
ObjectProperty: qualifies

UnwholesomeConjunction SubClassOf CourseOfActionConjunction
WholesomeConjunction SubClassOf CourseOfActionConjunction

Rule: UnwholesomeMaximum
    UnwholesomeConjunction(?c)
    -> hasMaximumCardinality(?c, 8)

Rule: PrincipalWholesomeCardinalities
    WholesomeConjunction(?c)
    and validInContext(?c, PrincipalRestraintScheme)
    -> AllowedCardinality(?c, 2, 3, 4, 6, 7, 9, 10)
       and excludesCardinality(?c, 1, 5, 8)

Rule: ContextualWholesomeQualification
    WholesomeConjunction(?c)
    and validInContext(?c, AlternativeAbstentionContext)
    -> MayHaveCardinality(?c, 1, 5, 8)

Constraint: SimultaneityIsNotEndowment
    hasCoPresentCourseOfAction within one VolitionalEvent
    is not identical with
    enduring possession of a Course of Action

Constraint: IndividualPossibilityDoesNotImplyJointPossibility
    possible Courses of Action require contextual compatibility
    before forming one valid conjunction

Constraint: CompletionRootDoesNotExhaustCoPresentDeterminations
    characteristic root at completion
    does not enumerate
    every mental Course of Action present in the concrete event
```
