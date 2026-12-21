# VAK_6.36 — One Interval and the Non-Returner Threshold

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्षीणसप्ताष्टदोषांश एकजन्मैकवीचिकः ।
तृतीयप्रतिपन्नश्च सोऽनागामी नवक्षयात् ॥ ६.३६ ॥
```

## 2. Sanskrit (IAST)

```text
kṣīṇa-saptāṣṭa-doṣāṃśa ekajanmaikavīcikaḥ |
tṛtīya-pratipannaś ca so 'nāgāmī nava-kṣayāt || 6.36 ||
```

Which interval is measured by “one”? The Bhāṣya changes the endpoint of the
measure from Nirvāṇa to the third fruit.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1076–1077.
Compare [Pradhan, pp. 358](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=189) and [Gokhale, p. 94, VI.37](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
Read *anāgāmī* with the Bhāṣya for the standalone *anāgāmi*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **kṣīṇa-sapta-aṣṭa-doṣāṃśaḥ** | masculine nominative singular compound | one in whom seven or eight portions of the faults are exhausted |
| **eka-janmā** | masculine nominative singular compound | one having a single birth remaining |
| **eka-vīcikaḥ** | masculine nominative singular technical designation | one separated by a single interval |
| **tṛtīya-pratipannaḥ** | masculine nominative singular | one proceeding toward the third fruit |
| **ca** | indeclinable | and; coordinates the candidate designation |
| **saḥ** | masculine nominative singular pronoun | that same practitioner |
| **anāgāmī** | masculine nominative singular | non-returner |
| **nava-kṣayāt** | masculine ablative singular | because of or upon destruction of the ninth grade |

```text
# tokens: kṣīṇa-sapta-aṣṭa-doṣāṃśaḥ eka-janmā eka-vīcikaḥ tṛtīya-pratipannaḥ ca saḥ anāgāmī nava-kṣayāt
```

## 4. Grammar

Resolve *ekajanmaikavīcikaḥ* as *eka-janmā + eka-vīcikaḥ*. The long ā of the
possessive nominative disappears into *ai*. *Ca* adds candidacy to the same
subject. The ablative *nava-kṣayāt* marks a new ground for predication. All nine
have now been exhausted.

```nltk-fcfg
% start S
# tokens: kṣīṇa-sapta-aṣṭa-doṣāṃśaḥ eka-janmā eka-vīcikaḥ tṛtīya-pratipannaḥ ca saḥ anāgāmī nava-kṣayāt
S[SEM=<(?interval & ?result)>] -> INTERVAL[SEM=?interval] RESULT[SEM=?result]
INTERVAL[SEM=<(?cut(?gap)&?birth(?gap)&?next(?gap))>] -> CUT[CASE=nom,NUM=?n,SEM=?cut] BIRTH[CASE=nom,NUM=?n,SEM=?birth] GAP[CASE=nom,NUM=?n,SEM=?gap] NEXT[CASE=nom,NUM=?n,SEM=?next] AND
RESULT[SEM=<(?fruit(?he)&?why(?he))>] -> HE[CASE=nom,NUM=?m,SEM=?he] FRUIT[CASE=nom,NUM=?m,SEM=?fruit] WHY[CASE=abl,NUM=sg,SEM=?why]
CUT[CASE=nom,NUM=sg,SEM=<\x.Freed(x,seveneight)>] -> 'kṣīṇa-sapta-aṣṭa-doṣāṃśaḥ'
BIRTH[CASE=nom,NUM=sg,SEM=<\x.OneBirth(x)>] -> 'eka-janmā'
GAP[CASE=nom,NUM=sg,SEM=<interval>] -> 'eka-vīcikaḥ'
NEXT[CASE=nom,NUM=sg,SEM=<\x.Candidate(x,third)>] -> 'tṛtīya-pratipannaḥ'
AND -> 'ca'
HE[CASE=nom,NUM=sg,SEM=<later>] -> 'saḥ'
FRUIT[CASE=nom,NUM=sg,SEM=<\x.Nonreturn(x)>] -> 'anāgāmī'
WHY[CASE=abl,NUM=sg,SEM=<\x.Exhausted(x,nine)>] -> 'nava-kṣayāt'
```

```nltk-dep
'eka-vīcikaḥ' -> 'kṣīṇa-sapta-aṣṭa-doṣāṃśaḥ' | 'eka-janmā' | 'tṛtīya-pratipannaḥ' | 'anāgāmī'
'tṛtīya-pratipannaḥ' -> 'ca'
'anāgāmī' -> 'saḥ' | 'nava-kṣayāt'
```

## 5. Translation

### Literal Translation

> With seven or eight portions of fault exhausted, having one birth, one is a
> one-interval practitioner and proceeding toward the third. With the exhaustion
> of the nine, that one is a non-returner.

### Bhāṣya-informed study translation

> The once-returner who has abandoned seven or eight grades and has one birth
> left is called one-interval and is proceeding toward the third fruit. With the
> ninth grade exhausted, that practitioner no longer returns to the Desire
> Realm.

## 6. Philosophical Translation

A single remaining fault has a different force at a Realm boundary. Here it can
still determine whether there will be a return. The Bhāṣya names the difference
*dhātu* itself in asking what must be crossed.

## 7. Technical Vocabulary

**`Ekavīcika` — one-interval practitioner**

The Bhāṣya glosses **vīci** as an interval or gap and preserves two related explanations:

```text
existential interval:
    one birth separates the practitioner from Nirvāṇa

Path-functional interval:
    one affliction-grade separates the practitioner from non-returning
```

Both express extreme proximity, but they should not be flattened into one
identical count. The term relates remaining existence to remaining Path-work.

The one-birth condition applies to practitioners with either seven or
eight grades destroyed. The alternative gloss, “one affliction grade,”
directly fits the eight-grade case, since two grades remain after seven
have been destroyed. The Bhāṣya still names both cases one-interval;
it does not explain away this difference between the two glosses.

**`Prahāṇa / anāsravendriya / janma` — abandonment, faculty, birth**

The Bhāṣya explains the one-interval position through three determinations:

```text
seven or eight grades abandoned
    + corresponding uncontaminated antidotal faculty acquired
    + only one birth remaining
    → ekavīcika
```

The Path-person is determined positively as well as negatively. Progress is not
only subtraction of fault; it is acquisition of the uncontaminated capacity
opposed to that fault.

**`Tṛtīya-pratipanna` — candidate for the third fruit**

After destruction of seven or eight grades, the practitioner is proceeding
toward the third fruit, non-returning. The seventh and eighth abandonments
belong to a renewed superior Path beyond the fruit of once-returning.

**`Phalaviśiṣṭa-mārga / saṃmukhīkṛta` — superior Path made present**

The Bhāṣya explicitly returns to the rule of VAK 6.32. If relevant grades had
been abandoned before fruit-attainment, that stored condition does not
immediately make the person *kulaṃkula* or *ekavīcika*. The Path superior to the
attained fruit must be **made present** (*samukhīkṛta*).

```text
prior abandonment
    ≠ active higher Path-status

prior abandonment
    + superior Path made present
    → new candidate designation
```

**`Dhātvatikrama` — crossing a realm**

Why can one weak remaining grade obstruct the fruit? The Bhāṣya answers: because
the transition is a **crossing beyond a domain**. The final grade is numerically
small but structurally decisive. Until it is destroyed, the desire realm remains
a possible domain of return.

Here **dhātu** is the existential desire realm, not the eighteen cognition-domains of Chapter 1.

**`Anāgāmin` — non-returner**

Upon destruction of all nine Desire Realm grades, the practitioner becomes a
**non-returner** because there is no return to *kāmadhātu*. The third fruit is
thus defined by complete Desire Realm afflictive abandonment.

**`Pañcāvarabhāgīya-saṃyojana` — five lower fetters**

The Bhāṣya also invokes abandonment of the five lower fetters. It warns that
this is a grouped description: two or three had necessarily been abandoned
earlier. The canonical formula summarizes a completed structure; it does not
imply simultaneous destruction of all five at the final instant.

## 8. Logical Determination

Compare an active candidate with a practitioner at the instant of fruit
attainment whose abandonment occurred earlier. Equal grade counts do not
establish the same present Path.

```nltk-sem
interval : (Freed(interval,seveneight) & OneBirth(interval) & Candidate(interval,third))
result : (Nonreturn(later) & Exhausted(later,nine))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Freed(interval,seveneight) & OneBirth(interval) & Candidate(interval,third)) & (Nonreturn(later) & Exhausted(later,nine)))
# THEORY prior
# EXPECT prior F
(Freed(prior,seveneight) & Candidate(prior,third))
# THEORY active
# EXPECT active T
(SuperiorPath(interval) & Candidate(interval,third))
```

```nltk-valuation
interval => interval
seveneight => seveneight
third => third
later => later
nine => nine
prior => prior
Freed => {(interval,seveneight),(prior,seveneight)}
OneBirth => {interval}
Candidate => {(interval,third)}
Nonreturn => {later}
Exhausted => {(later,nine)}
SuperiorPath => {interval}
```

## 9. Interpretive Note

The restriction *yāvat … na* reaches back to family-to-family as well. Prior
abandonment by itself gives neither name at the instant of fruit attainment. The
Path superior to the fruit must be made present.

## 10. OWL++ Seed

```text
Class: OnceReturner
Class: ThirdFruitCandidate
  SanskritLabel: tṛtīyapratipanna
Class: OneIntervalPractitioner
  SanskritLabel: ekavīcika
Class: NonReturner
  SanskritLabel: anāgāmin
Class: DesireRealm
  SanskritLabel: kāmadhātu
Class: FinalDesireRealmAffliction
Class: UncontaminatedFaculty
Class: SuperiorPath
Class: DomainCrossing
  SanskritLabel: dhātvatikrama

ObjectProperty: hasAbandonedGradeCount
ObjectProperty: hasRemainingBirthCount
ObjectProperty: separatedBy
ObjectProperty: acquires
ObjectProperty: progressesToward
ObjectProperty: makesPresent
ObjectProperty: obstructsCrossingOf
ObjectProperty: crossesBeyond
ObjectProperty: cannotReturnTo

OneIntervalPractitioner hasAbandonedGradeCount SevenOrEightGrades
OneIntervalPractitioner hasRemainingBirthCount OneBirth
OneIntervalPractitioner acquires UncontaminatedFaculty
ThirdFruitCandidate progressesToward NonReturnerFruit
FinalDesireRealmAffliction obstructsCrossingOf DesireRealm
NonReturner hasAbandonedGradeCount NineGrades
NonReturner crossesBeyond DesireRealm
NonReturner cannotReturnTo DesireRealm

KārikāRule: OneInterval combines seven or eight abandonments with one birth left and approach to the third fruit.
KārikāRule: Destruction of the ninth grade implies non-returner status.
BhāṣyaRule: Active intermediate status requires the superior Path to be made present.
BhāṣyaRule: One final grade can obstruct because the transition crosses an entire domain.
```
