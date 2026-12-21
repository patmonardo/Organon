# VAK_6.34 — Stream-Entry, Seven at Most, Family-to-Family

## 1. Sanskrit (Devanāgarī)

```sanskrit
अक्षीणभावनाहेयः फलस्थः सप्तकृत्परः ।
त्रिचतुर्विधमुक्तस्तु द्वित्रिजन्मा कुलंकुलः ॥ ६.३४ ॥
```

## 2. Sanskrit (IAST)

```text
akṣīṇa-bhāvanā-heyaḥ phalasthaḥ saptakṛt-paraḥ |
tri-catur-vidha-muktas tu dvi-tri-janmā kulaṃkulaḥ || 6.34 ||
```

The bound on birth and the name of a fruit answer different questions. The
Bhāṣya pauses over both before introducing the first subdivision.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1072–1073.
Compare [Pradhan, pp. 355–357](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=187) and [Gokhale, p. 94, VI.35](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The verse has *kulaṃkulaḥ*. Compare *kulaṅkulaḥ* in the running quotation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **akṣīṇa-bhāvanā-heyaḥ** | masculine nominative singular compound | one whose factors abandonable by cultivation have not been exhausted |
| **phala-sthaḥ** | masculine nominative singular compound | one established in the fruit |
| **sapta-kṛt-paraḥ** | masculine nominative singular compound | one for whom seven occurrences are the maximum |
| **tri-catur-vidha-muktaḥ** | masculine nominative singular compound | freed from three or four grades |
| **tu** | indeclinable | but; marks the second classification |
| **dvi-tri-janmā** | masculine nominative singular compound | one having two or three births |
| **kulaṃkulaḥ** | masculine nominative singular technical designation | one going from family to family |

```text
# tokens: akṣīṇa-bhāvanā-heyaḥ phalasthaḥ saptakṛt-paraḥ tri-catur-vidha-muktaḥ tu dvi-tri-janmā kulaṃkulaḥ
```

## 4. Grammar

Three nominatives agree in each half. *-stha* locates the practitioner in the
fruit, *-para* sets the outer limit. *Tu* changes the description. Resolve
*muktas tu* to *muktaḥ + tu* and *janmā* to the nominative singular of the
possessive compound in *-janman*. The two numeral pairs qualify distinct things.
The verse gives no instruction to pair them in written order.

```nltk-fcfg
% start S
# tokens: akṣīṇa-bhāvanā-heyaḥ phalasthaḥ saptakṛt-paraḥ tri-catur-vidha-muktaḥ tu dvi-tri-janmā kulaṃkulaḥ
S[SEM=<(?limit & ?special)>] -> LIMIT[SEM=?limit] SPECIAL[SEM=?special]
LIMIT[SEM=<(?left(?holder)&?bound(?holder))>] -> LEFT[CASE=nom,NUM=?n,SEM=?left] HOLDER[CASE=nom,NUM=?n,SEM=?holder] BOUND[CASE=nom,NUM=?n,SEM=?bound]
SPECIAL[SEM=<(?free(?family)&?birth(?family))>] -> FREE[CASE=nom,NUM=?m,SEM=?free] BUT BIRTH[CASE=nom,NUM=?m,SEM=?birth] FAMILY[CASE=nom,NUM=?m,SEM=?family]
LEFT[CASE=nom,NUM=sg,SEM=<\x.Unexhausted(x)>] -> 'akṣīṇa-bhāvanā-heyaḥ'
HOLDER[CASE=nom,NUM=sg,SEM=<entrant>] -> 'phalasthaḥ'
BOUND[CASE=nom,NUM=sg,SEM=<\x.Maximum(x,seven)>] -> 'saptakṛt-paraḥ'
FREE[CASE=nom,NUM=sg,SEM=<\x.Freed(x,threefour)>] -> 'tri-catur-vidha-muktaḥ'
BUT -> 'tu'
BIRTH[CASE=nom,NUM=sg,SEM=<\x.Range(x,twothree)>] -> 'dvi-tri-janmā'
FAMILY[CASE=nom,NUM=sg,SEM=<family>] -> 'kulaṃkulaḥ'
```

```nltk-dep
'phalasthaḥ' -> 'akṣīṇa-bhāvanā-heyaḥ'
'saptakṛt-paraḥ' -> 'phalasthaḥ' | 'kulaṃkulaḥ'
'kulaṃkulaḥ' -> 'tri-catur-vidha-muktaḥ' | 'dvi-tri-janmā'
'tri-catur-vidha-muktaḥ' -> 'tu'
```

## 5. Translation

### Literal Translation

> One standing in the fruit whose cultivation-removable faults are unexhausted
> has seven as the limit. But one freed from three or four kinds, with two or
> three births, goes from family to family.

### Bhāṣya-informed study translation

> For the stream-enterer established in the first fruit with the work of
> Cultivation still before them, seven births is the utmost limit. Freed from
> three or four grades and with two or three births in prospect, the
> stream-enterer is called family-to-family.

## 6. Philosophical Translation

How can one **make** the end of suffering if Nirvāṇa is unproduced? Dismantle a
pavilion and one says one has made space. The act changes what obstructs access.
The force of the verb remains real even where its apparent object never came
into being.

## 7. Technical Vocabulary

**`Phalastha / bhāvanā-heya` — fruit-established / cultivation-abandonable**

The **phalastha** here is established in stream-entry, the first Noble fruit.
This completion of the Path of Seeing is compatible with remaining
**bhāvanā-heya**, afflictions abandonable through cultivation:

```text
Seeing completed
    → first fruit established
    → cultivation-residue may remain
```

Fruit and residual task are not contradictory determinations. They identify
completion at one Path-level and incompletion at another.

**`Srota-āpanna` — stream-enterer**

The Bhāṣya analyzes **srota-āpanna** as one who has entered or attained the
stream. The stream is the Path directed toward Nirvāṇa (*nirvāṇa-srotas*). The
designation is thus Path-functional: the person's course has acquired an
irreversible orientation.

Vasubandhu tests the precise boundary of this name against the initial “eighth
person” and the already detached practitioner. His explanation associates full
stream-entry with complete realization of the relevant stream, not merely first
temporal contact with a Path moment.

**`Saptakṛtvaḥparama` — seven at most**

The **seven-at-most** practitioner is a stream-enterer with
cultivation-removable affliction still remaining. Seven is a maximum causal
range rather than a mandatory itinerary; liberation may occur sooner.

The Bhāṣya discusses alternative analyses of what the scriptural number counts
among gods, humans, and intermediate existences. The stable determination needed
here is the upper bound, not one harmonized sectarian arithmetic.

**`Duḥkhasyānta / tat-prāpti-vibandha` — end of suffering / obstruction to attainment**

The stream-enterer will make an end beyond which no new suffering connected with
rebirth occurs. The Bhāṣya clarifies that Nirvāṇa is not thereby produced. What
is removed is the obstruction to its attainment (*tat-prāpti-vibandha*):

```text
Nirvāṇa is not produced
obstruction to attainment is removed
    → the end of suffering is accomplished
```

**`Kulaṃkula` — family-to-family**

The **family-to-family** practitioner has abandoned three or four
cultivation-removable grades and has two or three births remaining. The Bhāṣya
distinguishes divine and human forms according to the domain in which those
remaining births occur.

The designation correlates three dimensions:

```text
affliction-grades abandoned
    ↔ uncontaminated antidotal faculties acquired
    ↔ remaining birth-range
```

**`Pañca / ṣaṣṭha-prakāra` — the fifth and sixth grades**

The Bhāṣya asks why abandonment of five grades does not define another
family-to-family position. Once the fifth is abandoned, the sixth must also be
abandoned because that one remaining grade cannot obstruct the next fruit. Thus
three or four grades constitute the family-to-family range; five cannot remain a
stable classification.

## 8. Logical Determination

The examples retain the two ranges as ranges. The verse bounds the first course.
The prose adds acquisition of the opposing uncontaminated faculty to the
description of the second.

```nltk-sem
limit : (Unexhausted(entrant) & Maximum(entrant,seven))
special : (Freed(family,threefour) & Range(family,twothree))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Unexhausted(entrant) & Maximum(entrant,seven)) & (Freed(family,threefour) & Range(family,twothree)))
# THEORY obligatory
# EXPECT obligatory F
(Maximum(entrant,seven) & Required(entrant,seven))
# THEORY faculty
# EXPECT faculty T
(Freed(family,threefour) & Acquired(family,antidote))
```

```nltk-valuation
entrant => entrant
seven => seven
family => family
threefour => threefour
twothree => twothree
antidote => antidote
Unexhausted => {entrant}
Maximum => {(entrant,seven)}
Freed => {(family,threefour)}
Range => {(family,twothree)}
Required => {}
Acquired => {(family,antidote)}
```

## 9. Interpretive Note

At Path Anvaya-Knowing the practitioner has acquired both the candidate Path and
the fruit Path. This is why the commentary can call the stream complete while
still discussing future births.

## 10. OWL++ Seed

```text
Class: StreamEnterer
  SanskritLabel: srotaāpanna
Class: FirstFruitPosition
Class: CultivationAbandonableAffliction
  SanskritLabel: bhāvanāheya
Class: SevenAtMost
  SanskritLabel: saptakṛtvaḥparama
Class: FamilyToFamily
  SanskritLabel: kulaṃkula
Class: AntidotalFaculty
Class: RemainingBirthRange
Class: Nirvana
Class: AttainmentObstruction
  SanskritLabel: tatprāptivibandha

ObjectProperty: establishedIn
ObjectProperty: hasRemainingAffliction
ObjectProperty: hasAbandonedGradeCount
ObjectProperty: hasAcquiredFaculty
ObjectProperty: hasMaximumRemainingBirths
ObjectProperty: hasRemainingBirthRange
ObjectProperty: removesObstructionTo
ObjectProperty: necessarilyTriggers

StreamEnterer establishedIn FirstFruitPosition
SevenAtMost hasMaximumRemainingBirths SevenBirths
FamilyToFamily hasAbandonedGradeCount ThreeOrFourGrades
FamilyToFamily hasRemainingBirthRange TwoOrThreeBirths
Path removesObstructionTo Nirvana
AbandonmentOfFifthGrade necessarilyTriggers AbandonmentOfSixthGrade

KārikāRule: Remaining cultivation-affliction with first-fruit establishment implies SevenAtMost classification.
KārikāRule: FamilyToFamily combines three or four abandonments with the two-or-three-birth range.
BhāṣyaRule: Seven births is a maximum and not a compulsory itinerary.
BhāṣyaRule: Abandonment of the fifth grade necessarily carries abandonment of the sixth.
```
