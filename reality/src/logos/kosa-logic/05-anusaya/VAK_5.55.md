# VAK_5.55 — Afflictions and Feeling Faculties

## 1. Sanskrit (Devanāgarī)

```sanskrit
सुखाभ्यां संप्रयुक्तो हि रागो द्वेषो विपर्ययात् ।
मोहः सर्वैरसद्दृष्टिर्मनोदुःखसुखेन तु ॥ ५.५५ ॥
```

## 2. Sanskrit (IAST)

```text
sukhābhyāṃ saṃprayukto hi rāgo dveṣo viparyayāt |
mohaḥ sarvair asaddṛṣṭir mano-duḥkha-sukhena tu || 5.55 ||
```

VAK 5.54 distributed afflictive factors by cognitive Basis. VAK 5.55 now
asks with which of the five feeling-faculties each kleśa or upakleśa can be
conjoined.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sukhābhyām` | instrumental dual neuter | with the two pleasant feeling-faculties: bodily pleasure and mental gladness |
| `saṃprayuktaḥ` | nominative singular masculine, past passive participle of `sam-pra-√yuj` | conjoined or associated within one cognitive event |
| `hi` | explanatory particle | indeed; for |
| `rāgaḥ` | nominative singular masculine | attachment, appropriative attraction |
| `dveṣaḥ` | nominative singular masculine | hostility, aversive rejection |
| `viparyayāt` | ablative singular | conversely; by reversal |
| `mohaḥ` | nominative singular masculine | delusion or obscuration |
| `sarvaiḥ` | instrumental plural | with all five feeling-faculties |
| `asaddṛṣṭiḥ` | nominative singular feminine compound | false view; identified by the Bhāṣya as `mithyādṛṣṭi` |
| `mano-duḥkha-sukhena` | instrumental singular neuter collective compound | with mental pain and mental pleasure, namely distress and gladness |
| `tu` | contrastive particle | but, however |

The verse does not call feeling an affliction. Its instrumental forms mark the
feeling with which an independently determined affliction is compatible.

```text
# tokens: sukhābhyām saṃprayuktaḥ hi rāgaḥ dveṣaḥ viparyayāt mohaḥ sarvaiḥ asaddṛṣṭiḥ mano-duḥkha-sukhena tu
```

## 4. Grammar

**Follow the instrumentals.** The dual *sukhābhyām* goes with
*saṃprayuktaḥ*, “conjoined with.” The Bhāṣya expands it as pleasure and
gladness. *Viparyayāt* asks us to reverse both, giving pain and distress.

Supply the predicate again with *sarvaiḥ*, “with all [five].” The last
instrumental is singular. In the compound *mano-duḥkha-sukhena*, apply
“mental” to both pain and pleasure. These are the two mental alternatives
for false view.

```nltk-fcfg
% start S
# tokens: sukhābhyām saṃprayuktaḥ hi rāgaḥ dveṣaḥ viparyayāt mohaḥ sarvaiḥ asaddṛṣṭiḥ mano-duḥkha-sukhena tu
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> PLEASANT[SEM=?s0] PAINFUL[SEM=?s1] ALLFIVE[SEM=?s2] MENTAL[SEM=?s3]
PLEASANT[SEM=<(With(?attachment,pleasure) & With(?attachment,gladness))>] -> PLEASURES[CASE=ins,NUM=du] CONJOINED[CASE=nom,NUM=sg,GEN=m] FOR ATTACHMENT[CASE=nom,NUM=sg,GEN=m,SEM=?attachment]
PAINFUL[SEM=<(With(?hostility,pain) & With(?hostility,distress))>] -> HOSTILITY[CASE=nom,NUM=sg,SEM=?hostility] REVERSE[CASE=abl,NUM=sg]
ALLFIVE[SEM=<(With(?delusion,pleasure) & With(?delusion,pain) & With(?delusion,gladness) & With(?delusion,distress) & With(?delusion,equanimity))>] -> DELUSION[CASE=nom,NUM=sg,SEM=?delusion] EVERY[CASE=ins,NUM=pl]
MENTAL[SEM=<(With(?denial,distress) & With(?denial,gladness))>] -> FALSEVIEW[CASE=nom,NUM=sg,GEN=f,SEM=?denial] MENTALPAIR[CASE=ins,NUM=sg] BUT
PLEASURES[CASE=ins,NUM=du] -> 'sukhābhyām'
CONJOINED[CASE=nom,NUM=sg,GEN=m] -> 'saṃprayuktaḥ'
FOR -> 'hi'
ATTACHMENT[CASE=nom,NUM=sg,GEN=m,SEM=<attachment>] -> 'rāgaḥ'
HOSTILITY[CASE=nom,NUM=sg,SEM=<hostility>] -> 'dveṣaḥ'
REVERSE[CASE=abl,NUM=sg] -> 'viparyayāt'
DELUSION[CASE=nom,NUM=sg,SEM=<delusion>] -> 'mohaḥ'
EVERY[CASE=ins,NUM=pl] -> 'sarvaiḥ'
FALSEVIEW[CASE=nom,NUM=sg,GEN=f,SEM=<denial>] -> 'asaddṛṣṭiḥ'
MENTALPAIR[CASE=ins,NUM=sg] -> 'mano-duḥkha-sukhena'
BUT -> 'tu'
```

```nltk-dep
'saṃprayuktaḥ' -> 'viparyayāt' | 'sarvaiḥ' | 'mano-duḥkha-sukhena' | 'sukhābhyām' | 'hi' | 'rāgaḥ'
'viparyayāt' -> 'dveṣaḥ'
'sarvaiḥ' -> 'mohaḥ'
'mano-duḥkha-sukhena' -> 'asaddṛṣṭiḥ' | 'tu'
```

## 5. Translation

### Literal Translation

> Attachment is indeed conjoined with the two pleasant [feelings];
> hostility, by reversal, [with the two painful feelings]. Delusion is
> conjoined with all; false view, however, with mental pain and pleasure.

### Bhāṣya-informed study translation

> In the Desire Realm attachment can accompany bodily pleasure or mental
> gladness, hostility bodily pain or mental distress. Delusion can accompany
> any of the five Feeling Faculties. False view can accompany mental
> distress or mental gladness.

## 6. Philosophical Translation

> Every afflicted occurrence has more than one determination. Feeling gives
> the event its agreeable, disagreeable, or neutral tone; the kleśa gives it
> an appropriative, aversive, or obscured orientation. Attachment can inhabit
> bodily pleasure or mental gladness, hostility their painful opposites, and
> delusion every affective register. False view remains a reflective mental
> determination and can therefore be either distressed or pleased. Affective
> tone and cognitive-afflictive orientation are conjoined but irreducible.

The verse thus establishes a compatibility matrix. It does not claim that a
pleasant occurrence is wholesome, that pain is hostility, or that feeling
generates the affliction with which it co-arises.

## 7. Technical Vocabulary

**`Saṃprayoga` — conjunction or association**

Synchronic co-occurrence of factors within one cognitive event. It differs
from temporal production, genetic derivation, and mere external proximity.

**The five feeling-faculties**

```text
sukha          bodily pleasure
duḥkha         bodily pain
saumanasya     mental gladness
daurmanasya    mental distress
upekṣā         equanimous or neutral feeling
```

This verse begins their distribution among the afflictions; the following
kārikā continues and qualifies the matrix.

**`Sukhābhyām` — the two pleasant faculties**

The Bhāṣya resolves the dual as bodily pleasure and mental gladness.
Attachment is compatible with both because rāga can occur in sensory as well
as mental Cognition. The running witness reads `sukhabhyāṃ` in the verse
fragment; the official kārikā prints `sukhābhyāṃ`, whose dual sense is
confirmed by the prose's `sukhasaumanasyābhyāṃ`.

**`Viparyayāt` — by reversal**

The inverse of the pleasant pair is bodily pain plus mental distress. This
pair is assigned to hostility, whose occurrence has the mode of dejection
(`dainya`) rather than gladness (`harṣa`).

**`Moha` / `avidyā` — delusion or ignorance**

Compatible with all five feelings. The Bhāṣya grounds this range in avidyā's
capacity for association with every kleśa (`sarvakleśasaṃprayogitva`), not in
a free phenomenological generalization.

**`Asaddṛṣṭi` — false view**

Explicitly identified by the Bhāṣya with `mithyādṛṣṭi`. As a mental view it
can be conjoined with the two mental polarities, distress and gladness, but
not with bodily pleasure or bodily pain.

**`Yathākramam` — respectively**

The final prose clause pairs mental distress with meritorious actions and
mental gladness with evil actions in that order. It leaves the precise
psychological explanation unstated.

**`Harṣa` and `dainya` — gladness and dejection**

Bhāṣya vocabulary explaining the contrary affective modes in which attachment
and hostility operate.

## 8. Logical Determination

**What does “with all five” allow?** It distributes the possibilities for
delusion over cases. The contrast with false view is clearest if we ask
about bodily pain. A false view is mental. Distress can accompany it, bodily
pain cannot.

The Bhāṣya preserves an order within the mental pair. Read *yathākramam*
with meritorious and evil actions respectively. Distress comes first,
gladness second. The general provision for equanimity follows in 5.56.

```nltk-sem
pleasant : (With(attachment,pleasure) & With(attachment,gladness))
painful : (With(hostility,pain) & With(hostility,distress))
allfive : (With(delusion,pleasure) & With(delusion,pain) & With(delusion,gladness) & With(delusion,distress) & With(delusion,equanimity))
mental : (With(denial,distress) & With(denial,gladness))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((With(attachment,pleasure) & With(attachment,gladness)) & (With(hostility,pain) & With(hostility,distress)) & (With(delusion,pleasure) & With(delusion,pain) & With(delusion,gladness) & With(delusion,distress) & With(delusion,equanimity)) & (With(denial,distress) & With(denial,gladness)))

# THEORY contrast
# EXPECT contrast T
With(delusion,pain) & With(denial,distress)

# THEORY bodily
# EXPECT bodily F
With(denial,pain) | With(denial,pleasure)
```

```nltk-valuation
attachment => attachment
delusion => delusion
denial => denial
distress => distress
equanimity => equanimity
gladness => gladness
hostility => hostility
pain => pain
pleasure => pleasure
With => {(attachment,pleasure), (attachment,gladness), (hostility,pain), (hostility,distress), (delusion,pleasure), (delusion,pain), (delusion,gladness), (delusion,distress), (delusion,equanimity), (denial,distress), (denial,gladness)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya frames the verse as an explicit question
about the five feeling-faculties. It identifies both dual pairs, grounds
moha's universal range, and fixes the apparently broader `asaddṛṣṭi` as
`mithyādṛṣṭi`.

**Feeling is not affliction.** Pleasure registers agreeability; attachment
appropriates the agreeable. Pain registers disagreeability; hostility rejects
the disagreeable. Their regular conjunction does not erase their distinct
functions in the event.

**Universal obscurability.** Because moha is compatible with every feeling,
no affective polarity by itself establishes clarity. Pleasure, pain, gladness,
distress, and neutrality can each occur under obscuration.

**False view and mental polarity.** The Bhāṣya's `yathākramam`
links mental distress with meritorious actions and mental gladness
with evil actions, respectively. It does not explain the precise
psychological sequence. The erroneous view can occur with either
mental feeling.

**Organon interpretation.** A semantic Dataset could represent feeling and
affliction as distinct Features joined through a provenance-bearing event:

```text
CognitiveEvent
    hasFeeling FeelingFaculty
    hasAfflictiveOrientation Klesa
    hasCognitiveBasis CognitionGroup
    supportedBy SourceSpan
```

This is a later modeling contact point, not a claim that the source teaches
the project's architecture. The doctrinal content remains the compatibility
relations established by the kārikā and Bhāṣya.

## 10. OWL++ Seed

```text
Class: CognitiveEvent
Class: FeelingFaculty
Class: PleasantFeelingFaculty
    SubClassOf: FeelingFaculty
Class: PainfulFeelingFaculty
    SubClassOf: FeelingFaculty
Class: BodilyFeelingFaculty
    SubClassOf: FeelingFaculty
Class: MentalFeelingFaculty
    SubClassOf: FeelingFaculty
Class: Klesa
Class: Raga
    SubClassOf: Klesa
Class: Dvesa
    SubClassOf: Klesa
Class: Moha
    SubClassOf: Klesa
Class: Mithyadrsti
    SubClassOf: Klesa

Individual: Sukha
    Types: PleasantFeelingFaculty, BodilyFeelingFaculty
Individual: Duhkha
    Types: PainfulFeelingFaculty, BodilyFeelingFaculty
Individual: Saumanasya
    Types: PleasantFeelingFaculty, MentalFeelingFaculty
Individual: Daurmanasya
    Types: PainfulFeelingFaculty, MentalFeelingFaculty
Individual: Upeksa
    Types: FeelingFaculty

ObjectProperty: hasConjoinedFeeling
    Domain: CognitiveEvent
    Range: FeelingFaculty

ObjectProperty: hasAfflictiveOrientation
    Domain: CognitiveEvent
    Range: Klesa

Relation: permitsConjunctionWith
    Domain: Klesa
    Range: FeelingFaculty

Assertion: Raga hasFeelingNamedHere {Sukha, Saumanasya}
Assertion: Dvesa hasFeelingNamedHere {Duhkha, Daurmanasya}
Assertion: Moha hasFeelingNamedHere
           {Sukha, Duhkha, Saumanasya, Daurmanasya, Upeksa}
Assertion: Mithyadrsti hasFeelingNamedHere
           {Daurmanasya, Saumanasya}

Constraint: hasFeelingNamedHere doesNotEntail ExhaustiveFeelingRange

Constraint: hasConjoinedFeeling disjointInMeaningFrom hasAfflictiveOrientation
Constraint: permitsConjunctionWith doesNotEntail causedBy
Constraint: PleasantFeelingEvent doesNotEntail WholesomeEvent

View: AfflictionFeelingCompatibilityMatrix
    Preserves: AfflictionIdentity, FeelingIdentity, BodilyOrMentalRegister,
               ConjunctionRelation, CognitiveBasis, SourceProvenance
```

The seed preserves the verse's central distinction: feeling supplies the
event's affective register, while kleśa supplies its afflicted orientation.
