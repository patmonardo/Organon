# VAK_4.08 — Manifestation and Two Grounds of Goodness

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामेऽपि निवृता नास्ति समुत्थानमसद्यतः ।
परमार्थशुभो मोक्षः स्वतो मूलह्य्रपत्रपाः ॥ ४.८ ॥
```

## 2. Sanskrit (IAST)

```text
kāme 'pi nivṛtā nāsti samutthānam asad yataḥ /
paramārthaśubho mokṣaḥ svato mūlahryapatrapāḥ // 4.8 //
```

VAK 4.07 classified karma by ethical quality and realm. VAK 4.08 first
explains the absence of obscured-indeterminate manifestation in the desire
realm, then begins a fourfold account of the grounds on which a Dharma is
classified as wholesome. This verse determines the first two grounds;
VAK 4.09 continues with the remaining two.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| kāme | locative singular | in the desire realm |
| api | particle | even; also |
| nivṛtā | nominative feminine singular adjective | obscured; the Bhāṣya supplies `vijñaptiḥ` as its subject |
| na asti | negation and third-person singular present | does not exist |
| samutthānam | nominative neuter singular | originating condition |
| asat | nominative neuter singular adjective | absent; qualifies the originating condition |
| yataḥ | causal adverb | because |
| paramārtha-śubhaḥ | nominative masculine singular compound | wholesome ultimately |
| mokṣaḥ | nominative masculine singular | liberation; identified by the Bhāṣya with nirvāṇa |
| svataḥ | indeclinable ablatival adverb | intrinsically; by its own nature |
| mūla-hrī-apatrapāḥ | compressed list in the nominative plural | the wholesome roots, `hrī`, and `apatrāpya`, as resolved by the Bhāṣya |

The verse leaves `vijñaptiḥ` understood in its first clause. The Bhāṣya
supplies it explicitly. Its final compound is likewise compressed; the
commentary resolves it as the three wholesome roots, `hrī`, and `apatrāpya`.

The final token is an editorial expansion. The separate kārikā file
reads `mūlahyrapatrapāḥ` and the running text at [202|10] has
`mūlahyar patrapāḥ`. The [following gloss](VAK_4.08_bhasya.md#L52-L56)
at [202|11–12] supplies the roots and the two additional factors.
The chart tests their classification and leaves the transmitted
spelling open.

```text
# tokens: kāme api nivṛtā na asti samutthānam asat yataḥ paramārtha-śubhaḥ mokṣaḥ svataḥ mūla-hrī-apatrapāḥ
```

## 4. Grammar

The first pāda places the understood subject in the locative `kāme`; `yataḥ` introduces the causal clause `samutthānam asat`. The second pāda contains two nominal predications: `mokṣaḥ paramārthaśubhaḥ`, and the factors `mūla`, `hrī`, and `apatrapā` qualified by `svataḥ`.

Supply manifestation with the feminine *nivṛtā*. The causal clause explains the denial in the Desire Realm. A new subject, liberation, begins the account of the wholesome.

```nltk-fcfg
% start S
# tokens: kāme api nivṛtā na asti samutthānam asat yataḥ paramārtha-śubhaḥ mokṣaḥ svataḥ mūla-hrī-apatrapāḥ
S[SEM=<(?limit & ?explanation & ?ultimate & ?intrinsic)>] -> LIMIT[SEM=?limit] EXPLANATION[SEM=?explanation] ULTIMATE[SEM=?ultimate] INTRINSIC[SEM=?intrinsic]
LIMIT[SEM=<(-OccursAt(?obscured_disclosure,?desire))>] -> REALM[CASE=loc, NUM=sg, SEM=?desire] EVEN[FORM=particle] OBSCURED[CASE=nom, NUM=sg, SEM=?obscured_disclosure] NEG[FORM=particle] IS[FORM=finite]
REALM[CASE=loc, NUM=sg, SEM=<desire>] -> 'kāme'
EVEN[FORM=particle] -> 'api'
OBSCURED[CASE=nom, NUM=sg, SEM=<obscured_disclosure>] -> 'nivṛtā'
NEG[FORM=particle] -> 'na'
IS[FORM=finite] -> 'asti'
EXPLANATION[SEM=<(AbsentAt(?origin,desire))>] -> ORIGIN[CASE=nom, NUM=sg, SEM=?origin] ABSENT[CASE=nom, NUM=sg] BECAUSE[FORM=particle]
ORIGIN[CASE=nom, NUM=sg, SEM=<origin>] -> 'samutthānam'
ABSENT[CASE=nom, NUM=sg] -> 'asat'
BECAUSE[FORM=particle] -> 'yataḥ'
ULTIMATE[SEM=<(WholesomeBy(?liberation,?ultimate))>] -> GOOD[CASE=nom, NUM=sg, SEM=?ultimate] RELEASE[CASE=nom, NUM=sg, SEM=?liberation]
GOOD[CASE=nom, NUM=sg, SEM=<ultimate>] -> 'paramārtha-śubhaḥ'
RELEASE[CASE=nom, NUM=sg, SEM=<liberation>] -> 'mokṣaḥ'
INTRINSIC[SEM=<(WholesomeBy(?roots,?intrinsic) & WholesomeBy(?shame,?intrinsic) & WholesomeBy(?concern,?intrinsic))>] -> OWN[FORM=adverb, SEM=?intrinsic] GROUP[CASE=nom, NUM=pl, SEM=?roots, SECOND=?shame, THIRD=?concern]
OWN[FORM=adverb, SEM=<intrinsic>] -> 'svataḥ'
GROUP[CASE=nom, NUM=pl, SEM=<roots>, SECOND=<shame>, THIRD=<concern>] -> 'mūla-hrī-apatrapāḥ'
```

```nltk-dep
'asti' -> 'kāme' | 'api' | 'nivṛtā' | 'na' | 'asat' | 'paramārtha-śubhaḥ' | 'svataḥ'
'asat' -> 'samutthānam' | 'yataḥ'
'paramārtha-śubhaḥ' -> 'mokṣaḥ'
'svataḥ' -> 'mūla-hrī-apatrapāḥ'
```

## 5. Translation

### Literal Translation
> Even in the desire realm, obscured [manifestation] does not occur, because
> its originating condition is absent. Liberation is wholesome ultimately;
> the roots, `hrī`, and `apatrāpya` are wholesome intrinsically.

### Bhāṣya-informed study translation

> Even in the desire realm, obscured manifestation does not arise because its
> originating condition is absent. Liberation is ultimately wholesome; the
> roots, *hrī*, and *apatrāpya* are wholesome by their own nature.

## 6. Philosophical Translation

> Even in the desire realm, obscured [manifestation] does not occur, because its originating condition is absent. Liberation is wholesome ultimately; the roots, ethical self-respect, and moral circumspection are wholesome intrinsically.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `vijñapti` | manifestation / disclosure | bodily or verbal action in its outwardly manifest mode |
| `nivṛta` | obscured | in `nivṛtāvyākṛta`, obscured but ethically indeterminate |
| `avyākṛta` | ethically indeterminate | neither wholesome nor unwholesome |
| `samutthāna` | originating condition | the Consciousness from which the manifestation is produced |
| `vitarka`, `vicāra` | initial application, sustained examination | factors of the Consciousness required for the manifestation described |
| `bhāvanāprahātavya` | to be abandoned through cultivation | class of Consciousness that can produce the relevant manifestation |
| `darśanaprahātavya` | to be abandoned through seeing | class described as proceeding inwardly |
| `kuśala`, `śubha` | wholesome | ethical classification determined here by two of four grounds |
| `paramārthataḥ` | ultimately | ground exemplified by liberation / nirvāṇa |
| `svabhāvataḥ`, `svataḥ` | intrinsically | ground exemplified by the three wholesome roots, `hrī`, and `apatrāpya` |
| `saṃprayogataḥ` | by association | third ground, treated in VAK 4.09 |
| `samutthānataḥ` | by originating condition | fourth ground, treated in VAK 4.09 |
| `mokṣa`, `nirvāṇa` | liberation, nirvāṇa | liberation is identified with the complete pacification of suffering and supreme security |
| `kuśalamūla` | wholesome root | one of the three factors wholesome intrinsically |
| `hrī` | ethical self-respect | wholesome intrinsically |
| `apatrāpya` | moral circumspection | wholesome intrinsically |

## 8. Logical Determination

Manifestation requires an originating Consciousness with *vitarka* and
*vicāra* that belongs to the class abandoned through cultivation. The first
requirement excludes manifestation above Brahmaloka in the account being
explained; the second excludes the obscured-indeterminate case in the desire
realm. Ethical wholesomeness, however, has four distinct grounds;
this verse determines liberation as wholesome ultimately and the three roots,
*hrī*, and *apatrāpya* as wholesome by their own nature.

The Bhāṣya allows obscured manifestation in Brahmaloka on the stated account. The precise gesture attributed to Mahābrahmā remains uncertain.

```nltk-sem
limit : -OccursAt(obscured_disclosure,desire)
explanation : AbsentAt(origin,desire)
ultimate : WholesomeBy(liberation,ultimate)
intrinsic : WholesomeBy(roots,intrinsic) & WholesomeBy(shame,intrinsic) & WholesomeBy(concern,intrinsic)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-OccursAt(obscured_disclosure,desire)) & (AbsentAt(origin,desire)) & (WholesomeBy(liberation,ultimate)) & (WholesomeBy(roots,intrinsic) & WholesomeBy(shame,intrinsic) & WholesomeBy(concern,intrinsic))

# THEORY restricted_denial
# EXPECT restricted_denial T
OccursAt(obscured_disclosure,brahmaloka) & -OccursAt(obscured_disclosure,desire)

# THEORY all_intrinsic
# EXPECT all_intrinsic F
all x.(WholesomeBy(x,ultimate) -> WholesomeBy(x,intrinsic))
```

```nltk-valuation
obscured_disclosure => obscured_disclosure_d
brahmaloka => brahmaloka_d
origin => origin_d
desire => desire_d
liberation => liberation_d
ultimate => ultimate_d
roots => roots_d
intrinsic => intrinsic_d
shame => shame_d
concern => concern_d
OccursAt => {(obscured_disclosure_d,brahmaloka_d)}
AbsentAt => {(origin_d,desire_d)}
WholesomeBy => {(liberation_d,ultimate_d), (roots_d,intrinsic_d), (shame_d,intrinsic_d), (concern_d,intrinsic_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya reports the Brahmaloka example and offers an alternative account at higher dhyāna levels, including the *vitarka*–*vicāra* condition. It explains liberation's ultimate wholesomeness as complete pacification of suffering and supreme security; the roots, *hrī*, and *apatrāpya* are wholesome intrinsically, not through another wholesome factor.

### Textual Notes

The natural unit runs from [201|18] through [202|12] in
`Vasubandhu/Sources/kosabhasya.txt`; `saṃprayogeṇa tadyuktāḥ` at [202|13]
begins VAK 4.09.

The running witness reads `nivṛktāvyākṛtā`, `kṣiptavāt`, and `svabhāevna`,
and gives the final verse phrase in a rough form. These readings are retained
in the source record; the study follows the Bhāṣya's explanation without
silently normalizing the witness. The Sanskrit describes Mahābrahmā's
deceitful act as bodily action, while the [parallel Chinese translations](https://www2.hf.uio.no/polyglotta/index.php?cid=503127&level=1&page=fulltext&vid=511&view=fulltext)
describe speech and self-praise. The precise form of that anecdotal act
remains unsettled.

### Interpretation

The first half explains a restriction on obscured-indeterminate
manifestation. The second half prevents that causal explanation from becoming
a universal rule for ethical classification: the Bhāṣya distinguishes four
grounds—ultimate, intrinsic, associative, and originating-condition—and
explains only the first two here.

The Bhāṣya's intervening question names the **Sound Essence**
(*śabdāyatana*), asking how sound caused by external Great Elements can
occur above Brahmaloka when verbal manifestation is denied there. The
question does **not** say that Sound Principles (*śabda-dhātu*) are absent.
In the Organon reading, *vāg-vijñapti* can be tested as an immediate
determination at the Sound Principle level, while Sound Essence names the
mediated auditory relation at issue in the question. The move from
Great-Element cause to Sound Essence does not by itself establish verbal
manifestation. This is a project-level distinction, not a substitution
of Sound Principle for *vāg-vijñapti* in the Sanskrit. Sound's role as a
Verbal Relation belongs to the *Nāma* determination; the Kośa also
classifies sound among Form.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; it is distinct from the consciousness
(*citta*) discussed as a producing condition in this passage. The same
`avijñapti` is classified in Form Base and Dharma Base, with *vijñāna*
bearing the stated *prati* relation to it.

## 10. OWL++ Seed
