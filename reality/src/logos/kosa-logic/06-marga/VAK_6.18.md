# VAK_6.18 — First Placement, Strengthening and Acceptance

## 1. Sanskrit (Devanāgarī)

```sanskrit
उभयाकरणं धर्मेणान्यैरपि तु वर्धनम् ।
तेभ्यः क्षान्तिर्द्विधा तद्वत् क्षान्त्या धर्मेण वर्धनम् ॥ ६.१८ ॥
```

## 2. Sanskrit (IAST)

```text
ubhayākaraṇaṃ dharmeṇānyair api tu vardhanam |
tebhyaḥ kṣāntir dvidhā tadvat kṣāntyā dharmeṇa vardhanam || 6.18 ||
```

The same noun *vardhanam* closes both lines. In the first,
*anyair api* admits additional means of strengthening. In
the second, the commentary makes *dharmeṇa* exclusive.
The intervening word *tadvat*, “like that,” requires us to
decide precisely how far the comparison extends.

The stanza joins the word divisions in `vakobhau.txt`,
lines 1040–1041. Compare [Pradhan, p. 344, VI.18](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=182)
and [Gokhale, p. 93, VI.19](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *ubhaya-ākaraṇam* | neuter nominative singular, head *ākaraṇa* | first placement for both Heat and the Summits |
| *dharmeṇa* | instrumental singular of *dharma* | through the establishment of recollection concerning dharmas |
| *anyaiḥ* | instrumental plural of *anya* | through the other establishments |
| *api* | additive particle | also |
| *tu* | contrastive particle | marks the change from first placement to strengthening |
| *vardhanam* | neuter nominative singular action noun | strengthening of both |
| *tebhyaḥ* | masculine ablative plural of *tad* | from those Summits |
| *kṣāntiḥ* | feminine nominative singular | Acceptance, subject of the supplied *utpadyate* |
| *dvidhā* | multiplicative adverb | in two ways, here in two grades |
| *tadvat* | indeclinable of comparison | as in the preceding case |
| *kṣāntyāḥ* | feminine genitive singular of *kṣānti* | of Acceptance |
| *dharmeṇa* | instrumental singular | through the dharma establishment |
| *vardhanam* | neuter nominative singular action noun | strengthening of Acceptance |

```text
# tokens: ubhaya-ākaraṇam dharmeṇa anyaiḥ api tu vardhanam₁ tebhyaḥ kṣāntiḥ dvidhā tadvat kṣāntyāḥ dharmeṇa vardhanam₂
```

## 4. Grammar

**What is placed, and where?** In *ubhaya + ākaraṇam* the
vowels coalesce. The Bhāṣya asks *kim idam ākaraṇam* and
answers *satyeṣv ākārāṇāṃ prathamato vinyasanam*. The
genitive plural *ākārāṇām* identifies what is placed. The
locative plural *satyeṣu* identifies where. The operation
brings the aspects of [6.17](VAK_6.17.md#8-logical-determination)
to bear on their respective Truths for the first time.

**What changes at *tu*?** Resolve *dharmeṇānyair api* as
*dharmeṇa anyaiḥ api*. The singular instrumental goes with
*ākaraṇam*. The plural goes with the first *vardhanam*.
*Api* keeps the original means available when the other three
are added. The prose confirms this with *caturbhir api*.

**What arises from what?** The prose supplies *utpadyate*
immediately before quoting *tebhyaḥ kṣāntiḥ*. The ablative
resumes the Summits after their successive increase. The
nominative singular names what arises. Before *dvidhā*,
*kṣāntiḥ* becomes *kṣāntir*.

**Two, then all.** The gloss *mṛdumadhye kṣāntī* is feminine
dual, weak and medium Acceptance. *Tathaivākaraṇāt* specifies
the point of likeness as first placement. Then *vivardhane
tv ayaṃ viśeṣaḥ* introduces a difference in strengthening.
The prose supplies *sarvasyāḥ* just before the last lemma.

**Why read a genitive?** The spelling *kṣāntyā* in isolation
allows an instrumental. Before voiced *dh*, the genitive
*kṣāntyāḥ* also gives *kṣāntyā*. Read across the boundary
between commentary and verse, *sarvasyāḥ kṣāntyāḥ ... vardhanam*,
“the strengthening of Acceptance in its entirety.” *Dharmeṇa*
expresses the means. The concluding *smṛtyupasthānenaiva
nānyena* settles the restriction.

The subscripts on *vardhanam* distinguish the two occurrences
for dependency parsing. They carry the same relation. *Api*
retains the means used for first placement. The derived reading includes
the gloss of *tadvat* and the resolution of *tebhyaḥ*. The
commentary tests below supply the grades and the explicit
restriction to one means.

```nltk-fcfg
% start S
# tokens: ubhaya-ākaraṇam dharmeṇa anyaiḥ api tu vardhanam₁ tebhyaḥ kṣāntiḥ dvidhā tadvat kṣāntyāḥ dharmeṇa vardhanam₂
S[SEM=<(?place & ?grow(?both) & ?rise & ?like(?stage) & ?last)>] -> INITIAL[MEANS=?m,REF=?both,SEM=?place] GROWTH[BASE=?m,SEM=?grow] ARISING[REF=?stage,SEM=?rise] COMPARISON[SEM=?like] FINAL[REF=?stage,SEM=?last]
INITIAL[MEANS=?m,REF=?b,SEM=<?start(?b,?m)>] -> PLACEMENT[CASE=nom,NUM=sg,REF=?b,SEM=?start] MEANS[CASE=ins,NUM=sg,SEM=?m]
GROWTH[BASE=?base,SEM=<\x.?add(?grow(x,?base),?grow(x,?m))>] -> OTHER[CASE=ins,NUM=pl,SEM=?m] ALSO[SEM=?add] TURN INCREASE[OCC=first,CASE=nom,NUM=sg,SEM=?grow]
ARISING[REF=?a,SEM=<ArisesFrom(?a,?s)>] -> SOURCE[CASE=abl,NUM=pl,SEM=?s] ACCEPT[CASE=nom,NUM=sg,GEN=f,REF=?a]
COMPARISON[SEM=<\x.?like(x,?count)>] -> TWOFOLD[SEM=?count] LIKE[SEM=?like]
FINAL[REF=?a,SEM=<?grow(?a,?m)>] -> OF[CASE=gen,NUM=sg,GEN=f,REF=?a] MEANS[CASE=ins,NUM=sg,SEM=?m] INCREASE[OCC=last,CASE=nom,NUM=sg,SEM=?grow]
PLACEMENT[CASE=nom,NUM=sg,REF=<both>,SEM=<\x y.FirstPlacement(x,y)>] -> 'ubhaya-ākaraṇam'
MEANS[CASE=ins,NUM=sg,SEM=<dharma>] -> 'dharmeṇa'
OTHER[CASE=ins,NUM=pl,SEM=<others>] -> 'anyaiḥ'
ALSO[SEM=<\P Q.(P & Q)>] -> 'api'
TURN -> 'tu'
INCREASE[OCC=first,CASE=nom,NUM=sg,SEM=<\x y.Strengthening(x,y)>] -> 'vardhanam₁'
INCREASE[OCC=last,CASE=nom,NUM=sg,SEM=<\x y.Strengthening(x,y)>] -> 'vardhanam₂'
SOURCE[CASE=abl,NUM=pl,SEM=<summits>] -> 'tebhyaḥ'
ACCEPT[CASE=nom,NUM=sg,GEN=f,REF=<acceptance>] -> 'kṣāntiḥ'
TWOFOLD[SEM=<two>] -> 'dvidhā'
LIKE[SEM=<\x y.LikeInPlacement(x,summits,y)>] -> 'tadvat'
OF[CASE=gen,NUM=sg,GEN=f,REF=<acceptance>] -> 'kṣāntyāḥ'
```

```nltk-dep
'kṣāntiḥ' -> 'ubhaya-ākaraṇam' | 'tebhyaḥ' | 'tadvat' | 'vardhanam₂'
'ubhaya-ākaraṇam' -> 'dharmeṇa' | 'vardhanam₁'
'vardhanam₁' -> 'anyaiḥ' | 'tu'
'vardhanam₂' -> 'kṣāntyāḥ' | 'dharmeṇa'
'anyaiḥ' -> 'api'
'tadvat' -> 'dvidhā'
```

## 5. Translation

### Literal Translation

> For both, first placement through [the establishment concerning]
> dharmas, but strengthening through the others also. From those
> [arises] Acceptance, in two ways like that. Strengthening of
> Acceptance is through [the establishment concerning] dharmas.

### Bhāṣya-informed study translation

> For both Heat and the Summits, the aspects are first placed
> on the Truths through the establishment of recollection
> concerning dharmas. All four establishments can strengthen
> both. From the developed Summits arises Acceptance. Its weak
> and medium grades begin in the same way as the Summits.
> Every grade of Acceptance is strengthened through the
> establishment concerning dharmas alone.

## 6. Philosophical Translation

> I can name the sixteen aspects. Now I must bring each to bear
> on its Truth. Once I have done so, I can return to the body,
> to feeling and to Consciousness to strengthen what I have begun.
> With Acceptance, the work of strengthening is gathered into
> the establishment concerning dharmas.

This Organon reading takes the first placement as an act of
discernment. The shift in means raises a question about the
fourth establishment. What can it accomplish on its own once
it has learned to take all four headings together?

## 7. Technical Vocabulary

**Ākaraṇa and ākāra — first placement and aspect.** The
commentary defines the action noun by *vinyasana*, placement.
The aspect is what one places. For example, *niḥsaraṇataḥ*,
“as escape,” belongs with cessation. *Nairyāṇikataḥ*, “as
leading out,” belongs with the Path.

**Vardhana — strengthening.** In *anyair api* the additional
means are the body, feeling and Consciousness establishments.
Here *dharmeṇa* abbreviates the fourth establishment. Its
range was examined in [6.16](VAK_6.16.md). The number of
establishments employed and the extent of the Support answer
different questions.

**Kṣānti — Acceptance.** Here this is the preparatory wholesome
root arising from the Summits. *Aparihāṇi* gives the decisive
contrast with the possibility of falling at the end of 6.17.
The strong grade receives its own determination in [6.19](VAK_6.19.md).
The Acceptance opening the Path of Seeing comes later.

## 8. Logical Determination

**Two operations, two scopes.** The verse groups Heat and
the Summits as *ubhaya*. The prose names them both and
expands “the others also” to all four establishments.
For Acceptance it gives a dual for first placement and
*sarvasyāḥ* for strengthening.

| Stage or grade | First placement | Means of strengthening |
|---|---|---|
| Heat | Dharma establishment | All four establishments |
| Summits | Dharma establishment | All four establishments |
| Weak Acceptance | As for the Summits | Dharma establishment alone |
| Medium Acceptance | As for the Summits | Dharma establishment alone |
| Strong Acceptance | Outside the stated two-grade comparison | Dharma establishment alone |

In the derived formula *both* abbreviates Heat and the Summits.
*Others* collects the body, feeling and Consciousness establishments.
The model expands those terms in *BeginsBy* and *GrowsBy*.
The first-placement test ranges over the four rows for which
the gloss gives the comparison or its precedent. Leaving the
fifth row outside that test makes no judgment against it.

**What changes in development?** Failure of an earlier attainment
to come before the practitioner again is a question of presence.
The closing alternative in [6.17](VAK_6.17.md) concerned falling
away. The model keeps the earlier attainment and the question
of decline at Acceptance in different predicates.

```nltk-sem
placement : FirstPlacement(both,dharma)
addition : (Strengthening(both,dharma) & Strengthening(both,others))
arising : ArisesFrom(acceptance,summits)
comparison : LikeInPlacement(acceptance,summits,two)
strengthening : Strengthening(acceptance,dharma)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(FirstPlacement(both,dharma) & Strengthening(both,dharma) & Strengthening(both,others) & ArisesFrom(acceptance,summits) & LikeInPlacement(acceptance,summits,two) & Strengthening(acceptance,dharma))
# THEORY placement
# EXPECT placement T
all x y.((Earlier(x) | Compared(x)) -> (BeginsBy(x,y) <-> (y = dharma)))
# THEORY first_two
# EXPECT first_two T
all x.(Earlier(x) <-> ((x = heat) | (x = summits)))
# THEORY four_means
# EXPECT four_means T
all x y.(Earlier(x) -> (GrowsBy(x,y) <-> Establishment(y)))
# THEORY three_grades
# EXPECT three_grades T
all x.(Grade(x) <-> ((x = weak) | (x = medium) | (x = strong)))
# THEORY comparison
# EXPECT comparison T
all x.(Compared(x) <-> ((x = weak) | (x = medium)))
# THEORY every_grade
# EXPECT every_grade T
all x y.(Grade(x) -> (GrowsBy(x,y) <-> (y = dharma)))
# THEORY same_growth
# EXPECT same_growth F
all x y.(Compared(x) -> (GrowsBy(x,y) <-> GrowsBy(summits,y)))
# THEORY sequence
# EXPECT sequence T
(Develops(summits,weak,medium) & Develops(summits,medium,strong))
# THEORY earlier_attainment
# EXPECT earlier_attainment T
(Attained(earlier) & -PresentAgain(earlier))
# THEORY nondecline
# EXPECT nondecline T
(CanDecline(summits) & -CanDecline(acceptance))
```

```nltk-valuation
both => both
dharma => dharma
others => others
acceptance => acceptance
summits => summits
two => two
heat => heat
weak => weak
medium => medium
strong => strong
earlier => earlier
FirstPlacement => {(both,dharma)}
Strengthening => {(both,dharma),(both,others),(acceptance,dharma)}
ArisesFrom => {(acceptance,summits)}
LikeInPlacement => {(acceptance,summits,two)}
Earlier => {heat,summits}
Establishment => {body,feeling,citta,dharma}
Grade => {weak,medium,strong}
Compared => {weak,medium}
BeginsBy => {(heat,dharma),(summits,dharma),(weak,dharma),(medium,dharma)}
GrowsBy => {(heat,body),(heat,feeling),(heat,citta),(heat,dharma),(summits,body),(summits,feeling),(summits,citta),(summits,dharma),(weak,dharma),(medium,dharma),(strong,dharma)}
Develops => {(summits,weak,medium),(summits,medium,strong)}
Attained => {earlier}
PresentAgain => {}
CanDecline => {summits}
```

## 9. Interpretive Note

The first question in the commentary is unusually practical.
What does it mean to begin? Its answer presupposes that the
sixteen aspects have already been distinguished. Beginning
here means placing them on the Truths. The test of progress
then changes. What forms of recollection can strengthen that
first discernment? The answer depends on how far the practitioner
has come, even when the first placement is alike.

## 10. OWL++ Seed

```text
Class: PreparatoryStage
Class: Heat
    SubClassOf: PreparatoryStage
Class: Summit
    SubClassOf: PreparatoryStage
Class: Acceptance
    SubClassOf: PreparatoryStage
Class: WeakAcceptance
    SubClassOf: Acceptance
Class: MediumAcceptance
    SubClassOf: Acceptance
Class: StrongAcceptance
    SubClassOf: Acceptance
Class: EstablishmentOfRecollection
Class: DharmaEstablishment
    SubClassOf: EstablishmentOfRecollection
Class: BodyEstablishment
    SubClassOf: EstablishmentOfRecollection
Class: FeelingEstablishment
    SubClassOf: EstablishmentOfRecollection
Class: ConsciousnessEstablishment
    SubClassOf: EstablishmentOfRecollection
Class: PracticeOperation
Class: InitialFormation
    SubClassOf: PracticeOperation
Class: Strengthening
    SubClassOf: PracticeOperation

ObjectProperty: initiallyFormedThrough
    Domain: PreparatoryStage
    Range: EstablishmentOfRecollection

ObjectProperty: strengthenedThrough
    Domain: PreparatoryStage
    Range: EstablishmentOfRecollection

ObjectProperty: arisesFrom
    Domain: PreparatoryStage
    Range: PreparatoryStage

Assertion: Heat initiallyFormedThrough DharmaEstablishment
Assertion: Summit initiallyFormedThrough DharmaEstablishment
Assertion: Heat strengthenedThrough BodyEstablishment
Assertion: Heat strengthenedThrough FeelingEstablishment
Assertion: Heat strengthenedThrough ConsciousnessEstablishment
Assertion: Heat strengthenedThrough DharmaEstablishment
Assertion: Summit strengthenedThrough BodyEstablishment
Assertion: Summit strengthenedThrough FeelingEstablishment
Assertion: Summit strengthenedThrough ConsciousnessEstablishment
Assertion: Summit strengthenedThrough DharmaEstablishment
Assertion: Acceptance arisesFrom Summit
Assertion: Acceptance strengthenedThrough DharmaEstablishment

Constraint: Acceptance strengthensThroughOnly DharmaEstablishment
Constraint: WeakAcceptance and MediumAcceptance formAs Summit

View: FormationAndStrengthening
    Preserves: Stage, Grade, InitialFormation, Strengthening,
               Means, TruthAspectPlacement, Presentness,
               SourceProvenance
```

The seed keeps the initial means and later means distinct for each stage.
