# VAK_4.47 — Karma Classified by the Feeling of Its Result

## 1. Sanskrit (Devanāgarī)

```sanskrit
सुखवेद्यं शुभं ध्यानादातृतीयादतः परम् ।
अदुःखासुखवेद्यं तु दुःखवेद्यमिहाशुभम् ॥ ४.४७ ॥
```

## 2. Sanskrit (IAST)

```iast
sukhavedyaṃ śubhaṃ dhyānād ā tṛtīyād ataḥ param /
aduḥkhāsukhavedyaṃ tu duḥkhavedyam ihāśubham // 4.47 //
```

Padapāṭha-style separation:

```iast
sukha-vedyam śubham dhyānāt ā tṛtīyāt ataḥ param /
aduḥkha-asukha-vedyam tu duḥkha-vedyam iha aśubham //
```

The Bhāṣya makes explicit that the field of pleasant maturation begins in the
Desire Realm and extends through the third dhyāna.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sukhavedyam` | nominative neuter singular compound | to be experienced as pleasure |
| `śubham` | nominative neuter singular | wholesome karma |
| `dhyānāt` | ablative neuter singular | from meditation; beginning with the meditative range |
| `ā` | preposition with ablative | as far as; through |
| `tṛtīyāt` | ablative neuter singular | through the third [dhyāna] |
| `ataḥ param` | ablative phrase and adjective | beyond this; above the third dhyāna |
| `aduḥkhāsukhavedyam` | nominative neuter singular compound | to be experienced as neither pain nor pleasure |
| `tu` | contrastive particle | but; whereas |
| `duḥkhavedyam` | nominative neuter singular compound | to be experienced as pain |
| `iha` | adverb | here; here in the Desire Realm |
| `aśubham` | nominative neuter singular | unwholesome karma |

**`vedya`**

The gerundive marks what is to be experienced when karma matures. It does not
describe the feeling necessarily accompanying the action at its production.

**`iha`**

The Bhāṣya explains “here” as the Desire Realm. Unwholesome karma occurs only
there and is classified as painfully experienced.

**`sasaṃbhāra`**

This Bhāṣya term means “together with its associated assemblage.” Feeling
characterizes the maturation, but feeling alone is not its entire fruit.

```text
# tokens: sukha-vedyam śubham dhyānāt ā tṛtīyāt ataḥ param aduḥkha-asukha-vedyam tu duḥkha-vedyam iha aśubham
```

## 4. Grammar

**Pleasantly experienced karma**

```text
śubham [karma]
[kāmadhātau]
dhyānāt ā tṛtīyāt
sukha-vedyam [bhavati]
```

> Wholesome karma in the Desire Realm and through the third dhyāna is to be
> experienced as pleasure.

The kārikā compresses the lower limit. The Bhāṣya states that the relevant
`bhūmi` includes the Desire Realm together with the first three dhyānas.

**Neutral-feeling maturation**

```text
ataḥ param
[śubham karma]
aduḥkha-asukha-vedyam tu [bhavati]
```

> Beyond the third dhyāna, however, wholesome karma is to be experienced as
> neither pain nor pleasure.

`Śubham` continues into this clause. The contrast follows the affective
constitution of the levels beyond the third dhyāna.

**Painfully experienced karma**

```text
iha
aśubham [karma]
duḥkha-vedyam [bhavati]
```

> Here in the Desire Realm, unwholesome karma is to be experienced as pain.

`Iha` restricts the occurrence of unwholesome karma to the Desire Realm.

Read the ablatives together across *ā*. Include the third absorption in the first
range. Resolve *iha* locally for the painful result.

```nltk-fcfg
% start S
# tokens: sukha-vedyam śubham dhyānāt ā tṛtīyāt ataḥ param aduḥkha-asukha-vedyam tu duḥkha-vedyam iha aśubham
S[SEM=<(?pleasant & ?neutral & ?painful)>] -> PLEASANT[SEM=?pleasant, WHOLESOME=?ref_wholesome] NEUTRAL[SEM=?neutral, WHOLESOME=?ref_wholesome] PAINFUL[SEM=?painful]
PLEASANT[SEM=<(Experienced(?wholesome,?third,?pleasant))>, WHOLESOME=?wholesome] -> RESULT[CASE=nom, NUM=sg, SEM=?pleasant] GOOD[CASE=nom, NUM=sg, SEM=?wholesome] ABSORPTION[CASE=abl, NUM=sg] LIMIT[FORM=particle] BOUND[CASE=abl, NUM=sg, SEM=?third]
RESULT[CASE=nom, NUM=sg, SEM=<pleasant>] -> 'sukha-vedyam'
GOOD[CASE=nom, NUM=sg, SEM=<wholesome>] -> 'śubham'
ABSORPTION[CASE=abl, NUM=sg] -> 'dhyānāt'
LIMIT[FORM=particle] -> 'ā'
BOUND[CASE=abl, NUM=sg, SEM=<third>] -> 'tṛtīyāt'
NEUTRAL[SEM=<(Experienced(?wholesome,?higher,?neutral))>, WHOLESOME=?wholesome] -> FROM[FORM=adverb] HIGHER[FORM=adverb, SEM=?higher] MIDDLE[CASE=nom, NUM=sg, SEM=?neutral] TURN[FORM=particle]
FROM[FORM=adverb] -> 'ataḥ'
HIGHER[FORM=adverb, SEM=<higher>] -> 'param'
MIDDLE[CASE=nom, NUM=sg, SEM=<neutral>] -> 'aduḥkha-asukha-vedyam'
TURN[FORM=particle] -> 'tu'
PAINFUL[SEM=<(Experienced(?unwholesome,?desire,?painful))>] -> PAIN[CASE=nom, NUM=sg, SEM=?painful] HERE[FORM=adverb, SEM=?desire] BAD[CASE=nom, NUM=sg, SEM=?unwholesome]
PAIN[CASE=nom, NUM=sg, SEM=<painful>] -> 'duḥkha-vedyam'
HERE[FORM=adverb, SEM=<desire>] -> 'iha'
BAD[CASE=nom, NUM=sg, SEM=<unwholesome>] -> 'aśubham'
```

```nltk-dep
'sukha-vedyam' -> 'śubham' | 'dhyānāt' | 'ā' | 'tṛtīyāt' | 'aduḥkha-asukha-vedyam' | 'duḥkha-vedyam'
'aduḥkha-asukha-vedyam' -> 'ataḥ' | 'param' | 'tu'
'duḥkha-vedyam' -> 'iha' | 'aśubham'
```

## 5. Translation

### Literal Translation
> Wholesome karma from the Desire Realm through the third dhyāna is to be
> experienced as pleasure. Beyond this it is to be experienced as neither
> pain nor pleasure; here, unwholesome karma is to be experienced as pain.

### Bhāṣya-informed study translation

> Wholesome karma is to be experienced pleasantly up to the third dhyāna; above
> that, it is to be experienced as neither painful nor pleasant. Here,
> unwholesome karma is to be experienced painfully.
## 6. Philosophical Translation

> Wholesome karma from the Desire Realm through the third dhyāna is to be experienced as pleasure. Beyond this it is to be experienced as neither pain nor pleasure; here, unwholesome karma is to be experienced as pain.

## 7. Technical Vocabulary

**The three `vedanīya` classes**

```text
sukhavedanīya
    karma whose maturation is characterized by pleasant feeling

duḥkhavedanīya
    karma whose maturation is characterized by painful feeling

aduḥkhāsukhavedanīya
    karma whose maturation is characterized by neither-painful-nor-pleasant feeling
```

**Distribution by level**

```text
Desire Realm through third dhyāna
    wholesome karma → pleasant maturation

above third dhyāna
    wholesome karma → neither-painful-nor-pleasant maturation

Desire Realm
    unwholesome karma → painful maturation
```

**Feeling at production and feeling at maturation**

```text
feeling accompanying the action
    ≠ necessarily
feeling characterizing its maturation
```

`Vedanīya` classifies the latter relation.

**Feeling and associated assemblage**

The Bhāṣya rejects:

```text
vedanā alone = the whole fruit
```

and affirms:

```text
fruit
    = characteristic feeling
    + associated maturation-complex
```

The precise members of that complex are not enumerated in this verse.

## 8. Logical Determination

**From level to experiential form**

VAK 4.46 established a relation between production-level and maturation-level.
VAK 4.47 adds:

```text
maturation-level
    → available feeling-form
```

Together:

```text
karma-quality
    + production field
    + maturation-level
    → characteristic feeling of result
```

**`Vedanā` and the associated result-complex**

The Bhāṣya names felt experience (`vedanā`) and says it is not the whole
result. It does not identify this feeling with a feeling-Faculty
(`vedanendriya`): the experience and the capacity to experience it are
distinct determinations.

**Determination of the whole by a characteristic moment**

```text
EXPERIENTIAL_CHARACTER(result) = feeling class

but

RESULT ≠ feeling alone
```

The name selects a decisive aspect without dissolving the concrete whole into
that aspect.

**No simple ascent of pleasure**

```text
higher than third dhyāna
    does not mean more pleasure

instead

pleasure/pain opposition
    → neither-painful-nor-pleasant feeling
```

The hierarchy changes the form of feeling rather than increasing one member
of the lower opposition indefinitely.

Keep this distribution local to the first account. IV.48 will ask whether the
neutral class can occur below the fourth absorption too.

```nltk-sem
pleasant : Experienced(wholesome,third,pleasant)
neutral : Experienced(wholesome,higher,neutral)
painful : Experienced(unwholesome,desire,painful)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Experienced(wholesome,third,pleasant)) & (Experienced(wholesome,higher,neutral)) & (Experienced(unwholesome,desire,painful))

# THEORY same_realm
# EXPECT same_realm T
Experienced(wholesome,desire,pleasant) & Experienced(unwholesome,desire,painful)

# THEORY early_boundary
# EXPECT early_boundary F
Experienced(wholesome,higher,neutral) & Experienced(wholesome,third,neutral)
```

```nltk-valuation
wholesome => wholesome_d
third => third_d
pleasant => pleasant_d
higher => higher_d
neutral => neutral_d
unwholesome => unwholesome_d
desire => desire_d
painful => painful_d
Experienced => {(wholesome_d,third_d,pleasant_d), (wholesome_d,higher_d,neutral_d), (unwholesome_d,desire_d,painful_d), (wholesome_d,desire_d,pleasant_d)}
```

## 9. Interpretive Note

**Translation note.** The inclusion of the Desire Realm and the qualification
concerning the whole associated result-complex are supplied by the Bhāṣya. The
Bhāṣya includes the Desire Realm with the first three dhyānas and says the feeling
does not exhaust the whole result: feeling together with its accompaniments matures.
It treats the neutral feeling above the third dhyāna and locates unwholesome karma
only in the Desire Realm.

**Realm, bhūmi, and vedanā remain distinct**

```text
kāmadhātu
    Realm in which the specified karma occurs

Bhūmi
    level that conditions the relevant feeling-range

Vedanā
    felt character of the karmic result

Karma
    whose vipāka is classified by its characteristic vedanā
```

The source connects these determinations without making them synonyms. Its
use of `kāmadhātu` is a local Realm designation, not a substitution for the
Organon rendering of Dhātu as Principle.

**The result is a concrete complex**

The `sasaṃbhāra` qualification is the decisive safeguard. A classification by
feeling can tempt us to treat pleasure or pain as the entire karmic result.
Vasubandhu instead preserves the concrete complex while identifying its
experiential character.

**Neutral feeling is positive determination**

Neither-painful-nor-pleasant feeling is not the absence of experience. It is a
determinate feeling-mode appropriate to the higher levels. The middle must not
be read as a blank between two positive extremes.

This is the Organon contact. The distribution, restriction of `iha`, and
`sasaṃbhāra` qualification belong to the Bhāṣya.

**Former Philosophical Translation.**
> Karma matures not only in a determinate realm and level but through a
> determinate mode of experience. Wholesome karma through the third dhyāna has
> pleasure as the characteristic feeling of its result; higher wholesome karma
> has neither-painful-nor-pleasant feeling; Desire Realm unwholesome karma has
> pain. Yet the experienced feeling is only the dominant determination by
> which the concrete maturation-complex is named, not the totality of that
> complex.

The verse therefore connects karmic production to experience without reducing
the fruit of karma to an isolated sensation.

## 10. OWL++ Seed

```text
Class: Karma
Class: WholesomeKarma
Class: UnwholesomeKarma
Class: Maturation
Class: MaturationComplex
Class: Feeling
Class: PleasantFeeling
Class: PainfulFeeling
Class: NeitherPainfulNorPleasantFeeling
Class: PleasantlyExperiencedKarma
Class: PainfullyExperiencedKarma
Class: NeutrallyExperiencedKarma
Class: DesireRealm
Class: DhyanaLevel
Class: FirstThroughThirdDhyana
Class: AboveThirdDhyana

ObjectProperty: belongsToField
ObjectProperty: producedAtLevel
ObjectProperty: producesMaturation
ObjectProperty: characterizedByFeeling
ObjectProperty: accompaniedByComplex

WholesomeKarma SubClassOf Karma
UnwholesomeKarma SubClassOf Karma
PleasantFeeling SubClassOf Feeling
PainfulFeeling SubClassOf Feeling
NeitherPainfulNorPleasantFeeling SubClassOf Feeling
MaturationComplex SubClassOf Maturation

Rule: LowerWholesomeKarmaHasPleasantMaturation
    WholesomeKarma(?k)
    and producedAtLevel(?k, FirstThroughThirdDhyana)
    -> PleasantlyExperiencedKarma(?k)

Rule: HigherWholesomeKarmaHasNeutralMaturation
    WholesomeKarma(?k)
    and producedAtLevel(?k, AboveThirdDhyana)
    -> NeutrallyExperiencedKarma(?k)

Rule: DesireRealmUnwholesomeKarmaHasPainfulMaturation
    UnwholesomeKarma(?k)
    and belongsToField(?k, DesireRealm)
    -> PainfullyExperiencedKarma(?k)

Constraint: FeelingIsNotWholeFruit
    MaturationComplex
    is characterizedByFeeling Feeling
    but is not identical with Feeling

Constraint: VedaniyaConcernsMaturation
    feeling at karmic production
    does not determine the vedanīya class by itself

Constraint: DesireRealmIncludedInPleasantRange
    wholesome DesireRealm karma
    may be PleasantlyExperiencedKarma
```

The seed distinguishes the characteristic feeling of maturation from the
complete maturation-complex that bears it.
