# VAK_5.06 — Who Abandons What, and How

## 1. Sanskrit (Devanāgarī)

```sanskrit
भवाग्रजाः क्षान्तिवध्या दृग्घेया एव शेषजाः ।
दृग्भावनाभ्यामक्षान्तिवध्या भावनयैव तु ॥ ५.६ ॥
```

## 2. Sanskrit (IAST)

```text
bhavāgrajāḥ kṣāntivadhyā dṛggheyā eva śeṣajāḥ |
dṛgbhāvanābhyām akṣāntivadhyā bhāvanayaiva tu || 5.6 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| bhavāgra-jāḥ | compound adjective; masculine; nominative plural | born at the summit of existence |
| kṣānti-vadhyāḥ | compound adjective; masculine; nominative plural | counteracted by Acceptance |
| dṛg-heyāḥ | compound adjective; masculine; nominative plural | to be abandoned through Seeing |
| eva | indeclinable | through Seeing alone |
| śeṣa-jāḥ | compound adjective; masculine; nominative plural | born on the remaining levels |
| dṛg-bhāvanābhyām | coordinative compound; feminine; instrumental dual | through Seeing and Cultivation, distributed by practitioner |
| a-kṣānti-vadhyāḥ | privative compound adjective; masculine; nominative plural | not counteracted by Acceptance |
| bhāvanayā | noun; feminine; instrumental singular (lemma: bhāvanā) | through Cultivation |
| eva | indeclinable | through Cultivation alone |
| tu | indeclinable | contrasts the final class |

Sandhi and word division: *dṛggheyā* = *dṛg-heyāḥ*;
*dṛgbhāvanābhyām* = *dṛg-bhāvanābhyām*; *bhāvanayaiva* =
*bhāvanayā eva*. The first *eva* restricts seeing at the summit; the second
restricts cultivation for the class not counteracted by Acceptance.

The Bhāṣya interprets `akṣāntivadhya` positively as `jñānavadhya`, counteracted
by Knowing. Here *kṣānti* is Acceptance in the sequence of the Path.

```text
# tokens: bhavāgra-jāḥ kṣānti-vadhyāḥ dṛg-heyāḥ eva śeṣa-jāḥ dṛg-bhāvanābhyām a-kṣānti-vadhyāḥ bhāvanayā eva tu
```

## 4. Grammar

Read *bhavāgra-jāḥ* and *kṣānti-vadhyāḥ* together. The first says where the
anuśayas arise, the second what counteracts them. Only with both
qualifications in place does *eva* restrict the means to Seeing.

At *śeṣa-jāḥ* the level changes. The Bhāṣya says *kṣāntivadhyā iti vartate*,
“counteracted by Acceptance carries over.” The instrumental dual
*dṛg-bhāvanābhyām* gives two means. Whose Seeing? Whose Cultivation? The
prose supplies the genitives *āryāṇām* and *pṛthagjanānām*.

Finally *a-* negates *kṣānti-vadhyāḥ*. Separate *bhāvanayaiva* into
*bhāvanayā eva*. The instrumental is singular again.

```nltk-fcfg
% start S
# tokens: bhavāgra-jāḥ kṣānti-vadhyāḥ dṛg-heyāḥ eva śeṣa-jāḥ dṛg-bhāvanābhyām a-kṣānti-vadhyāḥ bhāvanayā eva tu
S[SEM=<(?a & ?b & ?c)>] -> TOP[NUM=?n,SEM=?a] REMAINING[NUM=?n,SEM=?b] CONTRAST[NUM=?n,SEM=?c]
TOP[NUM=?n,SEM=<Only(?l,?c,?m)>] -> LEVEL[NUM=?n,SEM=?l] CLASS[NUM=?n,POL=pos,SEM=?c] METHOD[NUM=?n,SEM=?m] ONLY
REMAINING[NUM=?n,SEM=<(ClassAt(?l,acceptance) & ?b)>] -> LEVEL[NUM=?n,SEM=?l] BOTH[CASE=ins,NUM=du,SEM=?b]
CONTRAST[NUM=?n,SEM=<Only(every_level,?c,?m)>] -> CLASS[NUM=?n,POL=neg,SEM=?c] MEANS[CASE=ins,NUM=sg,SEM=?m] ONLY BUT
LEVEL[NUM=pl,SEM=<summit>] -> 'bhavāgra-jāḥ'
CLASS[NUM=pl,POL=pos,SEM=<acceptance>] -> 'kṣānti-vadhyāḥ'
METHOD[NUM=pl,SEM=<seeing>] -> 'dṛg-heyāḥ'
ONLY -> 'eva'
LEVEL[NUM=pl,SEM=<lower>] -> 'śeṣa-jāḥ'
BOTH[CASE=ins,NUM=du,SEM=<(Allows(lower,seeing) & Allows(lower,cultivation))>] -> 'dṛg-bhāvanābhyām'
CLASS[NUM=pl,POL=neg,SEM=<other>] -> 'a-kṣānti-vadhyāḥ'
MEANS[CASE=ins,NUM=sg,SEM=<cultivation>] -> 'bhāvanayā'
BUT -> 'tu'
```

```nltk-dep
'dṛg-heyāḥ' -> 'bhavāgra-jāḥ' | 'eva' | 'dṛg-bhāvanābhyām' | 'bhāvanayā'
'bhavāgra-jāḥ' -> 'kṣānti-vadhyāḥ'
'dṛg-bhāvanābhyām' -> 'śeṣa-jāḥ'
'bhāvanayā' -> 'a-kṣānti-vadhyāḥ' | 'eva' | 'tu'
```

## 5. Translation

### Literal Translation

> Those born at the summit of existence and counteracted by Acceptance are to
> be abandoned through Seeing alone. Those born on the remaining levels,
> through Seeing and Cultivation. Those beyond the reach of Acceptance,
> however, through Cultivation alone.

### Bhāṣya-informed study translation

> At the summit of existence, anuśayas counteracted by Acceptance are to be
> abandoned through Seeing alone. On the remaining levels, noble practitioners
> abandon such anuśayas through Seeing and ordinary persons through
> Cultivation. Those beyond the reach of Acceptance are to be abandoned
> through Cultivation alone.

## 6. Philosophical Translation

> An affliction does not carry its method of removal as an isolated intrinsic
> label. The valid counteraction depends upon where it operates, what kind of
> Path-capacity opposes it, and the attained condition of the practitioner.
> At the summit of conditioned existence, the relevant kṣānti-counteracted
> anuśayas yield only to seeing. On lower levels, the same counteragent-class
> is seeing-abandoned for one who has entered noble seeing but
> cultivation-abandoned for an ordinary practitioner. Knowledge-counteracted
> anuśayas require cultivation for both. The Path is thus adequate negation:
> its operation must be indexed to the determination and to the agent capable
> of realizing its removal.

The verse changes a static classification into a contextual rule:

```text
same broad affliction-class
    + different level or practitioner-state
    → different valid mode of abandonment
```

## 7. Technical Vocabulary

**`Bhavāgra` — summit of existence**

The highest level of conditioned existence. Its refinement does not place it
beyond `bhava`; it remains a level at which anuśayas require determinate
counteraction.

**`Bhūmi` — level or ground**

The Bhāṣya expands `bhavāgraja` as born on the `bhavāgra-bhūmi` and contrasts
it with the remaining levels. Here level is an operative coordinate in the
abandonment rule.

**`Kṣānti` — Acceptance**

It occurs here within `dharmajñānakṣānti` and `anvayajñānakṣānti`. Ordinary
“patience” is inadequate. The term names a determinate Path-capacity related
to truth-seeing; its full technical structure belongs to the later Path
analysis.

**`Kṣāntivadhya` and `jñānavadhya`**

`Vadhya` classifies an anuśaya by the counteragent capable of striking it
down. The Bhāṣya contrasts what is counteracted by kṣānti with what is
counteracted by Knowing.

**`Heya` — to be abandoned**

Where `vadhya` indexes the counteragent, `heya` indexes the corresponding mode
of removal: through seeing or cultivation. Their distinction prevents the
counteragent and the achieved abandonment from being collapsed.

**`Ārya` — noble practitioner**

For an ārya, the relevant kṣānti-counteracted anuśayas of the remaining levels
are abandoned through seeing.

**`Pṛthagjana` — ordinary person**

For a pṛthagjana, corresponding lower-level anuśayas may be abandoned through
cultivation rather than noble seeing.

**`Bāhyaka` — outsider**

The appended controversy concerns whether non-Buddhist practitioners can
abandon what is formally called seeing-abandonable. This is a polemical
classification, distinct from the neutral sense of `pṛthagjana`.

## 8. Logical Determination

Hold the lower level and the kind of affliction fixed. Change only the
practitioner. For an anuśaya counteracted by Acceptance, the noble
practitioner abandons it through Seeing and the ordinary person through
Cultivation. Giving both means to each person would lose the force of the
two genitives.

At the summit, Acceptance requires Seeing alone. Where Knowing is the
counteragent, both groups require Cultivation on every level.

The closing dispute turns on time. A view arises in someone formerly free of
sensual attachment. Had it persisted all along, or did the person fall away
just then? The occurrence alone cannot decide. The Vaibhāṣikas take the
second reading.

```nltk-sem
top : Only(summit,acceptance,seeing)
remaining : (ClassAt(lower,acceptance) & Allows(lower,seeing) & Allows(lower,cultivation))
contrast : Only(every_level,other,cultivation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Only(summit,acceptance,seeing) & ClassAt(lower,acceptance) & Allows(lower,seeing) & Allows(lower,cultivation) & Only(every_level,other,cultivation))

# THEORY distribution
# EXPECT distribution T
Route(noble,lower,acceptance,seeing) & Route(ordinary,lower,acceptance,cultivation)

# THEORY both_each
# EXPECT both_each F
all x.(Person(x) -> (Route(x,lower,acceptance,seeing) & Route(x,lower,acceptance,cultivation)))

# THEORY summit
# EXPECT summit T
all x.all y.(Route(x,summit,acceptance,y) -> (y = seeing))

# THEORY every_level
# EXPECT every_level T
all x.all y.((Person(x) & Level(y)) -> Route(x,y,other,cultivation))

# THEORY same_person
# EXPECT same_person F
exists x.(Route(x,lower,acceptance,seeing) & Route(x,lower,acceptance,cultivation))
```

```nltk-valuation
acceptance => acceptance
cultivation => cultivation
every_level => every_level
lower => lower
noble => noble
ordinary => ordinary
other => other
seeing => seeing
summit => summit
Only => {(summit,acceptance,seeing), (every_level,other,cultivation)}
ClassAt => {(lower,acceptance)}
Allows => {(lower,seeing), (lower,cultivation)}
Person => {noble, ordinary}
Level => {summit, lower}
Route => {(noble,summit,acceptance,seeing), (noble,lower,acceptance,seeing), (ordinary,lower,acceptance,cultivation), (noble,summit,other,cultivation), (ordinary,summit,other,cultivation), (noble,lower,other,cultivation), (ordinary,lower,other,cultivation)}
```

## 9. Interpretive Note

VAK 5.06 brings the Subject into the Path matrix without turning it into an
abstract subject-pole. Practitioner-status is not an external metadata field
attached to an otherwise finished correction rule. It determines which
counteraction can actually be realized as abandonment.

```text
affliction
    does not by itself determine its correction

affliction-in-a-level
    related to a counteragent
    for a determinately formed practitioner
    → valid abandonment operation
```

This is an important manifestation of the Middle we have begun to identify.
The objective display includes the level and Support of the
anuśaya; the Subject inheres as a specifically developed capacity to see or
cultivate. The Path-operation is the unity in which those determinations meet
and the affliction can actually be overcome.

The Absolute Concept must not be inserted as an unexplained additional term
inside Vasubandhu's classification. Its Interpretation appears in the form of
the result: the correction is adequate only when the whole relation—level,
Support, counteragent, and practitioner—determines itself as an executable
transformation.

Thus VAK 5.06 adds a decisive implementation principle:

```text
a correction is not valid merely because
it matches an abstract error-type

it must also be realizable
from the achieved state of the agent
```

This is Organon reconstruction. The textual basis is the Bhāṣya's explicit
distribution of abandonment by level, counteragent, and practitioner-status.

## 10. OWL++ Seed

```ttl
vak:VAK_5_06 a vak:Karika ;
    rdfs:label "VAK 5.06" ;
    vak:continues vak:VAK_5_05 ;
    vak:hasTopic vak:ContextualAbandonmentRule .

vak:ContextualAbandonmentRule a vak:TransformationRule ;
    vak:indexedBy vak:AnusayaType,
                  vak:Level,
                  vak:CounteragentClass,
                  vak:PractitionerStatus ;
    vak:determines vak:AbandonmentMode .

vak:BhavagraKsantiCounteractedCase
    vak:hasLevel vak:Bhavagra ;
    vak:hasCounteragent vak:AnvayaKnowledgeKsanti ;
    vak:hasAbandonmentMode vak:SeeingOnly .

vak:RemainingLevelAryaCase
    vak:hasLevelClass vak:RemainingLevels ;
    vak:hasCounteragentClass vak:KsantiCounteracted ;
    vak:forPractitioner vak:Arya ;
    vak:hasAbandonmentMode vak:SeeingAbandonment .

vak:RemainingLevelPrthagjanaCase
    vak:hasLevelClass vak:RemainingLevels ;
    vak:hasCounteragentClass vak:KsantiCounteracted ;
    vak:forPractitioner vak:Prthagjana ;
    vak:hasAbandonmentMode vak:CultivationAbandonment .

vak:KnowledgeCounteractedCase
    vak:appliesOn vak:EveryLevel ;
    vak:appliesToPractitioner vak:Arya,
                              vak:Prthagjana ;
    vak:hasAbandonmentMode vak:CultivationOnly .
```

The practitioner-specific branches are represented as separate cases so that
status and abandonment mode cannot be cross-paired accidentally.
