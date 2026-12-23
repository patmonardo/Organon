# VAK_6.45 — Knowing of Exhaustion and the Arhat Fruit

## 1. Sanskrit (Devanāgarī)

```sanskrit
तत्क्षयाप्त्या क्षयज्ञानमशैक्षोऽर्हन्नसौ तदा ।
लोकोत्तरेण वैराग्यं भवाग्रादन्यतो द्विधा ॥ ६.४५ ॥
```

## 2. Sanskrit (IAST)

```text
tat-kṣayāptyā kṣaya-jñānam aśaikṣo 'rhann asau tadā |
lokottareṇa vairāgyaṃ bhavāgrād anyato dvidhā || 6.45 ||
```

*Tat-* looks back to the ninth grade in 6.44. *Asau* picks up the person
who was still a candidate while abandoning it. *Tadā* tells us when that
description changes.

The standalone `Vasubandhu/Sources/vakobhau.txt`, lines 1094–1095, reads
*āśaikṣo* and separates *bhavāgrāt anyato*. For the short initial *a-* we
follow the running quotation [365|15], the gloss *aśaikṣaḥ* [365|17] and
[Pradhan, p. 365](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=192).
[Gokhale, p. 94, VI.46](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
also reads *aśaikṣo* and prints the joined *bhavāgrād anyato*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **tat-kṣaya-āptyā** | feminine instrumental singular compound | with attainment of the exhaustion of that ninth grade |
| **kṣaya-jñānam** | neuter nominative singular compound | Knowing of exhaustion |
| **aśaikṣaḥ** | masculine nominative singular | one beyond further training toward another fruit |
| **arhan** | masculine nominative singular of *arhant-* | arhat, one worthy of veneration |
| **asau** | masculine nominative singular pronoun | that same practitioner |
| **tadā** | indeclinable | then, at that moment |
| **lokottareṇa** | masculine instrumental singular | by the supramundane Path |
| **vairāgyam** | neuter singular, nominative or accusative | dispassion from a ground |
| **bhavāgrāt** | neuter ablative singular | from the summit of existence |
| **anyataḥ** | ablatival adverb | from elsewhere, from another level |
| **dvidhā** | indeclinable | in two ways |

```text
# tokens: tat-kṣaya-āptyā kṣaya-jñānam aśaikṣaḥ arhan asau tadā lokottareṇa vairāgyam bhava-agrāt anyataḥ dvidhā
```

## 4. Grammar

**Two instrumentals.** *Kṣaya + āpti* gives *kṣayāpti*, instrumental
*kṣayāptyā*. The commentary expands the first instrumental with *saha*
and supplies *utpadyate*. Knowing arises **together with** the attainment.
The second instrumental, *lokottareṇa*, answers *kena* (“by which
[Path]?”). It gives the means. The commentary's *vairāgyaṃ prāpnoti*
licenses the accusative reading used here. A nominal rendering allows
the identical neuter nominative.

**One subject, two predicates.** *Aśaikṣaḥ + arhan* gives *aśaikṣo 'rhan*,
and final *-n* after short *a* doubles before the vowel of *asau*.
Both predicates agree with *asau*. The locative absolute *utpanne …
kṣayajñāne* (“when Knowing of exhaustion has arisen”) supplies the
reference of *tadā*. The grammar passes that time to both clauses.

**From which ground?** *Bhavāgrāt* becomes *bhavāgrād* before
*anyataḥ*, which becomes *anyato* before *dvidhā*. Both answer *kutaḥ*
(“from where?”). The second clause carries forward *vairāgyam*.
*Dvidhā* counts ways of gaining it from each other ground.

```nltk-fcfg
% start S
# tokens: tat-kṣaya-āptyā kṣaya-jñānam aśaikṣaḥ arhan asau tadā lokottareṇa vairāgyam bhava-agrāt anyataḥ dvidhā
S[SEM=<(?rise(?time) & ?status(?time) & ?summit & ?other)>] -> RISE[SEM=?rise] STATUS[SEM=?status] THEN[SEM=?time] SUMMIT[SEM=?summit] OTHER[SEM=?other]
RISE[SEM=<\t.(?with(t) & ?knowing(t))>] -> WITH[CASE=ins,GEN=f,NUM=sg,SEM=?with] KNOWING[CASE=nom,GEN=n,NUM=sg,SEM=?knowing]
STATUS[SEM=<\t.(?beyond(?person)(t) & ?arhat(?person)(t))>] -> BEYOND[CASE=nom,GEN=?g,NUM=?n,SEM=?beyond] ARHAT[CASE=nom,GEN=?g,NUM=?n,SEM=?arhat] THAT[CASE=nom,GEN=?g,NUM=?n,SEM=?person]
SUMMIT[SEM=<?gain(?ground)(?means)>] -> MEANS[CASE=ins,GEN=m,NUM=sg,SEM=?means] GAIN[CASE=acc,GEN=n,NUM=sg,SEM=?gain] GROUND[CASE=abl,NUM=sg,SEM=?ground]
OTHER[SEM=<?twice(?elsewhere)>] -> ELSEWHERE[SEM=?elsewhere] TWOFOLD[SEM=?twice]
WITH[CASE=ins,GEN=f,NUM=sg,SEM=<\t.AttainedAt(ninth,t)>] -> 'tat-kṣaya-āptyā'
KNOWING[CASE=nom,GEN=n,NUM=sg,SEM=<\t.ArisesAt(knowing,t)>] -> 'kṣaya-jñānam'
BEYOND[CASE=nom,GEN=m,NUM=sg,SEM=<\x t.BeyondAt(x,t)>] -> 'aśaikṣaḥ'
ARHAT[CASE=nom,GEN=m,NUM=sg,SEM=<\x t.ArhatAt(x,t)>] -> 'arhan'
THAT[CASE=nom,GEN=m,NUM=sg,SEM=<practitioner>] -> 'asau'
THEN[SEM=<release>] -> 'tadā'
MEANS[CASE=ins,GEN=m,NUM=sg,SEM=<supramundane>] -> 'lokottareṇa'
GAIN[CASE=acc,GEN=n,NUM=sg,SEM=<\x y.By(x,y)>] -> 'vairāgyam'
GROUND[CASE=abl,NUM=sg,SEM=<summit>] -> 'bhava-agrāt'
ELSEWHERE[SEM=<\x.Lower(x)>] -> 'anyataḥ'
TWOFOLD[SEM=<\P.all x.(P(x) -> (exists y z.(By(x,y) & By(x,z) & -(y=z) & (all w.(By(x,w) -> ((w=y) | (w=z)))))))>] -> 'dvidhā'
```

```nltk-dep
'kṣaya-jñānam' -> 'tat-kṣaya-āptyā' | 'arhan' | 'vairāgyam'
'arhan' -> 'aśaikṣaḥ' | 'asau' | 'tadā'
'vairāgyam' -> 'lokottareṇa' | 'bhava-agrāt' | 'dvidhā'
'dvidhā' -> 'anyataḥ'
```

## 5. Translation

### Literal Translation

> With attainment of its exhaustion, Knowing of exhaustion [arises].
> That one is then beyond training, an arhat. From the summit of existence
> dispassion [is gained] by the supramundane [Path], from elsewhere in two ways.

### Bhāṣya-informed study translation

> With attainment of the exhaustion of that ninth grade, Knowing of
> exhaustion arises. That same practitioner is then beyond training, an
> arhat. Dispassion from the summit of existence is gained only by the
> supramundane Path. From every other ground either Path is available,
> mundane or supramundane.

## 6. Philosophical Translation

What remains to be abandoned is one grade. What is now known as exhausted
is the whole field of influxes. The difference in scope is the point of
the repeated *kṣaya*. The candidate performs the last act of abandonment.
When its result is attained, the same person bears a new determination.
There is no further fruit for which to train.

## 7. Technical Vocabulary

**`Kṣaya / kṣaya-prāpti / kṣaya-jñāna` — exhaustion, its attainment, and Knowing**

The Bhāṣya gives two temporal relations. *Anantaram* orders the Paths.
*Saha* and *sahaja* place attainment and Knowing together.

| Path | What happens | Practitioner |
|---|---|---|
| Final uninterrupted Path (6.44) | Diamond-like concentration abandons the ninth grade | Candidate for arhatship |
| Immediately following liberation Path (6.45) | Knowing of exhaustion arises with attainment of the exhaustion of all influxes | Arhat, beyond training |

**`Aśaikṣa` — beyond training for another fruit**

The limit is *phalāntaraṃ prati*, “with respect to another fruit.”
This leaves open further acts of Knowing and meditation.

**`Arhat` — possessor of the completed fruit**

The commentary connects *arhan* with worthiness. Its two grounds are
fitness to accomplish the supreme purpose and worthiness of veneration
by all still subject to attachment. For the alternative “to benefit
others,” see the [Bhāṣya textual note](VAK_6.45_bhasya.md#2-continuous-sanskrit).

**`Adhiśīla / adhicitta / adhiprajñā` — the three higher trainings**

The other seven Noble persons train continually for the exhaustion of
the influxes. The commentary pairs higher discipline with *śīla*, higher
Consciousness with *samādhi*, and higher Prajñā with *prajñā*. An ordinary
person can undertake the same practices without having understood the
Truths as they are and can give up the training.

**`Āśaya / prāpti` — orientation and continuing acquisition**

A traveler who stops to rest is still a traveler. In the same way,
a Noble trainee retains that status even when no Path-cognition is
manifest. The Bhāṣya gives two grounds, the person's orientation
(*āśaya*) and continuing possession of the three trainings.

**`Nirvāṇa` — neither trainee nor beyond-training**

These predicates classify the uncontaminated dharmas of trainee and beyond-training persons. Nirvāṇa itself is neither, because trainees, Arhats, and ordinary persons can stand in different relations to it.

**`Aṣṭāv āryapudgalāḥ / pañca dravyataḥ` — eight names, five distinct positions**

Count candidates and fruit-holders separately and there are four of each.
On the sequential course the stream-enterer proceeding toward the next
fruit already occupies the first fruit-position. The same holds for the
next two transitions. Counting each position once leaves the first
candidate and four fruit-holders. Prior dispassion can change where a
person enters this sequence, as the commentary explains.

**`Bhavāgra / lokottara-vairāgya` — summit and supramundane dispassion**

A mundane Path on a higher ground can counteract affliction on a lower
one. At the summit there is no higher ground. The mundane Path of the
summit itself admits the latency of the very affliction in question,
which disqualifies it as counteragent.

## 8. Logical Determination

The reading of *tadā* supplies one time, `release`, to the attainment,
Knowing and both predicates of the practitioner. `ninth` and `total`
name the exhaustion of the last grade and of all influxes respectively.
The model contrasts two adjacent Path moments.

`By(x,y)` means that dispassion **from** ground x can be gained **by**
Path type y. Two representative lower grounds test the scope of *anyataḥ*.
The grammar counts exactly two ways for each. The commentary names them
and explicitly excludes the mundane way at the summit.

```nltk-sem
arising : (AttainedAt(ninth,release) & ArisesAt(knowing,release))
status : (BeyondAt(practitioner,release) & ArhatAt(practitioner,release))
summit : By(summit,supramundane)
elsewhere : (all x.(Lower(x) -> (exists y z.(By(x,y) & By(x,z) & -(y=z) & (all w.(By(x,w) -> ((w=y) | (w=z))))))))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AttainedAt(ninth,release) & ArisesAt(knowing,release) & BeyondAt(practitioner,release) & ArhatAt(practitioner,release) & By(summit,supramundane) & (all x.(Lower(x) -> (exists y z.(By(x,y) & By(x,z) & -(y=z) & (all w.(By(x,w) -> ((w=y) | (w=z)))))))))
# THEORY transition
# EXPECT transition T
(ImmediatelyAfter(release,diamond) & CandidateAt(practitioner,diamond) & -ArhatAt(practitioner,diamond) & -CandidateAt(practitioner,release))
# THEORY together
# EXPECT together T
(AttainedAt(total,release) & -AttainedAt(ninth,diamond) & -AttainedAt(total,diamond) & -ArisesAt(knowing,diamond))
# THEORY means
# EXPECT means T
(all x.(Lower(x) -> (By(x,mundane) & By(x,supramundane))))
# THEORY summit_only
# EXPECT summit_only T
(all y.(By(summit,y) -> (y=supramundane)))
# THEORY counteragent
# EXPECT counteragent T
(all x y.(LatentIn(x,y) -> -Counteracts(y,x)))
```

```nltk-valuation
practitioner => practitioner
diamond => diamond
release => release
ninth => ninth
total => total
knowing => knowing
summit => summit
mundane => mundane
supramundane => supramundane
ImmediatelyAfter => {(release,diamond)}
CandidateAt => {(practitioner,diamond)}
AttainedAt => {(ninth,release),(total,release)}
ArisesAt => {(knowing,release)}
BeyondAt => {(practitioner,release)}
ArhatAt => {(practitioner,release)}
Lower => {desire,firstdhyana}
By => {(summit,supramundane),(desire,mundane),(desire,supramundane),(firstdhyana,mundane),(firstdhyana,supramundane)}
LatentIn => {(lastaffliction,summitmundanepath)}
Counteracts => {(diamond,lastaffliction)}
```

## 9. Interpretive Note

In the Organon reading of the DharmaChakra, *asau tadā* gives the
Copular Middle a precise task. How can we say of **that very candidate**
that **then** the training is complete? The final act belongs to the
candidate. Its result is possessed and known together on the immediately
following Path. Counting attainment, Knowing and status as three further
moments would lose the force of *saha*.

The second half changes the question. The Bhāṣya asks how a **trainee**
gains dispassion. In [6.46](VAK_6.46.md) *dvidhā* recurs, this time
qualifying the attainments of separation. Keep the number of means here
distinct from the number of attainments there.

## 10. OWL++ Seed

```text
Class: FinalUninterruptedPath
Class: FinalLiberationPath
Class: FinalObstruction
Class: ExhaustionOfFinalGrade
Class: AttainmentOfExhaustion
  SanskritLabel: kṣayaprāpti
Class: AttainmentOfTotalInfluxExhaustion
Class: KnowingOfExhaustion
  SanskritLabel: kṣayajñāna
Class: BeyondTraining
  SanskritLabel: aśaikṣa
Class: Arhat
Class: MundanePath
Class: SameGroundMundanePath
Class: SupramundanePath
Class: SummitOfExistence
  SanskritLabel: bhavāgra
Class: LowerGround
Class: LatentAffliction

ObjectProperty: destroys
ObjectProperty: immediatelyPrecedes
ObjectProperty: attainmentOf
ObjectProperty: arisesOn
ObjectProperty: arisesTogetherWith
ObjectProperty: establishes
ObjectProperty: qualifiesAs
ObjectProperty: canLieLatentIn
ObjectProperty: counteracts
ObjectProperty: canProduceDispassionFrom

FinalUninterruptedPath destroys FinalObstruction
FinalUninterruptedPath counteracts FinalObstruction
FinalUninterruptedPath immediatelyPrecedes FinalLiberationPath
AttainmentOfExhaustion attainmentOf ExhaustionOfFinalGrade
KnowingOfExhaustion arisesOn FinalLiberationPath
KnowingOfExhaustion arisesTogetherWith AttainmentOfExhaustion
KnowingOfExhaustion arisesTogetherWith AttainmentOfTotalInfluxExhaustion
FinalLiberationPath establishes Arhat
Arhat qualifiesAs BeyondTraining
SupramundanePath canProduceDispassionFrom SummitOfExistence
SupramundanePath canProduceDispassionFrom LowerGround
MundanePath canProduceDispassionFrom LowerGround
LatentAffliction canLieLatentIn SameGroundMundanePath

KārikāRule: Knowing of exhaustion arises with attainment of the final destruction.
KārikāRule: At that moment the practitioner becomes Aśaikṣa and Arhat.
BhāṣyaRule: A same-ground Path admitting an affliction's latency cannot counteract it.
BhāṣyaRule: Only the supramundane Path produces dispassion from bhavāgra.
ProjectRule: CopularMiddle articulates destruction into attained, known, and personally established liberation.
```
