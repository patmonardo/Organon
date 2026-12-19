# VAK_5.48 — The Ten Envelopments and Their Sources

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्रोधम्रक्षौ च रागोत्था आह्रीक्यौद्धत्यमत्सराः ।
म्रक्षे विवादः अविद्यातः स्त्यानमिद्धानपत्रपाः ॥ ५.४८ ॥
```

## 2. Sanskrit (IAST)

```text
krodha-mrakṣau ca rāgotthā āhrīkya-auddhatya-matsarāḥ |
mrakṣe vivādaḥ avidyātaḥ styāna-middha-anapatrapāḥ || 5.48 ||
```

VAK 5.48 extends the eight envelopments of 5.47 to the Vaibhāṣika ten
and begins assigning particular upakleśas to their afflictive sources. The
Bhāṣya names the relation `niḥṣyanda`, derivative or outflow, and preserves a
three-way dispute concerning concealment.

**Textual caution.** The working Bhāṣya e-text contains forms such as
`āhlīkya`, `bhrakṣa`, and `niḥṣyanada` for expected `āhrīkya`, `mrakṣa`, and
`niḥṣyanda`. They remain witness-level variants and are not silently inserted
into the kārikā.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `krodha-mrakṣau` | nominative dual masculine | anger and concealment |
| `ca` | conjunction | and, adding them to the prior eight |
| `rāga-utthāḥ` | nominative plural masculine | arisen from attachment |
| `āhrīkya-auddhatya-matsarāḥ` | nominative plural masculine coordinative compound | shamelessness, excitation, and avarice |
| `mrakṣe` | locative singular masculine | concerning concealment |
| `vivādaḥ` | nominative singular masculine | disagreement or dispute |
| `avidyātaḥ` | adverb in *-tas* with ablative force | from ignorance |
| `styāna-middha-anapatrapāḥ` | nominative plural masculine coordinative compound | torpor, sleepiness, and lack of moral concern |

The compound `rāgotthāḥ` and the ablative `avidyātaḥ` mark
source-relations. The Bhāṣya determines these more precisely as `rāga-niḥṣyanda` and
`avidyā-niḥṣyanda`.

```text
# tokens: krodha-mrakṣau ca rāga-utthāḥ āhrīkya-auddhatya-matsarāḥ mrakṣe vivādaḥ avidyātaḥ styāna-middha-anapatrapāḥ
```

## 4. Grammar

**Where does the addition end?** *Krodha-mrakṣau* is dual. Its *ca* reaches
back to the eight in 5.47. The next predicate *rāgotthāḥ* is plural. Match
it with the three names that follow. Reading it with the preceding pair
would miss the change of number.

*Mrakṣe* is locative, “concerning concealment.” Supply “there is” with
*vivādaḥ*. The next word *avidyātaḥ* uses the suffix *-tas* with the force
of “from.” It supplies a source for the following three.

```nltk-fcfg
% start S
# tokens: krodha-mrakṣau ca rāga-utthāḥ āhrīkya-auddhatya-matsarāḥ mrakṣe vivādaḥ avidyātaḥ styāna-middha-anapatrapāḥ
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> ADDED[SEM=?s0] ATTACHED[SEM=?s1] DISPUTE[SEM=?s2] IGNORANCE[SEM=?s3]
ADDED[SEM=<(Added(anger) & Added(concealment))>] -> ADDITIONS[CASE=nom,NUM=du,GEN=m] AND
ATTACHED[SEM=<(Source(shamelessness,?attachment) & Source(excitation,?attachment) & Source(avarice,?attachment))>] -> DERIVED[CASE=nom,NUM=pl,SEM=?attachment] TRIO[CASE=nom,NUM=pl]
DISPUTE[SEM=<Disputed(?concealment)>] -> CONCEALMENT[CASE=loc,NUM=sg,SEM=?concealment] DISPUTED[CASE=nom,NUM=sg]
IGNORANCE[SEM=<(Source(torpor,?ignorance) & Source(sleepiness,?ignorance) & Source(unconcern,?ignorance))>] -> FROMIGNORANCE[FORM=ablative,SEM=?ignorance] SECONDTRIO[CASE=nom,NUM=pl]
ADDITIONS[CASE=nom,NUM=du,GEN=m] -> 'krodha-mrakṣau'
AND -> 'ca'
DERIVED[CASE=nom,NUM=pl,SEM=<attachment>] -> 'rāga-utthāḥ'
TRIO[CASE=nom,NUM=pl] -> 'āhrīkya-auddhatya-matsarāḥ'
CONCEALMENT[CASE=loc,NUM=sg,SEM=<concealment>] -> 'mrakṣe'
DISPUTED[CASE=nom,NUM=sg] -> 'vivādaḥ'
FROMIGNORANCE[FORM=ablative,SEM=<ignorance>] -> 'avidyātaḥ'
SECONDTRIO[CASE=nom,NUM=pl] -> 'styāna-middha-anapatrapāḥ'
```

```nltk-dep
'krodha-mrakṣau' -> 'rāga-utthāḥ' | 'vivādaḥ' | 'styāna-middha-anapatrapāḥ' | 'ca'
'rāga-utthāḥ' -> 'āhrīkya-auddhatya-matsarāḥ'
'vivādaḥ' -> 'mrakṣe'
'styāna-middha-anapatrapāḥ' -> 'avidyātaḥ'
```

## 5. Translation

### Literal Translation

> Anger and concealment are also [included]. Shamelessness, excitation, and
> avarice arise from attachment. Concerning concealment there is
> disagreement. Torpor, sleepiness, and lack of moral concern arise from
> ignorance.

### Bhāṣya-informed study translation

> The Vaibhāṣikas add anger and concealment. Shamelessness, excitation and
> avarice arise from attachment. The source of concealment is disputed.
> Torpor, sleepiness and lack of moral concern arise from ignorance.

## 6. Philosophical Translation

> Classification of a manifest affliction does not yet complete its
> explanation. Six envelopments receive determinate genetic affiliations:
> attachment flows out into shamelessness, excitation, and avarice; ignorance
> flows out into torpor, sleepiness, and lack of moral concern. Concealment,
> however, is phenomenally defined while its ground remains contested. Its
> occurrence is one determination; whether it issues from craving, ignorance,
> or both is another. Analysis therefore preserves settled derivation and
> disputed derivation as different epistemic states rather than completing the
> taxonomy by artificial certainty.

The particular source-relations are warranted here; they must not be expanded
into a universal claim that every upakleśa is by definition a derivative of
exactly one kleśa.

## 7. Technical Vocabulary

**`Krodha` — anger**

Defined in the adjacent Bhāṣya prose as resentment toward
sentient or non-sentient objects, excluding the more specific factors
`vyāpāda` and `vihiṃsā`. Its own source-affiliation is treated in VAK 5.49.

**`Mrakṣa` — concealment**

Defined as concealment of a fault (`avadya-pracchādana`). The factor is
identified securely even though its genetic affiliation remains disputed.

**`Niḥṣyanda` — outflow, derivative, or consequence**

The Bhāṣya's controlling term for the relation between a source-affliction and
the specified upakleśa. This explicit relation licenses genetic language here
that VAK 5.46 did not establish as the general definition of `upakleśa`.

**`Rāga-niḥṣyanda` — derivative of attachment**

The shared affiliation of shamelessness, excitation, and avarice.

**`Avidyā-niḥṣyanda` — derivative of ignorance**

The shared affiliation of torpor, sleepiness, and lack of moral concern.

**`Āhrīkya` — shamelessness**

Here classified as an outflow of attachment. The verse does not itself supply
a further psychological mechanism linking the two.

**`Auddhatya` — excitation or restlessness**

An attachment-derived upakleśa, defined in this Bhāṣya unit as
non-pacification of Consciousness.

**`Mātsarya` — avarice**

An attachment-derived gripping of Consciousness opposed to giving Dharma, goods, or
skill.

**`Styāna` — torpor**

One of the three upakleśas explicitly established as an outflow of ignorance.

**`Middha` — sleepiness**

Likewise an ignorance-derived factor; only its afflicted instance enters the
paryavasthāna classification.

**`Anapatrāpya` — lack of moral concern**

The third ignorance-derived member of the triad.

**`Vivāda` — disagreement**

An explicit marker that the source-affiliation of concealment is not settled
by the tradition reported here.

## 8. Logical Determination

**Can we put concealment under ignorance?** That is one reported answer. The
others give craving or both. The change from a definite derivation to a
report of disagreement matters. The three following names belong to the
uncontested derivation from ignorance.

Count the assignments so far. Two groups of three and one disputed case
account for seven of the ten. Look for the remaining three in the opening of
5.49.

```nltk-sem
added : (Added(anger) & Added(concealment))
attached : (Source(shamelessness,attachment) & Source(excitation,attachment) & Source(avarice,attachment))
dispute : Disputed(concealment)
ignorance : (Source(torpor,ignorance) & Source(sleepiness,ignorance) & Source(unconcern,ignorance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Added(anger) & Added(concealment)) & (Source(shamelessness,attachment) & Source(excitation,attachment) & Source(avarice,attachment)) & Disputed(concealment) & (Source(torpor,ignorance) & Source(sleepiness,ignorance) & Source(unconcern,ignorance)))

# THEORY rival
# EXPECT rival T
Proposed(concealment,craving) & Proposed(concealment,ignorance) & Proposed(concealment,both)

# THEORY settled
# EXPECT settled F
all x.(Proposed(concealment,x) -> Source(concealment,x))
```

```nltk-valuation
anger => anger
attachment => attachment
avarice => avarice
both => both
concealment => concealment
craving => craving
excitation => excitation
ignorance => ignorance
shamelessness => shamelessness
sleepiness => sleepiness
torpor => torpor
unconcern => unconcern
Added => {anger, concealment}
Source => {(shamelessness,attachment), (excitation,attachment), (avarice,attachment), (torpor,ignorance), (sleepiness,ignorance), (unconcern,ignorance)}
Disputed => {concealment}
Proposed => {(concealment,craving), (concealment,ignorance), (concealment,both)}
```

## 9. Interpretive Note

**Source determination.** The verse works within the tenfold Vaibhāṣika field.
It assigns six factors to two sources and marks concealment as disputed. The
Bhāṣya expressly calls the two triads `niḥṣyandas`, turning general
classification into a stated genetic relation.

**What VAK 5.46 did not say.** VAK 5.46 used a separative ablative and defined
the broader upakleśa field through afflicting Consciousness. VAK 5.48 now introduces
source-derivation for specified members:

```text
broad functional membership
    ≠
particular genetic affiliation
```

The latter must be asserted factor by factor where textual evidence supplies
it.

**Disagreement without indeterminacy of the phenomenon.** All reported parties
can recognize concealment as covering a fault while differing over its source.
The disagreement therefore concerns explanatory ground, not whether the
afflictive factor exists or how it is locally defined.

**Path contact.** The passage warrants tracing a named affliction to its source,
but it does not yet prescribe a complete intervention theory. A disciplined
study distinguishes recognition, affiliation, disputed explanation, and later
abandonment rather than claiming that identifying one parent mechanically
solves the affliction.

**Organon interpretation.** Genetic assertions require provenance and status:

```text
GroundAssertion
    hasDerivative
    hasProposedGround
    hasRelationType Niḥṣyanda
    hasStatus {Established, ReportedAlternative, Disputed}
    hasSource
```

This permits convergent or competing grounds without converting a living
doctrinal dispute into a forced tree. It is an Organon representation of the
Bhāṣya's explicit voice structure.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Upaklesa
Class: Klesa
Class: GroundAssertion
Class: DerivationStatus
Class: EstablishedDerivation
    SubClassOf: DerivationStatus
Class: ReportedAlternative
    SubClassOf: DerivationStatus
Class: DisputedDerivation
    SubClassOf: DerivationStatus
Class: FaultKnowledgeStatus

ObjectProperty: hasDerivative
    Domain: GroundAssertion
    Range: Upaklesa

ObjectProperty: hasProposedGround
    Domain: GroundAssertion
    Range: Klesa

ObjectProperty: hasDerivationStatus
    Domain: GroundAssertion
    Range: DerivationStatus

ObjectProperty: conditionedByFaultKnowledge
    Domain: GroundAssertion
    Range: FaultKnowledgeStatus

ObjectProperty: isNihsyandaOf
    Domain: Upaklesa
    Range: Klesa

Rule: Shamelessness(?x)
    OR Excitation(?x)
    OR Avarice(?x)
    -> isNihsyandaOf(?x, Attachment)

Rule: Torpor(?x)
    OR Sleepiness(?x)
    OR LackOfMoralConcern(?x)
    -> isNihsyandaOf(?x, Ignorance)

Constraint: GroundAssertion(?a)
    requires hasDerivative(?a, ?factor)
    AND hasProposedGround(?a, ?ground)
    AND hasDerivationStatus(?a, ?status)

Constraint: DisputedDerivation(?a)
    doesNotEntail UniqueGround(?a)

View: MraksaGroundDispute
    Alternatives: {Craving, Ignorance, Both}
    Preserves: Attribution, FaultKnowledgeQualification,
               WitnessSpelling, SourceProvenance
```

The seed distinguishes an affliction's stable identification from the status
of claims about its source and preserves the three reported derivations of
concealment.
