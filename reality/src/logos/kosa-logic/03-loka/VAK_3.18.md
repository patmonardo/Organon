# VAK_3.18 — Continuity Without an Inner Transmigrator

## 1. Sanskrit (Devanāgarī)

```sanskrit
नात्मास्ति स्कन्धमात्रं तु क्लेशकर्माभिसंस्कृतम् ।
अन्तराभवसंतत्या कुक्षिमेति प्रदीपवत् ॥ ३.१८ ॥
```

## 2. Sanskrit (IAST)

```text
nātmāsti skandhamātraṃ tu kleśakarmābhisaṃskṛtam /
antarābhavasaṃtatyā kukṣim eti pradīpavat // 3.18 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| na | indeclinable negation | not |
| ātmā | nominative masculine singular | enduring individual principle asserted by the objector and denied here |
| asti | third-person singular present of √as | exists; is |
| skandhamātram | nominative neuter singular compound | Bases only; the Base-series and nothing further at this locus |
| tu | contrastive particle | but; rather |
| kleśa | compound member | affliction |
| karma | compound member | action and its karmic efficacy |
| abhisaṃskṛtam | nominative neuter singular past participle | formed, prepared, conditioned |
| antarābhava-saṃtatyā | instrumental feminine singular compound | through the continuity of intermediate existence |
| kukṣim | accusative feminine singular | womb; uterine cavity |
| eti | third-person singular present of √i | goes to; enters |
| pradīpavat | comparative indeclinable | like a lamp or flame |

The syntax opposes the objector's proposed transition-principle to the positive
account: `na ... tu ...`—not the former, but the Base-series conditioned
by affliction and karma.

**Grammar tokens.** Sandhi is opened in verse order: `nātmāsti` becomes `na ātmā asti`, and `kleśakarmābhisaṃskṛtam` is kept as one normalized compound. The Sanskrit witness above remains unchanged. The interpretation of the Base-series as a continuum follows the Bhāṣya.

```text
# tokens: na ātmā asti skandha-mātram tu kleśa-karma-abhisaṃskṛtam antarābhava-saṃtatyā kukṣim eti pradīpavat
```

## 4. Grammar

The first clause says `na ātmā asti`: “no ātman exists.” The Bhāṣya specifies the ātman under dispute as an inner operator imagined to discard one set of Bases and connect another. It also permits “ātman” as a figurative designation for the Bases. The denial of the operator and the acceptance of a conventional designation must both remain visible.

The contrastive *tu* turns to the positive account. `Skandhamātram` and `kleśakarmābhisaṃskṛtam` agree in nominative neuter singular: only the Bases, conditioned by affliction and karma, reach the womb through the continuity of intermediate existence, like a flame. The Bhāṣya says that the Bases are momentary and do not themselves travel; it explains the arrival through their continuum, as with a momentary flame that reaches another place through a series.

The feature grammar follows normalized verse order. `CASE`, `NUM`, and `GENDER` connect the Bases with “conditioned”; the instrumental names the mediating continuity, and the accusative names the womb reached. `SUPPLIED=prose` marks the specified inner-transmigrator reading and the Base-continuum interpretation. The `SEM` projection asserts the verse's denial of that operator and its positive account; it does not prove either from parsing.

```nltk-fcfg
% start S
# tokens: na ātmā asti skandha-mātram tu kleśa-karma-abhisaṃskṛtam antarābhava-saṃtatyā kukṣim eti pradīpavat
S[SEM=<(?denial & ?account)>] -> DENIAL[SUPPLIED=prose, SEM=?denial] ACCOUNT[SUPPLIED=prose, SEM=?account]
DENIAL[SUPPLIED=prose, SEM=<?neg(?exists(?self))>] -> NEG[SEM=?neg] SELF[CASE=nom, NUM=sg, GENDER=masc, SEM=?self] EXISTS[PERS=third, NUM=sg, SEM=?exists]
NEG[SEM=<\P.-P>] -> 'na'
SELF[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.InnerTransmigrator(x)>] -> 'ātmā'
EXISTS[PERS=third, NUM=sg, SEM=<\P.exists x.P(x)>] -> 'asti'
ACCOUNT[SUPPLIED=prose, SEM=<(?kind(?series) & ?formation(?series) & ?movement(?series,?womb,?continuity) & ?simile(?series))>] -> BASE[CASE=nom, NUM=sg, GENDER=neut, SEM=?series, KIND=?kind] CONTRAST FORMED[CASE=nom, NUM=sg, GENDER=neut, SEM=?formation] CONTINUITY[CASE=ins, SEM=?continuity] WOMB[CASE=acc, SEM=?womb] GO[PERS=third, NUM=sg, SEM=?movement] FLAME[SEM=?simile]
BASE[CASE=nom, NUM=sg, GENDER=neut, SEM=<base_continuum>, KIND=<\x.BaseContinuum(x)>] -> 'skandha-mātram'
CONTRAST -> 'tu'
FORMED[CASE=nom, NUM=sg, GENDER=neut, SEM=<\x.(ConditionedBy(x,affliction) & ConditionedBy(x,karma))>] -> 'kleśa-karma-abhisaṃskṛtam'
CONTINUITY[CASE=ins, SEM=<intermediate_continuity>] -> 'antarābhava-saṃtatyā'
WOMB[CASE=acc, SEM=<womb>] -> 'kukṣim'
GO[PERS=third, NUM=sg, SEM=<\x y z.(Reaches(x,y) & Via(x,z))>] -> 'eti'
FLAME[SEM=<\x.FlameAnalogy(x)>] -> 'pradīpavat'
```

```nltk-dep
'asti' -> 'na' | 'ātmā' | 'eti'
'eti' -> 'skandha-mātram' | 'tu' | 'antarābhava-saṃtatyā' | 'kukṣim' | 'pradīpavat'
'skandha-mātram' -> 'kleśa-karma-abhisaṃskṛtam'
```

**Feature chart checkpoints.** `DENIAL` spans [0, 3), `ACCOUNT` [3, 10), and the root [0, 10). The grammar constrains the agreement of the Bases and their qualifier. `InnerTransmigrator` is a deliberately specified reading of the disputed ātman, not a formal treatment of every meaning of “self.” The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> No ātman exists; rather, the Base-series alone, formed by affliction and
> karma, enters the womb through the continuity of intermediate existence,
> like a flame.

### Bhāṣya-informed study translation

> No ātman exists; rather, only a Base-continuum formed by affliction and
> karma enters the womb through continuity of intermediate existence, like a
> flame.

## 6. Philosophical Translation

> Rebirth-continuity is completely articulated at its own level by conditioned
> relations. Affliction and action form the Base-series; intermediate
> existence mediates its passage; the new embodied phase arises in dependence
> upon the preceding phase. The explanatory work belongs to this lawful
> process, not to an additional individual carried through it.

This translation states the local force of the argument. It does not convert
the mechanics of rebirth into a verdict about every possible meaning of
ultimate truth.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| nātmāsti | no ātman exists | categorical anti-adhyāsa warning directed against the externalist's inferred rebirth-principle |
| skandhamātra | Bases only / Base-series alone | positive determination of what undergoes conditioned continuity here |
| tu | but / rather | turns from the rejected inference to the positive causal account |
| kleśa | affliction | formative condition of the Base-series |
| karma | action / karmic efficacy | formative and projective condition of the series |
| abhisaṃskṛta | formed / conditioned | describes the preparation of the series by affliction and action |
| antarābhava-saṃtati | continuity of intermediate existence | mediating series between death and womb-entry |
| kukṣi | womb / uterine cavity | birth-matrix reached by the conditioned series |
| pradīpavat | like a lamp or flame | model of serial ignition and causal transmission |

The source-level negation is registered as the anti-adhyāsa warning that
controls this argument. The study then proceeds with Vasubandhu's positive
determinations: Bases, affliction, karma, intermediate continuity, and
womb-entry.

The research Bhāṣya treats this as the answer to an externalist inference from
the preceding transition-language. The working e-text remains non-critical;
no textual variant is silently resolved here.

## 8. Logical Determination

**Reading the verse formula.** There is no inner transmigrator of the kind specified in the Bhāṣya. A Base-continuum, conditioned by affliction and karma, reaches the womb through intermediate-existence continuity, like a flame. The formula translates the verse's `nātmāsti` with the particular predicate `InnerTransmigrator`; the Sanskrit itself says “no ātman exists,” and the prose immediately identifies the target of the dispute.

```nltk-sem
denial : -exists x.InnerTransmigrator(x)
formation : \x.(ConditionedBy(x,affliction) & ConditionedBy(x,karma))
transition : \x y z.(Reaches(x,y) & Via(x,z))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
-exists x.InnerTransmigrator(x) & (BaseContinuum(base_continuum) & (ConditionedBy(base_continuum,affliction) & ConditionedBy(base_continuum,karma)) & (Reaches(base_continuum,womb) & Via(base_continuum,intermediate_continuity)) & FlameAnalogy(base_continuum))

# THEORY figurative_designation
# EXPECT figurative_designation T
FigurativelyDesignated(base_continuum,self_term) & BaseContinuum(base_continuum) & -InnerTransmigrator(base_continuum)

# THEORY momentary_member_and_continuum
# EXPECT momentary_member_and_continuum T
BaseEvent(base_event) & Momentary(base_event) & -TravelsBetweenLives(base_event) & Reaches(base_continuum,womb)

# THEORY rejected_inner_traveler
# EXPECT rejected_inner_traveler F
exists x.InnerTransmigrator(x)

# THEORY opponent_reported
# EXPECT opponent_reported T
ReportsInference(externalists,transmigration,inner_self_claim) & -exists x.InnerTransmigrator(x)
```

```nltk-valuation
base_continuum => base_series
intermediate_continuity => intermediate_series
affliction => afflictions
karma => karmic_action
womb => womb_locus
self_term => conventional_self
base_event => momentary_base
externalists => opponent_group
transmigration => transmigration_claim
inner_self_claim => independent_self_claim
InnerTransmigrator => {}
BaseContinuum => {base_series}
ConditionedBy => {(base_series,afflictions),(base_series,karmic_action)}
Reaches => {(base_series,womb_locus)}
Via => {(base_series,intermediate_series)}
FlameAnalogy => {base_series}
FigurativelyDesignated => {(base_series,conventional_self)}
BaseEvent => {momentary_base}
Momentary => {momentary_base}
TravelsBetweenLives => {}
ReportsInference => {(opponent_group,transmigration_claim,independent_self_claim)}
```

**What the checks say.** The model represents the denial of the specified inner operator alongside the positive conditioned continuum. It separately records the Bhāṣya's allowance for figurative self-designation and its distinction between a momentary Base-event and the continuum said to reach the womb. The opponent's inference is a report, not an assertion that the inferred ātman exists.

The model stipulates an empty extension for `InnerTransmigrator`; its false existential checks that stipulated interpretation, not an independent proof that there is no self. `FlameAnalogy` records the comparison but does not derive causal succession, and `Via` does not model every link of the intermediate series. The scriptural quotation “when this exists, that comes to be” introduces dependent arising in the Bhāṣya; the complete account cannot be proven from this finite valuation.

The Bhāṣya concludes that a continuum conditioned by affliction and karma reaches the womb without the proposed operator. Its `skandhamātram` explanation at 129.18 rests on a disclosed substantive repair in the paired study. The Organon's Base–Essence–Principle interpretation remains in §9, distinct from the formal projection of this local dispute.

## 9. Interpretive Note

**Translation note.** The externalist inference and the interpretation of the flame as serial causal
continuity are Bhāṣya determinations.

### Continuity without a transmigrator

VAK 3.18 answers a specific inference: rebirth requires an inner ātman to
transfer the Bases from one life to another. The close translation of
`nātmāsti` is “no ātman exists”; retain it as the source's wording, not as the
Organon's primary question framed in terms of Being. Base–Essence–Principle
asks how a Dharma is articulated. Here the conditioned Skandha/Base unfolds
through the causal Principle expressed as “when this is, that comes to be.”
The passage assigns no independent ātman to carry that relation and posits no
“One True Thing” behind it. The Bhāṣya's figurative use of “ātman” is
conventional designation, not a second entity.

“Intermediate existence” translates `antarābhava` here as the conditioned
phase between death and rebirth. It names a causal transition, not a hidden
traveler; its relation to a Realm is a separate classification question.

```text
momentary Bases + affliction + karma
    → intermediate-existence continuum
    → new Base phase

conditioned continuity
    ≠ an independent owner or transmigrator
```

The Organon label “Agent,” where used in the preceding studies, names a
conventional role in this conditioned sequence; it does not designate a
permanent owner, transmigrator, or ātman. The flame analogy likewise explains
causal succession across change, not the travel of an identical substance.

### Scope of the argument

The passage traces the transition through conditioned Bases and their causal
relation. Questions about cessation and unconditioned dharmas require their
own analysis; they do not warrant introducing a hidden ātman beyond that
relation.

### Determination

```text
transmigrating ātman
    denied

conditioned Base-series
    linked through dependent arising
    causally conditioned
    sufficient to explain rebirth
```

The Bhāṣya's figurative use of “ātman” for the Skandha/Bases does not qualify
the denial by positing another self. It marks a conventional designation
within the causal account, not a hidden Being behind it.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_18 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:ConditionedRebirthContinuity ;
    vak:rejects loka:ExternalistTransitionInference .

loka:ConditionedRebirthContinuity a organon:CausalProcess ;
    organon:hasFormativeCondition loka:Affliction,
        loka:Karma ;
    organon:hasContinuant loka:BaseSeries ;
    organon:hasMediator loka:IntermediateExistenceContinuity ;
    organon:hasDestination loka:WombEntry ;
    organon:hasModel loka:FlameSeries .

loka:ExternalistTransitionInference a organon:RejectedInference ;
    organon:infersFrom loka:RebirthContinuity ;
    organon:adds loka:IndividualTransitionPrinciple ;
    organon:lacksRequiredCausalContribution true .

```
