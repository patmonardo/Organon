# VAK_4.63 — Two Alternative Allocations of Black Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
अन्ये नरकवेद्यान्यकामवेद्यं द्वयं विदुः ।
दृग्धेयं कृष्णमन्येऽन्यत्कृष्णशुक्लं तु कामजम् ॥ ४.६३ ॥
```

## 2. Sanskrit (IAST)

```iast
anye narakavedyānyakāmavedyaṃ dvayaṃ viduḥ /
dṛgdheyaṃ kṛṣṇam anye 'nyat kṛṣṇaśuklaṃ tu kāmajam // 4.63 //
```

Word division:

```iast
anye naraka-vedyam anya-kāma-vedyam dvayam viduḥ /
dṛk-dheyam kṛṣṇam anye anyat kṛṣṇa-śuklam tu kāma-jam //
```

The verse records two alternative interpretations by other teachers. Neither
silently replaces the principal classification of VAK 4.60.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anye` | nominative masculine plural | other teachers |
| `narakavedyam` | nominative/accusative neuter singular compound | karma to be experienced in hell |
| `anyakāmavedyam` | nominative/accusative neuter singular compound | karma to be experienced elsewhere in the Desire Realm |
| `dvayam` | accusative neuter singular | the pair; the two classes |
| `viduḥ` | third-person plural perfect of `√vid` | they know; they hold |
| `dṛgdheyam` | nominative/accusative neuter singular compound | to be abandoned by seeing |
| `kṛṣṇam` | nominative/accusative neuter singular | black |
| `anyat` | nominative/accusative neuter singular | the other; the remainder |
| `kṛṣṇaśuklam` | nominative/accusative neuter singular | black-and-white |
| `tu` | contrastive particle | but; whereas |
| `kāmajam` | nominative/accusative neuter singular | produced in or belonging to the Desire Realm |

**`anyakāmavedya`**

The Bhāṣya specifies karma whose maturation is experienced in a Desire Realm
destination other than hell.

**`dṛgdheya`**

This is the compact equivalent of `darśanaprahātavya`, what is to be abandoned
by seeing.

**`anyat`**

The Bhāṣya identifies the remainder as Desire Realm karma to be abandoned by
cultivation, `bhāvanāprahātavya`.

```text
# tokens: anye naraka-vedyam anya-kāma-vedyam dvayam viduḥ dṛk-dheyam kṛṣṇam anye anyat kṛṣṇa-śuklam tu kāma-jam
```

## 4. Grammar

**First alternative**

```text
anye
dvayam
naraka-vedyam
anya-kāma-vedyam [ca]
yathā-kramam [kṛṣṇaṃ kṛṣṇaśuklaṃ ca]
viduḥ
```

> Other teachers understand the pair as karma to be experienced in hell and
> karma to be experienced elsewhere in the Desire Realm, respectively.

The labels black and black-and-white are supplied from the established topic
and correlated in order by the Bhāṣya.

**Second alternative**

```text
anye
dṛk-dheyam [karma]
kṛṣṇam [viduḥ]

anyat tu kāma-jam [karma]
kṛṣṇa-śuklam [viduḥ]
```

> Still others call karma abandoned by seeing black; the remaining
> Desire Realm karma is black-and-white.

The repeated verb is understood. `Anyat` contrasts the cultivation-abandoned
remainder with the seeing-abandoned class.

The two occurrences of *anye* introduce distinct classifications. Resolve *dvayam*
as black and mixed. Carry the Desire Realm restriction through the second
classification.

```nltk-fcfg
% start S
# tokens: anye naraka-vedyam anya-kāma-vedyam dvayam viduḥ dṛk-dheyam kṛṣṇam anye anyat kṛṣṇa-śuklam tu kāma-jam
S[SEM=<(?destination & ?seeing & ?remainder)>] -> DESTINATION[SEM=?destination, BLACK=?ref_black, MIXED=?ref_mixed] SEEING[SEM=?seeing, BLACK=?ref_black, ABANDONMENT=?ref_abandonment] REMAINDER[SEM=?remainder, MIXED=?ref_mixed, ABANDONMENT=?ref_abandonment]
DESTINATION[SEM=<(Class(?destination,?hell,?black) & Class(?destination,?elsewhere,?mixed))>, BLACK=?black, MIXED=?mixed] -> FIRST[CASE=nom, NUM=pl, SEM=?destination] HELL[CASE=acc, NUM=sg, SEM=?hell] ELSEWHERE[CASE=acc, NUM=sg, SEM=?elsewhere] PAIR[CASE=acc, NUM=sg, SEM=?black, SECOND=?mixed] HOLD[FORM=finite]
FIRST[CASE=nom, NUM=pl, SEM=<destination>] -> 'anye'
HELL[CASE=acc, NUM=sg, SEM=<hell>] -> 'naraka-vedyam'
ELSEWHERE[CASE=acc, NUM=sg, SEM=<elsewhere>] -> 'anya-kāma-vedyam'
PAIR[CASE=acc, NUM=sg, SEM=<black>, SECOND=<mixed>] -> 'dvayam'
HOLD[FORM=finite] -> 'viduḥ'
SEEING[SEM=<(Class(?abandonment,?by_seeing,?black))>, BLACK=?black, ABANDONMENT=?abandonment] -> ABANDONED[CASE=nom, NUM=sg, SEM=?by_seeing] DARK[CASE=nom, NUM=sg, SEM=?black] SECOND[CASE=nom, NUM=pl, SEM=?abandonment]
ABANDONED[CASE=nom, NUM=sg, SEM=<by_seeing>] -> 'dṛk-dheyam'
DARK[CASE=nom, NUM=sg, SEM=<black>] -> 'kṛṣṇam'
SECOND[CASE=nom, NUM=pl, SEM=<abandonment>] -> 'anye'
REMAINDER[SEM=<(Class(?abandonment,?remaining,?mixed))>, MIXED=?mixed, ABANDONMENT=?abandonment] -> OTHER[CASE=nom, NUM=sg, SEM=?remaining] BOTH[CASE=nom, NUM=sg, SEM=?mixed] TURN[FORM=particle] REALM[CASE=nom, NUM=sg]
OTHER[CASE=nom, NUM=sg, SEM=<remaining>] -> 'anyat'
BOTH[CASE=nom, NUM=sg, SEM=<mixed>] -> 'kṛṣṇa-śuklam'
TURN[FORM=particle] -> 'tu'
REALM[CASE=nom, NUM=sg] -> 'kāma-jam'
```

```nltk-dep
'viduḥ' -> 'anye' | 'naraka-vedyam' | 'anya-kāma-vedyam' | 'dvayam' | 'kṛṣṇam' | 'kṛṣṇa-śuklam'
'kṛṣṇam' -> 'dṛk-dheyam' | 'anye'
'kṛṣṇa-śuklam' -> 'anyat' | 'tu' | 'kāma-jam'
```

## 5. Translation

### Literal Translation
> Other teachers understand the pair as karma to be experienced in hell and
> karma to be experienced elsewhere in the Desire Realm, respectively. Still
> others call karma abandoned by seeing black; the remaining Desire Realm
> karma is black-and-white.

### Bhāṣya-informed study translation

> Some teachers identify the pair respectively with karma to be experienced in
> hell and karma to be experienced elsewhere in the Desire Realm. Others
> classify karma abandoned by seeing as black and the remaining Desire Realm
> karma as black-and-white.
## 6. Philosophical Translation

> Other teachers understand the pair as karma to be experienced in hell and karma to be experienced elsewhere in the Desire Realm, respectively. Still others call karma abandoned by seeing black; the remaining Desire Realm karma is black-and-white.

## 7. Technical Vocabulary

**First alternative: maturation-field**

```text
hell
    only unwholesome karma matures
    → hell-result karma called black

other Desire Realm destinations
    wholesome and unwholesome karma mature
    → their result-field called black-and-white
```

The predicate is assigned through the composition of the maturation-field.

**Second alternative: mode of abandonment**

```text
darśanaprahātavya
    unmixed with wholesome karma
    → black

bhāvanāprahātavya
    includes wholesome and unwholesome karma
    → black-and-white
```

The predicate is assigned through the Path relation governing abandonment.

**Status of the alternatives**

The Bhāṣya attributes both accounts to other teachers:

```text
anye ācāryāḥ
anye punar āhuḥ
```

They are preserved as alternative taxonomies rather than silently merged with
VAK 4.60.

**Same vocabulary, different intension**

```text
black by ethical character
black by maturation-field
black by abandonment-mode
```

The extension and Meaning of the term change with the classificatory ground.

## 8. Logical Determination

**Classification requires a typed ground**

```text
TERM + GROUND_OF_DIVISION
    → DETERMINATE_MEANING
```

The term alone underdetermines the taxonomy.

**Principal and alternative classifications**

```text
PRINCIPAL_4_60(K)
    grounds color in ethical character and continuum-relative intermixture

ALTERNATIVE_A(K)
    grounds color in maturation-field

ALTERNATIVE_B(K)
    grounds color in mode of abandonment
```

These are different functions over overlapping karmic material.

**No inference from shared label to identity**

```text
BLACK_A(K)
    and BLACK_B(K)
    does not entail
the two classifications have identical intension
```

**Dhātu and Path as distinct classificatory grounds**

```text
field-based classification
    → where and with what other results karma matures

Path-based classification
    → how the karmic determination is abandoned
```

The same karma-field can be discriminated through either relation.

Ask which teachers use the destination of maturation and which use the manner of
abandonment. The same color names occur under both criteria.

```nltk-sem
destination : Class(destination,hell,black) & Class(destination,elsewhere,mixed)
seeing : Class(abandonment,by_seeing,black)
remainder : Class(abandonment,remaining,mixed)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Class(destination,hell,black) & Class(destination,elsewhere,mixed)) & (Class(abandonment,by_seeing,black)) & (Class(abandonment,remaining,mixed))

# THEORY same_label
# EXPECT same_label T
exists x.(Class(destination,hell,x) & Class(abandonment,by_seeing,x))

# THEORY one_criterion
# EXPECT one_criterion F
exists x.(Class(x,hell,black) & Class(x,by_seeing,black))
```

```nltk-valuation
destination => destination_d
hell => hell_d
black => black_d
elsewhere => elsewhere_d
mixed => mixed_d
abandonment => abandonment_d
by_seeing => by_seeing_d
remaining => remaining_d
Class => {(destination_d,hell_d,black_d), (destination_d,elsewhere_d,mixed_d), (abandonment_d,by_seeing_d,black_d), (abandonment_d,remaining_d,mixed_d)}
```

## 9. Interpretive Note

**Translation note.** The first group correlates the pair with black and
black-and-white karma, respectively. In hell, only unwholesome karma matures;
elsewhere in the Desire Realm, both wholesome and unwholesome karma mature. The
second group calls karma abandoned by the Path of Seeing black because it is unmixed
with wholesome karma. The remaining Desire Realm karma is abandoned through
cultivation and is black-and-white because it comprises both wholesome and
unwholesome karma.

The grounds supplied for both alternatives and the identification of the
remainder are supplied by the Bhāṣya.

**Abhidharma is a science of controlled discrimination**

The verse does not leave us with arbitrary polysemy. It shows how different
schools select different lawful grounds:

```text
ethical nature
continuum composition
maturation-field
mode of abandonment
```

Every classification must state which relation it is tracking.

**Meaning is relationally generated**

The term “black” does not carry one self-sufficient semantic object through
all contexts. Its determinate Meaning arises from the classificatory operation
in which it functions. This is exactly why translation must preserve the
ground rather than merely standardize the noun.

**Completion of the black-and-white block**

VAK 4.59–4.63 has moved through:

```text
afflictive genesis of practical predicates
    → four karmic colors
    → continuum versus intrinsic predication
    → typed path-operations of exhaustion
    → alternative grounds of classification
```

The thread ends not with another object but with the method for determining
the objects of karmic science.

**Rational and Practical Karma**

Rational discrimination identifies the correct ground of classification;
Practical discrimination identifies the causal or Path-operation tracked by
that ground. The two remain distinguishable while functioning together in
Abhidharma application.

This is the Organon contact. The alternative teachers, maturation-field
arguments, and abandonment-mode arguments belong to the Bhāṣya; the explicit
Rational/Practical formulation is project synthesis.

**Former Philosophical Translation.**
> A classificatory predicate receives determinate Meaning only through its
> ground of division. “Black” can name karma by intrinsic ethical quality, by
> the field in which its maturation occurs, or by the Path-operation through
> which it is abandoned. These uses need not be confused or reduced to one
> definition. The shared word remains controlled by the relation that licenses
> its application in each doctrinal presentation.

The verse therefore closes the block by reflecting the method of Abhidharma
classification back upon its own terminology.

## 10. OWL++ Seed

```text
Class: Karma
Class: BlackKarma
Class: BlackWhiteKarma
Class: HellResultKarma
Class: OtherDesireRealmResultKarma
Class: SeeingAbandonedKarma
Class: CultivationAbandonedKarma
Class: Classification
Class: PrincipalColorClassification
Class: MaturationFieldClassification
Class: AbandonmentModeClassification
Class: BlackUnderMaturationField
Class: BlackWhiteUnderMaturationField
Class: BlackUnderAbandonmentMode
Class: BlackWhiteUnderAbandonmentMode
Class: Hell
Class: OtherDesireRealmDestination
Class: PathOfSeeing
Class: PathOfCultivation
Class: OtherTeachersPosition

ObjectProperty: classifiedBy
ObjectProperty: maturesIn
ObjectProperty: abandonedBy
ObjectProperty: includesEthicalClass
ObjectProperty: attributedTo

HellResultKarma SubClassOf Karma
OtherDesireRealmResultKarma SubClassOf Karma
SeeingAbandonedKarma SubClassOf Karma
CultivationAbandonedKarma SubClassOf Karma

Rule: HellResultIsBlackUnderFieldClassification
    HellResultKarma(?k)
    and maturesIn(?k, Hell)
    -> classifiedBy(?k, BlackUnderMaturationField)

Rule: OtherDesireRealmResultIsMixedUnderFieldClassification
    OtherDesireRealmResultKarma(?k)
    and maturesIn(?k, OtherDesireRealmDestination)
    -> classifiedBy(?k, BlackWhiteUnderMaturationField)

Rule: SeeingAbandonedIsBlackUnderPathClassification
    SeeingAbandonedKarma(?k)
    and abandonedBy(?k, PathOfSeeing)
    -> classifiedBy(?k, BlackUnderAbandonmentMode)

Rule: CultivationAbandonedIsMixedUnderPathClassification
    CultivationAbandonedKarma(?k)
    and abandonedBy(?k, PathOfCultivation)
    -> classifiedBy(?k, BlackWhiteUnderAbandonmentMode)

Constraint: SameLabelDoesNotEntailSameIntension
    BlackUnderMaturationField
    and BlackUnderAbandonmentMode
    use the same surface label
    but have different classificatory grounds

Constraint: AlternativesRemainAttributed
    MaturationFieldClassification
    and AbandonmentModeClassification
    belong to OtherTeachersPosition

Constraint: PrincipalClassificationRemainsDistinct
    PrincipalColorClassification from VAK_4_60
    is not silently replaced by either alternative
```

The seed types each color predicate by the classificatory ground licensing its
use.
