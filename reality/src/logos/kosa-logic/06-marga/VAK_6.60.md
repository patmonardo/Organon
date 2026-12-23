# VAK_6.60 — Fruit Regression and Change to Unshakeable Disposition

## 1. Sanskrit (Devanāgarī)

```sanskrit
म्रियते न फलभ्रष्टस्तदकार्यं करोति न ।
विमुक्त्यानन्तर्यपथा नवाकोप्येऽतिसेवनात् ॥ ६.६० ॥
```

## 2. Sanskrit (IAST)

```text
mriyate na phalabhraṣṭas tadakāryaṃ karoti na |
vimuktyānantaryapathā navākopye ’tisevanāt || 6.60 ||
```

The question left by [6.58](VAK_6.58_bhasya.md) is acute.
Grant for the moment that an arhat can lose the fruit. Could
the arhat die in that interval and be born again? A second
question begins at *vimukti*. How much work does it take for
someone **already beyond training** to sharpen the faculties?

The text follows [Pradhan, p. 378, VI.60 and nn. 2–4](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=199).
The local `vakobhau.txt`, lines 1124–1125, lacks the final nasal
of *tadakāryam* before *karoti*. Pradhan flags *atisevanāt*
as a restoration. [Gokhale, p. 95, VI.61](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
also has that ending, with *na cā ’kāryaṃ karoti saḥ* in the
second quarter and *-mārgā* for *-pathā* in the third.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *mriyate* | √mṛ, present middle, third singular | dies |
| *na* | negative particle | negates dying in that condition |
| *phala-bhraṣṭaḥ* | masculine nominative singular, participle of √bhraṃś with ablative relation | one fallen from the fruit |
| *tad akāryam* | neuter accusative singular, demonstrative and negated gerundive of √kṛ | that which ought not to be done |
| *karoti* | √kṛ, present active, third singular | does |
| *na* | negative particle | negates doing it |
| *vimukti-ānantarya-pathāḥ* | masculine nominative plural, shared final member | Paths of liberation and uninterrupted Paths |
| *nava* | cardinal, nominative plural | nine of each |
| *akopye* | locative singular agreeing with supplied *gotre* | on entering the immovable disposition |
| *ati-sevanāt* | neuter ablative singular of *atisevana* | because of long habituation |

```text
# tokens: mriyate na₁ phala-bhraṣṭaḥ tat akāryam karoti na₂ vimukti- ānantarya- pathāḥ nava akopye ati-sevanāt
```

## 4. Grammar

**The two negatives.** *Phalabhraṣṭaḥ* becomes *phalabhraṣṭas*
before *t*. It supplies the subject of both finite verbs. Each
*na* follows its verb. The indices distinguish the occurrences.
The prose makes the restriction on time explicit with *parihīṇo
’pi san*, “even while fallen.”

**The third negative is inside the object.** The prose first
asks us to supply *tatphalasthena yad akāryam*, “what ought
not to be done by someone established in that fruit.” The
instrumental marks the agent of the gerundive. Read *tat +
akāryam* as *tad akāryam*, resuming *yad* with *tad*.
Before *k* final *m* becomes anusvāra. The one established in
the fruit supplies the standard of conduct. The one now fallen
is the subject of *karoti*. The two negations in this clause
operate on different things, obligation and performance.

**How many of each?** *Vimukti + ānantarya* gives *vimuktyānantarya-*.
The ending of *pathāḥ* loses visarga before *nava*. The prose
unpacks the shared noun in reverse order, *navānantaryamārgā
vimuktimārgāś ca bhavanti*. Supply *nava* with both and
*bhavanti* as the verb. The order of the nouns in the verse
does not prescribe which Path comes first.

**What is being entered?** *Nava + akopye + atisevanāt* gives
*navākopye ’tisevanāt*. The prose expands the locative to
*akopyagotre pratividhyamāne*, “as the immovable disposition
is being penetrated.” The following ablative answers *kiṃ
kāraṇam*. The commentary identifies what has been practised
so long. It is the disposition with gentle faculties.

```nltk-fcfg
% start S
# tokens: mriyate na₁ phala-bhraṣṭaḥ tat akāryam karoti na₂ vimukti- ānantarya- pathāḥ nava akopye ati-sevanāt
S[SEM=<(?limit & ?count)>] -> LIMIT[SEM=?limit] COUNT[SEM=?count]
LIMIT[SEM=<all x.(?fallen(x) -> (-?die(x) & -?do(x,?object)))>] -> DIE[NUM=?n,PER=?p,SEM=?die] NEG[SCOPE=death] SUBJECT[CASE=nom,NUM=?n,SEM=?fallen] OBJECT[CASE=acc,SEM=?object] DO[NUM=?n,PER=?p,SEM=?do] NEG[SCOPE=act]
OBJECT[CASE=?c,SEM=?a] -> THAT[CASE=?c,GEN=?g,NUM=?n] GERUNDIVE[CASE=?c,GEN=?g,NUM=?n,SEM=?a]
COUNT[SEM=<(Count(?target,?v,?k) & Count(?target,?a,?k) & Reason(?target,?cause))>] -> PATHS[CASE=?c,NUM=?n,LIB=?v,INT=?a] NINE[CASE=?c,NUM=?n,SEM=?k] TARGET[CASE=loc,SEM=?target] CAUSE[CASE=abl,SEM=?cause]
PATHS[CASE=?c,NUM=?n,LIB=?v,INT=?a] -> LIBERATION[FORM=stem,SEM=?v] UNINTERRUPTED[FORM=stem,SEM=?a] HEAD[CASE=?c,NUM=?n]
DIE[NUM=sg,PER=third,SEM=<Dies>] -> 'mriyate'
NEG[SCOPE=death] -> 'na₁'
SUBJECT[CASE=nom,NUM=sg,SEM=<Fallen>] -> 'phala-bhraṣṭaḥ'
THAT[CASE=acc,GEN=neut,NUM=sg] -> 'tat'
GERUNDIVE[CASE=acc,GEN=neut,NUM=sg,SEM=<contrary>] -> 'akāryam'
DO[NUM=sg,PER=third,SEM=<Does>] -> 'karoti'
NEG[SCOPE=act] -> 'na₂'
LIBERATION[FORM=stem,SEM=<release>] -> 'vimukti-'
UNINTERRUPTED[FORM=stem,SEM=<uninterrupted>] -> 'ānantarya-'
HEAD[CASE=nom,NUM=pl] -> 'pathāḥ'
NINE[CASE=nom,NUM=pl,SEM=<nine>] -> 'nava'
TARGET[CASE=loc,SEM=<fixed>] -> 'akopye'
CAUSE[CASE=abl,SEM=<habituation>] -> 'ati-sevanāt'
```

```nltk-dep
'mriyate' -> 'na₁' | 'phala-bhraṣṭaḥ' | 'karoti' | 'pathāḥ'
'karoti' -> 'akāryam' | 'na₂'
'akāryam' -> 'tat'
'pathāḥ' -> 'vimukti-' | 'ānantarya-' | 'nava' | 'akopye' | 'ati-sevanāt'
```

## 5. Translation

### Literal Translation

> One fallen from the fruit does not die, nor does one do
> that which ought not to be done. For the immovable there
> are nine Paths of liberation and uninterrupted Paths owing
> to long habituation.

### Bhāṣya-informed study translation

> One who falls from a fruit does not die while fallen and
> does nothing that someone established in that fruit ought
> not to do. To enter the immovable disposition takes nine
> Paths of liberation and nine uninterrupted Paths, because
> the gentler faculties have been exercised so long.

## 6. Philosophical Translation

What the practitioner ought to do is still determined by
the fruit from which the practitioner has fallen. And the
very faculties with which one reached the end of training
have acquired such strength through use that it takes a
whole series of Paths to change them.

## 7. Technical Vocabulary

**The stumble, *praskhalana*.** The Sanskrit simile in the
[Bhāṣya](VAK_6.60_bhasya.md#5-translation-and-interpretation)
turns on a vowel. Read *praskhalana + apatana*, a stumble
without a fall. The hero has the strength to hold himself up.
In the disputed account one can fall **from a fruit**, yet
the lapse cannot carry one through death into another birth.
[Yaśomitra, VI.62, p. 593](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
makes recovery before death explicit.

**Changing faculties, *indriyasaṃcāra*.** In [6.57](VAK_6.57.md)
the fifth arhat, *prativedhanābhavya*, was defined by the
capacity to reach the sixth disposition. Here the comparison
*yathārhattvaṃ prāpnuvataḥ*, “as for one attaining arhatship,”
tells us how much work that change requires. The comparison
concerns the count. The fifth arhat already has the fruit.

**Made firm, *dṛḍhīkṛta*.** Compare [6.58](VAK_6.58.md).
There the two Paths explain why the original disposition
is secure against loss. Here the same two Paths explain
why a slight effort cannot turn the disposition around.
The word *mṛdu*, “gentle,” describes the faculties. The word
*dṛḍha*, “firm,” describes how securely they are established.
Both predicates can hold together.

## 8. Logical Determination

The first half tests the Vaibhāṣika supposition. Each value
of `x` is a moment in one illustrative history. The fruit is
regained between lapse and death. No duration is assigned.
`contrary` denotes the class of acts excluded for someone
established in this fruit. The two prohibitions are independent.

The second half has a different subject. `late` is the case
from [6.57](VAK_6.57.md) of faculties sharpened after arhatship.
The model records the same fruit at both ends of this change.
The two counts share one numeral. The two Paths that made
the earlier disposition firm supply the reason for the count.
No rule makes a lapse a prerequisite for sharpening.

```nltk-sem
interval : all x.(Fallen(x) -> (-Dies(x) & -Does(x,contrary)))
paths : (Count(fixed,release,nine) & Count(fixed,uninterrupted,nine))
cause : Reason(fixed,habituation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x.(Fallen(x) -> (-Dies(x) & -Does(x,contrary)))) & (Count(fixed,release,nine) & Count(fixed,uninterrupted,nine) & Reason(fixed,habituation)))
# THEORY recovery
# EXPECT recovery T
(Fallen(lapse) & Before(lapse,returning) & Regained(returning,arhatship) & Before(returning,death) & Dies(death))
# THEORY immortality
# EXPECT immortality F
all x.-Dies(x)
# THEORY standard
# EXPECT standard T
all x.(Fallen(x) -> (all y.(Forbidden(arhatship,y) -> -Does(x,y))))
# THEORY change
# EXPECT change T
(Change(late,penetration,fixed) & HasFruit(penetration,arhatship) & HasFruit(fixed,arhatship))
# THEORY formation
# EXPECT formation T
(Practised(habituation,gentle) & Strengthens(training,gentle) & Strengthens(beyond,gentle) & -SlightEffortSuffices(gentle))
# THEORY new_disposition_already_habituated
# EXPECT new_disposition_already_habituated F
(Reason(fixed,habituation) & Practised(habituation,fixed))
```

```nltk-valuation
contrary => contrary
fixed => fixed
release => release
uninterrupted => uninterrupted
nine => nine
habituation => habituation
lapse => lapse
returning => returning
death => death
arhatship => arhatship
late => late
penetration => penetration
gentle => gentle
training => training
beyond => beyond
Fallen => {lapse}
Dies => {death}
Does => {(lapse,permitted)}
Forbidden => {(arhatship,contrary)}
Before => {(lapse,returning),(returning,death),(lapse,death)}
Regained => {(returning,arhatship)}
Change => {(late,penetration,fixed)}
HasFruit => {(penetration,arhatship),(fixed,arhatship)}
Count => {(fixed,release,nine),(fixed,uninterrupted,nine)}
Reason => {(fixed,habituation)}
Practised => {(habituation,gentle)}
Strengthens => {(training,gentle),(beyond,gentle)}
SlightEffortSuffices => {}
```

## 9. Interpretive Note

**Organon reading.** What can still be generated beyond
the End? In [6.50](VAK_6.50.md) we asked which Knowing can
follow Knowing of exhaustion. Here we can ask how the
practitioner acquires the very disposition by which that
succession is determined. The Path beyond training has
itself helped form the faculties on which it operates.

There is a precise limit to this reading. The comparison
with attaining arhatship licenses the count of Paths.
It does not give the arhat another fruit, identify a new
*manas*, or put the nine pairs into the instant immediately
following Knowing of exhaustion.

## 10. OWL++ Seed

```text
Class: FallenFromFruit
  SanskritLabel: phalabhraṣṭa
Class: IncompatibleAction
  SanskritLabel: phalaviruddhā kriyā
Class: ChangeOfFaculties
  SanskritLabel: indriyasaṃcāra
Class: GentleDisposition
  SanskritLabel: mṛdvindriyagotra
Class: ImmovableDisposition
  SanskritLabel: akopyagotra
Class: LongHabituation
  SanskritLabel: atisevana

ObjectProperty: excludesDuringLapse
ObjectProperty: madeFirmBy
ObjectProperty: enters
ObjectProperty: requires

FallenFromFruit excludesDuringLapse Death
FallenFromFruit excludesDuringLapse IncompatibleAction
GentleDisposition madeFirmBy PathOfTraining
GentleDisposition madeFirmBy PathBeyondTraining
FifthArhatChangingFaculties enters ImmovableDisposition
EntryIntoImmovability requires NineUninterruptedPaths
EntryIntoImmovability requires NineLiberationPaths

KārikāRule: On the supposition of a fall, neither death nor incompatible conduct occurs during it.
BhāṣyaRule: Both Paths have made the gentle disposition firm, so a slight effort cannot change it.
ProjectRule: The fruit can remain the same while the faculties of its possessor change.
```
