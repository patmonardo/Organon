# VAK_4.21 — Present Restraint and the Middle Bearer

## 1. Sanskrit (Devanāgarī)

```sanskrit
समाहीतार्यमार्गस्थौ तौ युक्तौ वर्तमानया ।
मध्यस्थस्यास्ति चेदादौ मध्यया ऊर्ध्वं द्विकालया ॥ ४.२१ ॥
```

## 2. Sanskrit (IAST)

```iast
samāhītāryamārgasthau tau yuktau vartamānayā /
madhyasthasyāsti ced ādau madhyayā ūrdhvaṃ dvikālayā // 4.21 //
```

Padapāṭha-style separation:

```iast
samāhita-ārya-mārga-sthau tau yuktau vartamānayā /
madhyasthasya asti cet ādau madhyayā ūrdhvam dvi-kālayā //
```

The transmitted `samāhītāryamārgasthau` is compressed and textually awkward.
The Bhāṣya resolves the intended pair as the practitioner entered into
concentration and the practitioner entered into the noble Path.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `samāhita` | prior-participial/adjectival member of a compressed dual construction | concentrated; entered into concentration |
| `āryamārgasthau` | nominative masculine dual construction as resolved by the prose | the concentrated practitioner and one established in the noble Path |
| `tau` | nominative masculine dual pronoun | those two |
| `yuktau` | nominative masculine dual | joined with; endowed with |
| `vartamānayā` | instrumental feminine singular | with present [avijñapti] |
| `madhyasthasya` | genitive masculine singular | of one standing in the middle |
| `asti` | third-person singular present of `as` | there is; he possesses |
| `cet` | conditional particle | if |
| `ādau` | locative singular used adverbially | at the beginning; in the first moment |
| `madhyayā` | instrumental feminine singular | with the middle [temporal mode], the present |
| `ūrdhvam` | adverb | afterward; subsequently |
| `dvikālayā` | instrumental feminine singular compound | with [avijñapti in] two times |

**`samāhita`**

`Samāhita` means collected, concentrated, or actually entered into meditative
concentration. The Bhāṣya contrasts this with `vyutthita`, one who has emerged
from that state.

**`āryamārgastha`**

One “standing in the noble Path” is presently entered into the Path-state.
The corresponding present avijñapti is Pure restraint.

**`anāsrava`**

“Pure” here renders “without influx,” the classification of the noble Path
restraint. It does not mean unconditioned.

**`madhyastha`**

The Bhāṣya defines the term exactly:

```text
neither established in restraint
nor established in non-restraint
```

“Middle” here names a third classificatory position. It does not by itself
mean moderation, synthesis, neutrality of every action, or spiritual
attainment.

**`madhyā`**

The present is called the middle temporal mode because it stands between past
and future:

```text
past — present — future
       middle
```

**`dvikāla`**

The two times are past and present. Future possession is not predicated of the
occasional avijñapti belonging to the middle person here.

```text
# tokens: samāhita-ārya-mārga-sthau tau yuktau vartamānayā madhyasthasya asti cet ādau madhyayā ūrdhvam dvi-kālayā
```

## 4. Grammar

**The dual subject**

```text
samāhita [and] āryamārgastha
tau yuktau vartamānayā [avijñaptyā]
```

`Tau` and `yuktau` are dual. The Bhāṣya distributes the predication in order:

```text
one entered into concentration
    → present meditation-born avijñapti

one entered into the noble Path
    → present Pure avijñapti
```

**Actual entry, not mere qualification**

The prose adds `na tu vyutthitau`, “but not when emerged.” Present possession
requires actual occurrence of the corresponding Consciousness. This completes
the meaning of `cittānuvartin` from VAK 4.17.

**The conditional middle case**

```text
madhyasthasya asti cet
```

> if one in the middle position possesses [avijñapti]

The conditional is doctrinally important. A person established in neither
system does not necessarily possess avijñapti at all.

**First and later moments**

```text
ādau madhyayā
    at first, with the present mode

ūrdhvaṃ dvikālayā
    afterward, with the two temporal modes
```

The Bhāṣya identifies the latter as past and present. `Atyāga`,
non-abandonment, continues to govern this possession.

Distinguish *madhyastha*, a person of neither standing, from *madhyayā*, the present time. The conditional *cet* restricts both times of possession to a person who has acquired the relevant continuity.

```nltk-fcfg
% start S
# tokens: samāhita-ārya-mārga-sthau tau yuktau vartamānayā madhyasthasya asti cet ādau madhyayā ūrdhvam dvi-kālayā
S[SEM=<(?pair & ?condition)>] -> PAIR[SEM=?pair] CONDITION[SEM=?condition]
PAIR[SEM=<(HasMode(?absorbed,?present) & HasMode(?on_path,?present))>] -> STATES[CASE=nom, NUM=dual, SEM=?absorbed, SECOND=?on_path] TWO[CASE=nom, NUM=dual] ENDOWED[CASE=nom, NUM=dual] CURRENT[CASE=ins, NUM=sg, SEM=?present]
STATES[CASE=nom, NUM=dual, SEM=<absorbed>, SECOND=<on_path>] -> 'samāhita-ārya-mārga-sthau'
TWO[CASE=nom, NUM=dual] -> 'tau'
ENDOWED[CASE=nom, NUM=dual] -> 'yuktau'
CURRENT[CASE=ins, NUM=sg, SEM=<present>] -> 'vartamānayā'
CONDITION[SEM=<(Holds(?middle_holder,?first,?present) & Holds(?middle_holder,?later,?present) & Holds(?middle_holder,?later,past))>] -> PERSON[CASE=gen, NUM=sg, SEM=?middle_holder] HAS[FORM=finite] IF[FORM=particle] FIRST[CASE=loc, NUM=sg, SEM=?first] MIDDLE[CASE=ins, NUM=sg, SEM=?present] AFTER[FORM=adverb, SEM=?later] TWOTIMES[CASE=ins, NUM=sg]
PERSON[CASE=gen, NUM=sg, SEM=<middle_holder>] -> 'madhyasthasya'
HAS[FORM=finite] -> 'asti'
IF[FORM=particle] -> 'cet'
FIRST[CASE=loc, NUM=sg, SEM=<first>] -> 'ādau'
MIDDLE[CASE=ins, NUM=sg, SEM=<present>] -> 'madhyayā'
AFTER[FORM=adverb, SEM=<later>] -> 'ūrdhvam'
TWOTIMES[CASE=ins, NUM=sg] -> 'dvi-kālayā'
```

```nltk-dep
'yuktau' -> 'samāhita-ārya-mārga-sthau' | 'tau' | 'vartamānayā' | 'asti'
'asti' -> 'madhyasthasya' | 'cet' | 'ādau' | 'madhyayā' | 'ūrdhvam' | 'dvi-kālayā'
```

## 5. Translation

### Literal Translation
> The concentrated practitioner and the one established in the noble Path are
> joined with present avijñapti. If one standing in the middle possesses
> avijñapti, at first it is possessed as present, and afterward in two times.

### Bhāṣya-informed study translation

> The one in concentration and the one established on the noble Path are endowed
> with present [*avijñapti*]. If one in the middle possesses *avijñapti*, at
> first it is present; afterward it belongs to both past and present.

## 6. Philosophical Translation

> The concentrated practitioner and the one established in the noble Path are joined with present avijñapti. If one standing in the middle possesses avijñapti, at first it is possessed as present, and afterward in two times.

## 7. Technical Vocabulary

**`vyutthita`**

`Vyutthita` means emerged from or no longer entered into a meditative or Path
state. A person may retain the status of a meditator or noble person while not
presently possessing the corresponding mind-following avijñapti.

**Present mind-following restraint**

```text
corresponding Consciousness present
    → corresponding restraint present

corresponding Consciousness absent
    → corresponding restraint not present
```

This is narrower than saying the continuum has lost every temporal relation to
that restraint. VAK 4.20 already distinguished possession in past and future
modes.

**The middle practical position**

The threefold field from VAK 4.13 is now temporally completed:

```text
restraint
non-restraint
neither restraint nor non-restraint
```

The third position lacks an established restraint-system or non-restraint-
system. It is nevertheless open to determinate karmic production.

**Occasional avijñapti**

The Bhāṣya mentions avijñapti included under misconduct, components of
discipline, and related cases. Such avijñapti is episodic rather than the
continuous mark of an established practical status.

**`dauḥśīlyaśīlāṅgādi-saṃgṛhīta`**

This Bhāṣya expression gathers occasional avijñapti connected with bad
conduct, components of discipline, and similar cases. It shows that the
middle person’s action can receive either practical coloration without making
the person established in the corresponding comprehensive system.

**Non-abandonment**

The inherited `atyāga` condition remains operative. Once an occasional
avijñapti has arisen, its past-and-present possession continues only so long as
it has not been abandoned.

## 8. Logical Determination

**State-dependent present determination**

```text
meditative Consciousness
    ↔ present meditation restraint

noble-Path Consciousness
    ↔ present Pure restraint
```

The double arrow marks co-presence in the present analysis, not identity of
Consciousness and restraint.

**System and episode**

```text
established restraint or non-restraint
    → continuing practical system

madhyastha
    → no necessary avijñapti-system
    → possible occasional avijñapti
```

One action-trace does not automatically constitute the bearer as established
in a comprehensive vow or counter-vow.

**Temporal development of the episode**

```text
first moment
    occasional avijñapti as present

subsequent moments
    occasional avijñapti as present and past
```

Even an episodic determination acquires temporal depth once produced.

**The opposition is not exhaustive**

```text
not established in restraint
    does not imply
established in non-restraint

not established in non-restraint
    does not imply
established in restraint
```

The `madhyastha` blocks conversion of contrary practical systems into a simple
exhaustive binary.

Keep two middle cases. The second instantiates the possibility left open by the condition. Emergence also removes present possession of the corresponding higher restraint.

```nltk-sem
pair : HasMode(absorbed,present) & HasMode(on_path,present)
condition : Holds(middle_holder,first,present) & Holds(middle_holder,later,present) & Holds(middle_holder,later,past)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(HasMode(absorbed,present) & HasMode(on_path,present)) & (Holds(middle_holder,first,present) & Holds(middle_holder,later,present) & Holds(middle_holder,later,past))

# THEORY after_emergence
# EXPECT after_emergence T
HasMode(absorbed,present) & -HasMode(emerged,present)

# THEORY middle_guarantees
# EXPECT middle_guarantees F
all x.(Middle(x) -> Holds(x,first,present))
```

```nltk-valuation
absorbed => absorbed_d
present => present_d
on_path => on_path_d
middle_holder => middle_holder_d
first => first_d
later => later_d
past => past_d
other_case => other_case_d
emerged => emerged_d
HasMode => {(absorbed_d,present_d), (on_path_d,present_d)}
Holds => {(middle_holder_d,first_d,present_d), (middle_holder_d,later_d,present_d), (middle_holder_d,later_d,past_d)}
Middle => {middle_holder_d, other_case_d}
```

## 9. Interpretive Note

**Translation note.** The identifications of the two restraints, the emerged-state qualification,
the definition of `madhyastha`, and the continuing non-abandonment condition
are supplied by the Bhāṣya.

**A vow is a system, not an isolated good deed**

VAK 4.21 helps distinguish a vow from an occasional action. A middle person
may perform a deed connected with discipline and thereby acquire an
avijñapti, yet this does not make the person established in restraint. The act
has karmic determination, but it has not necessarily instituted a
comprehensive practical system.

This is important for our coming discussion of vows:

```text
isolated disciplined act
    → determinate karmic episode

undertaken vow
    → instituted rule governing a continuum
```

The difference is not that one is real and the other unreal. It concerns the
scope and organization of the practical determination.

**The third position is not the speculative Middle**

The word `madhyastha` is tempting because the preceding studies have developed
the productive Middle of the Ideal Copula. Here the Sanskrit licenses a much
narrower determination: a person who belongs to neither established practical
class.

The philosophical value of the category is nevertheless considerable. It
shows that the opposition of restraint and non-restraint does not exhaust the
field. But the third position is initially indeterminate with respect to those
systems; it is not their accomplished reconciliation.

```text
logical Middle
    grounds and differentiates opposed determinations

madhyastha here
    lacks establishment in either opposed system
```

Keeping those levels separate prevents a useful analogy from falsifying the
text.

**Practice beyond formal vows**

This verse also explains why practical knowledge cannot be reduced to the
formal taxonomy of vows. A person outside both established systems can still
produce disciplined or undisciplined determinations. Practice is therefore
larger than institutional status, even though an instituted vow possesses a
more comprehensive continuity.

This connects indirectly with the user’s yama/niyama observation. The present
Karma sequence analyzes restraint with exceptional precision: acquisition,
temporal persistence, abandonment, state-dependence, and episodic action. It
does not organize self-study or dedication to Īśvara as parallel niyama
categories. Those inward disciplines would have to be reconstructed from
other domains of study, contemplation, and Path rather than extracted from
this restraint taxonomy.

**Two ways determination enters actuality**

At the Organon level, VAK 4.21 distinguishes:

```text
determination through an actual state
    the corresponding Consciousness and restraint co-occur

determination through a contingent deed
    an occasional avijñapti is produced and gains temporal depth
```

The first is structurally state-dependent; the second is episodically
generated. Both are real forms of practical determination, but neither should
be made the universal model of the other.

This is an Organon reconstruction. Vasubandhu’s explicit claims concern
present possession during concentration or Path, its absence when emerged,
and the conditional temporal possession of a middle person’s avijñapti.

**Former Philosophical Translation.**
> Mind-following restraint exists presently only with its corresponding
> Consciousness: meditation restraint while concentration is occurring, and
> Pure restraint while the noble Path is occurring. A person
> established in neither restraint nor non-restraint has no necessary
> avijñapti-system, yet a particular deed may produce an occasional
> non-manifest determination. In its first moment that determination is
> present; afterward it is possessed as both present and past.

The position of the `madhyastha` lets us distinguish state-dependent
restraint from the karmic determination of a particular occasion.

## 10. OWL++ Seed

```text
Class: Restraint
Class: NonRestraint
Class: MeditationBornRestraint
Class: PureRestraint
Class: Concentration
Class: NoblePath
Class: ConcentratedPractitioner
Class: NoblePathPractitioner
Class: EmergedPractitioner
Class: MiddlePositionPerson
Class: OccasionalAvijnapti
Class: PresentAvijnapti
Class: PastAvijnapti
Class: PresentMode
Class: PastMode
Class: FirstMoment
Class: SubsequentMoment
Class: NonAbandonment
Class: EstablishedPracticalSystem
Class: KarmicEpisode

ObjectProperty: endowedWith
ObjectProperty: actuallyEnteredInto
ObjectProperty: followsConsciousness
ObjectProperty: hasTemporalMode
ObjectProperty: occursAt
ObjectProperty: conditionedBy
ObjectProperty: establishedIn
ObjectProperty: producedBy

ConcentratedPractitioner SubClassOf
    actuallyEnteredInto some Concentration

NoblePathPractitioner SubClassOf
    actuallyEnteredInto some NoblePath

MiddlePositionPerson SubClassOf
    not (establishedIn some Restraint)
MiddlePositionPerson SubClassOf
    not (establishedIn some NonRestraint)

OccasionalAvijnapti SubClassOf KarmicEpisode

Rule: PresentMeditationRestraint
    ConcentratedPractitioner(?p)
    and actuallyEnteredInto(?p, Concentration)
    -> endowedWith(?p, PresentAvijnapti)

Rule: PresentPureRestraint
    NoblePathPractitioner(?p)
    and actuallyEnteredInto(?p, NoblePath)
    -> endowedWith(?p, PresentAvijnapti)

Rule: OccasionalAvijnaptiFirstMoment
    MiddlePositionPerson(?p)
    and endowedWith(?p, OccasionalAvijnapti)
    and occursAt(OccasionalAvijnapti, FirstMoment)
    -> hasTemporalMode(OccasionalAvijnapti, PresentMode)

Rule: OccasionalAvijnaptiAfterFirstMoment
    MiddlePositionPerson(?p)
    and endowedWith(?p, OccasionalAvijnapti)
    and occursAt(OccasionalAvijnapti, SubsequentMoment)
    -> hasTemporalMode(OccasionalAvijnapti, PresentMode)
    and hasTemporalMode(OccasionalAvijnapti, PastMode)

Constraint: MiddlePositionDoesNotRequireAvijnapti
    MiddlePositionPerson
    may possess no OccasionalAvijnapti

Constraint: EmergenceExcludesPresentMindFollowingRestraint
    EmergedPractitioner
    is not presently endowedWith
    the corresponding MeditationBornRestraint
    or PureRestraint

Constraint: EpisodeDoesNotEstablishSystem
    possession of OccasionalAvijnapti
    does not by itself imply
    establishment in Restraint or NonRestraint
```

The formal seed distinguishes a comprehensive practical status from an
occasional karmic episode and records the present-state dependence of the two
mind-following restraints.
