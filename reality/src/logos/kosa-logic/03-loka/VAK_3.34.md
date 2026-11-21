# VAK_3.34 — Ranging across Three Realms

## 1. Sanskrit (Devanāgarī)


```sanskrit
स्वोऽष्टालम्बनमारूप्यो द्वयोर्ध्यानद्वये तु षट् ।
कामाः षण्णां चतुर्णां स्व एकस्यालम्बनं परः ॥ ३.३४ ॥
```

## 2. Sanskrit (IAST)


```text
svo 'ṣṭālambanam ārūpyo dvayor dhyānadvaye tu ṣaṭ /
kāmāḥ ṣaṇṇāṃ caturṇāṃ sva ekasyālambanaṃ paraḥ // 3.34 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| svaḥ | nominative masculine singular | their own realm, namely the Form realm |
| aṣṭālambanam | accusative/neuter predicate compound in compact enumeration | Support for eight Mental Rangings |
| ārūpyaḥ | nominative masculine singular | the formless realm |
| dvayoḥ | genitive dual | of two, namely two dharma-rangings |
| dhyānadvaye | locative singular compound | in the other pair of dhyānas, the third and fourth |
| tu | adversative particle | but; marks the shift to the more restricted higher pair |
| ṣaṭ | nominative plural numeral | six, namely the equanimity-rangings |
| kāmāḥ | nominative masculine plural | the desire realm, expressed elliptically as Support |
| ṣaṇṇām | genitive plural numeral | of all six |
| caturṇām | genitive plural numeral | of four |
| svaḥ | nominative masculine singular | their own Form realm |
| ekasya | genitive masculine singular | of one, the dharma-ranging |
| ālambanam | nominative/accusative neuter singular | Support |
| paraḥ | nominative masculine singular | the higher realm, namely the formless realm |

The Kārikā is compressed tabular language. The referents and the two dhyāna
pairs cannot be recovered securely from the verse alone; the Bhāṣya supplies
the governing matrix.

**Grammar tokens.** Sandhi is opened in verse order: `svo 'ṣṭālambanam`
becomes `svaḥ aṣṭa-ālambanam`, and `ārūpyo dvayor` becomes `ārūpyaḥ
dvayoḥ`. The transmitted verse remains unchanged.

```text
# tokens: svaḥ aṣṭa-ālambanam ārūpyaḥ dvayoḥ dhyāna-dvaye tu ṣaṭ kāmāḥ ṣaṇṇām caturṇām svaḥ ekasya ālambanam paraḥ
```

## 4. Grammar


The opening continues the analysis of mental rangings belonging to the first
two Form realm dhyānas from 3.33:

```text
svaḥ [rūpadhātuḥ]
    aṣṭānām ālambanam

their own [Form realm]
    is the Support for eight

Ārūpyaḥ
    dvayoḥ [ālambanam]

the formless realm
    is [the Support] for two
```

The second distribution concerns the third and fourth dhyānas:

```text
dhyāna-dvaye tu ṣaṭ
    = but in the [latter] pair of dhyānas there are six

kāmāḥ ṣaṇṇām [ālambanam]
    = the desire realm is the Support for all six

svaḥ caturṇām [ālambanam]
    = their own realm is the Support for four

paraḥ ekasya ālambanam
    = the higher realm is the Support for one
```

The Bhāṣya identifies the six as the six equanimity-rangings and the one as
the dharma-ranging.

The chart follows the order of the verse. `CONTEXT=early` links the first
pair of clauses to the first two dhyānas of 3.33; `CONTEXT=later` marks the
third and fourth, supplied by the Bhāṣya. Genitive `dvayoḥ`, `ṣaṇṇām`,
`caturṇām`, and `ekasya` retain the numbers of the respective Rangings.
The final singular neuter `ālambanam` supplies the predication for the
three later realm clauses. The resulting semantics records counts as
predicates; §8 examines their composition separately.

```nltk-fcfg
% start S
# tokens: svaḥ aṣṭa-ālambanam ārūpyaḥ dvayoḥ dhyāna-dvaye tu ṣaṭ kāmāḥ ṣaṇṇām caturṇām svaḥ ekasya ālambanam paraḥ
S[SEM=<(?own & ?higher & ?later & ?desire & ?self & ?beyond)>] -> EARLY_OWN[SEM=?own] EARLY_HIGHER[SEM=?higher] LATER[SEM=?later] DESIRE_RANGE[SEM=?desire] OWN_RANGE[SEM=?self] HIGHER_RANGE[SEM=?beyond]
EARLY_OWN[CONTEXT=early, SUPPLIED=prose, SEM=<EarlyOwnEight(?realm)>] -> OWN_REALM[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm] EIGHT_SUPPORT[CASE=nom, NUM=sg, GENDER=neut]
OWN_REALM[CASE=nom, NUM=sg, GENDER=masc, SEM=<form_realm>] -> 'svaḥ'
EIGHT_SUPPORT[CASE=nom, NUM=sg, GENDER=neut] -> 'aṣṭa-ālambanam'
EARLY_HIGHER[CONTEXT=early, SUPPLIED=prose, SEM=<EarlyHigherTwo(?realm)>] -> FORMLESS[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm] TWO_GEN[CASE=gen, NUM=dual]
FORMLESS[CASE=nom, NUM=sg, GENDER=masc, SEM=<formless_realm>] -> 'ārūpyaḥ'
TWO_GEN[CASE=gen, NUM=dual] -> 'dvayoḥ'
LATER[CONTEXT=later, SUPPLIED=prose, SEM=<SixEquanimityRangings(?levels)>] -> DHYANA_PAIR[CASE=loc, NUM=sg, SEM=?levels] BUT SIX
DHYANA_PAIR[CASE=loc, NUM=sg, SEM=<later_dhyanas>] -> 'dhyāna-dvaye'
BUT -> 'tu'
SIX -> 'ṣaṭ'
DESIRE_RANGE[CONTEXT=later, SUPPLIED=prose, SEM=<LaterDesireSix(?realm)>] -> DESIRE_REALM[CASE=nom, NUM=pl, GENDER=masc, SEM=?realm] SIX_GEN[CASE=gen, NUM=pl]
DESIRE_REALM[CASE=nom, NUM=pl, GENDER=masc, SEM=<desire_realm>] -> 'kāmāḥ'
SIX_GEN[CASE=gen, NUM=pl] -> 'ṣaṇṇām'
OWN_RANGE[CONTEXT=later, SUPPLIED=prose, SEM=<LaterOwnFour(?realm)>] -> FOUR_GEN[CASE=gen, NUM=pl] OWN_REALM[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm]
FOUR_GEN[CASE=gen, NUM=pl] -> 'caturṇām'
HIGHER_RANGE[CONTEXT=later, SUPPLIED=prose, SEM=<LaterHigherOne(?realm)>] -> ONE_GEN[CASE=gen, NUM=sg] SUPPORT[CASE=nom, NUM=sg, GENDER=neut] HIGHER[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm]
ONE_GEN[CASE=gen, NUM=sg] -> 'ekasya'
SUPPORT[CASE=nom, NUM=sg, GENDER=neut] -> 'ālambanam'
HIGHER[CASE=nom, NUM=sg, GENDER=masc, SEM=<formless_realm>] -> 'paraḥ'
```

```nltk-dep
'svaḥ' -> 'aṣṭa-ālambanam' | 'ārūpyaḥ' | 'dhyāna-dvaye'
'ārūpyaḥ' -> 'dvayoḥ'
'dhyāna-dvaye' -> 'tu' | 'ṣaṭ' | 'ālambanam'
'ālambanam' -> 'kāmāḥ' | 'svaḥ' | 'paraḥ'
'kāmāḥ' -> 'ṣaṇṇām'
'svaḥ' -> 'caturṇām'
'paraḥ' -> 'ekasya'
```

The root covers fourteen tokens. The two occurrences of `svaḥ` are distinct
positions in the verse; the dependency block uses the same spelling for both
and is therefore only an informal structural sketch, not an indexed parse.

## 5. Translation


### Literal Translation
> Their own [realm] is the Support for eight, and the Formless realm for
> two. But in the [latter] pair of dhyānas there are six. The desire realm is
> the Support for all six, their own realm for four, and the higher realm
> of one.

### Bhāṣya-informed study translation

> Their own [Form realm] is Support for eight, the Formless realm for two; in
> the [higher] pair of dhyānas, six [occur]. The desire realm is Support for
> all six, their own realm for four, and the higher [realm] for one.

## 6. Philosophical Translation


The distribution holds three determinations together: realm-connection,
affective mode, and Support. For the first two dhyānas, the
Form realm Conditions support eight rangings and the Formless realm supports
two. In the third and fourth, six equanimity-Rangings reach the desire realm,
four reach the Form realm, and one reaches the Formless realm. The Condition's
constitution and the ranging's station jointly determine this distribution.

At the project level, realm-connection, affective mode, and cognitive
Condition jointly determine the admissible range; higher meditative
placement does not erase access to lower-realm Conditions.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| sva | own | the Form realm relative to Form-associated Mental Rangings |
| para | higher | the Formless realm relative to a Form realm station |
| ālambana | Support | realm or field on which a Mental Ranging depends |
| dhyānadvaya | pair of dhyānas | contextually either the first–second or third–fourth pair |
| upekṣopavicāra | equanimity-Ranging | sole affective class present in the third and fourth dhyānas |
| saumanasyopavicāra | gladness-Ranging | present in the first two dhyānas but absent from the latter pair |
| daurmanasyopavicāra | distress-Ranging | already excluded from all four Form realm dhyānas in this distribution |
| gandhopavicāra | Smell-Ranging | excluded when the Form realm is the Support |
| rasopavicāra | Taste-Ranging | excluded when the Form realm is the Support |
| dharmopavicāra | Dharma-Ranging | the sole Ranging able here to take the Formless realm as Support |
| rūpapratisaṃyukta | connected with the Form realm | realm-membership of the Mental Rangings analyzed here |
| kāmadhātu | desire realm | lower realm available to all six equanimity-Rangings |
| rūpadhātu | Form realm | own realm available to four of the six |
| ārūpyadhātu | Formless realm | higher realm available to one of the six |
| gandharasābhāva | absence of Smell and Taste | reason only four Conditions of the Form realm are accessible |

The relative terms form a topology around the stationed operation:

```text
adhara: kāmadhātu      lower realm-Support
sva:   rūpadhātu      own realm-Support
para:  ārūpyadhātu    higher realm-Support
```

## 8. Logical Determination

**Reading the verse formula.** In the first two dhyānas, eight Rangings
have the Form realm as Support, two the Formless. In the third and fourth,
six equanimity-Rangings occur; the desire realm supports all six, the Form
realm four, and the Formless realm one. The Bhāṣya supplies the dhyāna pairs,
the Feeling modes, and the members of each count.

```nltk-sem
early_own : EarlyOwnEight(form_realm)
early_higher : EarlyHigherTwo(formless_realm)
later : SixEquanimityRangings(later_dhyanas)
desire : LaterDesireSix(desire_realm)
own : LaterOwnFour(form_realm)
higher : LaterHigherOne(formless_realm)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
EarlyOwnEight(form_realm) & EarlyHigherTwo(formless_realm) & SixEquanimityRangings(later_dhyanas) & LaterDesireSix(desire_realm) & LaterOwnFour(form_realm) & LaterHigherOne(formless_realm)

# THEORY early_modes
# EXPECT early_modes T
ModeAvailable(early_dhyanas,gladness_mode) & ModeAvailable(early_dhyanas,equanimity_mode) & -ModeAvailable(early_dhyanas,distress_mode)

# THEORY later_modes
# EXPECT later_modes T
ModeAvailable(later_dhyanas,equanimity_mode) & -ModeAvailable(later_dhyanas,gladness_mode) & -ModeAvailable(later_dhyanas,distress_mode)

# THEORY form_support
# EXPECT form_support T
SupportsCondition(form_realm,form_condition) & SupportsCondition(form_realm,dharma_condition) & -SupportsCondition(form_realm,smell_condition) & -SupportsCondition(form_realm,taste_condition)

# THEORY formless_support
# EXPECT formless_support T
all x.(SupportsCondition(formless_realm,x) <-> x = dharma_condition)

# THEORY lower_access_retained
# EXPECT lower_access_retained T
SupportsCondition(desire_realm,smell_condition) & ModeAvailable(later_dhyanas,equanimity_mode) & -ModeAvailable(later_dhyanas,gladness_mode)
```

```nltk-valuation
form_realm => form_realm_d
formless_realm => formless_d
desire_realm => desire_d
early_dhyanas => early_d
later_dhyanas => later_d
gladness_mode => gladness_d
equanimity_mode => equanimity_d
distress_mode => distress_d
form_condition => form_d
sound_condition => sound_d
smell_condition => smell_d
taste_condition => taste_d
tangible_condition => tangible_d
dharma_condition => dharma_d
EarlyOwnEight => {form_realm_d}
EarlyHigherTwo => {formless_d}
SixEquanimityRangings => {later_d}
LaterDesireSix => {desire_d}
LaterOwnFour => {form_realm_d}
LaterHigherOne => {formless_d}
ModeAvailable => {(early_d,gladness_d),(early_d,equanimity_d),(later_d,equanimity_d)}
SupportsCondition => {(desire_d,form_d),(desire_d,sound_d),(desire_d,smell_d),(desire_d,taste_d),(desire_d,tangible_d),(desire_d,dharma_d),(form_realm_d,form_d),(form_realm_d,sound_d),(form_realm_d,tangible_d),(form_realm_d,dharma_d),(formless_d,dharma_d)}
```

**What the checks say.** Two factors are kept distinct: the Feeling modes
available at a dhyāna pair and the kinds of Condition available from a realm
as Support. The valuation stipulates two modes for the first pair and one
for the second, with six, four, and one Condition kinds supplied by the
desire, Form, and Formless realms respectively.

In the first pair, two modes across the four Form-realm Conditions give eight
Rangings; across the single Formless-realm Dharma Condition they give two.
In the latter pair, one mode across six, four, and one Conditions gives the
six–four–one distribution. These are counts of combinations under the
Bhāṣya's classification; the FOL group-count predicates are stipulated, and
the valuation does not enumerate the individual Rangings. The restriction
of modes does not erase the possibility of taking the desire realm as
Support.

`viṣaya` is **Condition**, `ālambana` **Support**, and `āśraya` **Basis**.
The present model uses realm-as-Support and Condition-kind as distinct
coordinates. It does not equate Support with a referent in FOL: relating
Supports and Bases to the interpretation of Principles is a further project
question requiring an explicit formal account.

## 9. Interpretive Note


**Translation note.** The Bhāṣya identifies the eight in the first two dhyānas as
excluding the four Smell- and Taste-Rangings; their two Formless-supported Rangings are the
Dharma-Rangings. The third and fourth dhyānas have only the six equanimity-Rangings.
Desire can condition all six; the own Form realm, four (without Smell and Taste);
and the higher Formless realm, one Dharma-Ranging. The reference of `sva`, the
identification of the two dhyāna pairs, and the affective and Condition membership
of each count are Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_34
    a vak:Karika ;
    vak:continues vak:VAK_3_33 ;
    vak:completes vak:FormAssociatedRangingDistribution ;
    vak:establishes vak:LowerOwnHigherAccessTopology .

vak:FirstTwoDhyanas
    vak:hasRealmOfBelonging vak:FormRealm ;
    vak:hasAffectiveMode vak:Gladness, vak:Equanimity ;
    vak:hasOwnRealmRangingCount 8 ;
    vak:hasHigherRealmRangingCount 2 .

vak:ThirdAndFourthDhyanas
    vak:hasRealmOfBelonging vak:FormRealm ;
    vak:hasAffectiveMode vak:Equanimity ;
    vak:hasMentalRangingCount 6 ;
    vak:hasLowerRealmRangingCount 6 ;
    vak:hasOwnRealmRangingCount 4 ;
    vak:hasHigherRealmRangingCount 1 .

vak:FormRealm
    vak:lacksCondition vak:SmellCondition, vak:TasteCondition .

vak:FormlessRealm
    vak:admitsCondition vak:DharmaCondition .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
