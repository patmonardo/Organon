# VAK_5.28 — Abandonment and Disconnection

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रहीणे दुःखदृग्घेये संयुक्तः शेषसर्वगैः ।
प्राक्प्रहीणे प्रकारे च शेषैस्तद्विषयैर्मलैः ॥ ५.२८ ॥
```

## 2. Sanskrit (IAST)

```text
prahīṇe duḥkhadṛggheye saṃyuktaḥ śeṣasarvagaiḥ |
prāk prahīṇe prakāre ca śeṣais tadviṣayair malaiḥ || 5.28 ||
```

The Bhāṣya introduces the verse by testing whether abandonment (`prahāṇa`) and
disconnection (`visaṃyoga`) are equivalent. They are not: disconnection entails
abandonment, but abandonment need not yet entail disconnection.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `prahīṇe` | locative singular past passive participle from `pra-√hā` | when it has been abandoned |
| `duḥkha-dṛg-heye` | locative singular compound, equivalent to `duḥkha-darśana-heye` | in the class to be abandoned through Seeing suffering |
| `saṃyuktaḥ` | nominative singular masculine | connected or bound [with it] |
| `śeṣa-sarva-gaiḥ` | instrumental plural compound | through the remaining universally ranging afflictions |
| `prāk` | adverb | previously, earlier |
| `prakāre` | locative singular masculine | in a grade or mode |
| `śeṣaiḥ` | instrumental plural | through the remaining ones |
| `tad-viṣayaiḥ` | instrumental plural compound | having that as their Condition |
| `malaiḥ` | instrumental plural masculine | through stains or defilements |

The kārikā says `tadviṣaya`, “having that as Condition.” The Bhāṣya
specifies the continuing bond through `tadālambana`, “taking that as
Support.” The two terms converge in this case without becoming synonyms.

```text
# tokens: prahīṇe duḥkha-dṛg-heye saṃyuktaḥ śeṣa-sarvagaiḥ prāk prahīṇe prakāre ca śeṣaiḥ tad-viṣayaiḥ malaiḥ
```

## 4. Grammar

Who is bound, and what has been abandoned? *Saṃyuktaḥ* is masculine
nominative singular. It describes the person. *Prahīṇe* is locative
singular. In the first line it agrees with *duḥkhadṛggheye*, in the second
with *prakāre*. The class and the grade are what the person has abandoned.

Read *saṃyuktaḥ* again in the second line. In each line the instrumental
plural tells us through what the person remains bound. The first answer is
*śeṣasarvagaiḥ*. The second is *śeṣais tadviṣayair malaiḥ*. All three words
agree. *Tad* points back to the very grade abandoned earlier.

```nltk-fcfg
% start S
# tokens: prahīṇe duḥkha-dṛg-heye saṃyuktaḥ śeṣa-sarvagaiḥ prāk prahīṇe prakāre ca śeṣaiḥ tad-viṣayaiḥ malaiḥ
S[SEM=<(?a & ?b)>] -> SEEING[SEM=?a] CULTIVATION[SEM=?b]
SEEING[SEM=<(Abandoned(?x) & BoundThrough(?x,?y))>] -> ABANDONED[CASE=loc,NUM=?n] CLASS[CASE=loc,NUM=?n,SEM=?x] BOUND[CASE=nom,NUM=sg,GEN=m] UNIVERSALS[CASE=ins,NUM=pl,SEM=?y]
CULTIVATION[SEM=<(Abandoned(?x) & BoundThrough(?x,?y) & Condition(?y,?x))>] -> EARLIER ABANDONED[CASE=loc,NUM=?n] GRADE[CASE=loc,NUM=?n,SEM=?x] AND REMAINING[CASE=ins,NUM=?p] CONDITION[CASE=ins,NUM=?p] STAINS[CASE=ins,NUM=?p,SEM=?y]
ABANDONED[CASE=loc,NUM=sg] -> 'prahīṇe'
CLASS[CASE=loc,NUM=sg,SEM=<suffering_class>] -> 'duḥkha-dṛg-heye'
BOUND[CASE=nom,NUM=sg,GEN=m] -> 'saṃyuktaḥ'
UNIVERSALS[CASE=ins,NUM=pl,SEM=<universal>] -> 'śeṣa-sarvagaiḥ'
EARLIER -> 'prāk'
GRADE[CASE=loc,NUM=sg,SEM=<earlier_grade>] -> 'prakāre'
AND -> 'ca'
REMAINING[CASE=ins,NUM=pl] -> 'śeṣaiḥ'
CONDITION[CASE=ins,NUM=pl] -> 'tad-viṣayaiḥ'
STAINS[CASE=ins,NUM=pl,SEM=<remaining_stain>] -> 'malaiḥ'
```

```nltk-dep
'duḥkha-dṛg-heye' -> 'prahīṇe'
'saṃyuktaḥ' -> 'duḥkha-dṛg-heye' | 'śeṣa-sarvagaiḥ' | 'prakāre' | 'malaiḥ'
'prahīṇe' -> 'prāk'
'prakāre' -> 'prahīṇe' | 'ca'
'malaiḥ' -> 'śeṣaiḥ' | 'tad-viṣayaiḥ'
```

## 5. Translation

### Literal Translation

> Even when what is to be abandoned through Seeing suffering has been
> abandoned, one remains bound to it through the remaining universal
> [afflictions]. And to a grade abandoned earlier [one remains bound] through
> the remaining stains that have it as their Condition.

### Bhāṣya-informed study translation

> Seeing suffering has removed one class of afflictions. One remains bound to
> that class through universal afflictions still to be abandoned through
> Seeing origination. In Cultivation, the remaining defilements that have an
> earlier grade as their Condition still bind one to that grade even after one
> has abandoned it.

## 6. Philosophical Translation

> Abandonment of a class or grade can be a genuine Path achievement while a
> remaining affliction still takes that Thing as Support. The current bond
> belongs to the remaining affliction and its relation to the abandoned
> Thing. Disconnection requires that this further relation also be released.

The verse distinguishes a genuine but incomplete achievement from complete
release. A stage of the Path is not invalid because further relations remain;
its determinacy is precisely what makes the next required operation visible.

## 7. Technical Vocabulary

**`Prahīṇa` and `prahāṇa` — abandoned and abandonment**

Abandonment of the relevant Thing, class, or grade. Here this is a real
achievement, but it is weaker than disconnection from every remaining
afflictive relation directed toward it.

**`Visaṃyukta` and `visaṃyoga` — disconnected and disconnection**

Bhāṣya terms governing the problem posed before the verse. Their implication
is asymmetric:

```text
visaṃyukta → prahīṇa
prahīṇa ↛ visaṃyukta
```

**`Sarvaga` — universally ranging**

An affliction whose objective reach extends across a broad contaminated domain.
Here the remaining universal afflictions belonging to Seeing origination
can still take the class already abandoned through Seeing suffering as Support.

**`Prakāra` — grade or mode**

One of the nine grades within the afflictions abandoned through Cultivation.
Their ordered removal makes partial abandonment without complete relational
release possible.

**`Viṣaya` and `ālambana` — Condition and Support**

The verse describes remaining defilements as having the abandoned grade as
their Condition (`tadviṣaya`). The Bhāṣya says they take it as Support
(`tadālambana`). Both describe the continuing bond, while the two
technical offices remain distinct. The abandoned Thing is not thereby
restored as an operative affliction.

**`Piṇḍavibhāṣā` — condensed systematic exposition**

The next Bhāṣya unit says that enumerating which anuśayas lie latent with
respect to which Things would be excessively long. It therefore announces the
condensed matrix beginning with VAK 5.29.

## 8. Logical Determination

Does abandonment imply disconnection? Stop between two moments of Knowing.
Knowing of suffering has arisen. Knowing of origination has yet to arise.
The first class is already abandoned. A universal affliction to be abandoned
through Seeing origination still takes that first class as Support. That is
enough to keep the person bound to it.

Now take the nine grades of Cultivation. Choose a grade already abandoned.
Which of the remaining afflictions still take that grade as Support? The
verse restricts the answer to those that have it as their Condition. Merely
counting how many grades remain cannot answer the question.

The Bhāṣya grants the converse. Wherever the person is disconnected, the
Thing has been abandoned. The model holds the person fixed and adds a case
of completed release to test that direction. In the two verse examples,
follow the bond from the abandoned Thing to the affliction that still takes
it as Support.

```nltk-sem
seeing : (Abandoned(suffering_class) & BoundThrough(suffering_class,universal))
cultivation : (Abandoned(earlier_grade) & BoundThrough(earlier_grade,remaining_stain) & Condition(remaining_stain,earlier_grade))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Abandoned(suffering_class) & BoundThrough(suffering_class,universal) & Abandoned(earlier_grade) & BoundThrough(earlier_grade,remaining_stain) & Condition(remaining_stain,earlier_grade))

# THEORY disconnection
# EXPECT disconnection T
all x.(Disconnected(x) -> Abandoned(x))

# THEORY converse
# EXPECT converse F
all x.(Abandoned(x) -> Disconnected(x))

# THEORY seeing
# EXPECT seeing T
Abandoned(suffering_class) & Remains(universal) & RemovedBy(universal,seeing_origin) & Support(universal,suffering_class)

# THEORY cultivation
# EXPECT cultivation T
Abandoned(earlier_grade) & Remains(remaining_stain) & Support(remaining_stain,earlier_grade)

# THEORY bond
# EXPECT bond T
all x.all y.(BoundThrough(x,y) <-> (Remains(y) & Support(y,x)))

# THEORY any_remaining
# EXPECT any_remaining F
all y.(Remains(y) -> BoundThrough(earlier_grade,y))

# THEORY release
# EXPECT release T
exists x.(Disconnected(x) & Abandoned(x) & -exists y.BoundThrough(x,y))
```

```nltk-valuation
earlier_grade => earlier_grade
remaining_stain => remaining_stain
seeing_origin => seeing_origin
suffering_class => suffering_class
universal => universal
Abandoned => {suffering_class, earlier_grade, released}
BoundThrough => {(suffering_class,universal), (earlier_grade,remaining_stain)}
Condition => {(remaining_stain,earlier_grade)}
Support => {(universal,suffering_class), (remaining_stain,earlier_grade)}
Remains => {universal, remaining_stain}
RemovedBy => {(universal,seeing_origin), (remaining_stain,cultivation)}
Disconnected => {released}
```

## 9. Interpretive Note

**Source determination.** Vasubandhu distinguishes abandonment of a Thing
from relation-level disconnection. On the Path of Seeing, the suffering-class
may be gone while universal afflictions to be removed through Seeing origination still
take it as Support. On the Path of Cultivation, an earlier grade may be gone
while remaining afflictions retain a relation to it as Support.

**Yoga–Organon reconstruction.** Aṣṭāṅga may be read as the Path in itself: the
internally articulated work required for release. The bhūmis display that Path
in appearances: real achieved determinations whose incompleteness is disclosed
by the relations still operative at each level. VAK 5.28 shows why a displayed
attainment can be both true and not yet final.

**Hegelian comparison.** Determinate negation removes something under a definite
determination while exposing the relations not yet transformed. Complete
sublation therefore cannot mean merely deleting an isolated member; the whole
relation through which it remains objectively effective must be reorganized.
This is a comparative logical articulation, not a doctrine asserted by the
kārikā or Bhāṣya.

**The Product is not skipped.** In this Organon reconstruction, the continuing
bond is the relational result of the current configuration: remaining
affliction, present continuum, and abandoned determination as Support. This
does not posit a fresh arising of bondage at the moment of abandonment. It
records why the achieved abandonment is not yet disconnection.

## 10. OWL++ Seed

```text
Class: Affliction
Class: UniversalAffliction
    SubClassOf: Affliction
Class: CultivationGrade
Class: PractitionerContinuum
Class: SupportRelation
Class: ContinuingConnection

ObjectProperty: hasBasis
    Domain: Affliction
    Range: PractitionerContinuum

ObjectProperty: takesAsSupport
    Domain: Affliction

ObjectProperty: hasCondition
    Domain: Affliction

ObjectProperty: remainsConnectedThrough
    Domain: PractitionerContinuum
    Range: Affliction

DataProperty: isAbandoned
DataProperty: isDisconnected

Rule: isDisconnected(x, true)
    -> isAbandoned(x, true)

Rule: isAbandoned(x, true)
    AND isAbandoned(y, false)
    AND takesAsSupport(y, x)
    -> remainsConnectedThrough(PractitionerContinuum, y)

Constraint: isAbandoned(x, true)
    doesNotEntail isDisconnected(x, true)

OrganonMapping:
    Hetu = RemainingAffliction
    Asraya = PresentPractitionerContinuum
    Alambana = AbandonedClassOrGrade
    Phala = ContinuingConnection
```

The seed models abandonment and disconnection separately. The abandoned item
may remain the Support of a current relation, but no rule restores it as an
operative cause.
