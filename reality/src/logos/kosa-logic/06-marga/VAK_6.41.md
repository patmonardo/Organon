# VAK_6.41 — Another Birth, Faculty Maturity, and No Regression

## 1. Sanskrit (Devanāgarī)

```sanskrit
न परावृत्तजन्मार्यः कामे धात्वन्तरोपगः ।
स चोर्ध्वजश्च नैवाक्षसञ्चारपरिहाणिभाक् ॥ ६.४१ ॥
```

## 2. Sanskrit (IAST)

```text
na parāvṛtta-janmāryaḥ kāme dhātv-antaropagaḥ |
sa cordhva-jaś ca naivākṣa-saṃcāra-parihāṇi-bhāk || 6.41 ||
```

Who can still change Realms? The location of the renewed birth matters. The next
restriction has a wider subject.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1086–1087.
Compare [Pradhan, pp. 361–362](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=190) and [Gokhale, p. 94, VI.42](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **na** | negative particle | does not |
| **parāvṛtta-janmā** | masculine nominative singular compound | one who has undergone another or changed birth |
| **āryaḥ** | masculine nominative singular | Noble practitioner |
| **kāme** | masculine locative singular | in the desire realm |
| **dhātu-antara-upagaḥ** | masculine nominative singular compound | one who goes to another realm |
| **saḥ ca** | pronoun plus conjunction | both that practitioner |
| **ūrdhva-jaḥ ca** | masculine nominative singular plus conjunction | and the Noble born above |
| **na eva** | emphatic negation | certainly does not |
| **akṣa-saṃcāra-** | compound member | transfer or transformation of faculties |
| **parihāṇi-bhāk** | masculine nominative singular compound | one who undergoes falling away or regression |

```text
# tokens: na parāvṛtta-janmā āryaḥ kāme dhātu-antara-upagaḥ saḥ ca ūrdhva-jaḥ ca na eva akṣa-saṃcāra-parihāṇi-bhāk
```

## 4. Grammar

Read *janmā + āryaḥ* across the coalesced vowel. The prose puts *kāme* with the
renewed birth. Correlative *sa ca … ca* adds a second subject only after the
first judgment. Resolve *naivākṣa-* as *na + eva + akṣa-*. The ending *-bhāk*
governs both changes denied to each subject.

```nltk-fcfg
% start S
# tokens: na parāvṛtta-janmā āryaḥ kāme dhātu-antara-upagaḥ saḥ ca ūrdhva-jaḥ ca na eva akṣa-saṃcāra-parihāṇi-bhāk
S[SEM=<(?realm & ?both)>] -> REALM[SEM=?realm] BOTH[SEM=?both]
REALM[SEM=<-(?go(?place)(?noble))>] -> NEG BORN[CASE=nom,NUM=?n] NOBLE[CASE=nom,NUM=?n,SEM=?noble] PLACE[CASE=loc,NUM=sg,SEM=?place] GO[CASE=nom,NUM=?n,SEM=?go]
BOTH[SEM=<(-(?share(?he))&-(?share(?high)))>] -> HE[CASE=nom,NUM=?n,SEM=?he] AND HIGH[CASE=nom,NUM=?n,SEM=?high] AND NEG EMPH SHARE[CASE=nom,NUM=?n,SEM=?share]
NEG -> 'na'
BORN[CASE=nom,NUM=sg] -> 'parāvṛtta-janmā'
NOBLE[CASE=nom,NUM=sg,SEM=<reborn>] -> 'āryaḥ'
PLACE[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
GO[CASE=nom,NUM=sg,SEM=<\x y.CrossesFrom(y,x)>] -> 'dhātu-antara-upagaḥ'
HE[CASE=nom,NUM=sg,SEM=<reborn>] -> 'saḥ'
AND -> 'ca'
HIGH[CASE=nom,NUM=sg,SEM=<higher>] -> 'ūrdhva-jaḥ'
EMPH -> 'eva'
SHARE[CASE=nom,NUM=sg,SEM=<\x.(Transfers(x) | Falls(x))>] -> 'akṣa-saṃcāra-parihāṇi-bhāk'
```

```nltk-dep
'dhātu-antara-upagaḥ' -> 'na' | 'āryaḥ' | 'akṣa-saṃcāra-parihāṇi-bhāk'
'āryaḥ' -> 'parāvṛtta-janmā' | 'kāme'
'akṣa-saṃcāra-parihāṇi-bhāk' -> 'saḥ' | 'ūrdhva-jaḥ' | 'na'
'saḥ' -> 'ca'
'ūrdhva-jaḥ' -> 'ca'
'na' -> 'eva'
```

## 5. Translation

### Literal Translation

> A Noble renewed in birth in Desire does not go to another Realm. Both that one
> and one born above have no share at all in transfer of faculties or falling
> away.

### Bhāṣya-informed study translation

> A Noble who has undergone a further birth in the Desire Realm does not pass to
> another Realm. Neither that practitioner nor a Noble born above undergoes a
> change of faculties or falls away.

## 6. Philosophical Translation

Maturation constrains which transformations remain possible. The Bhāṣya
distinguishes the ripening of faculties through another life from the
acquisition of a superior Basis (*āśraya*). The resulting stability still
permits ascent from Form.

## 7. Technical Vocabulary

**`Parāvṛtta-janman / kāmadhātu` — another birth in the Desire Realm**

Immediately before the kārikā, the Bhāṣya states that a Noble who undergoes
another birth in the desire realm does not afterward go to a different realm.
Upon attaining non-returning, this practitioner reaches final nirvāṇa in that
same life.

This restriction does not apply identically to every higher-born Noble. The
summit-bound upward-streamer born in the form realm may still enter the formless
attainments. The rule is tied to the practitioner's exact birth-position and
remaining course.

**`Ūrdhva-ja` — higher-born Noble**

The **higher-born** Noble has been reborn in an upper realm. Together with the
Desire Realm Noble after another birth, this practitioner has crossed a
maturation threshold that excludes faculty-transfer and falling away.

**`Indriya-saṃcāra` — faculty transfer**

**Indriya-saṃcāra** is transfer or transformation of faculty-type. Its exclusion
means that the practitioner's operative capacity has become sufficiently mature
and stabilized that a further change of this classification no longer occurs.

**`Parihāṇi` — falling away**

**Parihāṇi** is falling away or regression from attainment. The emphatic
**naiva** excludes it for both practitioner positions under discussion. This is
a local rule concerning Nobles after an intervening birth, not an unrestricted
claim that falling away is impossible at every stage.

**`Paripakvataratva` — greater faculty maturity**

The first Bhāṣya cause is the greater ripeness or maturity of the faculties
produced through residence over another birth:

```text
intervening Noble birth
    → faculties become more mature
    → faculty-transfer and regression cease
```

Time here is not empty duration. It is the causal maturation of an already determined Path-capacity.

**`Āśraya-viśeṣa-lābha` — acquisition of a superior Basis**

The second cause is acquisition of a superior **āśraya**, or Basis. The
faculty is stabilized through that transformed Basis:

```text
greater faculty-maturity
    + superior Basis acquired
    → narrowed transition-space
```

**`Vītarāga / asaṃmukhībhāva` — desire-detachment and absent Path**

The subsequent Bhāṣya asks why a trainee already free from desire does not
necessarily attain final nirvāṇa in the intermediate existence. The Vaibhāṣika
answer is that the Path may remain unmastered or not actually present, the
latent tendencies may not be sufficiently weak, and the Desire Realm current is
difficult to cross.

Much work can therefore remain:

```text
unwholesome and indeterminate afflictions abandoned
    + further fruits attained
    + three realms transcended
```

One local attainment does not substitute for the complete capacity required by this compound task.

## 8. Logical Determination

One higher-born example is the upward-streamer who proceeds from Form to the
Formless. A counterexample to extending the first negation can still satisfy
both clauses of the second.

```nltk-sem
realm : -CrossesFrom(reborn,desire)
both : (-(Transfers(reborn) | Falls(reborn)) & -(Transfers(higher) | Falls(higher)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-CrossesFrom(reborn,desire) & (-(Transfers(reborn) | Falls(reborn)) & -(Transfers(higher) | Falls(higher))))
# THEORY extension
# EXPECT extension F
(-CrossesFrom(reborn,desire) & -CrossesFrom(higher,form))
# THEORY exception
# EXPECT exception T
(CrossesFrom(higher,form) & -Falls(higher))
```

```nltk-valuation
reborn => reborn
desire => desire
higher => higher
form => form
CrossesFrom => {(higher,form)}
Transfers => {}
Falls => {}
```

## 9. Interpretive Note

The last question changes subject again. A trainee already detached from desire
still faces several tasks. The Vaibhāṣikas deny that all can be accomplished in
the intermediate existence.

## 10. OWL++ Seed

```text
Class: NoblePractitioner
Class: DesireRealmNobleAfterAnotherBirth
Class: HigherBornNoble
Class: FacultyTransfer
  SanskritLabel: indriyasaṃcāra
Class: Regression
  SanskritLabel: parihāṇi
Class: GreaterFacultyMaturity
  SanskritLabel: paripakvataratva
Class: SuperiorBasis
  SanskritLabel: āśrayaviśeṣa
Class: RemainingPathWork

ObjectProperty: hasUndergoneBirthIn
ObjectProperty: acquires
ObjectProperty: maturesInto
ObjectProperty: excludesTransition
ObjectProperty: supports
ObjectProperty: requiresCapacityFor

DesireRealmNobleAfterAnotherBirth hasUndergoneBirthIn DesireRealm
DesireRealmNobleAfterAnotherBirth excludesTransition EntryIntoAnotherRealm
DesireRealmNobleAfterAnotherBirth excludesTransition FacultyTransfer
DesireRealmNobleAfterAnotherBirth excludesTransition Regression
HigherBornNoble excludesTransition FacultyTransfer
HigherBornNoble excludesTransition Regression
InterveningNobleBirth maturesInto GreaterFacultyMaturity
InterveningNobleBirth acquires SuperiorBasis
SuperiorBasis supports StableNobleFaculty

KārikāRule: The two specified matured Noble positions admit neither faculty-transfer nor falling away.
BhāṣyaRule: Greater faculty maturity and superior Basis explain the excluded transitions.
BhāṣyaRule: Desire-detachment alone does not entail capacity to complete all remaining Path-work.
```
