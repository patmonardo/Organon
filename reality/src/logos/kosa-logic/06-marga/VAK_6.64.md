# VAK_6.64 — Two Liberations and Completeness Within Training

## 1. Sanskrit (Devanāgarī)

```sanskrit
निरोधलाभ्युभयतोविमुक्तः प्रज्ञयेतरः ।
समापत्तीन्द्रियफलैः पूर्णः शैक्षोऽभिधीयते ॥ ६.६४ ॥
```

## 2. Sanskrit (IAST)

```text
nirodhalābhy ubhayatovimuktaḥ prajñayetaraḥ |
samāpattīndriyaphalaiḥ pūrṇaḥ śaikṣo ’bhidhīyate || 6.64 ||
```

The first line answers a question left open by [6.63](VAK_6.63.md).
Who is Liberated in Both Respects, and who is Liberated by
Prajñā? The second asks how a person who still has something
to learn can already be called complete.

The verse follows `vakobhau.txt`, lines 1132–1133, and
[Pradhan, p. 381, lines 2 and 8](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=200).
[Gokhale, p. 95, VI.65](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
separates *ubhayato vimuktaḥ* and reads *śaikṣasya paripūrṇatā*,
“the completeness of the trainee,” in the last quarter.
The text here gives us a finite verb of designation.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *nirodha-lābhī* | masculine nominative singular of *nirodha-lābhin* | one who has gained [the attainment of] cessation |
| *ubhayataḥ* | adverb in *-tas* | in both respects |
| *vimuktaḥ* | past passive participle of *vi-√muc*, masculine nominative singular | liberated |
| *prajñayā* | instrumental singular of feminine *prajñā* | through Prajñā, discriminative comprehension |
| *itaraḥ* | masculine nominative singular | the other [arhat] |
| *samāpatti-* | feminine stem, first member of a coordinate compound | meditative attainment |
| *indriya-* | neuter stem, second member | faculty |
| *phalaiḥ* | instrumental plural ending on neuter *phala* | fruit, with the ending shared by all three members |
| *pūrṇaḥ* | masculine nominative singular adjective | complete |
| *śaikṣaḥ* | masculine nominative singular | one still in training |
| *abhidhīyate* | third singular present passive of *abhi-√dhā* | is called |

```text
# tokens: nirodha-lābhī ubhayataḥ vimuktaḥ prajñayā itaraḥ samāpatti- indriya- phalaiḥ pūrṇaḥ śaikṣaḥ abhidhīyate
```

## 4. Grammar

**What counts as having gained cessation?** In *nirodhalābhī
+ ubhayataḥ* the final *ī* becomes *y*. Before *v* the adverb
becomes *ubhayato*. The prose expands *nirodha* to
*nirodhasamāpatti* and uses *yo … sa*, “the one who … that
one.” The qualification *arhat* comes from the question of
liberation. It matters. The non-returner in [6.43](VAK_6.43.md)
can also be a *nirodhalābhin*.

**How much is carried forward?** Resolve *prajñayetaraḥ*
as *prajñayā + itaraḥ*, with *ā + i → e*. Supply *vimuktaḥ*
again with *itaraḥ*. The adverb *ubhayataḥ* belongs to the
first predicate alone. The prose confirms the ellipsis by
giving the second arhat the name *prajñāvimuktaḥ*. The singular
*prajñābalena* repeats one member of the earlier dual
*prajñāsamādhibalābhyām*.

**Two uses of the instrumental.** *Prajñayā* answers “by
what power?” In the second line *samāpatti + indriya* gives
*samāpattīndriya-* by *i + i → ī*. The instrumental plural
on *-phalaiḥ* answers “in what respects?” The Bhāṣya distributes
that ending into *phalataḥ*, *indriyataḥ* and *samāpattitaḥ*,
reversing the order of the outer members. The singular fruit
at issue for the trainee is non-return.

**Who receives the predicate?** Read *śaikṣaḥ + abhidhīyate*
as *śaikṣo ’bhidhīyate*. *Pūrṇaḥ* and *śaikṣaḥ* agree in the
nominative. The latter is the subject of the passive. The
former is what the trainee is called. The text keeps *śaikṣaḥ*
in the judgment even when all three respects are present.

The grammar separates the two predicates of liberation from
the respects under which the third predicate, “complete,”
can be applied. The arhat restriction is supplied from the
Bhāṣya. The separate tokens for the adverb and participle
make the scope of the ellipsis visible.

```nltk-fcfg
% start S
# tokens: nirodha-lābhī ubhayataḥ vimuktaḥ prajñayā itaraḥ samāpatti- indriya- phalaiḥ pūrṇaḥ śaikṣaḥ abhidhīyate
S[SEM=<(?lib & ?completion)>] -> LIBERATION[SEM=?lib] COMPLETION[SEM=?completion]
LIBERATION[SEM=<all x.(Arhat(x) -> ((?label(x,?both) <-> Has(x,?att)) & (?label(x,?other) <-> -Has(x,?att)) & (-Has(x,?att) -> By(x,?power))))>] -> HOLDER[CASE=nom,NUM=?n,GEN=?g,SEM=?att] BOTH[SCOPE=first,SEM=?both] FREE[CASE=nom,NUM=?n,GEN=?g,SEM=?label] MEANS[CASE=ins,NUM=sg,SEM=?power] OTHER[CASE=nom,NUM=?n,GEN=?g,SEM=?other]
COMPLETION[SEM=<?call(?who,?pred,?s,?i,?f)>] -> RESPECTS[CASE=ins,NUM=pl,ATT=?s,FAC=?i,FRUIT=?f] COMPLETE[CASE=nom,NUM=?n,GEN=?g,SEM=?pred] TRAINEE[CASE=nom,NUM=?n,GEN=?g,SEM=?who] CALLED[NUM=?n,VOICE=pass,SEM=?call]
RESPECTS[CASE=?c,NUM=?n,ATT=?s,FAC=?i,FRUIT=?f] -> ATTAIN[FORM=stem,SEM=?s] FACULTY[FORM=stem,SEM=?i] FRUIT[CASE=?c,NUM=?n,SEM=?f]
HOLDER[CASE=nom,NUM=sg,GEN=m,SEM=<cessation>] -> 'nirodha-lābhī'
BOTH[SCOPE=first,SEM=<bothfree>] -> 'ubhayataḥ'
FREE[CASE=nom,NUM=sg,GEN=m,SEM=<Named>] -> 'vimuktaḥ'
MEANS[CASE=ins,NUM=sg,SEM=<prajna>] -> 'prajñayā'
OTHER[CASE=nom,NUM=sg,GEN=m,SEM=<wisefree>] -> 'itaraḥ'
ATTAIN[FORM=stem,SEM=<attainment>] -> 'samāpatti-'
FACULTY[FORM=stem,SEM=<faculty>] -> 'indriya-'
FRUIT[CASE=ins,NUM=pl,SEM=<fruit>] -> 'phalaiḥ'
COMPLETE[CASE=nom,NUM=sg,GEN=m,SEM=<complete>] -> 'pūrṇaḥ'
TRAINEE[CASE=nom,NUM=sg,GEN=m,SEM=<trainee>] -> 'śaikṣaḥ'
CALLED[NUM=sg,VOICE=pass,SEM=<Respects>] -> 'abhidhīyate'
```

```nltk-dep
'abhidhīyate' -> 'vimuktaḥ' | 'phalaiḥ' | 'pūrṇaḥ' | 'śaikṣaḥ'
'vimuktaḥ' -> 'nirodha-lābhī' | 'ubhayataḥ' | 'itaraḥ'
'itaraḥ' -> 'prajñayā'
'phalaiḥ' -> 'samāpatti-' | 'indriya-'
```

## 5. Translation

### Literal Translation

> One who has gained cessation is liberated in both respects,
> the other through Prajñā. A trainee is called complete with
> respect to attainment, faculty and fruit.

### Bhāṣya-informed study translation

> The arhat who has gained the attainment of cessation is
> liberated in both respects. The other arhat is liberated
> through Prajñā. A trainee is called complete according to
> which of three respects are fulfilled — Samāpatti, faculty
> and fruit.

## 6. Philosophical Translation

The two arhats are equally free of the afflictions. Of the
one who has attained cessation we can make a further judgment
about what body and mind are able to do. The same attainment
is possible for a person who still has training to undertake.
To know what someone has attained, then, is still to leave
open the question of liberation.

## 7. Technical Vocabulary

### Two powers, two obstructions

The instrumental dual *prajñāsamādhibalābhyām* names two
powers. The long causal compound that follows names what
each overcomes. [Yaśomitra, VI.66cd, p. 597](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
makes the two different relations within the compounds explicit.

| Power | Obstruction | Relation |
|---|---|---|
| *prajñābala* | *kleśāvaraṇa* | The afflictions themselves constitute the obstruction. |
| *samādhibala* | *vimokṣāvaraṇa* | Something obstructs the realization of the releases. |

What is that something? *Kāyacittayor akarmaṇyatā*, the
inability of body and mind to do the work required to bring
forth the releases. The genitive dual *kāyacittayoḥ* names
both body and mind. The releases are the eight *vimokṣas*
enumerated in [8.32](../08-samapatti/VAK_8.32_bhasya.md).
The eighth is the cessation of perception and feeling.

The arhat Liberated by Prajñā has overcome the afflictions
completely. *Kevalam* in the explanation limits which
obstruction is removed. It gives no warrant for denying
that this arhat ever exercises Samādhi.

### Three respects, five cases

The measures are specific. *Phala* here is the fruit of
non-return. *Indriya* is sharpness of faculty, marked by
the designation Attained through Seeing. *Samāpatti* here
is the attainment of cessation, marked in a trainee by
Bodily Witness.

| Trainee in the reconstructed examples | Fruit | Faculty | Samāpatti |
|---|:---:|:---:|:---:|
| Faith-Resolved non-returner without cessation | ✓ | — | — |
| Attained through Seeing, still subject to desire | — | ✓ | — |
| Attained through Seeing, non-returner without cessation¹ | ✓ | ✓ | — |
| Faith-Resolved Bodily Witness | ✓ | — | ✓ |
| Bodily Witness Attained through Seeing | ✓ | ✓ | ✓ |

¹ The third row follows the two Chinese translations. The
local Sanskrit and Pradhan read *kāyasākṣiṇaḥ*, “of a Bodily
Witness.” For the exclusive table I supply the negative
*akāyasākṣiṇaḥ*, “of one who is not a Bodily Witness.”
The [Bhāṣya notes](VAK_6.64_bhasya.md#5-translation-and-interpretation)
give both readings and their consequences.

**The final exclusion is secure under either reading.**
*Vinā phalena*, “without the fruit,” excludes Samāpatti
alone and Samāpatti together with faculty alone. A trainee
cannot attain cessation without having attained non-return.
The converse fails in the very first example.

## 8. Logical Determination

`Named` records the two arhat designations of [6.63](VAK_6.63.md).
`By` and `FreedBy` record the powers doing the work. Both
arhats exercise Prajñā in liberation. Only one carries the
technical name “Liberated by Prajñā.” The model uses a
trainee with cessation as a counterexample to dropping the
arhat restriction from the first line.

`InRespect` encodes the five reconstructed cases in table
order. `ReportedWitness` records the disagreement about the
third case separately. The rule about non-return can be tested
without deciding that reading. The tests enumerate the seven
nonempty subsets of three respects and exclude just the two
that include attainment without fruit.

```nltk-sem
arhat : all x.(Arhat(x) -> (Named(x,bothfree) <-> Has(x,cessation)))
other : all x.(Arhat(x) -> (Named(x,wisefree) <-> -Has(x,cessation)))
trainee : Respects(trainee,complete,attainment,faculty,fruit)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x.(Arhat(x) -> ((Named(x,bothfree) <-> Has(x,cessation)) & (Named(x,wisefree) <-> -Has(x,cessation)) & (-Has(x,cessation) -> By(x,prajna))))) & Respects(trainee,complete,attainment,faculty,fruit))
# THEORY shared_power
# EXPECT shared_power T
all x.(Arhat(x) -> (By(x,prajna) & FreedBy(x,prajna,afflictions)))
# THEORY second_power
# EXPECT second_power T
all x.(Arhat(x) -> ((By(x,samadhi) <-> Named(x,bothfree)) & (FreedBy(x,samadhi,releasebarrier) <-> Named(x,bothfree))))
# THEORY power_is_title
# EXPECT power_is_title F
all x.(By(x,prajna) -> Named(x,wisefree))
# THEORY cessation_suffices
# EXPECT cessation_suffices F
all x.(Has(x,cessation) -> Named(x,bothfree))
# THEORY fruit
# EXPECT fruit T
all x.(Trainee(x) -> (InRespect(x,fruit) <-> Nonreturner(x)))
# THEORY faculty
# EXPECT faculty T
all x.(Trainee(x) -> (InRespect(x,faculty) <-> ThroughSeeing(x)))
# THEORY attainment
# EXPECT attainment T
all x.(Trainee(x) -> ((InRespect(x,attainment) <-> Witness(x)) & (Witness(x) <-> Has(x,cessation))))
# THEORY without_fruit
# EXPECT without_fruit T
all x.((Trainee(x) & InRespect(x,attainment)) -> InRespect(x,fruit))
# THEORY converse
# EXPECT converse F
all x.((Trainee(x) & InRespect(x,fruit)) -> InRespect(x,attainment))
# THEORY third_reading
# EXPECT third_reading T
(ReportedWitness(sanskrit,third,yes) & ReportedWitness(paramartha,third,no) & ReportedWitness(xuanzang,third,no) & -Witness(third))
# THEORY still_training
# EXPECT still_training T
(Trainee(fifth) & InRespect(fifth,fruit) & InRespect(fifth,faculty) & InRespect(fifth,attainment) & -Arhat(fifth))
```

```nltk-valuation
bothfree => bothfree
wisefree => wisefree
cessation => cessation
prajna => prajna
samadhi => samadhi
afflictions => afflictions
releasebarrier => releasebarrier
trainee => trainee
complete => complete
attainment => attainment
faculty => faculty
fruit => fruit
third => third
fifth => fifth
sanskrit => sanskrit
paramartha => paramartha
xuanzang => xuanzang
yes => yes
no => no
Arhat => {dual,other}
Has => {(dual,cessation),(fourth,cessation),(fifth,cessation)}
Named => {(dual,bothfree),(other,wisefree)}
By => {(dual,prajna),(other,prajna),(dual,samadhi)}
FreedBy => {(dual,prajna,afflictions),(other,prajna,afflictions),(dual,samadhi,releasebarrier)}
Respects => {(trainee,complete,attainment,faculty,fruit)}
Trainee => {first,second,third,fourth,fifth}
Nonreturner => {first,third,fourth,fifth}
ThroughSeeing => {second,third,fifth}
Witness => {fourth,fifth}
InRespect => {(first,fruit),(second,faculty),(third,fruit),(third,faculty),(fourth,fruit),(fourth,attainment),(fifth,fruit),(fifth,faculty),(fifth,attainment)}
ReportedWitness => {(sanskrit,third,yes),(paramartha,third,no),(xuanzang,third,no)}
```

## 9. Interpretive Note

**Organon reading.** In [6.43](VAK_6.43_bhasya.md) we met
the peace of the body and the Knowing that accompanies
emergence from cessation. Here we meet body and mind again,
this time in the question of their fitness to perform an act.
Yaśomitra asks what would prevent the releases from arising.
His answer concerns a capacity of both.

This gives our question about Samādhi a precise form. What
is gained when an obstruction to the exercise of a power
is removed? The verse speaks of **having attained**
cessation, *lābhī*. The commentary names the **power** by
which the obstruction is overcome, *bala*. Equating the power with the absence of
mental activity would leave its positive work unexplained.

The second line supplies a check. A Bodily Witness can still
be a trainee. An arhat can be free of the afflictions without
having gained cessation. Neither the occurrence of cessation
nor its absence settles the judgment of arhatship. The passage
does not describe a new state of *manas* after the final moment.

## 10. OWL++ Seed

```text
Class: LiberatedByPrajna
  SanskritLabel: prajñāvimukta
Class: LiberatedInBothRespects
  SanskritLabel: ubhayatobhāgavimukta
Class: CessationAttainment
  SanskritLabel: nirodhasamāpatti
Class: AfflictiveObstruction
  SanskritLabel: kleśāvaraṇa
Class: ObstructionToReleases
  SanskritLabel: vimokṣāvaraṇa
Class: CompleteTrainee
  SanskritLabel: paripūrṇa śaikṣa

ObjectProperty: freedFrom
ObjectProperty: removedBy
ObjectProperty: possesses
ObjectProperty: presupposes

LiberatedByPrajna freedFrom AfflictiveObstruction
LiberatedInBothRespects freedFrom AfflictiveObstruction
LiberatedInBothRespects freedFrom ObstructionToReleases
LiberatedInBothRespects possesses CessationAttainment
AfflictiveObstruction removedBy PrajnaPower
ObstructionToReleases removedBy SamadhiPower
TraineeCompleteInAttainment presupposes NonReturn

KārikāRule: Among arhats, possession of cessation-attainment distinguishes the one liberated in both respects.
BhāṣyaRule: For a trainee, completeness in Samāpatti presupposes completeness in fruit.
ProjectRule: Distinguish the attainment a person possesses from the work of the power that removes an obstruction.
```
