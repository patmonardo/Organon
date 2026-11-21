# VAK_3.44 — The Three Determinations of the Sentient World

## 1. Sanskrit (Devanāgarī)

```sanskrit
सम्यङ्मिथ्यात्वनियता आर्यानन्तर्यकारिणः ॥ ३.४४ ॥
```

## 2. Sanskrit (IAST)

```text
samyaṅmithyātvaniyatā āryānantaryakāriṇaḥ // 3.44 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| samyaktva | neuter abstract noun | rightness; defined by the Bhāṣya as complete abandonment of the afflictions |
| mithyātva | neuter abstract noun | wrongness; here determined through the three bad destinies |
| niyatāḥ | nominative masculine plural | fixed, determined, established upon a course |
| āryāḥ | nominative masculine plural | noble ones; those in whom the path without Influx has arisen |
| ānantarya-kāriṇaḥ | nominative masculine plural compound | performers of an action bearing an immediate result |

`Samyaṅmithyātvaniyatāḥ` compresses two coordinated predicates:
`samyaktva-niyatāḥ` and `mithyātva-niyatāḥ`. The two following nouns supply
their respective subjects.

**Grammar tokens.** Editorial hyphens expose the two transmitted compounds;
the verse and its sandhi remain unchanged. The Bhāṣya supplies the full
`samyaktva` and `mithyātva` predicates and their respective correlation.

```text
# tokens: samyaṅ-mithyātva-niyatāḥ ārya-ānantarya-kāriṇaḥ
```

## 4. Grammar

The elliptical verse resolves as two parallel clauses:

```text
āryāḥ
    samyaktva-niyatāḥ [santi]

ānantarya-kāriṇaḥ
    mithyātva-niyatāḥ [santi]
```

Thus the ordered correlation is:

```text
āryāḥ                 → samyaktva-niyatāḥ
ānantarya-kāriṇaḥ     → mithyātva-niyatāḥ
```

The copula is understood. The third class, `aniyata`, is stated in the
Bhāṣya's framing prose rather than in the compressed Kārikā.

The chart treats each compound as one token and represents the two
respective correspondences explicitly. `NUM` records their plural form;
`SUPPLIED=prose` marks the ordered mapping and the unpacked predicates as a
Bhāṣya-informed reading. `SEM` makes the two claims about classes, not about
a single person simultaneously fixed in rightness and wrongness. The third
class is introduced in the surrounding prose and modeled separately in §8.

```nltk-fcfg
% start S
# tokens: samyaṅ-mithyātva-niyatāḥ ārya-ānantarya-kāriṇaḥ
S[SUPPLIED=prose, SEM=<?mapping(?nobles)(?actors)>] -> FIXITIES[CASE=nom, NUM=?n, GENDER=masc, SEM=?mapping] AGENTS[CASE=nom, NUM=?n, GENDER=masc, FIRST=?nobles, SECOND=?actors]
FIXITIES[CASE=nom, NUM=pl, GENDER=masc, SEM=<\x.\y.(RightnessFixed(x) & WrongnessFixed(y))>] -> 'samyaṅ-mithyātva-niyatāḥ'
AGENTS[CASE=nom, NUM=pl, GENDER=masc, FIRST=<noble_group>, SECOND=<immediate_actor_group>] -> 'ārya-ānantarya-kāriṇaḥ'
```

```nltk-dep
'ārya-ānantarya-kāriṇaḥ' -> 'samyaṅ-mithyātva-niyatāḥ'
```

The chart root covers both tokens. The dependency block is a structural
sketch; it does not derive the ordered distribution independently.

## 5. Translation

### Literal Translation
> The noble ones are fixed in rightness; performers of immediate-result
> actions are fixed in wrongness.

### Bhāṣya-informed study translation

> The noble ones and those who perform immediate-result actions are fixed,
> respectively, in rightness and wrongness.

## 6. Philosophical Translation

> The Human World culminates in a classification of the Rational Moral Agent
> by trajectory rather than by a merely present mental state. One course has
> become irreversible toward the exhaustion of affliction; another has become
> fixed toward a destructive maturation; the remaining course is still open
> to determination through conditions. The third class is therefore not an
> empty remainder. It is the field in which Practical Reason can alter the
> Agent's course before it becomes fixed.

“Human World” is the Organon framing of this investigation. The textual scope
is `sattvaloka`, the broader sentient world.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| sattvaloka | sentient world | the world whose arising, persistence, death, and path-determination have now been explained |
| rāśi | group / class | one of three classes established according to fixity |
| samyaktva | rightness | complete abandonment of attachment, hatred, delusion, and all afflictions |
| samyaktva-niyata | fixed in rightness | irreversibly determined toward exhaustion of affliction |
| mithyātva | wrongness | here specified through hell, preta, and animal destinies |
| mithyātva-niyata | fixed in wrongness | determined toward a bad destiny |
| aniyata | not fixed | dependent upon conditions for participation in either course or neither |
| ārya | noble one | one in whom the path without Influx has arisen |
| anāsrava-mārga | path without Influx | criterion used by the Bhāṣya to identify the noble ones |
| kleśakṣaya | exhaustion of affliction | terminus with respect to which the noble ones are fixed |
| ānantarya-karman | immediate-result action | action determining the agent toward hell |
| mokṣabhāgīya | conducive to liberation | sufficient for eventual liberation, but not by itself for present fixity in rightness |
| pratyayāpekṣa | dependent upon conditions | modal status of those who are not fixed |
| bhājanaloka | container-world | the physical world announced as the next subject |

The threefold matrix is:

```text
fixed in rightness     → āryas
fixed in wrongness     → performers of immediate-result actions
not fixed              → all others, according to conditions
```

## 8. Logical Determination

**Reading the verse formula.** Noble ones are fixed in rightness, and
performers of immediate-result actions in wrongness. The two predicates in
the chart apply to two classes. The Bhāṣya introduces a third group, those
not fixed, and explains how all three relate to the path, destiny, and
conditions.

```nltk-sem
verse : RightnessFixed(noble_group) & WrongnessFixed(immediate_actor_group)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
RightnessFixed(noble_group) & WrongnessFixed(immediate_actor_group)

# THEORY named_classes
# EXPECT named_classes T
all x.(Noble(x) -> RightFixedPerson(x)) & all x.(ImmediateActionPerformer(x) -> WrongFixedPerson(x))

# THEORY three_groups
# EXPECT three_groups T
all x.(Sentient(x) -> (RightFixedPerson(x) | WrongFixedPerson(x) | NotFixedPerson(x))) & all x.-(RightFixedPerson(x) & WrongFixedPerson(x)) & all x.(Sentient(x) -> (NotFixedPerson(x) <-> (-RightFixedPerson(x) & -WrongFixedPerson(x))))

# THEORY noble_path
# EXPECT noble_path T
Noble(noble_case) & PathWithoutInfluxHasArisen(noble_case) & FixedTowardExhaustion(noble_case)

# THEORY liberation_conducive_not_yet_fixed
# EXPECT liberation_conducive_not_yet_fixed T
LiberationConducive(acquirer) & EventualLiberation(acquirer) & NotFixedPerson(acquirer) & PossibleLaterWrongFixity(acquirer)

# THEORY liberation_conducive_implies_present_fixity
# EXPECT liberation_conducive_implies_present_fixity F
all x.(LiberationConducive(x) -> RightFixedPerson(x))

# THEORY immediate_action_and_destination
# EXPECT immediate_action_and_destination T
ImmediateActionPerformer(performer) & WrongFixedPerson(performer) & FixedForHell(performer)

# THEORY open_case
# EXPECT open_case T
NotFixedPerson(acquirer) & CourseDependsOnConditions(acquirer)
```

```nltk-valuation
noble_group => noble_group_d
immediate_actor_group => actor_group_d
noble_case => noble_d
performer => performer_d
acquirer => acquirer_d
RightnessFixed => {noble_group_d}
WrongnessFixed => {actor_group_d}
Sentient => {noble_d,performer_d,acquirer_d}
Noble => {noble_d}
ImmediateActionPerformer => {performer_d}
RightFixedPerson => {noble_d}
WrongFixedPerson => {performer_d}
NotFixedPerson => {acquirer_d}
PathWithoutInfluxHasArisen => {noble_d}
FixedTowardExhaustion => {noble_d}
LiberationConducive => {acquirer_d}
EventualLiberation => {acquirer_d}
PossibleLaterWrongFixity => {acquirer_d}
FixedForHell => {performer_d}
CourseDependsOnConditions => {acquirer_d}
```

**What the checks say.** The verse formula assigns the predicates to two
classes; the finite interpretation illustrates the Bhāṣya's three-group
classification with three individuals. The non-fixed class is defined here
relative to the two fixed classes and the domain of sentient beings. It is a
condition-dependent status, not a claim that anything occurs without causes.

The liberation-conducive example keeps eventual liberation, present fixity,
and possible later wrong fixity distinct. `PossibleLaterWrongFixity` is a
primitive predicate in this simple valuation: it records a modal claim but
does not model future worlds, temporal sequence, or how the asserted
possibility and eventual liberation are reconciled. The example is not a
proof that every person with liberation-conducive Dharmas has the same
trajectory. The Bhāṣya's exact temporal wording remains provisional.

The cited sūtra defines rightness through complete abandonment of the
afflictions. The Bhāṣya identifies noble ones through the arisen path without
Influx and describes their fixity toward exhaustion; the model does not
assert that every noble one has already completed that exhaustion. Wrongness
is explained through three bad destinies, while the verse's immediate-action
performers are specifically fixed for hell. The model does not generalize
that latter predicate to every being in a bad destiny.

The prose concludes: the sentient world has been explained; the
container-world is the next subject. That transition belongs to the natural
unit but is not a third assertion in the verse formula.

## 9. Interpretive Note

**Translation note.** The Bhāṣya gives a third class, those not fixed: only whether
they enter rightness, wrongness, or neither depends on conditions. Noble ones are
fixed in rightness because the path without Influx has arisen and their course leads
to exhaustion of afflictions; performers of an immediate-result action are fixed in
wrongness because their course leads to hell. The three groups, the definitions of
rightness and wrongness, and the reasons for each determination are supplied by the
Bhāṣya.

At the project level, the sentient-world account distinguishes fixed trajectory from condition-dependent course. The Bhāṣya’s transition to the container-world marks the boundary between those inquiries; the Agent schema is an Organon model, not Vasubandhu’s terminology.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_44
    a vak:Karika ;
    vak:completes vak:SentientWorldAccount ;
    vak:classifies vak:RightnessFixedGroup,
        vak:WrongnessFixedGroup,
        vak:NotFixedGroup ;
    vak:precedes vak:ContainerWorldAccount .

vak:NobleOne
    vak:hasTrajectory vak:RightnessFixed ;
    vak:hasPath vak:PathWithoutInflux ;
    vak:isFixedToward vak:ExhaustionOfAffliction .

vak:PerformerOfImmediateResultAction
    vak:hasTrajectory vak:WrongnessFixed ;
    vak:isFixedToward vak:HellDestination .

vak:NotFixedAgent
    vak:hasTrajectory vak:ConditionDependent ;
    vak:dependsUpon vak:Conditions .

organon:TrajectoryClassification
    a organon:ProjectInterpretation ;
    organon:distinguishes organon:PresentState,
        organon:EventualResult,
        organon:FixedCourse ;
    organon:locatesPracticalReasonIn vak:NotFixedGroup .
```
