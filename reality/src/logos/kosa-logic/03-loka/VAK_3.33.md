# VAK_3.33 — Mental Ranging by Realm

## 1. Sanskrit (Devanāgarī)


```sanskrit
कामे स्वालम्बनाः सर्वे रूपी द्वादशगोचरः ।
त्रयाणामुत्तरः ध्यानद्वये द्वादश कामगाः ॥ ३.३३ ॥
```

## 2. Sanskrit (IAST)


```text
kāme svālambanāḥ sarve rūpī dvādaśagocaraḥ /
trayāṇām uttaraḥ dhyānadvaye dvādaśa kāmagāḥ // 3.33 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| kāme | locative singular of `kāma` | in the desire realm |
| svālambanāḥ | nominative masculine plural; `sva` + `ālambana` | having their own realm as cognitive Condition |
| sarve | nominative masculine plural | all, namely all eighteen Mental Rangings |
| rūpī | nominative masculine singular | the Form realm, understood from the doctrinal context |
| dvādaśagocaraḥ | nominative masculine singular compound | field or range of twelve |
| trayāṇām | genitive plural numeral | of three mental rangings |
| uttaraḥ | nominative masculine singular | the higher realm, namely the Formless realm |
| dhyānadvaye | locative singular compound | in the pair of meditations; the first and second dhyānas |
| dvādaśa | nominative masculine plural numeral | twelve Mental Rangings |
| kāmagāḥ | nominative masculine plural; `kāma` + `ga` | going toward desire; taking the desire realm as cognitive Condition |

The compact verse moves between two axes which the Bhāṣya explicitly
distinguishes: realm-membership (`pratisaṃyukta`) and cognitive Condition
(`ālambana`).

**Grammar tokens.** Sandhi and selected compounds are opened with editorial
hyphens: `svālambanāḥ` becomes `sva-ālambanāḥ`, while `dhyānadvaye` and
`kāmagāḥ` become `dhyāna-dvaye` and `kāma-gāḥ`. The witness above is
unchanged.

```text
# tokens: kāme sva-ālambanāḥ sarve rūpī dvādaśa-gocaraḥ trayāṇām uttaraḥ dhyāna-dvaye dvādaśa kāma-gāḥ
```

## 4. Grammar


The first three clauses concern realms as cognitive Conditions:

```text
kāme sarve svālambanāḥ
    = in the desire realm, all [eighteen] have their own [realm]
      as cognitive Condition

rūpī dvādaśa-gocaraḥ
    = the Form realm is the range of twelve

uttaraḥ trayāṇām [gocaraḥ]
    = the higher [formless realm] is the range of three
```

`Gocaraḥ` is carried forward into the third clause. The Bhāṣya resolves
`rūpī` as the Form realm and `uttaraḥ` as the still higher, formless realm.

The final clause changes the question from possible range to the
rangings belonging to the Form realm:

```text
dhyāna-dvaye dvādaśa
    = in the [first] two dhyānas there are twelve

[te] kāma-gāḥ
    = those [twelve] go toward the desire realm
```

The Bhāṣya glosses `kāmagāḥ` as taking the desire realm as cognitive
Condition.

The feature chart keeps the plural agreement of “all” with “having their
own Condition,” the singular realm predicates, and the locative pair of
meditations distinct. `SUPPLIED=prose` marks the Bhāṣya's supplied referents:
the eighteen Desire-Realm-connected rangings, the higher Formless realm,
and the first two dhyānas. In particular, `gocaraḥ` is carried into the
third clause; it is not a second token in the witness. The semantic values
record group-level claims; the relation between belonging and Condition is
modeled separately in §8.

```nltk-fcfg
% start S
# tokens: kāme sva-ālambanāḥ sarve rūpī dvādaśa-gocaraḥ trayāṇām uttaraḥ dhyāna-dvaye dvādaśa kāma-gāḥ
S[SEM=<(?own & ?form & ?formless & ?dhyana)>] -> OWN[SEM=?own] FORM_RANGE[SEM=?form] HIGHER_RANGE[SEM=?formless] DHYANA_RANGE[SEM=?dhyana]
OWN[SUPPLIED=prose, SEM=<?predicate(?realm)>] -> DESIRE[CASE=loc, NUM=sg, SEM=?realm] OWN_CONDITION[CASE=nom, NUM=?n, GENDER=?g, SEM=?predicate] ALL[CASE=nom, NUM=?n, GENDER=?g]
DESIRE[CASE=loc, NUM=sg, SEM=<desire_realm>] -> 'kāme'
OWN_CONDITION[CASE=nom, NUM=pl, GENDER=masc, SEM=<\r.AllOwnCondition(r)>] -> 'sva-ālambanāḥ'
ALL[CASE=nom, NUM=pl, GENDER=masc] -> 'sarve'
FORM_RANGE[SUPPLIED=prose, SEM=<?predicate(?realm)>] -> FORM_REALM[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm] TWELVE_RANGE[CASE=nom, NUM=sg, GENDER=masc, SEM=?predicate]
FORM_REALM[CASE=nom, NUM=sg, GENDER=masc, SEM=<form_realm>] -> 'rūpī'
TWELVE_RANGE[CASE=nom, NUM=sg, GENDER=masc, SEM=<\r.RangeOfTwelve(r)>] -> 'dvādaśa-gocaraḥ'
HIGHER_RANGE[SUPPLIED=prose, SEM=<RangeOfThree(?realm)>] -> THREE_GEN[CASE=gen, NUM=pl] HIGHER[CASE=nom, NUM=sg, GENDER=masc, SEM=?realm]
THREE_GEN[CASE=gen, NUM=pl] -> 'trayāṇām'
HIGHER[CASE=nom, NUM=sg, GENDER=masc, SEM=<formless_realm>] -> 'uttaraḥ'
DHYANA_RANGE[SUPPLIED=prose, SEM=<(?count(?levels) & ?target(?levels))>] -> TWO_DHYANAS[CASE=loc, NUM=sg, SEM=?levels] TWELVE[SEM=?count] DESIRE_GOING[CASE=nom, NUM=pl, GENDER=masc, SEM=?target]
TWO_DHYANAS[CASE=loc, NUM=sg, SEM=<first_two_dhyanas>] -> 'dhyāna-dvaye'
TWELVE[SEM=<\d.TwelveRangings(d)>] -> 'dvādaśa'
DESIRE_GOING[CASE=nom, NUM=pl, GENDER=masc, SEM=<\d.DesireDirected(d)>] -> 'kāma-gāḥ'
```

```nltk-dep
'kāme' -> 'sva-ālambanāḥ' | 'rūpī' | 'uttaraḥ' | 'dhyāna-dvaye'
'sva-ālambanāḥ' -> 'sarve'
'rūpī' -> 'dvādaśa-gocaraḥ'
'uttaraḥ' -> 'trayāṇām'
'dhyāna-dvaye' -> 'dvādaśa' | 'kāma-gāḥ'
```

The chart root spans ten normalized tokens. The dependency block is a
structural proposal; the carried predicate and doctrinal referents are
explained in the feature grammar and prose rather than added to the witness.

## 5. Translation


### Literal Translation
> In the desire realm, all [eighteen] have their own [realm] as
> cognitive Condition. The Form realm is the range of twelve; the higher realm is
> the range of three. In the pair of dhyānas there are twelve, and [those
> twelve] go toward the desire realm.

### Bhāṣya-informed study translation

> In the desire realm all [eighteen] have their own [realm] as object; the
> Form realm is object-range for twelve, the higher [Formless realm] for
> three. In the two dhyānas, twelve go to the desire realm.

## 6. Philosophical Translation

VAK 3.32 established the repeated ranging of Mind under the force of Feeling.
Here the Bhāṣya distinguishes a ranging's connection with a realm from the
realm that conditions it. All eighteen rangings are possible in the desire
realm; the Form realm conditions twelve, and the Formless realm conditions
three. The first two dhyānas connect twelve rangings with the Form realm,
while the desire realm can condition those same twelve.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| manopavicāra | Mental Ranging | Feeling-governed mental traversal classified by mode and cognitive Condition |
| kāmadhātu | desire realm | realm in which all eighteen Mental Rangings occur and which all eighteen may take as Condition |
| rūpadhātu | Form realm | range of twelve, excluding Smell- and Taste-Rangings |
| ārūpyadhātu | Formless realm | range of the three Dharma-Rangings alone |
| pratisaṃyukta | connected with / belonging to | identifies the realm to which a ranging belongs |
| ālambana | cognitive Condition / support | that on which the ranging depends |
| svālambana | own cognitive Condition | one's own realm functioning as Condition |
| gocara | field / range | admissible range of operation |
| gandha | Smell | sensory Condition absent from the Form realm |
| rasa | Taste | sensory Condition absent from the Form realm |
| dharmopavicāra | Dharma-Ranging | Mental Ranging whose Condition is Dharma |
| dhyānadvaya | pair of dhyānas | first and second meditative levels of the Form realm |
| daurmanasyopavicāra | distress-Ranging | sixfold affective class absent from the first two dhyānas |
| kāmaga | desire-going / desire-directed | taking the desire realm as cognitive Condition |
| gami-prayoga | use of a verb of going | Bhāṣya's explanation of “going” as taking a cognitive Condition |

Two determinations must not be collapsed:

```text
pratisaṃyukta
    = where the mental ranging belongs

ālambana / gocara
    = what field the mental ranging can take up
```

## 8. Logical Determination

**Reading the verse formula.** All the Desire-Realm-connected rangings have
their own realm as Condition; the Form realm is the range of twelve of those
rangings, and the Formless realm of three. In the first two dhyānas, twelve
rangings are directed toward the desire realm. The counts in the formula are
group-level claims, with the referents supplied by the Bhāṣya.

```nltk-sem
own : AllOwnCondition(desire_realm)
form : RangeOfTwelve(form_realm)
formless : RangeOfThree(formless_realm)
dhyana : TwelveRangings(first_two_dhyanas) & DesireDirected(first_two_dhyanas)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
AllOwnCondition(desire_realm) & RangeOfTwelve(form_realm) & RangeOfThree(formless_realm) & (TwelveRangings(first_two_dhyanas) & DesireDirected(first_two_dhyanas))

# THEORY distinct_axes
# EXPECT distinct_axes T
BelongsTo(sample_ranging,form_realm) & TakesRealmAsCondition(sample_ranging,desire_realm) & -TakesRealmAsCondition(sample_ranging,form_realm)

# THEORY false_identity_of_axes
# EXPECT false_identity_of_axes F
all x.all y.(BelongsTo(x,y) -> TakesRealmAsCondition(x,y))

# THEORY form_realm_restriction
# EXPECT form_realm_restriction T
AdmitsCondition(form_realm,form_condition) & AdmitsCondition(form_realm,dharma_condition) & -AdmitsCondition(form_realm,smell_condition) & -AdmitsCondition(form_realm,taste_condition)

# THEORY formless_realm_restriction
# EXPECT formless_realm_restriction T
all x.(AdmitsCondition(formless_realm,x) <-> x = dharma_condition)

# THEORY affect_depends_on_continuum
# EXPECT affect_depends_on_continuum T
GladFor(shared_form,first_continuum) & -GladFor(shared_form,second_continuum) & EquanimousFor(shared_form,second_continuum)
```

```nltk-valuation
desire_realm => desire_d
form_realm => form_realm_d
formless_realm => formless_d
first_two_dhyanas => dhyanas_d
sample_ranging => ranging_d
form_condition => form_d
sound_condition => sound_d
smell_condition => smell_d
taste_condition => taste_d
tangible_condition => tangible_d
dharma_condition => dharma_d
shared_form => shared_form_d
first_continuum => first_continuum_d
second_continuum => second_continuum_d
AllOwnCondition => {desire_d}
RangeOfTwelve => {form_realm_d}
RangeOfThree => {formless_d}
TwelveRangings => {dhyanas_d}
DesireDirected => {dhyanas_d}
BelongsTo => {(ranging_d,form_realm_d)}
TakesRealmAsCondition => {(ranging_d,desire_d)}
AdmitsCondition => {(desire_d,form_d),(desire_d,sound_d),(desire_d,smell_d),(desire_d,taste_d),(desire_d,tangible_d),(desire_d,dharma_d),(form_realm_d,form_d),(form_realm_d,sound_d),(form_realm_d,tangible_d),(form_realm_d,dharma_d),(formless_d,dharma_d)}
GladFor => {(shared_form_d,first_continuum_d)}
EquanimousFor => {(shared_form_d,second_continuum_d)}
```

**What the checks say.** Realm of belonging and realm taken as Condition are
different relations. The illustrative ranging belongs to the Form realm
while taking the desire realm as its Condition; it demonstrates why the
first relation cannot simply be substituted for the second. The negative
Form-realm assignment is an illustrative model choice, not a source claim
that a ranging cannot take both realms as Conditions.

For rangings belonging to the desire realm, the valuation gives six
Condition kinds available in the desire realm, four in the Form realm, and
one in the Formless realm. With the three Feeling modes of 3.32, these yield
18, 12, and 3 mode–Condition combinations respectively. The valuation
checks the availability relation; it does not itself enumerate those
combinations or prove the group-level count predicates.

The twelve belonging to the first two dhyānas are a different count: six
gladness plus six equanimity rangings, with six distress rangings excluded.
They belong to the Form realm yet can take the desire realm as Condition.
The sample in `distinct_axes` illustrates this distinction; it does not
assert that all twelve are simultaneously occurring events.

The Bhāṣya also asks whether a Form is exclusively a basis for a particular
feeling mode. It qualifies the answer by reference to a continuum rather
than fixing the mode in the Condition alone. The two-continuum example is
one possible interpretation, not an empirical finding or an exhaustive
formal account of affect. The Sanskrit witness and its repairs in this
passage remain provisional in the paired Bhāṣya.

## 9. Interpretive Note


**Translation note.** The Bhāṣya specifies that all eighteen Mental Rangings occur
in the desire realm and may take it as their cognitive Condition. The Form realm is
a Condition for twelve, excluding the Smell- and Taste-Rangings; the higher,
formless realm is a Condition only for the three Dharma-Rangings. In the first two
dhyānas, twelve occur because the six distress-Rangings are absent, and all twelve
can take the desire realm as Condition. The identification of the omitted rangings,
the reference of `rūpī` and `uttaraḥ`, and the interpretation of `kāmagāḥ` are
Bhāṣya determinations.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_33
    a vak:Karika ;
    vak:continues vak:VAK_3_32 ;
    vak:distinguishes vak:RealmOfBelonging, vak:RealmAsCondition ;
    vak:distributes vak:EighteenMentalRangingsByRealm .

vak:DesireRealmAsCondition
    vak:admits 18 ;
    vak:admitsAffectiveMode vak:Gladness, vak:Distress, vak:Equanimity ;
    vak:admitsCondition vak:FormCondition, vak:SoundCondition,
        vak:SmellCondition, vak:TasteCondition, vak:TangibleCondition,
        vak:DharmaCondition .

vak:FormRealmAsCondition
    vak:admits 12 ;
    vak:excludesCondition vak:SmellCondition, vak:TasteCondition .

vak:FormlessRealmAsCondition
    vak:admits 3 ;
    vak:admitsCondition vak:DharmaCondition .

vak:FirstTwoDhyanas
    vak:hasRealmOfBelonging vak:FormRealm ;
    vak:hasMentalRangingCount 12 ;
    vak:excludesAffectiveMode vak:Distress ;
    vak:mayHaveRealmAsCondition vak:DesireRealm .

organon:SituatedLearningOperation
    a organon:ProjectInterpretation ;
    organon:hasCoordinate organon:RealmOfBelonging,
        organon:RealmAsCondition ;
    organon:constrainedBy organon:TargetFieldSchema ;
    organon:preserves organon:OperationProvenance,
        organon:ContentProvenance .
```
