# VAK_4.22 — Contrary Action Within an Established Standing

## 1. Sanskrit (Devanāgarī)

```sanskrit
असंवरस्थः शुभयाशुभया संवरे स्थितः ।
अविज्ञप्त्यान्वितो यावत् प्रसादक्लेशवेगवान् ॥ ४.२२ ॥
```

## 2. Sanskrit (IAST)

```iast
asaṃvarasthaḥ śubhayāśubhayā saṃvare sthitaḥ /
avijñaptyānvito yāvat prasādakleśavegavān // 4.22 //
```



The syntax distributes the two instrumental adjectives across two subjects.
The Bhāṣya confirms the respective pairing: wholesome avijñapti belongs to
the non-restraint bearer’s contrary episode, and unwholesome avijñapti to the
restraint bearer’s contrary episode.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `asaṃvarasthaḥ` | nominative masculine singular compound | one established in non-restraint |
| `śubhayā` | instrumental feminine singular | with wholesome [avijñapti] |
| `aśubhayā` | instrumental feminine singular | with unwholesome [avijñapti] |
| `saṃvare sthitaḥ` | locative plus nominative masculine singular participle | one established in restraint |
| `avijñaptyā` | instrumental feminine singular | with avijñapti |
| `anvitaḥ` | nominative masculine singular | endowed with; connected with |
| `yāvat` | relative adverb | for as long as |
| `prasāda` | compound member | serene clarity, confidence, or faith |
| `kleśa` | compound member | defilement; affliction |
| `vegavān` | nominative masculine singular possessive adjective | possessing force, momentum, or intensity |


**Word division (verse order).** `asaṃvara-sthaḥ śubhayā aśubhayā saṃvare sthitaḥ / avijñaptyā anvitaḥ yāvat prasāda-kleśa-vega-vān //`

**`śubha` and `aśubha`**

The verse uses the broad evaluative pair wholesome/unwholesome. The Bhāṣya’s
prose restates it as `kuśala` and `akuśala`. The point is ethical opposition
between the bearer’s established status and the occasional avijñapti.

**`prasāda`**

`Prasāda` combines clarity, serene confidence, and faith. Here it is not mere
assent to a proposition. It is a wholesome affective-cognitive force capable
of generating praise, reverence, and related action.

**`kleśa`**

`Kleśa` is a defilement or affliction. In this verse it supplies the force by
which one established in restraint can nevertheless generate an unwholesome
action-trace.

**`vega`**

```text
vega
    force
    momentum
    intensity
    powerful impulse
```

The duration of the contrary avijñapti follows the duration of its generating
force.

```text
# tokens: asaṃvara-sthaḥ śubhayā aśubhayā saṃvare sthitaḥ avijñaptyā anvitaḥ yāvat prasāda-kleśa-vega-vān
```

## 4. Grammar

**First distributed construction**

```text
asaṃvara-sthaḥ
śubhayā avijñaptyā anvitaḥ
```

> One established in non-restraint is endowed with wholesome avijñapti.

The Bhāṣya gives praise and reverence as examples of acts produced by a strong
movement of `prasāda`.

**Second distributed construction**

```text
saṃvare sthitaḥ
aśubhayā avijñaptyā anvitaḥ
```

> One established in restraint is endowed with unwholesome avijñapti.

The Bhāṣya gives killing, binding, and striking as examples of actions
produced by a powerful defilement.

**Duration clause**

```text
yāvat prasāda-kleśa-vega-vān
```

The compound is distributed correspondingly:

```text
wholesome contrary avijñapti
    lasts while the force of prasāda continues

unwholesome contrary avijñapti
    lasts while the force of kleśa continues
```

The standing restraint or non-restraint has its own acquisition and
abandonment conditions. This duration clause governs the occasional contrary
avijñapti, not the entire established system.

**Temporal possession**

The Bhāṣya adds the temporal rule:

```text
first moment
    present avijñapti only

later moments
    present and past avijñapti
```

This is commentary, not wording contained in the kārikā itself.

The reversed ethical terms share the instrumental *avijñaptyā*. The prose pairs confidence with the first case and affliction with the second. The opening question reads *vijñaptyā*, a discrepancy preserved in the paired study.

```nltk-fcfg
% start S
# tokens: asaṃvara-sthaḥ śubhayā aśubhayā saṃvare sthitaḥ avijñaptyā anvitaḥ yāvat prasāda-kleśa-vega-vān
S[SEM=<(?episodes & ?duration)>] -> EPISODES[SEM=?episodes] DURATION[SEM=?duration]
EPISODES[SEM=<(Episode(?unrestrained,?good) & Episode(?restrained,?bad))>] -> UNRESTRAINED[CASE=nom, NUM=sg, SEM=?unrestrained] GOOD[CASE=ins, NUM=sg, SEM=?good] BAD[CASE=ins, NUM=sg, SEM=?bad] STANDING[CASE=loc, NUM=sg, SEM=?restrained] ESTABLISHED[CASE=nom, NUM=sg] CONTINUITY[CASE=ins, NUM=sg] HOLDS[CASE=nom, NUM=sg]
UNRESTRAINED[CASE=nom, NUM=sg, SEM=<unrestrained>] -> 'asaṃvara-sthaḥ'
GOOD[CASE=ins, NUM=sg, SEM=<good>] -> 'śubhayā'
BAD[CASE=ins, NUM=sg, SEM=<bad>] -> 'aśubhayā'
STANDING[CASE=loc, NUM=sg, SEM=<restrained>] -> 'saṃvare'
ESTABLISHED[CASE=nom, NUM=sg] -> 'sthitaḥ'
CONTINUITY[CASE=ins, NUM=sg] -> 'avijñaptyā'
HOLDS[CASE=nom, NUM=sg] -> 'anvitaḥ'
DURATION[SEM=<(LastsWith(good,?confidence) & LastsWith(bad,?affliction))>] -> WHILE[FORM=particle] FORCES[CASE=nom, NUM=sg, SEM=?confidence, SECOND=?affliction]
WHILE[FORM=particle] -> 'yāvat'
FORCES[CASE=nom, NUM=sg, SEM=<confidence>, SECOND=<affliction>] -> 'prasāda-kleśa-vega-vān'
```

```nltk-dep
'anvitaḥ' -> 'asaṃvara-sthaḥ' | 'śubhayā' | 'aśubhayā' | 'saṃvare' | 'sthitaḥ' | 'avijñaptyā' | 'prasāda-kleśa-vega-vān'
'prasāda-kleśa-vega-vān' -> 'yāvat'
```

## 5. Translation

### Literal Translation
> One established in non-restraint may be endowed with wholesome avijñapti,
> and one established in restraint with unwholesome avijñapti, for as long as
> the force of serene confidence or affliction continues.

### Bhāṣya-informed study translation

> One established in non-restraint is endowed with wholesome non-disclosing
> continuity, and one established in restraint with unwholesome non-disclosing
> continuity, for as long as the force of serene confidence or affliction continues.

## 6. Philosophical Translation

> One established in non-restraint may be endowed with wholesome avijñapti, and one established in restraint with unwholesome avijñapti, for as long as the force of serene confidence or affliction continues.

## 7. Technical Vocabulary

**Established ethical status**

```text
saṃvarastha
    established in restraint

asaṃvarastha
    established in non-restraint
```

These are standing practical classifications. Neither is a complete inventory
of every determination that can occur in the continuum.

**Contrary occasional avijñapti**

```text
non-restraint bearer
    + strong prasāda
    → wholesome avijñapti

restraint bearer
    + strong kleśa
    → unwholesome avijñapti
```

The contrary trace is real without automatically replacing the bearer’s
established classification.

**`stavavandana`**

Praise and reverence exemplify wholesome action generated within a continuum
established in non-restraint. The examples show that the standing status does
not make wholesome action impossible.

**`vadhabandhanatāḍana`**

Killing, binding, and striking exemplify unwholesome action generated within a
continuum established in restraint. A vow-system therefore does not provide
automatic immunity from grave contrary action.

**Force-dependent duration**

The occasional trace persists according to a different rule from the
established system:

```text
generating force continues
    → contrary avijñapti continues

generating force ceases
    → contrary avijñapti ceases
```

**Closure of the avijñapti topic**

After explaining the first and later temporal moments, Vasubandhu states:

```text
avijñaptyadhikāraḥ samāptaḥ
    the topic concerning avijñapti is concluded
```

VAK 4.23 therefore begins a new analysis centered upon possession of
`vijñapti`.

## 8. Logical Determination

**Standing determination and occurrent determination**

```text
standing ethical status
    ≠
ethical quality of every occurring action
```

The same continuum can simultaneously bear an established orientation and a
contrary local determination.

**Neither status is mechanically total**

```text
established in restraint
    does not imply
every possible action is wholesome

established in non-restraint
    does not imply
every possible action is unwholesome
```

This does not make the established statuses meaningless. It prevents their
conversion into exceptionless descriptions of occurrent conduct.

**Distinct conditions of persistence**

```text
established system
    persists by its own non-abandonment conditions

contrary episode
    persists through prasāda-vega or kleśa-vega
```

Coexistence does not imply identity because the two determinations have
different causal grounds and duration rules.

**Temporal articulation of the episode**

```text
moment 1
    contrary avijñapti present

later moments while force continues
    contrary avijñapti present and past
```

Thus intensity determines duration, while temporal position determines the
mode in which the trace is possessed.

In the Bhāṣya praise and striking illustrate contrary episodes. A person’s standing alone cannot determine the ethical value of every episode.

```nltk-sem
episodes : Episode(unrestrained,good) & Episode(restrained,bad)
duration : LastsWith(good,confidence) & LastsWith(bad,affliction)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Episode(unrestrained,good) & Episode(restrained,bad)) & (LastsWith(good,confidence) & LastsWith(bad,affliction))

# THEORY examples
# EXPECT examples T
Example(good,praise) & Example(bad,striking)

# THEORY standing_excludes_contrary
# EXPECT standing_excludes_contrary F
all x.(Episode(restrained,x) -> -(x = bad))
```

```nltk-valuation
unrestrained => unrestrained_d
good => good_d
restrained => restrained_d
bad => bad_d
confidence => confidence_d
affliction => affliction_d
praise => praise_d
striking => striking_d
Episode => {(unrestrained_d,good_d), (restrained_d,bad_d)}
LastsWith => {(good_d,confidence_d), (bad_d,affliction_d)}
Example => {(good_d,praise_d), (bad_d,striking_d)}
```

## 9. Interpretive Note

**Translation note.** The examples and the explicit causal language are supplied by the Bhāṣya.

**A vow is resilient, not magical**

VAK 4.22 gives a sober account of vows. To be established in restraint is to
possess a durable practical system; it is not to become incapable of contrary
action. A sufficiently powerful kleśa can cut across the standing orientation
and produce an unwholesome avijñapti.

Yet the contrary act does not by itself prove that the vow never existed. The
Bhāṣya distinguishes the duration of the force-generated episode from the
conditions governing the established restraint. This gives us the conceptual
space required for serious analysis of breach, weakening, repair, and eventual
abandonment without collapsing them into one event.

```text
vow-system
    enduring practical orientation

contrary act
    locally produced determination

their conflict
    real, but requiring further rules to determine the result
```

**Non-restraint is not a complete essence of the person**

The converse case is equally important. A person established in non-restraint
can act through powerful `prasāda` and produce wholesome avijñapti. The
standing system is ethically grave, but it does not exhaust the person’s
capacity for a contrary determination.

The Kośa therefore avoids defining the bearer as a homogeneous moral
substance. It analyzes a continuum carrying determinations of different scope,
quality, cause, and duration.

**Practical freedom appears as a cross-current**

At the Organon level, the contrary episode is a cross-current within an
established practical pipeline. The pipeline conditions what normally arises,
but does not render opposed determination logically impossible.

```text
standing rule
    structures the continuum

contrary motivating force
    produces a local opposed determination

duration of the cross-current
    follows the force that produced it
```

This is valuable for yama because genuine discipline cannot be measured by a
fantasy of uninterrupted psychological purity. It must understand how contrary
forces arise, how they persist, and when they merely cross the vow versus when
they undo it.

**The completed avijñapti movement**

The section beginning at VAK 4.13 has now moved through:

```text
three kinds of avijñapti
    restraint, non-restraint, neither

acquisition and continuing possession

mind-following and non-mind-following persistence

past, present, and future temporal modes

systematic and occasional determinations

contrary cross-currents and their duration
```

This is indeed a compact practical science of vows. It explains how a
determination is undertaken, sustained, temporally articulated, opposed, and
locally contradicted. The Bhāṣya explicitly closes the avijñapti topic here;
the next verse turns to `vijñapti`.

This synthesis is Interpretation. Vasubandhu’s explicit teaching is the
possibility and duration of contrary wholesome or unwholesome avijñapti within
an established opposite status.

**Former Philosophical Translation.**
> An established ethical orientation does not mechanically determine every
> action arising in its bearer. Non-restraint can coexist temporarily with a
> wholesome determination generated by powerful serene confidence; restraint
> can coexist temporarily with an unwholesome determination generated by a
> powerful defilement. The established system and the contrary episode remain
> distinguishable, and the episode persists only with the momentum that
> produced it.

“System” and “episode” are analytical terms. They articulate the distinction
made by the verse and Bhāṣya without replacing the source categories.

## 10. OWL++ Seed

```text
Class: EstablishedEthicalStatus
Class: RestraintStatus
Class: NonRestraintStatus
Class: RestraintBearer
Class: NonRestraintBearer
Class: OccasionalAvijnapti
Class: WholesomeAvijnapti
Class: UnwholesomeAvijnapti
Class: Prasada
Class: Defilement
Class: MotivatingForce
Class: PrasadaForce
Class: DefilementForce
Class: FirstMoment
Class: SubsequentMoment
Class: PresentMode
Class: PastMode

ObjectProperty: establishedIn
ObjectProperty: endowedWith
ObjectProperty: generatedBy
ObjectProperty: continuesWhile
ObjectProperty: hasTemporalMode
ObjectProperty: occursAt
ObjectProperty: contraryTo

RestraintStatus SubClassOf EstablishedEthicalStatus
NonRestraintStatus SubClassOf EstablishedEthicalStatus
WholesomeAvijnapti SubClassOf OccasionalAvijnapti
UnwholesomeAvijnapti SubClassOf OccasionalAvijnapti
PrasadaForce SubClassOf MotivatingForce
DefilementForce SubClassOf MotivatingForce

WholesomeAvijnapti SubClassOf
    generatedBy some PrasadaForce
WholesomeAvijnapti SubClassOf
    continuesWhile some PrasadaForce

UnwholesomeAvijnapti SubClassOf
    generatedBy some DefilementForce
UnwholesomeAvijnapti SubClassOf
    continuesWhile some DefilementForce

Rule: WholesomeCrossCurrent
    NonRestraintBearer(?p)
    and PrasadaForce(?f)
    and generatedBy(?a, ?f)
    and WholesomeAvijnapti(?a)
    -> endowedWith(?p, ?a)

Rule: UnwholesomeCrossCurrent
    RestraintBearer(?p)
    and DefilementForce(?f)
    and generatedBy(?a, ?f)
    and UnwholesomeAvijnapti(?a)
    -> endowedWith(?p, ?a)

Constraint: StatusDoesNotFixEveryEpisode
    RestraintBearer may possess UnwholesomeAvijnapti
    NonRestraintBearer may possess WholesomeAvijnapti

Constraint: CrossCurrentDoesNotAutomaticallyReplaceStatus
    possession of contrary OccasionalAvijnapti
    does not by itself imply
    abandonment of EstablishedEthicalStatus

Constraint: ForceGovernsDuration
    OccasionalAvijnapti a generatedBy MotivatingForce f
    continues only while f continues

Constraint: FirstAndLaterTemporalModes
    at FirstMoment a has PresentMode only
    at SubsequentMoment a has PresentMode and PastMode
```

The formal seed preserves the distinction among standing status, local ethical
quality, motivating force, and duration. No one feature is permitted to stand
for the whole practical continuum.
