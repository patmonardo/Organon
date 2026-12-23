# VAK_6.52 — Four Fruits and Five Criteria

## 1. Sanskrit (Devanāgarī)

```sanskrit
चतुष्फलव्यवस्था तु पञ्चकारणसम्भवात् ।
पूर्वत्यागोऽन्यमार्गाप्तिः क्षयसंकलनं फले ॥ ६.५२ ॥
```

## 2. Sanskrit (IAST)

```text
catuṣphalavyavasthā tu pañcakāraṇasaṃbhavāt |
pūrvatyāgo ’nyamārgāptiḥ kṣayasaṃkalanaṃ phale || 6.52 ||
```

[6.51](VAK_6.51.md) counts eighty-nine liberation Paths together
with their respective abandonments. Does the Buddha's list of four
fruits need supplementing? *Tu* marks the turn in the answer.

Read *pañcakāraṇasaṃbhavāt* with `vakobhau.txt` lines 1108–1109
and [Pradhan, p. 370](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=195).
The running e-text at [370|04] drops *c*. [Gokhale, p. 95, VI.53](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
prints *catuḥphalavyavasthā* and also gives *pañca*. We retain
Pradhan's *catuṣphala-* and numbering. Both editions place the verse
boundary after *phale*. The enumeration crosses that boundary.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **catuḥ-phala-vyavasthā** | feminine nominative singular compound | establishment of a fourfold division of fruits |
| **tu** | adversative particle | yet, despite the larger reckoning |
| **pañca-kāraṇa-saṃbhavāt** | masculine ablative singular compound | because five grounds are present together |
| **pūrva-tyāgaḥ** | masculine nominative singular compound | relinquishment of the previous [Path] |
| **anya-mārga-āptiḥ** | feminine nominative singular compound | attainment of another Path |
| **kṣaya-saṃkalanam** | neuter nominative singular compound | gathering of exhaustions |
| **phale** | neuter locative singular | at the fruit, distributively at each fruit |

```text
# tokens: catuḥ-phala-vyavasthā tu pañca-kāraṇa-saṃbhavāt pūrva-tyāgaḥ anya-mārga-āptiḥ kṣaya-saṃkalanam phale
```

## 4. Grammar

**What does the ablative explain?** *Vyavasthā* names the act of
distinguishing four fruits. The commentary supplies the concession
*yady api bhūyāṃsi phalāni*, “although there are more fruits.”
The ablative in *-saṃbhavāt* gives the reason for this distinction.
The prose unpacks the compound as *pañca kāraṇāni saṃbhavanti*.
Five counts the grounds for recognizing a fruit. Four counts the
fruits so recognized.

**What is relinquished?** Restore *pūrvatyāgaḥ + anyamārgāptiḥ*
from *pūrvatyāgo ’nyamārgāptiḥ*. The avagraha marks the elided
*a* of *anya*. The long *ā* in *mārgāptiḥ* comes from *mārga + āptiḥ*.
The commentary repeats the construction with a small but decisive
change, *pūrvamārgatyāgo ’pūrvamārgāptiḥ*. It supplies *mārga*
in the first compound and replaces “another” with “previously
unattained” in the second.

**Where do the conditions coincide?** The three event nouns are
coordinate nominatives. Each keeps its own gender. The question
*katamāni pañca*, “which five?”, supplies their common heading.
The final locative *phale* applies to the list. The prose repeats
it distributively, *phale phale*, after the other two members in
[6.53ab](VAK_6.53.md). The dependency tree attaches the locative
to the first conjunct as head of the list. The feature grammar
applies it to the whole conjunction expressed here.

```nltk-fcfg
% start S
# tokens: catuḥ-phala-vyavasthā tu pañca-kāraṇa-saṃbhavāt pūrva-tyāgaḥ anya-mārga-āptiḥ kṣaya-saṃkalanam phale
S[SEM=<(?claim & ?scope(?items))>] -> CLAIM[SEM=?claim] LIST[SEM=?items] AT[CASE=loc,NUM=sg,SEM=?scope]
CLAIM[SEM=<(?count & ?why(?ref))>] -> DIVISION[CASE=nom,NUM=sg,REF=?ref,SEM=?count] BUT[FORCE=contrast] GROUND[CASE=abl,NUM=sg,SEM=?why]
LIST[SEM=<\x.(?loss(x) & ?gain(x) & ?group(x))>] -> ITEM[ROLE=loss,CASE=nom,NUM=sg,SEM=?loss] ITEM[ROLE=gain,CASE=nom,NUM=sg,SEM=?gain] ITEM[ROLE=group,CASE=nom,NUM=sg,SEM=?group]
DIVISION[CASE=nom,GEN=f,NUM=sg,REF=<fruits>,SEM=<Count(fruits,four)>] -> 'catuḥ-phala-vyavasthā'
BUT[FORCE=contrast] -> 'tu'
GROUND[CASE=abl,GEN=m,NUM=sg,SEM=<\x.GroundCount(x,five)>] -> 'pañca-kāraṇa-saṃbhavāt'
ITEM[ROLE=loss,CASE=nom,GEN=m,NUM=sg,SEM=<\x.RelinquishesPrior(x)>] -> 'pūrva-tyāgaḥ'
ITEM[ROLE=gain,CASE=nom,GEN=f,NUM=sg,SEM=<\x.AttainsAnother(x)>] -> 'anya-mārga-āptiḥ'
ITEM[ROLE=group,CASE=nom,GEN=n,NUM=sg,SEM=<\x.Gathers(x)>] -> 'kṣaya-saṃkalanam'
AT[CASE=loc,GEN=n,NUM=sg,SEM=<\P.all x.(Principal(x) -> P(x))>] -> 'phale'
```

```nltk-dep
'catuḥ-phala-vyavasthā' -> 'tu' | 'pañca-kāraṇa-saṃbhavāt'
'pañca-kāraṇa-saṃbhavāt' -> 'pūrva-tyāgaḥ'
'pūrva-tyāgaḥ' -> 'anya-mārga-āptiḥ' | 'kṣaya-saṃkalanam' | 'phale'
```

## 5. Translation

### Literal Translation

> Yet the fourfold division of fruits [holds] because five grounds
> occur. At the fruit [there are] relinquishment of the previous
> [Path], attainment of another Path, gathering of exhaustions …

### Bhāṣya-informed study translation

> Yet the Buddha distinguishes four fruits because five conditions
> concur at each. The practitioner relinquishes the candidate's Path,
> attains a previously unattained fruit Path and gathers the
> abandonments through a single acquisition.

## 6. Philosophical Translation

What can one give up at the fruit without losing what one has
accomplished? One gives up the Path of proceeding toward that fruit.
One acquisition now covers all the abandonments already accomplished.
The change of Path and the unity of acquisition answer different
parts of the question.

## 7. Technical Vocabulary

**Ekānnanavati and catuṣphala.** The eighty-nine count the paired
results of the work of abandonment. The four are Stream-Entry,
Once-Return, Non-Return and arhatship. The fourfold division selects
the stages at which all five grounds concur. Adding the two counts
would count the same work twice.

**Pratipannaka and phala.** In [6.31](VAK_6.31_bhasya.md) the
sixteenth moment finds the practitioner standing in the very fruit
toward which that person had been proceeding. Depending on prior
dispassion this can be any of the first three fruits. The fruit Path
is new to the practitioner even when some abandonments precede it.

**Saṃkalana and prāpti.** The Bhāṣya restates *kṣaya* as *prahāṇa*,
abandonment. Divide *sarvasyaikaprāptilābhāt* into *sarvasya*
“of the whole” and *eka-prāpti-lābhāt* “because a single acquisition
is gained.” The genitive gives the range of the acquisition.
The numeral *eka* qualifies *prāpti*. The several abandonments
remain distinguishable.

## 8. Logical Determination

The grammar gives the two counts and distributes the first three
grounds over each principal fruit. The commentary completes the
test with the opening of 6.53. Here *AttainsAnother* takes the
gloss *apūrva*, and *Gathers* means that one acquisition covers
the relevant abandonments. The variable *x* stands for a stage
in the test of concurrence. The four named stages instantiate the
traditional list. Their number cannot be deduced from the number
of conditions alone.

The last two checks compare the different count of *parijñās* in
[5.69](../05-anusaya/VAK_5.69_bhasya.md) and
[5.70](../05-anusaya/VAK_5.70_bhasya.md). The stages are taken at
attainment. Stream-Entry supplies a counterexample to the inference
from a single acquisition to a single *parijñā*.

```nltk-sem
division : (Count(fruits,four) & GroundCount(fruits,five))
at_each : all x.(Principal(x) -> (RelinquishesPrior(x) & AttainsAnother(x) & Gathers(x)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(fruits,four) & GroundCount(fruits,five) & all x.(Principal(x) -> (RelinquishesPrior(x) & AttainsAnother(x) & Gathers(x))))
# THEORY concurrence
# EXPECT concurrence T
all x.(Principal(x) <-> (RelinquishesPrior(x) & AttainsAnother(x) & Gathers(x) & GainsEightTogether(x) & CultivatesSixteen(x)))
# THEORY designation
# EXPECT designation T
(Gathers(stream) & ParijnaCount(stream,six) & ParijnaCount(nonreturn,one) & ParijnaCount(arhat,one))
# THEORY collapse
# EXPECT collapse F
all x.(Gathers(x) -> ParijnaCount(x,one))
```

```nltk-valuation
fruits => fruits
four => four
five => five
stream => stream
once => once
nonreturn => nonreturn
arhat => arhat
one => one
six => six
Count => {(fruits,four)}
GroundCount => {(fruits,five)}
Principal => {stream,once,nonreturn,arhat}
RelinquishesPrior => {stream,once,nonreturn,arhat}
AttainsAnother => {stream,once,nonreturn,arhat}
Gathers => {stream,once,nonreturn,arhat}
GainsEightTogether => {stream,once,nonreturn,arhat}
CultivatesSixteen => {stream,once,nonreturn,arhat}
ParijnaCount => {(stream,six),(once,six),(nonreturn,one),(arhat,one)}
```

## 9. Interpretive Note

**What becomes one at Stream-Entry?** Take a practitioner who
reaches the sixteenth moment without prior dispassion. In 6.31
that person stands in the fruit of Stream-Entry. In 5.69 that
same person possesses six *parijñās*. In 6.52 one *prāpti*
gathers the abandonments. All three judgments can hold of one
practitioner at one moment.

The word *saṃkalana* occurs in both 5.70 and 6.52. In 5.70 the
question is when the several abandonments receive the designation
of **one parijñā**. That requires dispassion toward a Realm together
with attainment of a fruit. In 6.52 the question is what has been
**acquired together** at each fruit. Stream-Entry already exhibits
this unity while the six remain six.

For the Organon reading of Reflective Judgment, the significant
step is the objection that the Buddha's list must be enlarged.
It assumes that counting further results gives grounds for naming
further principal fruits. Vasubandhu makes us specify what warrants
the judgment “this is one fruit.” A common acquisition supplies
one of five grounds. The [Kantian question of unity](../../kant-logic/deduction-trans-b.md)
helps us ask what is united and on what ground. Here the Sanskrit
names the acquisition of abandonments. An identification of
*prāpti* with apperception would go beyond the argument.

## 10. OWL++ Seed

```text
Class: IndividualPathFruit
Class: PrincipalSramanyaFruit
Class: FourfoldFruitSystem
Class: FivefoldFruitCriterion
Class: CandidateForFruitPath
  SanskritLabel: pratipannaka-mārga
Class: PreviouslyUnattainedPath
  SanskritLabel: apūrva-mārga
Class: PreviousPathRelinquishment
  SanskritLabel: pūrva-mārga-tyāga
Class: AbandonmentIntegration
  SanskritLabel: prahāṇa-saṃkalana
Class: SingleAcquisition
  SanskritLabel: eka-prāpti
Class: AcquiredCessation
Class: NewPathAttainment
Class: SimultaneousAcquisitionOfEightKnowings
Class: CultivationOfSixteenAspects

ObjectProperty: relinquishes
ObjectProperty: attains
ObjectProperty: integrates
ObjectProperty: gatheredBy
ObjectProperty: satisfiesCriterion
ObjectProperty: preservesAsAccomplishedContent

FourfoldFruitSystem organizedBy FivefoldFruitCriterion
PrincipalSramanyaFruit relinquishes CandidateForFruitPath
PrincipalSramanyaFruit attains PreviouslyUnattainedPath
PrincipalSramanyaFruit integrates AcquiredCessation
AbandonmentIntegration gatheredBy SingleAcquisition
PrincipalSramanyaFruit satisfiesCriterion PreviousPathRelinquishment
PrincipalSramanyaFruit satisfiesCriterion NewPathAttainment
PrincipalSramanyaFruit satisfiesCriterion AbandonmentIntegration
PrincipalSramanyaFruit satisfiesCriterion SimultaneousAcquisitionOfEightKnowings
PrincipalSramanyaFruit satisfiesCriterion CultivationOfSixteenAspects

KārikāRule: A principal fruit includes relinquishment of the previous Path, acquisition of another Path, and gathering of cessations.
BhāṣyaRule: Gathering means possession of the relevant abandonments through one attainment.
BhāṣyaRule: Five jointly occurring conditions establish each of the four principal fruits.
ProjectRule: The new fruit-form preserves prior Path-results as integrated accomplished content.
```
