# VAK_3.26 — Affliction, Karma, Vastu, and Inference from the Middle

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्लेशास्त्रीणि द्वयं कर्म सप्त वस्तु फलं तथा ।
फलहेत्वभिसंक्षेपो द्वयोर्मध्यानुमानतः ॥ ३.२६ ॥
```

## 2. Sanskrit (IAST)

```text
kleśās trīṇi dvayaṃ karma sapta vastu phalaṃ tathā /
phalahetvabhisaṃkṣepo dvayor madhyānumānataḥ // 3.26 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| kleśāḥ | nominative masculine plural | afflictions; functional nature of three members |
| trīṇi | nominative neuter plural numeral | three members |
| dvayam | nominative neuter singular collective | a pair; two members |
| karma | nominative neuter singular | karma; functional nature of two members |
| sapta | nominative plural numeral | seven members |
| vastu | nominative neuter singular collective/predicate | Thing or basis; here explained by its function as support |
| phalam | nominative neuter singular | result; another functional determination of the same seven |
| tathā | indeclinable | likewise; in the same way |
| phalahetvabhisaṃkṣepaḥ | nominative masculine singular compound | compression of result and cause |
| dvayoḥ | genitive dual | of the two temporal limits |
| madhyānumānataḥ | ablative compound | because of inference from the middle; by middle-based inference |

The Bhāṣya explicitly explains `vastu` through `kleśa-karmāśrayatva`: the
seven are the support of affliction and karma. The same seven are `phala`
when determined as products of prior causes.

**Grammar tokens.** Sandhi is opened in verse order: `kleśās trīṇi` becomes `kleśāḥ trīṇi`, and `phalahetvabhisaṃkṣepaḥ` is kept as one normalized compound. The Sanskrit witness above remains unchanged. The members belonging to the three groups and the two limits are identified by the Bhāṣya.

```text
# tokens: kleśāḥ trīṇi dvayam karma sapta vastu phalam tathā phala-hetu-abhisaṃkṣepaḥ dvayoḥ madhya-anumānataḥ
```

## 4. Grammar

The first half divides the twelve members according to three functional natures: **three afflictions, two karmic members, and seven Vastu members**. *Tathā* applies “result” to those same seven. The Bhāṣya explains their Vastu character through their role as support (*āśraya*) for affliction and karma. Thus Vastu names the group in this analysis; support names the relation the commentary uses to explain it.

The second half concerns a different arrangement: the two temporal limits. Result and cause are compressed there because their fuller articulation can be inferred from the middle. The Bhāṣya expands the middle as five Vastu members, two afflictions, and one karmic member. This functional 3 / 2 / 7 classification therefore crosses the temporal 2 / 8 / 2 arrangement; it does not replace it.

The feature grammar follows normalized verse order. `CASE=gen, NUM=dual` marks the two limits and `CASE=abl` the inference from the middle. `REF` links *vastu* and *phalam* to the same seven-member group. `SUPPLIED=prose` marks the identification of the member groups and limits from the commentary. `SEM` records the three classifications and the reported inference; the number predicates are not themselves counts computed by the parser.

```nltk-fcfg
% start S
# tokens: kleśāḥ trīṇi dvayam karma sapta vastu phalam tathā phala-hetu-abhisaṃkṣepaḥ dvayoḥ madhya-anumānataḥ
S[SEM=<(?affliction & ?action & ?basis & ?compression)>] -> AFFLICTIONS[SEM=?affliction] KARMA[SEM=?action] VASTU_RESULT[SEM=?basis] COMPRESSION[SEM=?compression]
AFFLICTIONS[SUPPLIED=prose, SEM=<(?kind(?group) & ?count(?group))>] -> AFFLICTION_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=?kind, GROUP=?group] THREE[NUM=pl, GENDER=neut, SEM=?count]
AFFLICTION_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.AfflictionGroup(g)>, GROUP=<affliction_group>] -> 'kleśāḥ'
THREE[NUM=pl, GENDER=neut, SEM=<\g.ThreeMembers(g)>] -> 'trīṇi'
KARMA[SUPPLIED=prose, SEM=<(?count(?group) & ?kind(?group))>] -> PAIR[NUM=sg, GENDER=neut, SEM=?count] KARMA_NOUN[CASE=nom, NUM=sg, GENDER=neut, SEM=?kind, GROUP=?group]
PAIR[NUM=sg, GENDER=neut, SEM=<\g.TwoMembers(g)>] -> 'dvayam'
KARMA_NOUN[CASE=nom, NUM=sg, GENDER=neut, SEM=<\g.KarmaGroup(g)>, GROUP=<karma_group>] -> 'karma'
VASTU_RESULT[SUPPLIED=prose, SEM=<(?count(?group) & ?basis(?group) & ?result(?same))>] -> SEVEN[SEM=?count] VASTU[CASE=nom, NUM=sg, GENDER=neut, REF=?r, SEM=?basis, GROUP=?group] RESULT[CASE=nom, NUM=sg, GENDER=neut, REF=?r, SEM=?result, GROUP=?same] LIKEWISE
SEVEN[SEM=<\g.SevenMembers(g)>] -> 'sapta'
VASTU[CASE=nom, NUM=sg, GENDER=neut, REF=seven, SEM=<\g.VastuGroup(g)>, GROUP=<vastu_group>] -> 'vastu'
RESULT[CASE=nom, NUM=sg, GENDER=neut, REF=seven, SEM=<\g.ResultGroup(g)>, GROUP=<vastu_group>] -> 'phalam'
LIKEWISE -> 'tathā'
COMPRESSION[SUPPLIED=prose, SEM=<(?compressed(?limits) & ?inference(?limits))>] -> COMPRESSED[CASE=nom, NUM=sg, GENDER=masc, SEM=?compressed] LIMITS[CASE=gen, NUM=dual, SEM=?limits] INFERENCE[CASE=abl, SEM=?inference]
COMPRESSED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.CauseResultCompressed(x)>] -> 'phala-hetu-abhisaṃkṣepaḥ'
LIMITS[CASE=gen, NUM=dual, SEM=<two_temporal_limits>] -> 'dvayoḥ'
INFERENCE[CASE=abl, SEM=<\x.InferredFromMiddle(x)>] -> 'madhya-anumānataḥ'
```

```nltk-dep
'kleśāḥ' -> 'trīṇi' | 'karma' | 'vastu' | 'phala-hetu-abhisaṃkṣepaḥ'
'karma' -> 'dvayam'
'vastu' -> 'sapta' | 'phalam'
'phalam' -> 'tathā'
'phala-hetu-abhisaṃkṣepaḥ' -> 'dvayoḥ' | 'madhya-anumānataḥ'
```

**Feature chart checkpoints.** `AFFLICTIONS` spans [0, 2), `KARMA` [2, 4), `VASTU_RESULT` [4, 8), `COMPRESSION` [8, 11), and the root [0, 11). The shared `REF` links Vastu and result to the same seven; the lexical entries also fix their common group constant. The number and predicate forms have their own grammatical features rather than being forced to match in gender or number. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> Three are afflictions, two are karma, and seven have the nature of Vastu
> (Thing or basis) and likewise of result. Cause and result are compressed
> at the two limits because they can be inferred from the middle.

### Bhāṣya-informed study translation

> Three [members] are afflictions, two are karma, and seven have the nature
> of Vastu and likewise of result. Cause and result are compressed at the
> two limits, inferred from the middle.

## 6. Philosophical Translation

> The twelve-member Base-continuum is now comprehended through three functional
> natures: affliction supplies distorted orientation, karma gives that
> orientation projective efficacy, and the resulting embodied structure
> supplies the ground on which affliction and action can operate again. Result
> becomes support; support becomes the field of renewed cause. Because this
> recursion is manifest in the middle, Reason can infer both its inherited
> ground and its projected consequence.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| trisvabhāva | having three functional natures | Bhāṣya classification of the twelve as kleśa, karma, and vastu |
| kleśa | affliction | functional nature of avidyā, tṛṣṇā, and upādāna |
| kleśasvabhāva | afflictive in functional nature | classification of the three afflictive members |
| karma | karmic action | functional nature of saṃskāra and bhava |
| karmasvabhāva | karmic in functional nature | confirms `bhava` as renewal-producing karma |
| vastu | Thing or basis | the seven members whose support-function is explained through *āśraya* |
| vastusvabhāva | Vastu in functional nature | classification of the seven members as supports for affliction and karma |
| āśraya | support / footing | Bhāṣya's explicit explanation of the structural role of `vastu` |
| phala | result | the same seven members as products of prior affliction and karma |
| phalabhūta | having the nature of result | Bhāṣya determination of the seven `vastu` members |
| hetu | cause / ground | the five affliction and karma members as productive conditions |
| hetubhūta | having the nature of cause | classification of the three afflictions and two karmic members |
| abhisaṃkṣepa | compression / condensed presentation | non-redundant summary of cause and result at the two limits |
| madhya | middle | present course where result and renewed cause are both expanded |
| anumāna | inference | rational reconstruction of the two limits from the middle |

The functional assignment is:

```text
Kleśa — 3
    avidyā
    tṛṣṇā
    upādāna

Karma — 2
    saṃskāra
    bhava

Vastu / Phala — 7
    vijñāna
    nāmarūpa
    ṣaḍāyatana
    sparśa
    vedanā
    jāti
    jarāmaraṇa
```

## 8. Logical Determination

**Reading the verse formula.** There are three affliction-members, two karmic members, and seven Vastu members; the seven are also results. Cause and result are compressed at the two limits and their fuller articulation is inferred from the middle. The formula treats the group counts and inference as predicates. The Bhāṣya's assignment of the twelve individual members is modeled separately.

```nltk-sem
affliction : AfflictionGroup(affliction_group) & ThreeMembers(affliction_group)
karma : TwoMembers(karma_group) & KarmaGroup(karma_group)
vastu_result : SevenMembers(vastu_group) & VastuGroup(vastu_group) & ResultGroup(vastu_group)
limits : CauseResultCompressed(two_temporal_limits) & InferredFromMiddle(two_temporal_limits)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AfflictionGroup(affliction_group) & ThreeMembers(affliction_group)) & (TwoMembers(karma_group) & KarmaGroup(karma_group)) & (SevenMembers(vastu_group) & VastuGroup(vastu_group) & ResultGroup(vastu_group)) & (CauseResultCompressed(two_temporal_limits) & InferredFromMiddle(two_temporal_limits))

# THEORY functional_partition
# EXPECT functional_partition T
all x.(Member(x) <-> (Affliction(x) | Karmic(x) | Vastu(x)))
all x.-((Affliction(x) & Karmic(x)) | (Affliction(x) & Vastu(x)) | (Karmic(x) & Vastu(x)))

# THEORY same_seven_as_result
# EXPECT same_seven_as_result T
all x.(Vastu(x) <-> Result(x))
all x.(Vastu(x) -> SupportsAfflictionAndKarma(x))

# THEORY five_causes
# EXPECT five_causes T
all x.(Cause(x) <-> (Affliction(x) | Karmic(x)))

# THEORY bhashya_named_functions
# EXPECT bhashya_named_functions T
Affliction(ignorance) & Affliction(craving) & Affliction(appropriation) & Karmic(formations) & Karmic(becoming) & Vastu(cognition) & Vastu(name_form) & Vastu(six_essences) & Vastu(contact) & Vastu(feeling) & Vastu(birth) & Vastu(aging_death)

# THEORY temporal_partition
# EXPECT temporal_partition T
all x.(Member(x) <-> (PastPart(x) | MiddlePart(x) | FuturePart(x)))
all x.-((PastPart(x) & MiddlePart(x)) | (PastPart(x) & FuturePart(x)) | (MiddlePart(x) & FuturePart(x)))

# THEORY rejected_result_cannot_be_vastu
# EXPECT rejected_result_cannot_be_vastu F
all x.(Result(x) -> -Vastu(x))
```

```nltk-valuation
affliction_group => affliction_group_d
karma_group => karma_group_d
vastu_group => vastu_group_d
two_temporal_limits => limits_d
ignorance => ignorance_member
formations => formations_member
cognition => cognition_member
name_form => name_form_member
six_essences => six_essences_member
contact => contact_member
feeling => feeling_member
craving => craving_member
appropriation => appropriation_member
becoming => becoming_member
birth => birth_member
aging_death => aging_death_member
AfflictionGroup => {affliction_group_d}
ThreeMembers => {affliction_group_d}
TwoMembers => {karma_group_d}
KarmaGroup => {karma_group_d}
SevenMembers => {vastu_group_d}
VastuGroup => {vastu_group_d}
ResultGroup => {vastu_group_d}
CauseResultCompressed => {limits_d}
InferredFromMiddle => {limits_d}
Member => {ignorance_member,formations_member,cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,craving_member,appropriation_member,becoming_member,birth_member,aging_death_member}
Affliction => {ignorance_member,craving_member,appropriation_member}
Karmic => {formations_member,becoming_member}
Vastu => {cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,birth_member,aging_death_member}
Result => {cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,birth_member,aging_death_member}
SupportsAfflictionAndKarma => {cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,birth_member,aging_death_member}
Cause => {ignorance_member,craving_member,appropriation_member,formations_member,becoming_member}
PastPart => {ignorance_member,formations_member}
MiddlePart => {cognition_member,name_form_member,six_essences_member,contact_member,feeling_member,craving_member,appropriation_member,becoming_member}
FuturePart => {birth_member,aging_death_member}
```

**What the checks say.** The functional partition assigns each modeled member to affliction, karma, or Vastu. It also checks the Bhāṣya's double determination: the seven Vastu members are results and have the stated support role, while the other five are causes. The false reading shows that “result” and “Vastu” are not disjoint classifications in this model. The support predicate records the commentary's explanation; it does not equate the word *vastu* with the word *āśraya*.

The separate temporal partition preserves the 2 / 8 / 2 arrangement from 3.20. Extension-count checks verify the finite valuation's 3 / 2 / 7 functional counts and the middle's five Vastu, two affliction, and one karma members. The FOL partition formulas establish coverage and non-overlap in this valuation, not cardinalities by themselves; the group-count predicates in the verse formula are stipulated.

`InferredFromMiddle` records the Bhāṣya's stated method. It does not supply premises sufficient to reconstruct a unique past or predict a particular future. The prose's final phrase about avoiding further effort is textually uncertain, as disclosed in the paired Bhāṣya study. The next unit takes up the concern that the sequence might appear to have a beginning and an end.

## 9. Interpretive Note

**Translation note.** The member-assignments, the `āśraya` function of `vastu`, and the reason for
compression are Bhāṣya determinations.

In the Organon's Ground–Condition reading, the middle is both a present
result that supports renewed causes and the evidential basis for inferring
the prior and future limits. Calling this a “transcendental time schema” or
reading it as a diagnosis of Atman-adhyāsa is project-level interpretation;
the Bhāṣya directly establishes inference from the middle.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_26
    a vak:Karika ;
    vak:continues vak:VAK_3_25 ;
    vak:classifiesByFunction vak:KleshaGroup, vak:KarmaGroup,
        vak:VastuPhalaGroup ;
    vak:statesMethod vak:InferenceFromMiddle .

vak:KleshaGroup
    a vak:FunctionalNature ;
    vak:hasMember vak:Avidya, vak:Trsna, vak:Upadana .

vak:KarmaGroup
    a vak:FunctionalNature ;
    vak:hasMember vak:Samskara, vak:Bhava .

vak:VastuPhalaGroup
    a vak:FunctionalNature, loka:ConditionedSupport ;
    vak:hasMember vak:Vijnana, vak:Namarupa, vak:Sadayatana,
        vak:Sparsa, vak:Vedana, vak:Jati, vak:Jaramarana ;
    vak:isResultOf vak:KleshaGroup, vak:KarmaGroup ;
    vak:isSupportFor vak:RenewedKlesha, vak:RenewedKarma .

vak:InferenceFromMiddle
    a organon:InferenceRule ;
    organon:hasEvidence vak:ManifestMiddle ;
    organon:infers vak:PriorCausalGround, vak:FutureResult .

organon:GroundConditionTruth
    a organon:HypotheticalSyllogisticStructure ;
    organon:hasGround vak:Hetu ;
    organon:hasResult vak:Phala ;
    organon:hasSupport vak:Asraya ;
    organon:hasEmpiricalBasis vak:ManifestMiddle .
```
