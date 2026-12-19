# VAK_5.03 — Five Views and the Tenfold Base

## 1. Sanskrit (Devanāgarī)

```sanskrit
दृष्टयः पञ्च सत्कायमिथ्यान्तग्रहदृष्टयः ।
दृष्टिशीलव्रतपरामर्शाविति पुनर्दश ॥ ५.३ ॥
```

## 2. Sanskrit (IAST)

```text
dṛṣṭayaḥ pañca satkāya-mithyā-antagraha-dṛṣṭayaḥ |
dṛṣṭi-śīlavrata-parāmarśāv iti punar daśa || 5.3 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| dṛṣṭayaḥ | noun; feminine; nominative plural (lemma: dṛṣṭi) | views, the class now divided |
| pañca | numeral | five species of view |
| satkāya-mithyā-antagraha-dṛṣṭayaḥ | compressed coordination; feminine; nominative plural | satkāya-view, false view, and extreme-grasping view |
| dṛṣṭi-śīlavrata-parāmarśau | compressed coordination; masculine; nominative dual | overvaluation of views and overvaluation of discipline and observance |
| iti | indeclinable | closes the fivefold enumeration |
| punar | indeclinable (form of punaḥ before voiced d) | again, in turn |
| daśa | numeral | ten anuśayas after the view division |

The first compressed expression supplies a shared *dṛṣṭi* ending to three
view names: *satkāyadṛṣṭi*, *mithyādṛṣṭi*, and *antagrahadṛṣṭi*. The dual
*parāmarśau* supplies a shared ending to *dṛṣṭiparāmarśa* and
*śīlavrataparāmarśa*. The local running witness writes *śīlavṛta* and
*antagrāha*; the kārikā study uses the normalized *śīlavrata* and
*antagraha* forms. These spellings do not change the five members of
the enumeration.

```text
# tokens: dṛṣṭayaḥ pañca satkāya-mithyā-antagraha-dṛṣṭayaḥ dṛṣṭi-śīlavrata-parāmarśau iti punar daśa
```

## 4. Grammar

*Dṛṣṭayaḥ pañca* is a complete nominal sentence. In the next compound supply
the final noun “view” after each of *satkāya*, *mithyā* and *antagraha*.
Then the ending changes. *Parāmarśau* is dual. One overvaluation concerns
views, the other discipline and observance together.

*Iti* closes the five. What does *daśa* count? The Bhāṣya returns to *ete
ṣaḍ anuśayāḥ*, “these six anuśayas.”

```nltk-fcfg
% start S
# tokens: dṛṣṭayaḥ pañca satkāya-mithyā-antagraha-dṛṣṭayaḥ dṛṣṭi-śīlavrata-parāmarśau iti punar daśa
S[SEM=<(?v & ?l & ?c)>] -> NUMBER[SEM=?v] LIST[SEM=?l] RETURN[SEM=?c]
NUMBER[SEM=<Count(?v,?n)>] -> VIEWS[CASE=nom,NUM=pl,SEM=?v] FIVE[SEM=?n]
LIST[SEM=<(?a & ?b)>] -> TRIPLE[NUM=pl,SEM=?a] PAIR[NUM=du,SEM=?b] END
RETURN[SEM=<Count(anusaya,?c)>] -> AGAIN TEN[SEM=?c]
VIEWS[CASE=nom,NUM=pl,SEM=<view>] -> 'dṛṣṭayaḥ'
FIVE[SEM=<five>] -> 'pañca'
TRIPLE[NUM=pl,SEM=<(View(satkaya) & View(denial) & View(extreme))>] -> 'satkāya-mithyā-antagraha-dṛṣṭayaḥ'
PAIR[NUM=du,SEM=<(View(overviews) & View(observance))>] -> 'dṛṣṭi-śīlavrata-parāmarśau'
END -> 'iti'
AGAIN -> 'punar'
TEN[SEM=<ten>] -> 'daśa'
```

```nltk-dep
'daśa' -> 'dṛṣṭayaḥ' | 'punar'
'dṛṣṭayaḥ' -> 'pañca' | 'satkāya-mithyā-antagraha-dṛṣṭayaḥ' | 'dṛṣṭi-śīlavrata-parāmarśau' | 'iti'
```

## 5. Translation

### Literal Translation

> The views are five. Satkāya-view, false view, extreme-grasping view,
> overvaluation of views and overvaluation of discipline and observance. Thus,
> in turn, ten.

### Bhāṣya-informed study translation

> The five views are satkāya-view, false view, extreme-grasping view,
> overvaluation of views and overvaluation of discipline and observance.
> Counting view among the six in this way gives ten anuśayas.

## 6. Philosophical Translation

> Afflicted view is not one indeterminate failure of cognition. It has five
> distinct forms, each of which binds through a determinate way of construing,
> grasping, or authorizing its field. By unfolding the genus `dṛṣṭi`, the
> initial six anuśayas become ten basic types. These types then form the input
> to a larger system: each must be located in its operative realm and
> distinguished according to whether it is abandoned through seeing or
> through cultivation. Affliction becomes scientifically tractable when its
> kind, range, and condition of removal are jointly determined.

The verse itself supplies the fivefold division and the number ten. The
Bhāṣya supplies the next horizon—the ninety-eightfold Abhidharma matrix—without
yet carrying out its detailed derivation.

## 7. Technical Vocabulary

**`Dṛṣṭi` — afflicted view**

Here `dṛṣṭi` is neither visual perception nor opinion in general. The Bhāṣya
uses `dṛṣṭisvabhāva`, “having the nature of view,” to classify five of the ten
basic anuśayas. The other five are anuśayas without being view by nature.

**The five views**

| Sanskrit | Controlled rendering | Provisional determination |
|---|---|---|
| `satkāyadṛṣṭi` | satkāya-view | view concerning the existing collection of Bases |
| `mithyādṛṣṭi` | false view | a path-relevant false determination |
| `antagrahadṛṣṭi` | extreme-grasping view | fixation upon an extreme determination |
| `dṛṣṭiparāmarśa` | overvaluation of views | grasping or overvaluing a view as authoritative |
| `śīlavrataparāmarśa` | overvaluation of discipline and observance | grasping practices or observances under a false valuation |

These renderings remain controlled and provisional. The present Bhāṣya names
the five but does not yet supply their full definitions; later units must
determine, rather than merely inherit, their exact doctrinal content.

**`Parāmarśa` — overvaluation**

More than the occurrence of a view or practice. It marks a reflexive taking
hold of the determination and assigning it a binding authority or value.

**`Dṛṣṭisvabhāva` — having the nature of view**

The Bhāṣya's classificatory predicate for the five named species. It yields a
clean partition of the ten:

```text
view by nature:
    five dṛṣṭis

not view by nature:
    rāga, pratigha, māna, avidyā, vicikitsā
```

**`Darśanaprahātavya` and `bhāvanāprahātavya`**

To be abandoned through seeing and to be abandoned through cultivation. The
Bhāṣya introduces these as the Path-axis along which anuśayas in the three
realms are further differentiated.

**Realm predicates**

`Kāmāvacara`, `rūpāvacara`, and `ārūpyāvacara` locate an anuśaya in the desire,
Form, or Formless realm. A realm is an operative coordinate, not a detached
label added after the type has already been fully determined.

## 8. Logical Determination

Start with the six of 5.01. Replace the single entry “view” with the five
just named. Attachment, hostility, conceit, ignorance and doubt retain their
places. Five retained and five specified give ten.

There are two ways to get eleven by mistake. Keep “view” alongside its five
forms, or start with the seven of 5.02 and carry both forms of attachment
into this count.

```nltk-sem
number : Count(view,five)
list : (View(satkaya) & View(denial) & View(extreme) & View(overviews) & View(observance))
return : Count(anusaya,ten)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(view,five) & View(satkaya) & View(denial) & View(extreme) & View(overviews) & View(observance) & Count(anusaya,ten))

# THEORY replacement
# EXPECT replacement T
all x.(Expanded(x) <-> ((Original(x) & -(x = view)) | View(x)))

# THEORY disjoint
# EXPECT disjoint T
all x.(View(x) -> -Original(x))

# THEORY double_count
# EXPECT double_count F
Original(view) & Expanded(view)

# THEORY carry_seven
# EXPECT carry_seven F
Expanded(sensual) & Expanded(existence_attachment)
```

```nltk-valuation
anusaya => anusaya
denial => denial
existence_attachment => existence_attachment
extreme => extreme
five => five
observance => observance
overviews => overviews
satkaya => satkaya
sensual => sensual
ten => ten
view => view
Count => {(view,five), (anusaya,ten)}
View => {satkaya, denial, extreme, overviews, observance}
Original => {attachment, hostility, conceit, ignorance, view, doubt}
Expanded => {attachment, hostility, conceit, ignorance, doubt, satkaya, denial, extreme, overviews, observance}
```

## 9. Interpretive Note

VAK 5.03 exposes the method beneath the Abhidharma enumeration. The science
does not merely collect names of errors. It begins with a governing class,
articulates internal species, and then asks of each species:

```text
What kind of affliction is it?
In which realm can it operate?
By what mode of Path is it removed?
```

This is the Interpretation of the passage: determination becomes adequate only
through position in a system of difference, range, and transformation. Error
is not represented by the undifferentiated predicate `false`; it has a form,
an operative field, and a corresponding condition of abandonment.

A restrained computational analogy follows from the text:

```text
false content
    is not identical with
attachment to a view as authoritative

attachment to a view
    is not identical with
attachment to a procedure as sufficient
```

Thus `mithyādṛṣṭi`, `dṛṣṭiparāmarśa`, and `śīlavrataparāmarśa` anticipate
distinct failure modes: misdetermination, reflexive overcommitment to a
determination, and overcommitment to a practice or rule as though conformity
alone guaranteed release. This is an Organon interpretation of the typed
distinctions, not a substitute for their later textual definitions.

The Path is already internal to the classification. An affliction is not
fully determined until the exposition can say not only what it is and where
it operates, but how it ceases.

## 10. OWL++ Seed

```ttl
vak:VAK_5_03 a vak:Karika ;
    rdfs:label "VAK 5.03" ;
    vak:continues vak:VAK_5_02 ;
    vak:hasTopic vak:FiveViews,
                 vak:TenBasicAnusayas,
                 vak:NinetyEightfoldMatrix .

vak:FiveViews a vak:InternalDivision ;
    vak:divides vak:Drsti ;
    vak:hasMember vak:SatkayaDrsti,
                  vak:MithyaDrsti,
                  vak:AntagrahaDrsti,
                  vak:DrstiParamarsa,
                  vak:SilavrataParamarsa .

vak:TenBasicAnusayas a vak:Classification ;
    vak:hasViewNatureClass vak:FiveViews ;
    vak:hasNonViewNatureMember vak:Raga,
                               vak:Pratigha,
                               vak:Mana,
                               vak:Avidya,
                               vak:Vicikitsa ;
    vak:hasBasicCount 10 .

vak:NinetyEightfoldMatrix a vak:OperativeClassification ;
    vak:hasRealmCoordinate vak:KamaDhatu,
                            vak:RupaDhatu,
                            vak:ArupyaDhatu ;
    vak:hasAbandonmentCoordinate vak:AbandonedThroughSeeing,
                                 vak:AbandonedThroughCultivation ;
    vak:hasDesireRealmCount 36 ;
    vak:hasFormRealmCount 31 ;
    vak:hasFormlessRealmCount 31 ;
    vak:hasTotalCount 98 ;
    vak:derivedBeginningWith vak:VAK_5_04 .
```

The seed models the ninety-eight as positions generated by discriminating
relations. It does not assert an unrestricted Cartesian product; the next
verses must supply the constraints governing which combinations occur.
