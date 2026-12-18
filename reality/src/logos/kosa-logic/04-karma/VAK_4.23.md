# VAK_4.23 — Possession of Manifest Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
विज्ञप्त्या तु पुनः सर्वे कुर्वन्तो मध्ययान्विताः ।
अतीतया क्षणादूर्ध्वमात्यागान्नास्त्यजातया ॥ ४.२३ ॥
```

## 2. Sanskrit (IAST)

```iast
vijñaptyā tu punaḥ sarve kurvanto madhyayānvitāḥ /
atītayā kṣaṇād ūrdhvam ātyāgān nāsty ajātayā // 4.23 //
```



The preceding Bhāṣya explicitly closes the avijñapti topic. `Tu punaḥ`, “but
now, in turn,” therefore marks a real transition back to the temporal
possession of `vijñapti`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vijñaptyā` | instrumental feminine singular | with disclosure; with vijñapti |
| `tu` | adversative/transition particle | but; now in contrast |
| `punaḥ` | adverb | again; in turn; now returning to |
| `sarve` | nominative masculine plural | all [three practical classes] |
| `kurvantaḥ` | nominative masculine plural present participle of `kṛ` | producing; while acting |
| `madhyayā` | instrumental feminine singular | with the middle temporal mode, the present |
| `anvitāḥ` | nominative masculine plural | endowed with; connected with |
| `atītayā` | instrumental feminine singular | with past [vijñapti] |
| `kṣaṇāt` | ablative singular | from the [first] moment |
| `ūrdhvam` | adverb | afterward; subsequently |
| `ā tyāgāt` | preposition `ā` with ablative singular | until abandonment |
| `na asti` | negated existential construction | there is not; no one possesses |
| `ajātayā` | instrumental feminine singular | with not-yet-arisen, future [vijñapti] |


**Word division (verse order).** `vijñaptyā tu punaḥ sarve kurvantaḥ madhyayā anvitāḥ / atītayā kṣaṇāt ūrdhvam ā tyāgāt na asti ajātayā //`

**`tu punaḥ`**

The two particles jointly carry the transition:

```text
tu
    contrast with the preceding avijñapti analysis

punaḥ
    return to vijñapti in its turn
```

The phrase is modest grammatically but structurally decisive.

**`sarve`**

The Bhāṣya identifies “all” as the three practical positions already
distinguished:

```text
one established in restraint
one established in non-restraint
one established in neither
```

The temporal rule for disclosure applies irrespective of standing ethical
status.

**`madhyā`**

As in VAK 4.21, the present is the middle of past and future. Thus
`madhyayā anvitaḥ` means endowed with vijñapti in its present temporal mode.

**`ajāta`**

“Not yet arisen” functions as the future temporal determination. The Bhāṣya
restates it with `anāgata`, future, and categorically denies possession of
future vijñapti.

```text
# tokens: vijñaptyā tu punaḥ sarve kurvantaḥ madhyayā anvitāḥ atītayā kṣaṇāt ūrdhvam ā tyāgāt na asti ajātayā
```

## 4. Grammar

**Present production and possession**

```text
sarve kurvantaḥ
vijñaptyā madhyayā anvitāḥ
```

> All, while producing [disclosure], are endowed with present vijñapti.

The Bhāṣya supplies an exact coextension:

```text
yāvat vijñaptiṃ kurvanti tāvat
    for as long as they produce the vijñapti,
    for that long they possess it as present
```

**Possession after the first moment**

```text
atītayā [vijñaptyā anvitāḥ]
kṣaṇāt ūrdhvam
ā tyāgāt
```

> After the first moment, until abandonment, they are also endowed with past
> vijñapti.

The Bhāṣya resolves the implicit moment as `prathamāt kṣaṇāt`, the first
moment.

**Categorical denial of future possession**

```text
na asti ajātayā [vijñaptyā samanvāgataḥ]
```

> There is no one endowed with future vijñapti.

This is a rule about `samanvāgama`, technical possession. It does not deny
that future actions may later be performed; it denies that their not-yet-
arisen disclosure is presently possessed as vijñapti.

The object changes at *vijñaptyā*. Read *madhyayā* temporally. The limit on the past clause carries forward to 4.24, which narrows the general rule for past possession.

```nltk-fcfg
% start S
# tokens: vijñaptyā tu punaḥ sarve kurvantaḥ madhyayā anvitāḥ atītayā kṣaṇāt ūrdhvam ā tyāgāt na asti ajātayā
S[SEM=<(?present & ?past & ?limit)>] -> PRESENT[SEM=?present] PAST[SEM=?past] LIMIT[SEM=?limit]
PRESENT[SEM=<(Has(?acting,?disclosure,?present))>] -> DISCLOSURE[CASE=ins, NUM=sg, SEM=?disclosure] TURN[FORM=particle] AGAIN[FORM=adverb] ALL[CASE=nom, NUM=pl] ACTING[CASE=nom, NUM=pl, SEM=?acting] MIDDLE[CASE=ins, NUM=sg, SEM=?present] ENDOWED[CASE=nom, NUM=pl]
DISCLOSURE[CASE=ins, NUM=sg, SEM=<disclosure>] -> 'vijñaptyā'
TURN[FORM=particle] -> 'tu'
AGAIN[FORM=adverb] -> 'punaḥ'
ALL[CASE=nom, NUM=pl] -> 'sarve'
ACTING[CASE=nom, NUM=pl, SEM=<acting>] -> 'kurvantaḥ'
MIDDLE[CASE=ins, NUM=sg, SEM=<present>] -> 'madhyayā'
ENDOWED[CASE=nom, NUM=pl] -> 'anvitāḥ'
PAST[SEM=<(Has(?later,disclosure,?past))>] -> BEFORE[CASE=ins, NUM=sg, SEM=?past] MOMENT[CASE=abl, NUM=sg] LATER[FORM=adverb, SEM=?later] UNTIL[FORM=particle] LOSS[CASE=abl, NUM=sg]
BEFORE[CASE=ins, NUM=sg, SEM=<past>] -> 'atītayā'
MOMENT[CASE=abl, NUM=sg] -> 'kṣaṇāt'
LATER[FORM=adverb, SEM=<later>] -> 'ūrdhvam'
UNTIL[FORM=particle] -> 'ā'
LOSS[CASE=abl, NUM=sg] -> 'tyāgāt'
LIMIT[SEM=<(-exists x.Has(x,disclosure,?future))>] -> NEG[FORM=particle] IS[FORM=finite] UNBORN[CASE=ins, NUM=sg, SEM=?future]
NEG[FORM=particle] -> 'na'
IS[FORM=finite] -> 'asti'
UNBORN[CASE=ins, NUM=sg, SEM=<future>] -> 'ajātayā'
```

```nltk-dep
'anvitāḥ' -> 'vijñaptyā' | 'tu' | 'punaḥ' | 'sarve' | 'kurvantaḥ' | 'madhyayā' | 'atītayā' | 'asti'
'atītayā' -> 'kṣaṇāt' | 'ūrdhvam' | 'ā' | 'tyāgāt'
'asti' -> 'na' | 'ajātayā'
```

## 5. Translation

### Literal Translation
> But now, with vijñapti in turn: all who are acting are endowed with it as
> present. After the first moment, until abandonment, they are also endowed
> with it as past. No one is endowed with future vijñapti.

### Bhāṣya-informed study translation

> All who act possess disclosure as present while they perform it; after its
> first moment, until abandonment, they also possess it as past. No
> one possesses future disclosure.

## 6. Philosophical Translation

> But now, with vijñapti in turn: all who are acting are endowed with it as present. After the first moment, until abandonment, they are also endowed with it as past. No one is endowed with future vijñapti.

## 7. Technical Vocabulary

**`vijñapti`**

`Vijñapti` is bodily or verbal action insofar as it manifests, indicates, or
makes the act known. The present verse treats not its ethical content but the
temporal modes in which the agent is technically endowed with it.

**Actual production**

Present possession is coextensive with doing:

```text
action is being manifestly produced
    → present vijñapti is possessed

production has ceased
    → that occurrence is no longer present vijñapti
```

**Past vijñapti**

After the first moment, the prior manifest occurrence is possessed as past.
This supplies the return from current expression into the temporal history of
the agent’s action.

**No future possession**

No agent possesses a future vijñapti because disclosure requires actual
arising. This distinguishes a presently operative disposition or projected
possibility from an action that has become manifest.

**`ā tyāgāt`**

The preposition `ā` with ablative `tyāgāt` gives the endpoint: until
abandonment. This differs in wording from `atyāgāt`, “because of
non-abandonment,” in 4.19, though both limit possession to a period in
which abandonment has not occurred.

**Transition marker**

The sequence is explicit:

```text
avijñaptyadhikāraḥ samāptaḥ
    the avijñapti topic is complete

vijñaptyā tu punaḥ
    but now, vijñapti again in its turn
```

This is the textual basis for recognizing the return, though the Wheel and its
reciprocation belong to the Organon interpretation.

## 8. Logical Determination

**Temporal grammar of disclosure**

```text
actual production
    → present vijñapti

completed preceding moment
    → past vijñapti

not-yet-arisen action
    → no future vijñapti possession
```

Manifestation is therefore indexed to actual expression.

**Universal across practical status**

```text
restraint bearer
non-restraint bearer
middle-position person
    ↓
same temporal rule while producing vijñapti
```

Standing ethical classification affects the quality and wider karmic context
of action, but not this basic temporal form of disclosure.

**Reciprocation is not temporal symmetry**

The return from avijñapti to vijñapti does not make their temporal ranges
identical:

```text
some avijñapti
    can be possessed across past, present, and future

vijñapti
    present during production
    past after production
    never possessed as future
```

Semantic reciprocity preserves rather than erases this difference.

**Manifestation requires actuality**

```text
future possibility of action
    ≠
future vijñapti presently possessed
```

The predicate `vijñapti` becomes valid only with the act’s manifest arising.

The sample acting and later cases concern one retained wholesome disclosure. The middle person is included among possible actors. Future possession of another mode in 4.20 cannot be transferred here.

```nltk-sem
present : Has(acting,disclosure,present)
past : Has(later,disclosure,past)
limit : -exists x.Has(x,disclosure,future)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Has(acting,disclosure,present)) & (Has(later,disclosure,past)) & (-exists x.Has(x,disclosure,future))

# THEORY middle_acts
# EXPECT middle_acts T
Middle(acting) & Has(acting,disclosure,present)

# THEORY same_future
# EXPECT same_future F
all x.(Has(x,continuity,future) -> Has(x,disclosure,future))
```

```nltk-valuation
acting => acting_d
disclosure => disclosure_d
present => present_d
later => later_d
past => past_d
meditator => meditator_d
continuity => continuity_d
future => future_d
Has => {(acting_d,disclosure_d,present_d), (later_d,disclosure_d,past_d), (meditator_d,continuity_d,future_d)}
Middle => {acting_d}
```

## 9. Interpretive Note

**Translation note.** The identification of “all,” the exact duration of present possession, and the
universal force of the final denial are supplied by the Bhāṣya.

**The return to vijñapti**

The textual movement now exhibits the Wheel’s dyadic plane with unusual
clarity:

```text
vijñapti
    manifest act
        ↓
avijñapti
    non-manifest persistence and efficacy
        ↓
vijñapti again
    disclosure newly determined through the contrast
```

The final term is not a return to the untouched starting point. After the
analysis of avijñapti, vijñapti can no longer be mistaken for the whole act.
It is now known as the manifest Aspect of a practical determination whose
effects, possession, and continuity can exceed immediate expression.

Likewise, avijñapti cannot be understood without returning to vijñapti. Its
non-manifest determination is produced through action, attributed to an agent,
and made intelligible through the manifest pole it negates. Each term sends
semantic determination back into the other.

**The dyadic plane of the Wheel**

The reciprocation can be stated exactly:

```text
vijñapti → avijñapti
    disclosure posits a determination
    that persists beyond disclosure

avijñapti → vijñapti
    persistence returns to disclosure
    as its ground, expression, and possible renewal
```

This is not alternation between two independent objects. The Wheel is the
relation that lets either pole be semantically traversed into the other. Each
is an Aspect because each contains the reference to its contrary within its
own determination.

The privative `a-` is therefore productive. It negates manifestness while
preserving action-determination. The return removes the temptation to make
avijñapti a transcendent hidden thing: its truth must be expressible back in
the field of vijñapti.

**Reciprocation preserves asymmetry**

A dialectical return is not a flattening symmetry. VAK 4.23 draws a strict
temporal boundary around disclosure. Future vijñapti cannot be possessed;
disclosure must actually arise. Some forms of avijñapti, however, have a
future temporal range.

The terms reciprocate semantically precisely because they contribute
different determinations:

```text
vijñapti contributes
    actuality of expression

avijñapti contributes
    continuity beyond expression

their reciprocal unity contributes
    determinate action through time
```

Without vijñapti, the analysis loses actual expression. Without avijñapti, it
loses instituted persistence. Without their return into one another, it loses
the practical act as a complete movement.

**Paramārthika dyads**

At the Organon level, this provides a model for arranging the Paramārthika
Principles as dyadic oppositions. A Principle differentiates itself into
opposed Aspects; semantic movement can pass from either Aspect to the other;
and the Wheel holds their opposition as one reciprocating plane.

```text
Principle
    → positive Aspect
    → privative or counter-Aspect
    → return through reciprocal determination
```

The pair is not exhaustive because it names two objects. It is complete when
the movement between the terms has been constructed. This is the Ideal Copula
as Wheel: not static identity, but reversible determination preserving the
difference of its poles.

This is our Organon synthesis. Vasubandhu explicitly supplies the structural
return to vijñapti and its temporal possession-rule; he does not formulate the
Paramārthika Wheel in these terms.

**Former Philosophical Translation.**
> Disclosure belongs to the present only in its actual production. Once a
> moment of that production has passed, the action is also possessed under the
> determination of pastness, until abandonment. But
> disclosure cannot be possessed in advance as future disclosure: what
> has not yet arisen may be intended or otherwise conditioned, but it is not
> yet `vijñapti` as an actually expressed bodily or verbal act.

This states the temporal asymmetry of vijñapti without importing the Organon
Wheel into the source translation.

## 10. OWL++ Seed

```text
Class: Vijnapti
Class: Avijnapti
Class: ManifestAction
Class: NonManifestAction
Class: ActingAgent
Class: RestraintBearer
Class: NonRestraintBearer
Class: MiddlePositionPerson
Class: PresentVijnapti
Class: PastVijnapti
Class: FutureVijnapti
Class: PresentMode
Class: PastMode
Class: FutureMode
Class: ActualProduction
Class: NonAbandonment
Class: ReciprocalDetermination
Class: DyadicPlane

ObjectProperty: endowedWith
ObjectProperty: producedDuring
ObjectProperty: hasTemporalMode
ObjectProperty: conditionedBy
ObjectProperty: semanticallyReturnsTo
ObjectProperty: reciprocallyDetermines
ObjectProperty: formsPlaneWith

Vijnapti SubClassOf ManifestAction
Avijnapti SubClassOf NonManifestAction

PresentVijnapti SubClassOf Vijnapti
PresentVijnapti SubClassOf
    hasTemporalMode some PresentMode

PastVijnapti SubClassOf Vijnapti
PastVijnapti SubClassOf
    hasTemporalMode some PastMode

Rule: PresentVijnaptiDuringProduction
    ActingAgent(?p)
    and ActualProduction(?a)
    and producedDuring(?a, ?p)
    -> endowedWith(?p, PresentVijnapti)

Rule: PastVijnaptiAfterFirstMoment
    ActingAgent(?p)
    and endowedWith(?p, PresentVijnapti)
    and NonAbandonment(?n)
    -> endowedWith(?p, PastVijnapti)

Constraint: NoFutureVijnaptiPossession
    no ActingAgent
    is presently endowedWith FutureVijnapti

Constraint: PracticalStatusDoesNotAlterManifestTemporalRule
    RestraintBearer,
    NonRestraintBearer,
    and MiddlePositionPerson
    each follow the same rule of present production
    and past possession of Vijnapti

OrganonRule: DyadicReciprocation
    Vijnapti(?v)
    and Avijnapti(?a)
    -> reciprocallyDetermines(?v, ?a)
    and reciprocallyDetermines(?a, ?v)
    and formsPlaneWith(?v, ?a)

Constraint: ReciprocationPreservesDifference
    reciprocallyDetermines(Vijnapti, Avijnapti)
    does not imply
    Vijnapti = Avijnapti
```

The final Organon rule formalizes the Wheel’s semantic plane separately from
the source-level temporal rules. Reciprocation makes the passage between the
two Aspects reversible without making them identical.
