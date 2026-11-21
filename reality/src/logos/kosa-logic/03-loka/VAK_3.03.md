# VAK_3.03 — The Formless Realm Has No Station

## 1. Sanskrit (Devanāgarī)

```sanskrit
आरूप्यधातुरस्थानः उपपत्त्या चतुर्विधः ।
निकायं जीवितं चात्र निश्रिता चित्तसन्ततिः ॥ ३.३ ॥
```

## 2. Sanskrit (IAST)

```text
ārūpyadhāturasthānaḥ upapattyā caturvidhaḥ /
nikāyaṃ jīvitaṃ cātra niśritā cittasantatiḥ // 3.3 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| ārūpya-dhātuḥ | nominative masculine singular compound | Formless Realm |
| asthānaḥ | nominative masculine singular adjective, `a-` + `sthāna` | without station |
| upapattyā | instrumental feminine singular of `upapatti` | according to rebirth / by differentiation of rebirth |
| catur-vidhaḥ | nominative masculine singular adjective | fourfold, of four kinds |
| nikāyam | accusative masculine singular | class; interpreted by the Bhāṣya as common class-character |
| jīvitam | accusative neuter singular | life; interpreted by the Bhāṣya as life-Faculty |
| atra | locative adverb | here, in this Formless Realm |
| niśritā | nominative feminine singular past participle of `ni-√śri` | resting upon, dependent upon |
| citta-santatiḥ | nominative feminine singular compound | continuity of consciousness |

The sandhi `ārūpyadhātuḥ + asthānaḥ → ārūpyadhātur asthānaḥ` joins the
subject and its predicate. `Cātra` resolves as `ca + atra`.

**Grammar tokens.** Sandhi is opened in verse order; compounds remain single tokens. `ārūpyadhātur asthānaḥ` is normalized as `ārūpya-dhātuḥ asthānaḥ`, and `cātra` as `ca atra`. The Sanskrit witness above is unchanged.

```text
# tokens: ārūpya-dhātuḥ asthānaḥ upapattyā catur-vidhaḥ nikāyam jīvitam ca atra niśritā citta-santatiḥ
```

## 4. Grammar

The first half makes two determinations of the Formless Realm. *Asthānaḥ* negates station; the Bhāṣya explains this as absence of spatial station. *Upapattyā* is instrumental: the Realm is fourfold through differentiation of rebirth, not through four spatial places.

The second half places the continuity of Consciousness here, in that Realm, and says that it depends on class and life. The accusatives *nikāyam* and *jīvitam* are the two complements of *niśritā*; the participle agrees in feminine singular with *cittasantatiḥ*. The Ābhidhārmikas expand the two supports as common class-character and life-Faculty. The Bhāṣya then subjects this account to criticism, so the expansion and the controversy remain distinct from the verse's compressed wording.

The feature grammar follows the normalized verse order. `CASE`, `NUM`, and `GENDER` connect the adjectives with the Realm and the participle with the continuity; `REF` connects “here” with the Realm. `SEM` expressions combine the two predications and the two dependencies. `INTERP=prose` marks the Bhāṣya's spatial interpretation of station; `nikaya` and `life` in the verse formula retain the unexpanded words. The fourfold count is a predicate, not a list of four individuals.

```nltk-fcfg
% start S
# tokens: ārūpya-dhātuḥ asthānaḥ upapattyā catur-vidhaḥ nikāyam jīvitam ca atra niśritā citta-santatiḥ
S[SEM=<(?realmclaim & ?continuity)>, REF=?r] -> REALMCLAUSE[REF=?r, SEM=?realmclaim] CONTINUITY[REF=?r, SEM=?continuity]
REALMCLAUSE[REF=?r, SEM=<(?no_station(?realm) & ?rebirth(?realm))>] -> REALM[CASE=nom, NUM=sg, GENDER=masc, REF=?r, SEM=?realm] NO_STATION[CASE=nom, NUM=sg, GENDER=masc, INTERP=prose, SEM=?no_station] REBIRTH[CASE=ins, SEM=?rebirth]
REALM[CASE=nom, NUM=sg, GENDER=masc, REF=formless, SEM=<formless_realm>] -> 'ārūpya-dhātuḥ'
NO_STATION[CASE=nom, NUM=sg, GENDER=masc, INTERP=prose, SEM=<\r.-HasSpatialStation(r)>] -> 'asthānaḥ'
REBIRTH[CASE=ins, SEM=<?four(?means)>] -> UPAPATTI[CASE=ins, SEM=?means] FOUR[CASE=nom, NUM=sg, GENDER=masc, SEM=?four]
UPAPATTI[CASE=ins, SEM=<rebirth>] -> 'upapattyā'
FOUR[CASE=nom, NUM=sg, GENDER=masc, SEM=<\b r.FourfoldBy(r,b)>] -> 'catur-vidhaḥ'
CONTINUITY[REF=?r, SEM=<(?objects(?supporter,?subject) & InRealm(?subject,?place))>] -> SUPPORTS[SEM=?objects] HERE[REF=?r, SEM=?place] DEPEND[CASE=nom, NUM=sg, GENDER=fem, SEM=?supporter] SUBJECT[CASE=nom, NUM=sg, GENDER=fem, SEM=?subject]
SUPPORTS[SEM=<\P x.(P(x,nikaya) & P(x,life))>] -> CLASS[CASE=acc] LIFE[CASE=acc] AND
CLASS[CASE=acc] -> 'nikāyam'
LIFE[CASE=acc] -> 'jīvitam'
AND -> 'ca'
HERE[REF=formless, SEM=<formless_realm>] -> 'atra'
DEPEND[CASE=nom, NUM=sg, GENDER=fem, SEM=<\x y.DependsOn(x,y)>] -> 'niśritā'
SUBJECT[CASE=nom, NUM=sg, GENDER=fem, SEM=<consciousness_continuity>] -> 'citta-santatiḥ'
```

```nltk-dep
'ārūpya-dhātuḥ' -> 'asthānaḥ' | 'catur-vidhaḥ' | 'citta-santatiḥ'
'catur-vidhaḥ' -> 'upapattyā'
'citta-santatiḥ' -> 'niśritā' | 'atra'
'niśritā' -> 'nikāyam' | 'jīvitam'
'jīvitam' -> 'ca'
```

**Feature chart checkpoints.** `REALMCLAUSE` spans [0, 4), `SUPPORTS` [4, 7), `CONTINUITY` [4, 10), and the root [0, 10). Agreement features constrain the Realm's predicates and the continuity's participle; the shared `REF` relates *atra* to the Formless Realm. The dependency block records a proposed analysis and token coverage, not a second semantic derivation.

## 5. Translation

### Literal Translation
> The Formless Realm has no station; it is fourfold according to rebirth.
> Here the continuity of consciousness rests upon class and life.

### Bhāṣya-informed study translation

> The Formless Realm has no spatial station and is fourfold through rebirth.
> Here, the continuity of consciousness rests upon class and the
> life-Faculty.

## 6. Philosophical Translation

> At its most abstract limit, the World System relinquishes spatial station
> without relinquishing conditioned differentiation. The Formless Realm is
> articulated through four modes of rebirth, while continuity of consciousness
> remains dependent. Form and location disappear; world-order, genesis, life,
> and continuity do not.

This is an Organon rendering. It does not translate `ārūpya` as Absolute or
identify the Formless Realm with liberation.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| dhātu | Principle in the general Organon mapping; Realm in this conventional compound | use Formless Realm for *ārūpyadhātu*, distinct from the general project mapping |
| ārūpyadhātu | Formless Realm | the Realm without form-stations but still differentiated by conditioned rebirth |
| asthāna | without station | direct negation of the `sthāna` structure used for rūpadhātu |
| adeśastha | not spatially situated | Bhāṣya clarification of `asthāna`; also predicated there of other non-spatial dharmas |
| upapatti | rebirth | mode of conditioned arising that differentiates the Formless Realm |
| nikāya | class | Kārikā term expanded by the Bhāṣya as `nikāyasabhāga` |
| nikāyasabhāga | common class-character | proposed non-material support in the Ābhidhārmika account |
| jīvita | life | Kārikā term expanded by the Bhāṣya as `jīvitendriya` |
| jīvitendriya | life-Faculty | second proposed support of consciousness-continuity |
| citta-santati | continuity of consciousness | conditioned succession of `citta` |
| niśrita | dependent upon | specifies the relevant support relation |
| samāpattiviśeṣaja | arisen from a distinctive attainment | Ābhidhārmika explanation of the strength of the proposed supports |
| ākṣepahetu | projecting cause | Sautrāntika genetic explanation of a continuity arising with or without form |

The Bhāṣya names the four formless modes of rebirth:

```text
ākāśānantyāyatana
    Essence of the infinitude of space

vijñānānantyāyatana
    Essence of the infinitude of Cognition

ākiṃcanyāyatana
    Essence of nothingness

naivasaṃjñānāsaṃjñāyatana
    Essence of neither perception nor non-perception
```

These names are Bhāṣya enumeration. Their order is not a spatial hierarchy
produced by higher and lower locations.

## 8. Logical Determination

**Reading the verse formula.** The Formless Realm has no spatial station and is fourfold by rebirth. In that Realm, the continuity of Consciousness depends on class and life. The word “spatial” follows the Bhāṣya; the formula keeps the verse's two supports under the unexpanded names `nikaya` and `life`. The formula does not assert that the Realm has four stations, nor that non-station entails an absence of conditioned continuity.

```nltk-sem
no_station : \r.-HasSpatialStation(r)
fourfold : \b r.FourfoldBy(r,b)
dependence : \x y.DependsOn(x,y)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-HasSpatialStation(formless_realm) & FourfoldBy(formless_realm,rebirth)) & ((DependsOn(consciousness_continuity,nikaya) & DependsOn(consciousness_continuity,life)) & InRealm(consciousness_continuity,formless_realm))

# THEORY abhidharmika_expansion
# EXPECT abhidharmika_expansion T
ReportsExpansion(abhidharmikas,nikaya,class_character) & ReportsExpansion(abhidharmikas,life,life_faculty)

# THEORY rejected_spatial_station
# EXPECT rejected_spatial_station F
HasSpatialStation(formless_realm) & FourfoldBy(formless_realm,rebirth)

# THEORY rejected_dependence_on_class_alone
# EXPECT rejected_dependence_on_class_alone F
DependsOn(consciousness_continuity,nikaya) & -DependsOn(consciousness_continuity,life)

# THEORY reported_sautrantika
# EXPECT reported_sautrantika T
ReportsNoMutualSupport(sautrantikas,support_pair) & ReportsFormFreeCause(sautrantikas,consciousness_continuity)
```

```nltk-valuation
formless_realm => formless_world
rebirth => rebirth_kind
consciousness_continuity => citta_series
nikaya => class_term
life => life_term
abhidharmikas => abhidharma_school
class_character => class_character_term
life_faculty => life_faculty_term
sautrantikas => sutra_school
support_pair => support_pair_term
HasSpatialStation => {}
FourfoldBy => {(formless_world,rebirth_kind)}
DependsOn => {(citta_series,class_term),(citta_series,life_term)}
InRealm => {(citta_series,formless_world)}
ReportsExpansion => {(abhidharma_school,class_term,class_character_term),(abhidharma_school,life_term,life_faculty_term)}
ReportsNoMutualSupport => {(sutra_school,support_pair_term)}
ReportsFormFreeCause => {(sutra_school,citta_series)}
```

**What the checks say.** The first formula is true in the constructed model. The two false readings respectively give the Realm a spatial station and omit life as a support. The reported Ābhidhārmika expansion and Sautrāntika alternative are recorded as reports, not silently installed as a single settled explanation. The latter report compresses the Bhāṣya's conditional causal account: its precise distinction between a projecting cause with and one without craving for form remains in the paired Bhāṣya study; the report predicate does not derive that account.

`FourfoldBy` records the fourfold claim but does not enumerate or count the four rebirth modes. `InRealm` locates the continuity in the doctrinal Realm; it does not give it a spatial station. The finite valuation tests the chosen representation, not the truth of the doctrine or the adequacy of the Sanskrit reading.

The later Bhāṣya asks why these are called *dhātu*: `svalakṣaṇadhāraṇād dhātuḥ`, a dhātu bears its own characteristic. It also distinguishes a dharma's occurring in a Realm from its being connected with that Realm through latent craving. Those are further determinations of the complete unit, not claims generated by this verse's grammar. The Organon interpretation of Principle and World System remains in §9.

## 9. Interpretive Note

**Translation note.** “Spatial” reflects the Bhāṣya's explanation `adeśastha`, not a separate word
in the Kārikā. “Common class-character” and “life-Faculty” render the
Bhāṣya's `nikāyasabhāga` and `jīvitendriya`. The commentary attributes the expanded support account to the Ābhidhārmikas and subjects it to criticism; the verse translation states its dependence claim without adding an attribution absent from the verse.

VAK 3.03 prevents the World System from being reduced to the physical world.
The negation of `sthāna` does not terminate `loka`. An ordered continuum of
conditioned existence remains, differentiated by rebirth and marked by life
and consciousness-continuity.

This makes the Formless Realm the strongest possible abstraction internal to
the World System—not the Absolute:

```text
formlessness
    still has upapatti
    still has conditioned continuity
    still has class-character and life-Faculty in the Ābhidhārmika account
    still has a projecting cause in the Sautrāntika account

therefore
    formlessness remains World
```

The large Organon architecture can now be stated more rigorously:

```text
Tāmasic World System
    kāmadhātu
        stationed desire-world
    rūpadhātu
        stationed form-world
    Formless Realm (ārūpyadhātu)
        non-stationed conditioned continuity

Pāramārthika / Pure Principles
    is not the final formless state
    is not another rebirth-mode
    is not the highest location
    comprehends and sublates the complete World System
```

This is a project-level synthesis, not Vasubandhu's assertion. Its textual
discipline lies in recognizing exactly what the Formless Realm fails to
overcome: conditioned arising and continuity. The pāramārthika can enclose the
entire World System precisely because it is not one determination within the
system's opposition of form and formlessness.

The most compact result is:

```text
Loka survives the negation of Location.

The World System is not fundamentally extension;
it is the determinate field of conditioned continuity.
```

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix citta: <http://127.0.0.1:3000/citta#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

vak:VAK_3_03 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:determines loka:ArupyaDhatu .

loka:ArupyaDhatu a organon:Realm ;
    organon:hasStationStatus organon:NonStationed ;
    organon:hasRebirthModeCount "4"^^xsd:integer ;
    organon:isDifferentiatedBy loka:Upapatti ;
    organon:hasContinuity citta:CittaSantati .

citta:CittaSantati a organon:ConditionedContinuity .

organon:AbhidharmikaSupportModel a organon:DependencyModel ;
    organon:proposesSupport loka:Nikayasabhaga,
        loka:Jivitendriya ;
    organon:isChallengedBy organon:SupportRegressObjection .

organon:SautrantikaGeneticModel a organon:CausalModel ;
    organon:groundsContinuityIn loka:AksepaHetu ;
    organon:determinesFormDependenceBy loka:CravingOrientationTowardForm .

organon:TamasicWorldSystem a organon:WorldSystem ;
    organon:hasDomain loka:KamaDhatu,
        loka:RupaDhatu,
        loka:ArupyaDhatu .

organon:ParamarthikaPurePrinciples
    a organon:ProjectLevelPrinciple ;
    organon:comprehends organon:TamasicWorldSystem ;
    organon:sublates organon:TamasicWorldSystem .
```
