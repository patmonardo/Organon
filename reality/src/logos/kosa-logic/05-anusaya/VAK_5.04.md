# VAK_5.04 — Thirty-Two Abandoned Through Seeing

## 1. Sanskrit (Devanāgarī)

```sanskrit
दशैते सप्त सप्ताष्टौ त्रिद्विदृष्टिविवर्जिताः ।
यथाक्रमं प्रहीयन्ते कामे दुःखादिदर्शनैः ॥ ५.४ ॥
```

## 2. Sanskrit (IAST)

```text
daśaite sapta saptāṣṭau tri-dvi-dṛṣṭi-vivarjitāḥ |
yathākramaṃ prahīyante kāme duḥkhādi-darśanaiḥ || 5.4 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| daśa | numeral | ten anuśayas in the first group |
| ete | pronoun; masculine; nominative plural (lemma: etad) | these, the ten just established |
| sapta | numeral | seven in the second group |
| sapta | numeral | seven in the third group |
| aṣṭau | numeral | eight in the fourth group |
| tri-dvi-dṛṣṭi-vivarjitāḥ | compound adjective; masculine; nominative plural | reduced groups lacking three or two views |
| yathā-kramam | indeclinable compound | in corresponding order |
| prahīyante | verb; present passive; third-person plural (lemma: pra-√hā) | are abandoned |
| kāme | noun; masculine; locative singular (lemma: kāma) | in the Desire Realm |
| duḥkha-ādi-darśanaiḥ | compound noun; neuter; instrumental plural | through seeing suffering and the other truths |

Word division: *daśaite* = *daśa ete*; *saptāṣṭau* = *sapta aṣṭau*;
*duḥkhādi* = *duḥkha ādi*. The ten anuśayas of 5.03 are now distributed
within the Desire Realm according to the truth-seeing through which they
are abandoned.

The sequence indicated by `duḥkhādi` is suffering, origination, cessation, and
the Path. `Kāme` is a concise locative for `kāmadhātau`. Here “realm” is
indeed `dhātu`, used at the scale of the three realms of conditioned
existence rather than for the eighteen cognitive Principles analyzed in Chapter
1.

```text
# tokens: daśa ete sapta sapta aṣṭau tri-dvi-dṛṣṭi-vivarjitāḥ yathā-kramam prahīyante kāme duḥkha-ādi-darśanaiḥ
```

## 4. Grammar

Separate *daśa ete* and *sapta sapta aṣṭau*. *Ete* resumes the ten anuśayas
of 5.03, the subject of the plural passive *prahīyante*. The locative *kāme*
limits the whole sentence to the Desire Realm. The instrumental *darśanaiḥ*
gives the means of abandonment.

*Yathākramam* asks us to read two series in order. Match the two occurrences
of *sapta* to different Truths, origination and cessation. Both sevens lack
three views. The eight lacks two.

```nltk-fcfg
% start S
# tokens: daśa ete sapta sapta aṣṭau tri-dvi-dṛṣṭi-vivarjitāḥ yathā-kramam prahīyante kāme duḥkha-ādi-darśanaiḥ
S[SEM=<(?g & ?a)>] -> GROUPS[NUM=?n,SEM=?g] ORDER ABANDON[NUM=?n,SEM=?a]
GROUPS[NUM=?n,SEM=<(Size(suffering,?a) & Size(origin,?b) & Size(cessation,?c) & Size(path,?d) & ?o)>] -> TEN[SEM=?a] THESE[CASE=nom,NUM=?n] SEVEN[SEM=?b] SEVEN[SEM=?c] EIGHT[SEM=?d] LACK[CASE=nom,NUM=?n,SEM=?o]
ABANDON[NUM=?n,SEM=<By(?r,?m)>] -> PASS[NUM=?n,VOICE=pass] REALM[CASE=loc,SEM=?r] MEANS[CASE=ins,NUM=pl,SEM=?m]
TEN[SEM=<ten>] -> 'daśa'
THESE[CASE=nom,NUM=pl] -> 'ete'
SEVEN[SEM=<seven>] -> 'sapta'
EIGHT[SEM=<eight>] -> 'aṣṭau'
LACK[CASE=nom,NUM=pl,SEM=<(OmitCount(seven,three) & OmitCount(eight,two))>] -> 'tri-dvi-dṛṣṭi-vivarjitāḥ'
ORDER -> 'yathā-kramam'
PASS[NUM=pl,VOICE=pass] -> 'prahīyante'
REALM[CASE=loc,SEM=<desire>] -> 'kāme'
MEANS[CASE=ins,NUM=pl,SEM=<seeing>] -> 'duḥkha-ādi-darśanaiḥ'
```

```nltk-dep
'ete' -> 'daśa' | 'sapta' | 'aṣṭau' | 'tri-dvi-dṛṣṭi-vivarjitāḥ'
'prahīyante' -> 'ete' | 'yathā-kramam' | 'kāme' | 'duḥkha-ādi-darśanaiḥ'
```

## 5. Translation

### Literal Translation

> These ten, seven, seven and eight, lacking respectively [in the reduced
> groups] three and two views, are abandoned in the Desire Realm in order
> through Seeing suffering and the rest.

### Bhāṣya-informed study translation

> In the Desire Realm, ten of these anuśayas are abandoned through Seeing
> suffering, seven through Seeing origination, seven through Seeing cessation
> and eight through Seeing the Path. Each seven excludes three views and the
> eight excludes two.

## 6. Philosophical Translation

> An affliction is not completely known when it has merely been named. Within
> the Desire Realm it must be related to the truth whose disclosure removes
> its cognitive standing. All ten basic forms can be abandoned through seeing
> suffering, while only specifically admissible groups are correlated with
> seeing origination, cessation, and the Path. The resulting thirty-two are
> removed through truth-disclosure itself; the following verse opens the
> complementary cultivation classification.
> Thus the subjective field is articulated by realm and the specific
> truth-seeing through which an affliction is abandoned.

The verse joins epistemic disclosure and practical change:

```text
truth is seen
    → the corresponding afflicted determination loses its standing
        → the anuśaya is abandoned
```

The next verse distinguishes this seeing from the cultivation required for
other anuśayas after disclosure.

## 7. Technical Vocabulary

**`Kāma` / `kāmadhātu` — Desire Realm**

The first existential realm in which the tenfold anuśaya scheme is worked
out. This is a contextual use of `dhātu` as an encompassing realm:

```text
traidhātuka
    kāmadhātu
    rūpadhātu
    ārūpyadhātu
```

It is continuous with the Kośa's systematic concern for determination by
realm, but it is not numerically or functionally identical with the eighteen
dhātus of cognition in Dhātunirdeśa.

**`Dṛṣṭi` and `darśana`**

Both derive from √dṛś, “to see,” but function oppositely here:

```text
dṛṣṭi
    an afflicted view or determinate cognitive stance

satya-darśana
    seeing of a truth through which that stance is abandoned
```

The common root does not make them synonyms. It sharpens the transformation
from misconstruing vision to truth-disclosing vision.

**`Darśanaprahātavya` — to be abandoned through seeing**

The Bhāṣya's classification for the thirty-two. Its criterion is
`satyānāṃ darśanamātreṇa prahāṇa`, abandonment through the mere seeing of the
truths.

**`Bhāvanāprahātavya` — to be abandoned through cultivation**

The complementary classification is introduced in the preceding prose and
taken up by the next verse. Its four Desire Realm members are established
there.

**`Mārgābhyāsa` — repeated practice of the Path**

The following unit explains the second removal mode through Path practice;
it does not belong to this verse's Bhāṣya unit.

**`Prahāṇa` — abandonment**

More exact than behavioral restraint. The anuśaya is removed according to its
classified cognitive and practical ground. The acquisition-mechanics of
abandonment remain for later units.

## 8. Logical Determination

Follow overvaluation of discipline and observance through the four Truths.
It occurs under suffering, drops out under origination and cessation, then
returns under the Path. Satkāya-view and extreme-grasping view occur only
under suffering. That gives 10 + 7 + 7 + 8 = 32.

For origination the prose gives the count alone.
[5.05](VAK_5.05_bhasya.md#3-continuous-translation) confirms which views
drop out. Try exchanging the two kinds of overvaluation. The total stays at
thirty-two, yet the wrong view returns under the Path.

```nltk-sem
groups : (Size(suffering,ten) & Size(origin,seven) & Size(cessation,seven) & Size(path,eight) & OmitCount(seven,three) & OmitCount(eight,two))
abandon : By(desire,seeing)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Size(suffering,ten) & Size(origin,seven) & Size(cessation,seven) & Size(path,eight) & OmitCount(seven,three) & OmitCount(eight,two) & By(desire,seeing))

# THEORY intact
# EXPECT intact T
-exists x.Omit(suffering,x)

# THEORY sevens
# EXPECT sevens T
all x.((Omit(origin,x) <-> Omit(cessation,x)) & (Omit(origin,x) <-> ((x = satkaya) | (x = extreme) | (x = observance))))

# THEORY eight
# EXPECT eight T
all x.(Omit(path,x) <-> ((x = satkaya) | (x = extreme)))

# THEORY swap
# EXPECT swap F
Omit(origin,overviews) & -Omit(origin,observance)

# THEORY same_omissions
# EXPECT same_omissions F
all x.(Omit(path,x) <-> Omit(cessation,x))
```

```nltk-valuation
cessation => cessation
desire => desire
eight => eight
extreme => extreme
observance => observance
origin => origin
overviews => overviews
path => path
satkaya => satkaya
seeing => seeing
seven => seven
suffering => suffering
ten => ten
three => three
two => two
Size => {(suffering,ten), (origin,seven), (cessation,seven), (path,eight)}
OmitCount => {(seven,three), (eight,two)}
By => {(desire,seeing)}
Omit => {(origin,satkaya), (origin,extreme), (origin,observance), (cessation,satkaya), (cessation,extreme), (cessation,observance), (path,satkaya), (path,extreme)}
```

## 9. Interpretive Note

The increasingly subjective and psychological tone is real, but “subjective”
must be understood systematically. Chapter 5 begins from `dhātu`, the
conditioned realm in which a form of affliction can operate, and determines
the affliction here by the truth-seeing through which it is abandoned. The
criterion involving its Support (*ālambana*) is stated in 5.05.

```text
dhātu
    situated field of possible operation

anuśaya
    afflictive determination within that field

dṛṣṭi
    the field misconstrued in a determinate way

darśana
    the corresponding truth of the field disclosed

prahāṇa
    transformation produced by that disclosure
```

In this sense the chapter moves inward from manifested karma toward its
subjective ground while preserving the objective articulation of that ground
through realm and truth. Psychology becomes a science of situated relations,
not a collection of free-floating mental properties.

The Organon significance is correspondingly strong: the truth of a defective
determination is not merely the label “false.” Its truth includes the exact
disclosure capable of cancelling its authority. The correction relation
belongs to the meaning of the error itself.

This fourfold seeing matrix establishes one mode of abandonment. The next
verse introduces the complementary cultivation mode; the distinction between
seeing and sustained practice belongs to the developing Path account.

This language of subjective and objective moments is Organon reconstruction.
The textual basis is Vasubandhu's exact correlation of realm, afflicted view,
truth-seeing, and abandonment.

## 10. OWL++ Seed

```ttl
vak:VAK_5_04 a vak:Karika ;
    rdfs:label "VAK 5.04" ;
    vak:continues vak:VAK_5_03 ;
    vak:hasRealm vak:KamaDhatu ;
    vak:hasTopic vak:DesireRealmSeeingMatrix .

vak:DesireRealmSeeingMatrix a vak:AbandonmentMatrix ;
    vak:hasCase vak:SeeingSufferingCase,
                vak:SeeingOriginationCase,
                vak:SeeingCessationCase,
                vak:SeeingPathCase ;
    vak:hasSeeingAbandonedCount 32 .

vak:SeeingSufferingCase
    vak:hasTruth vak:SufferingTruth ;
    vak:hasAbandonedCount 10 .

vak:SeeingOriginationCase
    vak:hasTruth vak:OriginationTruth ;
    vak:excludesViewCount 3 ;
    vak:hasAbandonedCount 7 .

vak:SeeingCessationCase
    vak:hasTruth vak:CessationTruth ;
    vak:excludesView vak:SatkayaDrsti,
                     vak:AntagrahaDrsti,
                     vak:SilavrataParamarsa ;
    vak:hasAbandonedCount 7 .

vak:SeeingPathCase
    vak:hasTruth vak:PathTruth ;
    vak:excludesView vak:SatkayaDrsti,
                     vak:AntagrahaDrsti ;
    vak:hasAbandonedCount 8 .

```

The seed treats `KamaDhatu` as the situated realm of the matrix and keeps
the four truth-seeings distinct. The cultivation cases belong to the next
verse's determination.
