# VAK_5.12 — Universal Range Within a Domain

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वत्रगा दुःखहेतुदृग्घेया दृष्टयस्तथा ।
विमतिः सह ताभिश्च याऽविद्याऽवैणिकी च या ॥ ५.१२ ॥
```

## 2. Sanskrit (IAST)

```text
sarvatragā duḥkha-hetu-dṛg-gheyā dṛṣṭayas tathā |
vimatiḥ saha tābhiś ca yāvidyā 'veṇikī ca yā || 5.12 ||
```

The verse begins a new classification of the ninety-eight anuśayas: those
whose range is universal within their own realm and those whose range is not.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarvatragāḥ` | nominative plural feminine | universally ranging; extending throughout the appropriate realm |
| `duḥkha-hetu-dṛk-heyāḥ` | nominative plural feminine compound | to be abandoned by seeing suffering and its cause/origination |
| `dṛṣṭayaḥ` | nominative plural feminine | views |
| `tathā` | indeclinable | likewise; in the same classification |
| `vimatiḥ` | nominative singular feminine | doubt, uncertainty |
| `saha tābhiḥ` | indeclinable plus instrumental plural feminine | together with those views and doubts |
| `avidyā` | nominative singular feminine | ignorance |
| `āveṇikī` | nominative singular feminine adjective | independent, unassociated |

Padaccheda: `sarvatragāḥ | duḥkha-hetu-dṛk-heyāḥ | dṛṣṭayaḥ |
tathā | vimatiḥ | saha | tābhiḥ | ca | yā | avidyā | āveṇikī |
ca | yā`. The Bhāṣya reads `hetu` here as `samudaya`, origination,
and restricts `sarvatraga` to the corresponding realm.

```text
# tokens: sarvatragāḥ duḥkha-hetu-dṛk-heyāḥ dṛṣṭayaḥ tathā vimatiḥ saha tābhiḥ ca yā avidyā āveṇikī ca yā
```

## 4. Grammar

Read *sarvatragāḥ* as the predicate. Which views range universally?
*Duḥkha-hetu-dṛk-heyāḥ* limits the answer to those abandoned through Seeing
suffering and its cause. The Bhāṣya gives *samudaya*, origination, for
*hetu*. *Tathā* carries the same restriction to doubt.

Follow the two occurrences of *yā*. The first introduces the ignorance that
goes with them (*saha tābhiḥ*). The second takes *avidyā* from the first and
adds *āveṇikī*, independent. The feminine instrumental plural *tābhiḥ* takes
up the preceding views and doubt together.

```nltk-fcfg
% start S
# tokens: sarvatragāḥ duḥkha-hetu-dṛk-heyāḥ dṛṣṭayaḥ tathā vimatiḥ saha tābhiḥ ca yā avidyā āveṇikī ca yā
S[SEM=<(?a & ?b & Ranges(ignorance,?t,?r))>] -> SCOPE[TRUTHS=?t,REALM=?r,SEM=?a] RELATIVES[SEM=?b]
SCOPE[TRUTHS=?t,REALM=?r,SEM=<(Ranges(?v,?t,?r) & Ranges(?d,?t,?r))>] -> PRED[NUM=?n,SEM=?r] LIMIT[NUM=?n,SEM=?t] VIEWS[NUM=?n,SEM=?v] LIKEWISE DOUBT[NUM=sg,SEM=?d]
RELATIVES[SEM=<(With(?i,?a) & Mode(?i,?m))>] -> WITH THOSE[CASE=ins,NUM=pl,SEM=?a] AND REL[GEN=?g,NUM=?n] IGN[GEN=?g,NUM=?n,SEM=?i] INDEP[GEN=?g,NUM=?n,SEM=?m] AND REL[GEN=?g,NUM=?n]
PRED[NUM=pl,SEM=<own_realm>] -> 'sarvatragāḥ'
LIMIT[NUM=pl,SEM=<first_two>] -> 'duḥkha-hetu-dṛk-heyāḥ'
VIEWS[NUM=pl,SEM=<views>] -> 'dṛṣṭayaḥ'
LIKEWISE -> 'tathā'
DOUBT[NUM=sg,SEM=<doubt>] -> 'vimatiḥ'
WITH -> 'saha'
THOSE[CASE=ins,NUM=pl,SEM=<both>] -> 'tābhiḥ'
AND -> 'ca'
REL[GEN=f,NUM=sg] -> 'yā'
IGN[GEN=f,NUM=sg,SEM=<ignorance>] -> 'avidyā'
INDEP[GEN=f,NUM=sg,SEM=<independent>] -> 'āveṇikī'
```

```nltk-dep
'dṛṣṭayaḥ' -> 'duḥkha-hetu-dṛk-heyāḥ'
'sarvatragāḥ' -> 'dṛṣṭayaḥ' | 'vimatiḥ' | 'avidyā'
'vimatiḥ' -> 'tathā'
'avidyā' -> 'saha' | 'ca' | 'yā' | 'āveṇikī'
'saha' -> 'tābhiḥ'
'āveṇikī' -> 'ca' | 'yā'
```

## 5. Translation

### Literal Translation

> The views to be abandoned through Seeing suffering and its cause range
> universally. So too do doubt, the ignorance that accompanies them and that
> which is independent.

### Bhāṣya-informed study translation

> The views abandoned through Seeing suffering and origination range
> throughout their own realm. So do the corresponding doubts, the ignorance
> conjoined with those views or doubts, and independent ignorance in the same
> two classes.

## 6. Philosophical Translation

> An anuśaya is universal not because it is active at every place and moment,
> but because its way of determining a Support is general enough to range
> throughout its proper realm. Views, doubt, and their forms of ignorance can
> misdetermine an entire field under a common character. Attachment and
> conceit may repeatedly follow such views, yet repetition over particulars
> does not itself constitute a general determination of the field.

The Bhāṣya therefore separates three notions:

```text
occurring together with a universal view
    ≠ ranging successively over many particulars
        ≠ determining a realm under a general character
```

Only the third supplies the decisive sense of `sarvatraga` in the Vaibhāṣika
resolution.

## 7. Technical Vocabulary

**`Sarvatraga` — universally ranging**

A classification by Support range. The term does not mean omnipresent,
continually manifest, maximally intense, or unrestricted across every realm.

**`Sabhāgadhātu-sarvatraga` — universal within a corresponding realm**

The Bhāṣya's restriction prevents “universal” from becoming absolutely
unbounded. The affliction ranges throughout its own homogeneous realm.

**`Sakala-svadhātu-ālambana` — having the whole of its own realm as Support**

This is the Bhāṣya's defining rationale. `Ālambana` names the cognitive
Support range of the affliction. The reply to the simultaneity objection
allows taking all five classes of its own domain together; “whole” does
not require apprehending every individual item at once.

**The eleven universal anuśayas**

```text
seven views
+ two doubts
+ two ignorances
= eleven universal anuśayas
```

All belong to the classes abandoned through seeing suffering and origination.

**`Vimati / vicikitsā` — doubt**

The kārikā uses `vimati`; the Bhāṣya explains it as `vicikitsā`. Two instances
are counted, corresponding to suffering and origination.

**Conjoined and independent ignorance**

Ignorance can accompany the relevant views or doubt, or it can occur
independently. Each Truth contributes one place for ignorance to the count.

**`Svalakṣaṇa-kleśa` and `sāmānya-kleśa`**

The final distinction is explicitly the Vaibhāṣika answer. Attachment and
conceit concern particular characteristics; the universal afflictions operate
through general characteristics. Broad recurrence does not erase this
difference in logical form.

## 8. Logical Determination

Why eleven? Under suffering count five views, doubt and ignorance. Under
origination count two views, doubt and ignorance. Under each Truth ignorance occupies
one place however it occurs. Seven and four give eleven.

What makes their range universal? A view can take all five classes of its
own realm together. Imagine that one class contains two particulars. Taking
something from each class leaves open whether the second particular was
taken. The model uses this example to test the difference between every
class and every item.

Does craving for a self inherit the range of the view of self? The
Vaibhāṣikas deny that inference. They say craving and conceit fasten
on particular characteristics.

```nltk-sem
scope : (Ranges(views,first_two,own_realm) & Ranges(doubt,first_two,own_realm))
relatives : (With(ignorance,both) & Mode(ignorance,independent))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Ranges(views,first_two,own_realm) & Ranges(doubt,first_two,own_realm) & With(ignorance,both) & Mode(ignorance,independent) & Ranges(ignorance,first_two,own_realm))

# THEORY classes
# EXPECT classes T
Universal(suffering,ignorance) & Universal(origin,ignorance) & -Universal(path,ignorance)

# THEORY scope
# EXPECT scope T
all x.(Class(x) -> exists y.(InClass(y,x) & Taken(y)))

# THEORY all_items
# EXPECT all_items F
all x.all y.(InClass(y,x) -> Taken(y))

# THEORY two_modes
# EXPECT two_modes T
With(ignorance,both) & Mode(ignorance,independent)

# THEORY extension
# EXPECT extension F
Ranges(craving,first_two,own_realm) | Ranges(conceit,first_two,own_realm)
```

```nltk-valuation
both => both
conceit => conceit
craving => craving
doubt => doubt
first_two => first_two
ignorance => ignorance
independent => independent
origin => origin
own_realm => own_realm
path => path
suffering => suffering
views => views
Ranges => {(views,first_two,own_realm), (doubt,first_two,own_realm), (ignorance,first_two,own_realm)}
With => {(ignorance,both)}
Mode => {(ignorance,independent)}
Class => {suffering, origin, cessation, path, cultivation}
InClass => {(first,suffering), (extra,suffering), (second,origin), (third,cessation), (fourth,path), (fifth,cultivation)}
Taken => {first, second, third, fourth, fifth}
Universal => {(suffering,satkaya), (suffering,extreme), (suffering,denial), (suffering,overviews), (suffering,observance), (suffering,doubt), (suffering,ignorance), (origin,denial), (origin,overviews), (origin,doubt), (origin,ignorance)}
```

## 9. Interpretive Note

VAK 5.12 gives `ālambana` a decisive systematic role as Support. Here
it reaches across the five classes of the affliction's own domain.
`Sarvatraga` describes the scope of that relation, while
`sabhāgadhātu` supplies its boundary.

This lets the Product be represented at two different logical resolutions:

```text
general-character determination
    configures how an entire realm can appear

particular-character relation
    attaches to or ranks a determinate content within that display
```

A view may corrupt the rule under which the objective display is intelligible;
attachment and conceit may then appropriate particular contents disclosed
within it. The latter may propagate widely without thereby becoming the
general rule of disclosure. Thus frequency, extension, and logical scope must
remain distinct.

In Organon terms, this is the difference between a schema-level determination
and any number of instance-level transactions. The general determination is
manifest only through particulars, but it is not reducible to their sum.
Conversely, many particular transactions do not by accumulation produce a
universal determination.

This advances the Subject–Product–Object architecture without importing it
into the source doctrine. The Subject is not placed opposite a ready-made
object. The Product first articulates an objective realm under a general
determination; particular relations then occur within that articulated field.
Truth-seeing can therefore transform the principle governing the display, not
merely cancel isolated contents one by one.

This is Organon reconstruction. Its textual ground is the Bhāṣya's account of
whole-realm `ālambana` and the explicitly attributed Vaibhāṣika distinction
between general-character and particular-character affliction.

## 10. OWL++ Seed

```ttl
vak:VAK_5_12 a vak:Karika ;
    rdfs:label "VAK 5.12" ;
    vak:hasTopic vak:UniversalAnusaya,
                 vak:GeneralRealmRange ;
    vak:enumerates vak:ElevenUniversalAnusayas .

vak:ElevenUniversalAnusayas
    vak:includesCount [
        vak:anusayaClass vak:View ;
        vak:count 7
    ], [
        vak:anusayaClass vak:Doubt ;
        vak:count 2
    ], [
        vak:anusayaClass vak:Ignorance ;
        vak:count 2
    ] .

vak:UniversalAnusaya
    vak:hasSupportRange vak:WholeOfOwnRealm ;
    vak:rangeRestrictedBy vak:CorrespondingRealm ;
    vak:doesNotEntail vak:SimultaneousTotalApprehension .

vak:Attachment a vak:ParticularCharacteristicAffliction .
vak:Conceit a vak:ParticularCharacteristicAffliction .

vak:ParticularCharacteristicAffliction
    owl:disjointWith vak:GeneralCharacteristicAffliction .

vak:VaibhasikaResolution a vak:AttributedDoctrine ;
    vak:asserts vak:ParticularGeneralAfflictionDistinction ;
    vak:excludesFromUniversalClass vak:Attachment,
                                   vak:Conceit .
```

The seed treats realm, Support range, manifestation, and association as
separate relations. It does not infer universality from frequency,
co-occurrence, or propagation across particulars.
