# VAK_3.35 — Formless Ranging and Influx

## 1. Sanskrit (Devanāgarī)


```sanskrit
चत्वारोऽरूपिसामन्ते रूपगाः एक ऊर्ध्वगः ।
एको मौले स्वविषयः सर्वेऽष्टादश सास्रवाः ॥ ३.३५ ॥
```

## 2. Sanskrit (IAST)


```text
catvāro 'rūpisāmante rūpagāḥ eka ūrdhvagaḥ /
eko maule svaviṣayaḥ sarve 'ṣṭādaśa sāsravāḥ // 3.35 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| catvāraḥ | nominative masculine plural numeral | four Mental Rangings |
| arūpisāmante | locative singular compound | at the threshold of the Formless realm |
| rūpagāḥ | nominative masculine plural; `rūpa` + `ga` | Form-directed; taking the fourth dhyāna as Support |
| ekaḥ | nominative masculine singular | one Mental Ranging |
| ūrdhvagaḥ | nominative masculine singular | upward-directed; taking the Formless realm as Support |
| maule | locative singular of `maula` | in a fundamental, rather than threshold, Formless attainment |
| svaviṣayaḥ | nominative masculine singular | having its own Condition as its range |
| sarve | nominative masculine plural | all |
| aṣṭādaśa | nominative masculine plural numeral | the complete eighteen mental rangings |
| sāsravāḥ | nominative masculine plural; `sa` + `āsrava` | with Influx |

The first three clauses complete the distribution of rangings connected with
the Formless realm. The last clause predicates `sāsrava` of the complete
eighteenfold class.

**Grammar tokens.** Sandhi is opened in verse order: `catvāro 'rūpi-` is
represented as `catvāraḥ arūpi-`, `eko` as `ekaḥ`, and `sarve 'ṣṭādaśa`
as `sarve aṣṭādaśa`. Editorial hyphens expose selected compounds without
changing the transmitted verse.

```text
# tokens: catvāraḥ arūpi-sāmante rūpa-gāḥ ekaḥ ūrdhva-gaḥ ekaḥ maule sva-viṣayaḥ sarve aṣṭādaśa sāsravāḥ
```

## 4. Grammar


The first hemistich concerns the threshold of the first formless attainment:

```text
arūpi-sāmante
    catvāraḥ rūpa-gāḥ
    ekaḥ ūrdhva-gaḥ

at the formless threshold,
    four are Form-directed
    one is upward-directed
```

The Bhāṣya identifies the threshold as the approach to the Essence of Infinite
Space. The four range toward Form, Sound, Tangible, and Dharma in the fourth
dhyāna; the upward-directed one is a Dharma-Ranging directed to the Formless
realm.

The second hemistich distinguishes the fundamental attainment and closes the
classification:

```text
maule
    ekaḥ sva-viṣayaḥ

in the fundamental [formless attainment],
    one has its own field

sarve aṣṭādaśaḥ sāsravāḥ
    = all eighteen have Influx
```

The single ranging in the fundamental Formless attainment is a
Dharma-Ranging whose Support is the Formless realm itself.

The chart keeps the plural four and singular one determinations apart.
`CASE`, `NUM`, and `GENDER` unify the four with “Form-directed,” each
singular one with its respective predicate, and “all” with “with Influx.”
`STATION` distinguishes threshold and fundamental attainment. The Bhāṣya
supplies the four specific Rangings, the Dharma-Ranging, and the respective
Supports; the group predicates record the verse's claims rather than derive
these details.

```nltk-fcfg
% start S
# tokens: catvāraḥ arūpi-sāmante rūpa-gāḥ ekaḥ ūrdhva-gaḥ ekaḥ maule sva-viṣayaḥ sarve aṣṭādaśa sāsravāḥ
S[SEM=<(?four & ?up & ?fundamental & ?influx)>] -> THRESHOLD_FOUR[SEM=?four] THRESHOLD_ONE[SEM=?up] FUNDAMENTAL[SEM=?fundamental] INFLUX[SEM=?influx]
THRESHOLD_FOUR[STATION=threshold, SUPPLIED=prose, SEM=<?predicate(?station)>] -> FOUR[CASE=nom, NUM=?n, GENDER=?g] THRESHOLD[CASE=loc, NUM=sg, SEM=?station] FORM_GOING[CASE=nom, NUM=?n, GENDER=?g, SEM=?predicate]
FOUR[CASE=nom, NUM=pl, GENDER=masc] -> 'catvāraḥ'
THRESHOLD[CASE=loc, NUM=sg, SEM=<formless_threshold>] -> 'arūpi-sāmante'
FORM_GOING[CASE=nom, NUM=pl, GENDER=masc, SEM=<\s.FourFormDirected(s)>] -> 'rūpa-gāḥ'
THRESHOLD_ONE[STATION=threshold, SUPPLIED=prose, SEM=<OneUpwardDirected(formless_threshold)>] -> ONE[CASE=nom, NUM=?n, GENDER=?g] UPWARD[CASE=nom, NUM=?n, GENDER=?g]
ONE[CASE=nom, NUM=sg, GENDER=masc] -> 'ekaḥ'
UPWARD[CASE=nom, NUM=sg, GENDER=masc] -> 'ūrdhva-gaḥ'
FUNDAMENTAL[STATION=fundamental, SUPPLIED=prose, SEM=<?predicate(?station)>] -> ONE[CASE=nom, NUM=?n, GENDER=?g] FUNDAMENTAL_WORD[CASE=loc, NUM=sg, SEM=?station] OWN_CONDITION[CASE=nom, NUM=?n, GENDER=?g, SEM=?predicate]
FUNDAMENTAL_WORD[CASE=loc, NUM=sg, SEM=<fundamental_formless>] -> 'maule'
OWN_CONDITION[CASE=nom, NUM=sg, GENDER=masc, SEM=<\s.OneOwnCondition(s)>] -> 'sva-viṣayaḥ'
INFLUX[SUPPLIED=prose, SEM=<?predicate(?group)>] -> ALL[CASE=nom, NUM=?n, GENDER=?g] EIGHTEEN[SEM=?group] WITH_INFLUX[CASE=nom, NUM=?n, GENDER=?g, SEM=?predicate]
ALL[CASE=nom, NUM=pl, GENDER=masc] -> 'sarve'
EIGHTEEN[SEM=<eighteen_rangings>] -> 'aṣṭādaśa'
WITH_INFLUX[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.AllWithInflux(g)>] -> 'sāsravāḥ'
```

```nltk-dep
'catvāraḥ' -> 'arūpi-sāmante' | 'rūpa-gāḥ' | 'ūrdhva-gaḥ' | 'maule' | 'sāsravāḥ'
'ūrdhva-gaḥ' -> 'ekaḥ'
'maule' -> 'ekaḥ' | 'sva-viṣayaḥ'
'sāsravāḥ' -> 'sarve' | 'aṣṭādaśa'
```

The root covers eleven normalized tokens. There are two occurrences of
`ekaḥ`; the dependency block records their spelling without positional
indices, so it is a structural sketch rather than a distinct indexed parse.

## 5. Translation


### Literal Translation
> At the threshold of the Formless realm, four are Form-directed and one is
> upward-directed. In the fundamental [Formless attainment], one has its own
> Condition. All eighteen have Influx.

### Bhāṣya-informed study translation

> At the threshold of the Formless realm, four are directed to the Form realm,
> one goes higher. In the fundamental [attainment], one has its own Condition.
> All eighteen have Influx.

## 6. Philosophical Translation


The Vaibhāṣika account completes the distribution of Mental Rangings and
states that all eighteen have Influx. The alternative sūtra interpretation,
explicitly attributed to “another,” narrows *manopavicāra* to reactive
attraction, repulsion, and neutrality without discriminative consideration.
The six stable dwellings name the counter-operation: equanimity, recollection,
and clear comprehension. The distinction concerns how the field is traversed,
not whether Feeling or wholesome cognition continues.

This project-level distinction separates the Vaibhāṣika distribution of
Mental Rangings from the narrower practical sūtra interpretation. The latter
changes the mode of traversal, not the field of available Conditions.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| arūpisāmanta | Formless threshold | approach attainment to the Essence of Infinite Space |
| ākāśānantyāyatanasāmantaka | threshold of the Essence of Infinite Space | Bhāṣya's exact specification of `arūpisāmanta` |
| rūpaga | Form-directed | taking the fourth dhyāna as Support |
| ūrdhvaga | upward-directed | taking the Formless realm as Support |
| maula | fundamental attainment | fully established formless attainment, contrasted with its threshold |
| svaviṣaya | having its own Condition | taking the Formless realm itself as Support |
| vyavacchinnālambana | distinctly delimited Support | ground for separately counting several Rangings |
| paripiṇḍitālambana | collectively taken Support | Conditions gathered rather than separately delimited |
| saṃbhinnālambana | mixed Support | gathered Conditions counted under one Dharma-Ranging |
| sāsrava | with Influx | status of all eighteen in the Vaibhāṣika classification |
| anāsrava | without Influx | explicitly denied of these eighteen |
| sāṃkleśika | afflicted | alternative sūtra-reading's narrower functional determination of Mental Ranging |
| anunīyate | is drawn along | reactive traversal |
| pratihanyate | is repelled | reactive traversal |
| apratisaṃkhyāya upekṣate | remains neutral without discriminative consideration | non-discriminative neutral traversal |
| sātatāvihāra | stable mode of dwelling | practical counter-form to reactive mental ranging |
| gardhāśrita | grounded in attachment | afflicted basis of an affective mode |
| naiṣkramyāśrita | grounded in renunciation | wholesome basis of an affective mode |
| samanvāgata | possessed / endowed with | relation in the distribution by birth and level |

The Bhāṣya preserves two different scopes:

```text
Vaibhāṣika extension:
    eighteen classified Mental Rangings, all with Influx

alternative sūtra intension:
    specifically afflicted modes by which Mind ranges
```

## 8. Logical Determination

**Reading the verse formula.** At the Formless threshold there are four
Form-directed Rangings and one upward-directed Ranging. At the fundamental
attainment one has its own Condition. The eighteenfold group has Influx.
The interpretation of the stations, the Supports, and the affected group is
supplied by the Bhāṣya.

```nltk-sem
threshold_four : FourFormDirected(formless_threshold)
threshold_one : OneUpwardDirected(formless_threshold)
fundamental : OneOwnCondition(fundamental_formless)
influx : AllWithInflux(eighteen_rangings)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
FourFormDirected(formless_threshold) & OneUpwardDirected(formless_threshold) & OneOwnCondition(fundamental_formless) & AllWithInflux(eighteen_rangings)

# THEORY threshold_supports
# EXPECT threshold_supports T
FormDirected(threshold_form) & HasSupport(threshold_form,fourth_dhyana) & UpwardDirected(threshold_dharma) & HasSupport(threshold_dharma,formless_realm)

# THEORY fundamental_support
# EXPECT fundamental_support T
DharmaRanging(fundamental_ranging) & HasSupport(fundamental_ranging,formless_realm) & -HasSupport(fundamental_ranging,fourth_dhyana)

# THEORY class_with_influx
# EXPECT class_with_influx T
all x.(TechnicalRanging(x) -> WithInflux(x))

# THEORY influx_implies_affliction
# EXPECT influx_implies_affliction F
all x.(WithInflux(x) -> Afflicted(x))

# THEORY alternative_interpretation
# EXPECT alternative_interpretation T
ReportsNarrowAfflictedRanging(other_interpreter) & WithInflux(wholesome_gladness) & Wholesome(wholesome_gladness) & -Afflicted(wholesome_gladness)
```

```nltk-valuation
formless_threshold => threshold_d
fundamental_formless => fundamental_station_d
eighteen_rangings => group_d
threshold_form => form_ranging_d
threshold_dharma => higher_ranging_d
fundamental_ranging => fundamental_ranging_d
fourth_dhyana => fourth_d
formless_realm => formless_d
other_interpreter => interpreter_d
wholesome_gladness => wholesome_gladness_d
FourFormDirected => {threshold_d}
OneUpwardDirected => {threshold_d}
OneOwnCondition => {fundamental_station_d}
AllWithInflux => {group_d}
FormDirected => {form_ranging_d}
UpwardDirected => {higher_ranging_d}
DharmaRanging => {higher_ranging_d,fundamental_ranging_d}
HasSupport => {(form_ranging_d,fourth_d),(higher_ranging_d,formless_d),(fundamental_ranging_d,formless_d)}
TechnicalRanging => {form_ranging_d,higher_ranging_d,fundamental_ranging_d}
WithInflux => {form_ranging_d,higher_ranging_d,fundamental_ranging_d,wholesome_gladness_d}
Afflicted => {form_ranging_d,higher_ranging_d,fundamental_ranging_d}
Wholesome => {wholesome_gladness_d}
ReportsNarrowAfflictedRanging => {interpreter_d}
```

**What the checks say.** The Bhāṣya identifies four Form-directed Rangings
at the threshold, with the fourth dhyāna as Support: Form, Sound, Tangible,
and Dharma. One upward-directed Dharma-Ranging takes the Formless realm as
Support. The count of four assumes separately delimited Supports; when they
are gathered, the Bhāṣya counts one mixed-Support Dharma-Ranging. The
valuation illustrates selected cases; its group predicates do not enumerate
or prove the four and one.

All eighteen technical Rangings are with Influx. The universal formula is
restricted to the model's illustrative `TechnicalRanging` extension; it does
not establish that this sample contains eighteen instances. With Influx does
not by itself mean afflicted. The wholesome-gladness example makes that
distinction explicit and preserves the Bhāṣya's contrast with the narrower
sūtra interpretation offered by “another”: that account identifies the
Mental Rangings to be countered as afflicted attraction, repulsion, and
neutrality without discriminative consideration. It is a reported view, not
a verdict silently attributed to Vasubandhu.

The Bhāṣya gives the six stable dwellings as counteragents and retains the
possibility of an Arhat's wholesome worldly gladness with Dharma as Support.
The dense possession calculation and the stated warrant for the thirty-six
Teacher's terms remain textually provisional in the paired study. The unit
ends by closing the exposition of the Becoming limb called Feeling.

## 9. Interpretive Note


**Translation note.** At the threshold of the first Formless attainment, the four
Form, Sound, Tangible, and Dharma Rangings take the fourth dhyāna as Support; one
Dharma-Ranging takes the higher Formless realm as Support. In a fundamental
Formless attainment, only one Dharma-Ranging occurs, taking its own Formless realm
as Support. The Vaibhāṣika classification holds all eighteen Mental Rangings to
have Influx, none without Influx. The identification of the threshold, the
Conditions of the four, the single Dharma-Ranging, and the Vaibhāṣika scope of the
concluding statement are determinations made explicit in the Bhāṣya.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_35
    a vak:Karika ;
    vak:continues vak:VAK_3_34 ;
    vak:completes vak:FormlessAssociatedRangingDistribution ;
    vak:predicates vak:WithInfluxOfAllEighteen .

vak:FormlessThreshold
    vak:hasFormDirectedRangingCount 4 ;
    vak:hasUpwardDirectedRangingCount 1 ;
    vak:mayHaveConditionRealm vak:FormRealm, vak:FormlessRealm .

vak:FundamentalFormlessAttainment
    vak:hasMentalRangingCount 1 ;
    vak:hasCondition vak:DharmaCondition ;
    vak:hasConditionRealm vak:FormlessRealm ;
    vak:excludesConditionRealm vak:LowerRealm .

vak:EighteenMentalRangings
    vak:hasInfluxStatus vak:WithInflux .

vak:AlternativeSutraReading
    a vak:CommentarialPosition ;
    vak:restrictsIntensionOf vak:Manopavicara ;
    vak:hasTraversalMode vak:Attraction, vak:Repulsion,
        vak:UnexaminedNeutrality ;
    vak:hasCounterOperation vak:SixStableDwellings .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
