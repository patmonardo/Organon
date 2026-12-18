# VAK_4.20 — Temporal Possession Across Three Restraints

## 1. Sanskrit (Devanāgarī)

```sanskrit
तथैवासंवरस्थोऽपि ध्यानसंवरवान् सदा ।
अतीताजातया आर्यस्तु प्रथमे नाभ्यतीतया ॥ ४.२० ॥
```

## 2. Sanskrit (IAST)

```iast
tathaivāsaṃvarastho 'pi dhyānasaṃvaravān sadā /
atītājātayā āryas tu prathame nābhyatītayā // 4.20 //
```

Padapāṭha-style separation:

```iast
tathā eva asaṃvara-sthaḥ api dhyāna-saṃvara-vān sadā /
atīta-ajātayā āryaḥ tu prathame na abhi-atītayā //
```

The compound `atītājātayā` is compressed. The Bhāṣya resolves it as possession
of past and future avijñapti. That prose explanation controls the study
translation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tathā` | adverb | in that manner; likewise |
| `eva` | emphatic particle | precisely; just |
| `asaṃvarasthaḥ` | nominative masculine singular compound | one established in non-restraint |
| `api` | particle | also |
| `dhyānasaṃvaravān` | nominative masculine singular possessive compound | one possessing meditation-born restraint |
| `sadā` | adverb | always; continually while not abandoned |
| `atītājātayā` | instrumental feminine singular compound | with past and not-yet-arisen, hence future, avijñapti |
| `āryaḥ` | nominative masculine singular | the noble person |
| `tu` | adversative particle | but; however |
| `prathame` | locative singular | in the first [moment] |
| `na` | negation | not |
| `abhyatītayā` | instrumental feminine singular | with past [avijñapti] |

**`asaṃvara`**

`Asaṃvara`, non-restraint, is not the mere absence of a vow. It is the
acquired contrary practical determination discussed in VAK 4.13. Its temporal
possession can therefore be analyzed in parallel with prātimokṣa restraint.

**`atītājāta`**

```text
atīta
    past

ajāta
    unborn
    not yet arisen
    future
```

The Bhāṣya paraphrases the expression with the dual
`atītānāgatābhyām avijñaptibhyām`, “with past and future avijñaptis.” The
translation therefore makes both temporal modes explicit.

**`anāsrava`**

“Pure” renders “without influx” for the noble person's restraint here.
It does not mean unconditioned, and it is distinct from the past/future
classification.

**`abhyatīta`**

In context `abhyatītayā` is understood as past avijñapti. The negation applies
only to the noble person’s first Path moment, not to all subsequent noble
moments.

**`sadā` and `atyāga`**

VAK 4.19’s condition `atyāgāt`, “because of non-abandonment,” remains in force
throughout. `Sadā` therefore means continual possession while the restraint
has not been abandoned, not unconditional eternity.

```text
# tokens: tathā eva asaṃvara-sthaḥ api dhyāna-saṃvara-vān sadā atīta-ajātayā āryaḥ tu prathame na abhi-atītayā
```

## 4. Grammar

**Non-restraint by anaphora**

```text
tathā eva asaṃvara-sthaḥ api
```

The predicate is supplied from VAK 4.19:

> One established in non-restraint is also precisely so.

The Bhāṣya spells out the anaphora. While non-restraint is not abandoned, its
bearer possesses present avijñapti; after the first moment, the bearer also
possesses past avijñapti.

**The bearer of meditation restraint**

```text
dhyāna-saṃvara-vān sadā atīta-ajātayā [avijñaptyā anvitaḥ]
```

The instrumental object and possession-predicate are completed from the
preceding discussion:

> One possessing meditation restraint is continually endowed with past and
> future avijñapti.

This verse specifies past and future possession. The conditions for present
possession are stated in 4.21.

**The noble exception**

```text
āryaḥ tu [evam]
prathame [kṣaṇe]
na atītayā [avijñaptyā samanvāgataḥ]
```

> The noble person is likewise; however, in the first moment he is not endowed
> with past avijñapti.

The Bhāṣya supplies “likewise” for Pure restraint, then states the
exception. At the first noble Path moment, future Pure *avijñapti* is
included by that comparison, but no past instance exists. Present
possession is specified in 4.21.

*Tathā eva* imports the timing of 4.19 into non-restraint. The next compound unites past and future. The final negative has the narrow scope of past Pure restraint at first attainment.

```nltk-fcfg
% start S
# tokens: tathā eva asaṃvara-sthaḥ api dhyāna-saṃvara-vān sadā atīta-ajātayā āryaḥ tu prathame na abhi-atītayā
S[SEM=<(?analogy & ?meditation & ?noble)>] -> ANALOGY[SEM=?analogy] MEDITATION[SEM=?meditation] NOBLE[SEM=?noble]
ANALOGY[SEM=<(Holds(?nonrestraint,first,present) & Holds(?nonrestraint,later,present) & Holds(?nonrestraint,later,past))>] -> THUS[FORM=adverb] JUST[FORM=particle] BEARER[CASE=nom, NUM=sg, SEM=?nonrestraint] ALSO[FORM=particle]
THUS[FORM=adverb] -> 'tathā'
JUST[FORM=particle] -> 'eva'
BEARER[CASE=nom, NUM=sg, SEM=<nonrestraint>] -> 'asaṃvara-sthaḥ'
ALSO[FORM=particle] -> 'api'
MEDITATION[SEM=<(Holds(?meditative,first,?past) & Holds(?meditative,first,?future) & Holds(?meditative,later,?past) & Holds(?meditative,later,?future))>] -> HOLDER[CASE=nom, NUM=sg, SEM=?meditative] ALWAYS[FORM=adverb] TIMES[CASE=ins, NUM=sg, SEM=?past, SECOND=?future]
HOLDER[CASE=nom, NUM=sg, SEM=<meditative>] -> 'dhyāna-saṃvara-vān'
ALWAYS[FORM=adverb] -> 'sadā'
TIMES[CASE=ins, NUM=sg, SEM=<past>, SECOND=<future>] -> 'atīta-ajātayā'
NOBLE[SEM=<(-Holds(?pure,?first,?past) & Holds(?pure,?first,future) & Holds(?pure,later,?past))>] -> NOBLE[CASE=nom, NUM=sg, SEM=?pure] TURN[FORM=particle] INITIAL[CASE=loc, NUM=sg, SEM=?first] NEG[FORM=particle] BEFORE[CASE=ins, NUM=sg, SEM=?past]
NOBLE[CASE=nom, NUM=sg, SEM=<pure>] -> 'āryaḥ'
TURN[FORM=particle] -> 'tu'
INITIAL[CASE=loc, NUM=sg, SEM=<first>] -> 'prathame'
NEG[FORM=particle] -> 'na'
BEFORE[CASE=ins, NUM=sg, SEM=<past>] -> 'abhi-atītayā'
```

```nltk-dep
'asaṃvara-sthaḥ' -> 'tathā' | 'eva' | 'api' | 'dhyāna-saṃvara-vān' | 'āryaḥ'
'dhyāna-saṃvara-vān' -> 'sadā' | 'atīta-ajātayā'
'āryaḥ' -> 'tu' | 'prathame' | 'na' | 'abhi-atītayā'
```

## 5. Translation

### Literal Translation
> One established in non-restraint is likewise. One possessing meditation
> restraint is continually endowed with past and future avijñapti. The noble
> person is likewise, but in the first moment is not endowed with past
> avijñapti.

### Bhāṣya-informed study translation

> So too for one established in non-restraint. One possessing meditation-born
> restraint is continually endowed with past and future *avijñapti*. A noble
> person likewise, but in the first moment has no past [Pure
> *avijñapti*].

## 6. Philosophical Translation

> One established in non-restraint is likewise. One possessing meditation restraint is continually endowed with past and future avijñapti. The noble person is likewise, but in the first moment is not endowed with past avijñapti.

## 7. Technical Vocabulary

**The temporal pattern of non-restraint**

```text
first moment
    present non-restraint avijñapti

later moments
    present non-restraint avijñapti
    + past non-restraint avijñapti

condition throughout
    non-abandonment
```

This parallel confirms that avijñapti can sustain either disciplined or
undisciplined practical determination. Persistence alone does not decide
ethical value.

**`dhyānasaṃvaralābhin`**

The Bhāṣya calls the bearer one who has obtained meditation restraint. Such a
bearer possesses the restraint as past and future, and possesses its present
mode when the corresponding meditative Consciousness occurs.

**`janmāntaratyakta`**

```text
janma-antara
    another birth

tyakta
    abandoned
```

At the first current moment of meditation restraint, the practitioner obtains
past restraint abandoned in another birth. The present acquisition is thus not
the absolute beginning of this class of determination in the continuum.

**`pūrvam anutpādita`**

The first noble Path moment differs because the Path was “not previously
produced.” No earlier Pure restraint can therefore be possessed as
past at that moment.

**`ārya`**

Here `ārya` is not merely an honorific. It identifies the person in whom the
Pure Path has arisen. The temporal exception applies to the first
moment of that Path.

**The temporal modes across 4.20–4.21**

For meditation restraint, and for Pure restraint apart from its
first-moment exception, the analysis involves:

```text
past
present
future
```

This verse states past and future possession. The following verse specifies
present possession during the corresponding meditative or noble Path state.

## 8. Logical Determination

**Similar present status, different past**

```text
first present moment of recovered meditation restraint
    → past restraint possessed

first present moment of the noble Path
    → no past Pure restraint possessed
```

The difference cannot be inferred from “first present moment” alone.

**Prior history is the discriminator**

```text
if determination D previously arose in continuum C
    D may be possessed as past

if determination D never previously arose in continuum C
    D cannot be possessed as past at its first occurrence
```

Temporal possession therefore requires both a present classification and the
history of the continuum.

**Ethical polarity does not alter the basic temporal form**

```text
prātimokṣa restraint
    present, then present + past

non-restraint
    present, then present + past
```

The same formal pattern can carry opposed practical contents. The form of
continuity and the value of what continues are distinct determinations.

**The governing non-abandonment condition**

```text
possession through the temporal modes
    remains valid while
the determination has not been abandoned
```

This inherited condition applies to non-restraint, meditation restraint, and
Pure restraint throughout the Bhāṣya’s discussion.

The commentary invokes meditation restraint abandoned in another birth. The Path, by contrast, has no prior arising at first entry.

```nltk-sem
analogy : Holds(nonrestraint,first,present) & Holds(nonrestraint,later,present) & Holds(nonrestraint,later,past)
meditation : Holds(meditative,first,past) & Holds(meditative,first,future) & Holds(meditative,later,past) & Holds(meditative,later,future)
noble : -Holds(pure,first,past) & Holds(pure,first,future) & Holds(pure,later,past)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Holds(nonrestraint,first,present) & Holds(nonrestraint,later,present) & Holds(nonrestraint,later,past)) & (Holds(meditative,first,past) & Holds(meditative,first,future) & Holds(meditative,later,past) & Holds(meditative,later,future)) & (-Holds(pure,first,past) & Holds(pure,first,future) & Holds(pure,later,past))

# THEORY different_histories
# EXPECT different_histories T
PriorArising(meditative) & -PriorArising(pure)

# THEORY same_first_past
# EXPECT same_first_past F
Holds(meditative,first,past) & Holds(pure,first,past)
```

```nltk-valuation
nonrestraint => nonrestraint_d
first => first_d
present => present_d
later => later_d
past => past_d
meditative => meditative_d
future => future_d
pure => pure_d
Holds => {(nonrestraint_d,first_d,present_d), (nonrestraint_d,later_d,present_d), (nonrestraint_d,later_d,past_d), (meditative_d,first_d,past_d), (meditative_d,first_d,future_d), (meditative_d,later_d,past_d), (meditative_d,later_d,future_d), (pure_d,first_d,future_d), (pure_d,later_d,past_d), (pure_d,later_d,future_d)}
PriorArising => {meditative_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya extends the preceding pattern to non-restraint: present *avijñapti* persists until abandonment, and after the first moment past *avijñapti* is also possessed. With meditation-born restraint, the verse states possession of past and future *avijñapti*. The noble person's Pure restraint follows this pattern except that past *avijñapti* is absent at the first moment. Present possession for these two restraints is specified in 4.21.

**The present does not contain its whole truth immediately**

VAK 4.20 demonstrates that present actuality cannot by itself disclose the
complete determination of a continuum. Two practitioners may each be in a
first present moment, yet one possesses a past and the other does not. The
meaning of “first” differs according to what has already occurred.

The first current attainment of meditation restraint is a recovery. The
restraint has a past because this type of determination belonged to the
continuum in another birth. The first noble Path moment is a genuine first:
the Path had never arisen before. Its lack of past is therefore a positive
historical determination, not an empty omission.

```text
current appearance
    + history of the continuum
    → complete temporal determination
```

**Persistence is content-neutral**

The parallel between restraint and non-restraint is philosophically severe.
Avijñapti does not guarantee goodness. It is the mode by which a practical
determination continues beyond immediate manifestation; the determination
can be disciplined or undisciplined.

This prevents a romantic account of hidden continuity. A persistent habit of
misconduct and a persistent vow share a formal capacity to govern later
action. Their ethical opposition belongs to their content and causal
orientation, not merely to the fact that they persist.

At the level of yama, the implication is exact: discipline must not only posit
a good rule but displace the contrary instituted continuity. Non-restraint is
already organized practical form, not blank material awaiting instruction.

**History as a determination of the Copula**

In the Organon reconstruction, the Ideal Copula must carry more than present
predication:

```text
the practitioner is endowed with restraint
```

The “is endowed” includes temporal depth. What can be predicated now depends
upon whether the determination has arisen before, whether it was abandoned,
and whether it is recoverable. The Copula relates the current bearer to the
determination’s complete history in the continuum.

The distinction is especially valuable for the Dharma/appearance problem.
The current appearance is only one temporal presentation. The Dharma is the
intelligible determination through which past, present, and future modes form
one ordered field. But that Organon thesis must remain distinguished from the
Sarvāstivāda claim that avijñapti is possessed in three temporal modes.

**A genuine beginning**

The first noble Path moment reveals what a genuine beginning means. It is not
merely the latest appearance in a repeating series. Because the Path was never
previously produced, there is no past instance to possess. Nevertheless a
future range is already attributable to the new determination.

Thus beginning is not temporal emptiness. It is a positive transition in which
a determination without a prior instance becomes actual and opens a new
future. This is an Organon development of the contrast Vasubandhu explicitly
draws between recovered meditation restraint and the unprecedented noble Path.

**Former Philosophical Translation.**
> The temporal range of a practical determination depends upon its history in
> the continuum. Non-restraint continues like prātimokṣa restraint through
> present possession and, after its first moment, possession as past.
> Meditation-born restraint can already possess a past at its first current
> attainment because restraint abandoned in another birth is recovered; it
> also possesses a future range. Pure restraint has no past at the
> first noble Path moment because that Path has never before arisen in the
> continuum.

This is a Bhāṣya-informed statement of the source doctrine. “Temporal range”
is interpretive language for the explicitly distinguished modes of
possession.

## 10. OWL++ Seed

```text
Class: PracticalDetermination
Class: Restraint
Class: NonRestraint
Class: MeditationBornRestraint
Class: PureRestraint
Class: NonRestraintBearer
Class: MeditationRestraintBearer
Class: NoblePerson
Class: FirstMoment
Class: SubsequentMoment
Class: FirstNoblePathMoment
Class: PastMode
Class: PresentMode
Class: FutureMode
Class: PastAvijnapti
Class: PresentAvijnapti
Class: FutureAvijnapti
Class: PriorBirth
Class: NonAbandonment

ObjectProperty: endowedWith
ObjectProperty: hasTemporalMode
ObjectProperty: occurredIn
ObjectProperty: abandonedIn
ObjectProperty: recoveredFrom
ObjectProperty: conditionedBy
ObjectProperty: previouslyAroseIn
ObjectProperty: accompanies

NonRestraint SubClassOf PracticalDetermination
MeditationBornRestraint SubClassOf Restraint
PureRestraint SubClassOf Restraint

PastAvijnapti SubClassOf
    hasTemporalMode some PastMode
PresentAvijnapti SubClassOf
    hasTemporalMode some PresentMode
FutureAvijnapti SubClassOf
    hasTemporalMode some FutureMode

Rule: NonRestraintPresentPossession
    NonRestraintBearer(?p)
    and NonAbandonment(?n)
    and conditionedBy(?p, ?n)
    -> endowedWith(?p, PresentAvijnapti)

Rule: NonRestraintPastPossessionAfterFirstMoment
    NonRestraintBearer(?p)
    and occurredIn(?p, SubsequentMoment)
    and NonAbandonment(?n)
    -> endowedWith(?p, PastAvijnapti)

Rule: RecoveredMeditationRestraintHasPast
    MeditationRestraintBearer(?p)
    and MeditationBornRestraint(?r)
    and abandonedIn(?r, PriorBirth)
    and recoveredFrom(?p, ?r)
    -> endowedWith(?p, PastAvijnapti)

Rule: MeditationRestraintHasFuture
    MeditationRestraintBearer(?p)
    and NonAbandonment(?n)
    -> endowedWith(?p, FutureAvijnapti)

Constraint: FirstNoblePathMomentHasNoPast
    if NoblePerson p occurs in FirstNoblePathMoment
    and PureRestraint never previously arose in p
    then p is not endowedWith PastAvijnapti
    of PureRestraint

Constraint: FirstCurrentMomentDoesNotDeterminePastPossession
    first current occurrence
    does not by itself imply
    either possession or absence of PastAvijnapti

Constraint: TemporalFormDoesNotDetermineEthicalValue
    shared temporal possession pattern
    does not imply
    shared ethical content
```

The formal seed records the Bhāṣya’s governing discriminator: past possession
depends upon whether the relevant determination has previously arisen in the
continuum.
