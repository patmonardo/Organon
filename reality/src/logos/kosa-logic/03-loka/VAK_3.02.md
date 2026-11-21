# VAK_3.02 — Seventeen Stations of the Form Realm

## 1. Sanskrit (Devanāgarī)

```sanskrit
ऊर्ध्वं सप्तदशस्थानो रूपधातुः पृथक् पृथक् ।
ध्यानं त्रिभूमिकं तत्र चतुर्थं त्वष्टभूमिकम् ॥ ३.२ ॥
```

## 2. Sanskrit (IAST)

```text
ūrdhvaṃ saptadaśasthāno rūpadhātuḥ pṛthak pṛthak /
dhyānaṃ tribhūmikaṃ tatra caturthaṃ tvaṣṭabhūmikam // 3.2 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| ūrdhvam | adverbial accusative / indeclinable use of `ūrdhva` | above, upward from the Desire Realm |
| saptadaśa-sthānaḥ | nominative masculine singular possessive compound | having seventeen stations |
| rūpa-dhātuḥ | nominative masculine singular compound | Form Realm |
| pṛthak pṛthak | repeated indeclinable | separately, each distinctly |
| dhyānam | nominative neuter singular | a dhyāna; meditative absorption-order |
| tri-bhūmikam | nominative neuter singular adjective | having three levels or grounds |
| tatra | locative adverb | there, within the Form Realm |
| caturtham | nominative neuter singular | the fourth dhyāna |
| tu | contrastive particle | but, whereas |
| aṣṭa-bhūmikam | nominative neuter singular adjective | having eight levels or grounds |

The transmitted `tvaṣṭabhūmikam` resolves as `tu + aṣṭa-bhūmikam`. The
Bhāṣya glosses distributive `pṛthak pṛthak` with `pratyekam`, “each
separately.”

**Grammar tokens.** The normalized stream opens sandhi and retains compounds as units. `tvaṣṭabhūmikam` is resolved as `tu aṣṭa-bhūmikam`; the Sanskrit witness above remains unchanged. The comparison with the Desire Realm and the first three dhyānas are supplied from the Bhāṣya, not added as Sanskrit tokens.

```text
# tokens: ūrdhvam saptadaśa-sthānaḥ rūpa-dhātuḥ pṛthak pṛthak dhyānam tri-bhūmikam tatra caturtham tu aṣṭa-bhūmikam
```

## 4. Grammar

The verse first says that the Form Realm is above and has seventeen stations. The Bhāṣya supplies the comparison: above the Desire Realm. It then answers how the stations are distributed: *pṛthak pṛthak* means “each separately,” and the Bhāṣya identifies the first three dhyānas as the scope of that distribution. Each has three levels; *tu* contrasts the fourth, which has eight. *Tatra*, “there,” locates these dhyānas in the Form Realm.

The feature grammar follows the verse's word order. `CASE`, `NUM`, and `GENDER` express agreement in the two nominal predications. `REF` connects “there” to the Form Realm. `SUPPLIED=prose` marks where the Bhāṣya resolves the comparison and the first-three scope; it does not add words to the token stream. `SEM` carries meanings that combine at each phrase. The grammar models the counts as predicates; it does not itself count seventeen stations or derive the sum.

```nltk-fcfg
% start S
# tokens: ūrdhvam saptadaśa-sthānaḥ rūpa-dhātuḥ pṛthak pṛthak dhyānam tri-bhūmikam tatra caturtham tu aṣṭa-bhūmikam
S[SEM=<(?realmclause & ?distribution & ?fourth)>, REF=?r] -> REALMCLAUSE[REF=?r, SEM=?realmclause] DISTRIBUTION[REF=?r, SEM=?distribution] FOURTH[REF=?r, SEM=?fourth]
REALMCLAUSE[REF=?r, SEM=<(?above(?realm) & ?stations(?realm))>] -> ABOVE[SUPPLIED=prose, SEM=?above] STATIONS[CASE=nom, NUM=sg, GENDER=masc, SEM=?stations] REALM[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?realm]
ABOVE[SUPPLIED=prose, SEM=<\r.Above(r,desire_realm)>] -> 'ūrdhvam'
STATIONS[CASE=nom, NUM=sg, GENDER=masc, SEM=<\r.SeventeenStations(r)>] -> 'saptadaśa-sthānaḥ'
REALM[CASE=nom, NUM=sg, GENDER=masc, REF=form, SEM=<form_realm>] -> 'rūpa-dhātuḥ'
DISTRIBUTION[REF=?r, SEM=<?dist(?levels,?place)>] -> EACH[SUPPLIED=prose, SEM=?dist] DHYANA[CASE=nom, NUM=sg, GENDER=neut] THREE[CASE=nom, NUM=sg, GENDER=neut, SEM=?levels] THERE[REF=?r, SEM=?place]
EACH[SUPPLIED=prose, SEM=<\P r.(P(first_dhyana) & P(second_dhyana) & P(third_dhyana) & InRealm(first_dhyana,r) & InRealm(second_dhyana,r) & InRealm(third_dhyana,r))>] -> 'pṛthak' 'pṛthak'
DHYANA[CASE=nom, NUM=sg, GENDER=neut] -> 'dhyānam'
THREE[CASE=nom, NUM=sg, GENDER=neut, SEM=<\d.ThreeLevels(d)>] -> 'tri-bhūmikam'
THERE[REF=form, SEM=<form_realm>] -> 'tatra'
FOURTH[REF=form, SEM=<?levels(?d) & InRealm(?d,form_realm)>] -> ORDINAL[CASE=nom, NUM=sg, GENDER=neut, SEM=?d] CONTRAST EIGHT[CASE=nom, NUM=sg, GENDER=neut, SEM=?levels]
ORDINAL[CASE=nom, NUM=sg, GENDER=neut, SEM=<fourth_dhyana>] -> 'caturtham'
CONTRAST -> 'tu'
EIGHT[CASE=nom, NUM=sg, GENDER=neut, SEM=<\d.EightLevels(d)>] -> 'aṣṭa-bhūmikam'
```

```nltk-dep
'rūpa-dhātuḥ' -> 'ūrdhvam' | 'saptadaśa-sthānaḥ' | 'dhyānam' | 'caturtham'
'dhyānam' -> 'pṛthak' | 'tri-bhūmikam' | 'tatra'
'caturtham' -> 'tu' | 'aṣṭa-bhūmikam'
```

**Feature chart checkpoints.** `REALMCLAUSE` spans [0, 3), `DISTRIBUTION` [3, 8), `FOURTH` [8, 11), and the root [0, 11). The agreement features constrain the stated rules; the shared reference links the Realm with “there.” The fourth-clause referent is fixed in its rule. The dependency block records token vocabulary and a proposed analysis, not a second semantic derivation; it does not distinguish the two occurrences of *pṛthak*.

## 5. Translation

### Literal Translation
> Above, the Form Realm has seventeen stations. There, each [of the first
> three] dhyānas has three levels, but the fourth has eight levels.

### Bhāṣya-informed study translation

> Above the Desire Realm lies the Form Realm, comprising seventeen stations.
> Its first three dhyānas each have three levels, while the fourth has
> eight.

## 6. Philosophical Translation

> The World System rises above the Desire Realm into the Form Realm, yet
> remains internally ordered World. Here dhyāna is not merely an inward state:
> it articulates a cosmic hierarchy of grounds and stations. The first three
> dhyāna-orders each have three levels, and the fourth has eight, yielding the
> seventeen stations of refined form.

This is the Organon rendering of the verse's structure. “World System” and
“cosmic hierarchy” do not replace the close translations `rūpadhātu`,
`dhyāna`, `bhūmi`, or `sthāna`.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| ūrdhvam | above | ordered vertical relation to kāmadhātu; not liberation or transcendence beyond World |
| dhātu | Principle in the general Organon mapping; Realm in the conventional compound here | retain Form Realm for *rūpadhātu*; do not use Realm as the general Organon rendering |
| rūpadhātu | Form Realm | the Realm of refined Form above kāmadhātu and organized through dhyāna |
| sthāna | station | determinate position within a Realm; not automatically a distinct structural ground |
| dhyāna | dhyāna | meditative absorption functioning here as a principle of world-articulation |
| bhūmi | level / ground | a distinct structural level within a dhyāna-order |
| pṛthak pṛthak | each separately | distributive rule applied to the first three dhyānas |
| pratyekam | each individually | Bhāṣya clarification of `pṛthak pṛthak` |
| utkṛṣṭatara | more elevated | Bhāṣya description of Mahābrahmā's exceptional station |
| bhūmyantara | distinct ground | Bhāṣya criterion denied of Mahābrahmā by the Kāśmīras |

The seventeen-station scheme is:

```text
First dhyāna
    Brahmakāyika
    Brahmapurohita
    Mahābrahmā

Second dhyāna
    Parīttābha
    Apramāṇābha
    Ābhāsvara

Third dhyāna
    Parīttaśubha
    Apramāṇaśubha
    Śubhakṛtsna

Fourth dhyāna
    Anabhraka
    Puṇyaprasava
    Bṛhatphala
    Abṛha
    Atapa
    Sudṛśa
    Sudarśana
    Akaniṣṭha
```

The names are Bhāṣya enumeration, not wording present in the Kārikā.

## 8. Logical Determination

**Reading the formula.** The first clause says that the Form Realm is above the Desire Realm and has seventeen stations. The next says that the first, second, and third dhyānas are each three-levelled and belong to the Form Realm. The last says that the fourth is eight-levelled and belongs there. The comparison and the scope of the first three follow the Bhāṣya. The contrastive *tu* marks the distinction in the grammar; no additional logical connective for contrast is claimed.

```nltk-sem
above : \r.Above(r,desire_realm)
three_levels : \d.ThreeLevels(d)
eight_levels : \d.EightLevels(d)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Above(form_realm,desire_realm) & SeventeenStations(form_realm)) & (ThreeLevels(first_dhyana) & ThreeLevels(second_dhyana) & ThreeLevels(third_dhyana) & InRealm(first_dhyana,form_realm) & InRealm(second_dhyana,form_realm) & InRealm(third_dhyana,form_realm)) & (EightLevels(fourth_dhyana) & InRealm(fourth_dhyana,form_realm))

# THEORY reported_kashmira
# EXPECT reported_kashmira T
ReportsSixteen(kashmiras,form_realm) & ElevatedWithin(mahabrahma,brahmapurohitas) & -DistinctGround(mahabrahma)

# THEORY rejected_three_for_fourth
# EXPECT rejected_three_for_fourth F
ThreeLevels(fourth_dhyana) & EightLevels(fourth_dhyana)

# THEORY counterexample_rank_entails_ground
# EXPECT counterexample_rank_entails_ground T
exists x.(ElevatedWithin(x,brahmapurohitas) & -DistinctGround(x))
```

```nltk-valuation
form_realm => form_world
desire_realm => desire_world
first_dhyana => dhyana_one
second_dhyana => dhyana_two
third_dhyana => dhyana_three
fourth_dhyana => dhyana_four
kashmiras => kashmira_group
mahabrahma => maha
brahmapurohitas => brahma_group
Above => {(form_world,desire_world)}
SeventeenStations => {form_world}
ThreeLevels => {dhyana_one,dhyana_two,dhyana_three}
EightLevels => {dhyana_four}
InRealm => {(dhyana_one,form_world),(dhyana_two,form_world),(dhyana_three,form_world),(dhyana_four,form_world)}
ReportsSixteen => {(kashmira_group,form_world)}
ElevatedWithin => {(maha,brahma_group)}
DistinctGround => {}
```

**What the model tests.** The verse formula is true in this deliberately constructed model. The rejected reading assigns three levels to the fourth dhyāna and is false in that model. The final formula exhibits a counterexample to the proposed inference that elevated position entails a distinct ground: Mahābrahmā is elevated within the Brahmapurohitas but is not a distinct ground. That counterexample represents the **reported Kāśmīra account**, not an adjudication between the two counts. The status of the house analogy is left open in the paired Bhāṣya study.

The counts `SeventeenStations`, `ThreeLevels`, and `EightLevels` are primitive predicates here. The model does not enumerate or prove the distinctness of the seventeen stations, or derive 17 from 3 + 3 + 3 + 8. The names of those stations and the sixteenfold alternative come from the Bhāṣya, not the verse grammar. Model satisfaction checks this interpretation's behavior; it does not establish the Sanskrit reading independently.

The source distinction between station and ground also matters for the Organon World System interpretation in §9: a higher position within the Realm does not by itself establish a distinct ground, nor does upward placement itself state release from World. The latter is an interpretive distinction, not an extra predicate derived from *ūrdhvam*.

## 9. Interpretive Note

**Translation note.** “Above the Desire Realm,” “the first three,” and the sixteenfold alternative
are Bhāṣya determinations. The Kārikā itself states “above,” seventeen
stations, the distributive three-level rule, and the eight-level exception.

This verse makes the scale of Loka-nirdeśa unmistakable. We are not receiving
a parade of gods detached from philosophical necessity. We are receiving a
World System whose modes of consciousness, grounds, stations, inhabitants,
and Cosmic Frame are internally correlated.

The first great result is that dhyāna belongs to the architecture of Cosmos.
Within the Kośa's presentation, a meditative distinction can articulate a
Realm. “Inner state” and “cosmic station” therefore cannot simply be
presupposed as two unrelated orders.

The second result is negative but decisive: ascent within the World System is
not transcendence of the World System. `Ūrdhvam` carries us from the Desire
Realm to the Form Realm, but every dhyāna-level remains a `bhūmi`, every
station remains a `sthāna`, and the Form Realm remains conditioned existence.

This gives the Organon project room to think big while remaining textually
clean:

```text
Tāmasic World System
    Desire Realm (kāmadhātu)
    Form Realm (rūpadhātu)
    Formless Realm (ārūpyadhātu)
    every internal ascent and refinement

Pāramārthika
    does not occupy the highest station inside that system
    comprehends the system as a whole
    sublates its claim to independent ultimacy
    preserves its determinate articulation within a higher truth
```

Here **Tāmasic World System** and **Pāramārthika** are explicit project-level
determinations, not terms or conclusions of VAK 3.02. Sublation does not mean
that the articulated world is erased. It means that the complete cosmic order
is enclosed and comprehended: retained as determinate appearance, overcome in
its claim to independent ultimacy.

The scale relation is therefore not:

```text
kāmadhātu → rūpadhātu → ārūpyadhātu → pāramārthika
```

as though the Pure Principles were one more cosmic address. It is:

```text
Pāramārthika / Pure Principles
    comprehends and sublates
        the entire Tāmasic World System
            kāmadhātu
            rūpadhātu
            ārūpyadhātu
```

That is the large philosophical promise of Loka-nirdeśa: it may supply the
complete Cosmic Frame and articulated World System which the pāramārthika does
not merely abandon, but comprehends.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

vak:VAK_3_02 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:RupaDhatu .

loka:RupaDhatu a organon:Realm ;
    organon:isAbove loka:KamaDhatu ;
    organon:hasStationCount "17"^^xsd:integer ;
    organon:isArticulatedBy loka:DhyanaOrder .

loka:FirstDhyana a loka:Dhyana ;
    organon:hasGroundCount "3"^^xsd:integer .

loka:SecondDhyana a loka:Dhyana ;
    organon:hasGroundCount "3"^^xsd:integer .

loka:ThirdDhyana a loka:Dhyana ;
    organon:hasGroundCount "3"^^xsd:integer .

loka:FourthDhyana a loka:Dhyana ;
    organon:hasGroundCount "8"^^xsd:integer .

organon:Sthana a organon:PositionType .
organon:Bhumi a organon:GroundType .

organon:HigherStationDoesNotEntailDistinctGround
    a organon:IndividuationConstraint ;
    organon:reportedFor loka:KashmiraSixteenStationAccount .

organon:TamasicWorldSystem a organon:WorldSystem ;
    organon:hasDomain loka:KamaDhatu,
        loka:RupaDhatu,
        loka:ArupyaDhatu .

organon:ParamarthikaPurePrinciples
    a organon:ProjectLevelPrinciple ;
    organon:comprehends organon:TamasicWorldSystem ;
    organon:sublates organon:TamasicWorldSystem .
```
