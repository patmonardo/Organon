# VAK_4.12 — Ethical Variation Within an Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रवर्तके शुभादौ हि स्यात्त्रिधाप्यनुवर्तकम् ।
तुल्यं मुनेः शुभं यावन्नोभयं तु विपाकजम् ॥ ४.१२ ॥
```

## 2. Sanskrit (IAST)

```text
pravartake śubhādau hi syāt tridhāpy anuvartakam /
tulyaṃ muneḥ śubhaṃ yāvan nobhayaṃ tu vipākajam // 4.12 //
```

VAK 4.10 distinguished initiating from accompanying cognition; VAK 4.11
classified kinds of Cognition by those functions. VAK 4.12 asks whether
the ethical quality of the accompanying cognition must match the initiator.
The Bhāṣya says no as a general rule, then gives a qualified Buddha-case and
excludes maturation-born cognition from both functions.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| pravartake | locative singular | when the initiator is [wholesome, etc.] |
| śubha-ādau | locative singular compound | wholesome and the other ethical classes |
| hi | emphatic particle | indeed; marks the stated possibility |
| syāt | third-person singular optative | may be; can be |
| tridhā | indeclinable adverb | in three ways: wholesome, unwholesome, indeterminate |
| api | particle | even; still |
| anuvartakam | nominative neuter singular | the accompanying Cognition |
| tulyam | nominative neuter singular adjective | corresponding; matching |
| muneḥ | genitive singular | of the Sage; identified by the Bhāṣya as the Buddha |
| śubham | nominative neuter singular | wholesome |
| yāvat | limit adverb | up to; within the limit of |
| na ubhayam | negation and nominative neuter singular | neither [initiating nor accompanying] |
| vipāka-jam | nominative neuter singular compound adjective | born from karmic maturation |

The Bhāṣya expands `śubha-ādi` into the three ethical classes:
`kuśala`, `akuśala`, and `avyākṛta`. It explains the compressed Buddha-clause
as an asymmetric correspondence, not an exceptionless identity.

```text
# tokens: pravartake śubha-ādau hi syāt tridhā api anuvartakam tulyam muneḥ śubham yāvat na ubhayam tu vipāka-jam
```

## 4. Grammar

The first clause places the initiating condition in the locative `pravartake śubhādau` and predicates `tridhāpy anuvartakam` of what accompanies it. The second clause gives a parallel nominal phrase for the Sage; the final `na ubhayam ... vipākajam` is a negated nominal predication.

The locative construction sets the initiator as condition. The optative permits variation. Restrict the qualified correspondence to the Sage and the final double exclusion to maturation-born Consciousness.

```nltk-fcfg
% start S
# tokens: pravartake śubha-ādau hi syāt tridhā api anuvartakam tulyam muneḥ śubham yāvat na ubhayam tu vipāka-jam
S[SEM=<(?range & ?sage & ?exclusion)>] -> RANGE[SEM=?range] SAGE[SEM=?sage] EXCLUSION[SEM=?exclusion]
RANGE[SEM=<(ThreeValuesPossible(?accompanier))>] -> STARTER[CASE=loc, NUM=sg] CLASSES[CASE=loc, NUM=sg] FOR[FORM=particle] POSSIBLE[FORM=optative] THREE[FORM=adverb] EVEN[FORM=particle] FOLLOWER[CASE=nom, NUM=sg, SEM=?accompanier]
STARTER[CASE=loc, NUM=sg] -> 'pravartake'
CLASSES[CASE=loc, NUM=sg] -> 'śubha-ādau'
FOR[FORM=particle] -> 'hi'
POSSIBLE[FORM=optative] -> 'syāt'
THREE[FORM=adverb] -> 'tridhā'
EVEN[FORM=particle] -> 'api'
FOLLOWER[CASE=nom, NUM=sg, SEM=<accompanier>] -> 'anuvartakam'
SAGE[SEM=<(CorrespondsUpTo(?sage,?wholesome))>] -> MATCH[CASE=nom, NUM=sg] SAGEGEN[CASE=gen, NUM=sg, SEM=?sage] LIMIT[CASE=nom, NUM=sg, SEM=?wholesome] UNTIL[FORM=particle]
MATCH[CASE=nom, NUM=sg] -> 'tulyam'
SAGEGEN[CASE=gen, NUM=sg, SEM=<sage>] -> 'muneḥ'
LIMIT[CASE=nom, NUM=sg, SEM=<wholesome>] -> 'śubham'
UNTIL[FORM=particle] -> 'yāvat'
EXCLUSION[SEM=<(-Initiates(?ripened) & -Accompanies(?ripened))>] -> NEG[FORM=particle] ROLES[CASE=nom, NUM=sg] BUT[FORM=particle] RIPENED[CASE=nom, NUM=sg, SEM=?ripened]
NEG[FORM=particle] -> 'na'
ROLES[CASE=nom, NUM=sg] -> 'ubhayam'
BUT[FORM=particle] -> 'tu'
RIPENED[CASE=nom, NUM=sg, SEM=<ripened>] -> 'vipāka-jam'
```

```nltk-dep
'syāt' -> 'pravartake' | 'śubha-ādau' | 'hi' | 'tridhā' | 'api' | 'anuvartakam' | 'tulyam' | 'ubhayam'
'tulyam' -> 'muneḥ' | 'śubham' | 'yāvat'
'ubhayam' -> 'na' | 'tu' | 'vipāka-jam'
```

## 5. Translation

### Literal Translation
> When the initiator is wholesome and so forth, the accompanying Cognition
> may nevertheless be threefold. For the Sage, [the two are] corresponding,
> within the wholesome limit. Maturation-born [Cognition], however, is
> neither.

### Bhāṣya-informed study translation

> When the initiator is wholesome and so forth, the accompanier may nevertheless
> be of any of the three ethical kinds. For the Sage, they correspond within the
> wholesome range. Maturation-born Consciousness is neither.

## 6. Philosophical Translation

> When the initiator is wholesome and so forth, the accompanying [Cognition] may nevertheless be threefold. For the Sage, [the two are] corresponding, within the wholesome limit. Maturation-born [Cognition], however, is neither.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `pravartaka` | initiator | Cognition that projects an action into operation |
| `anuvartaka` | accompanier | Cognition accompanying performance |
| `kuśala`, `śubha` | wholesome | ethical classification |
| `akuśala` | unwholesome | ethical classification |
| `avyākṛta` | indeterminate | neither wholesome nor unwholesome |
| `muni` | Sage | specifically the Buddha in the Bhāṣya |
| `tulya` | corresponding | qualified correspondence in the Buddha-case |
| `samāhita` | concentrated | description cited in the dispute about Buddha-consciousness |
| `vipākaja-citta` | maturation-born Consciousness | excluded from both action functions |
| `airyāpathika-citta` | posture-related Consciousness | indeterminate Consciousness of a Buddha retained by the Vaibhāṣikas |
| `nirmāṇa-citta` | creation-related Consciousness | further indeterminate Consciousness of a Buddha retained by the Vaibhāṣikas |
| `nirabhisaṃskāra-vāhitva` | proceeding without deliberate construction | reason maturation-born Consciousness is neither function |
| `anāsrava` | Pure | fourth member of the 4.11 classification, not a synonym for indeterminate |

## 8. Logical Determination

For ordinary agents, the accompanier can take any of the three ethical
qualities whatever the initiator's quality. The Buddha case restricts this
range asymmetrically: wholesome initiation has wholesome accompaniment,
while indeterminate initiation can have either indeterminate or wholesome
accompaniment. Maturation-born Consciousness performs neither function.
The subsequent objection tests which function determines the ethical
quality of manifestation; the reply favors initiation while qualifying
which causal initiator is relevant when another Consciousness intervenes.

For the Sage the Bhāṣya allows wholesome accompaniment of an indeterminate initiative in recitation. It expressly excludes the reverse. The ordinary example tests a possibility.

```nltk-sem
range : ThreeValuesPossible(accompanier)
sage : CorrespondsUpTo(sage,wholesome)
exclusion : -Initiates(ripened) & -Accompanies(ripened)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ThreeValuesPossible(accompanier)) & (CorrespondsUpTo(sage,wholesome)) & (-Initiates(ripened) & -Accompanies(ripened))

# THEORY recitation
# EXPECT recitation T
SagePair(neutral,good) & -SagePair(good,neutral)

# THEORY ordinary_must_match
# EXPECT ordinary_must_match F
all x.all y.(OrdinaryPair(x,y) -> (x = y))
```

```nltk-valuation
accompanier => accompanier_d
sage => sage_d
wholesome => wholesome_d
ordinary => ordinary_d
neutral => neutral_d
good => good_d
bad => bad_d
ripened => ripened_d
ThreeValuesPossible => {accompanier_d}
CorrespondsUpTo => {(sage_d,wholesome_d)}
Initiates => {ordinary_d}
Accompanies => {ordinary_d}
SagePair => {(neutral_d,good_d), (good_d,good_d), (neutral_d,neutral_d)}
OrdinaryPair => {(good_d,bad_d)}
```

## 9. Interpretive Note

**Translation note.** For ordinary action-series, the accompanier may be wholesome, unwholesome, or indeterminate whatever the initiator's quality. For the Buddha, a wholesome initiator has a wholesome accompanier; an indeterminate initiator may be followed by an indeterminate or wholesome accompanier, while a wholesome initiator is not followed by an indeterminate one. Maturation-born Consciousness is neither initiating nor accompanying because it proceeds without deliberate construction. These qualifications come from the Bhāṣya.

### Textual Notes

The Bhāṣya unit begins with `kiṃ khalu yathā pravartakaṃ tathaivānuvartakaṃ
bhavati` at [204|11] and ends with `avasitaḥ prasaṅgaḥ` at [205|11] in
`Vasubandhu/Sources/kosabhasya.txt`. The following passage begins the
discussion of `avijñapti` and restraint.

The running witness reads `vipāpkajam`, `kuślaṃ`, and a compressed list of
indeterminate Buddha-Cognitions; these are retained in the Bhāṣya study.
The final phrase `anyavyavahitaṃ hetusamutthānaṃ` is translated
provisionally as causal origination separated by an intervening cognition.
The closing objection and this qualification require further witness
comparison.

### Interpretation

The verse distinguishes causal continuity from sameness of ethical quality
at every cognitive stage. The Buddha-case is specially qualified; the
Bhāṣya also preserves a disagreement about whether the Buddha has
indeterminate consciousness. Its final exchange assigns ethical
classification of manifestation to the initiating causal sequence while
qualifying which initiator is relevant.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; it remains distinct from
consciousness (*citta*) and manifestation (*vijñapti*) in this passage. The
same `avijñapti` is classified in Form Base and Dharma Base, with
*vijñāna* bearing the stated *prati* relation to it.

## 10. OWL++ Seed
