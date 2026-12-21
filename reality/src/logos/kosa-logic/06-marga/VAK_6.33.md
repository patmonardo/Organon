# VAK_6.33 — Nine Grades of Fault and Opposing Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
नवप्रकारा दोषा हि भूमौ भूमौ तथा गुणाः ।
मृदुमध्याधिमात्राणां पुनर्मृद्वादिभेदतः ॥ ६.३३ ॥
```

## 2. Sanskrit (IAST)

```text
nava-prakārā doṣā hi bhūmau bhūmau tathā guṇāḥ |
mṛdu-madhyādhimātrāṇāṃ punar mṛdv-ādi-bhedataḥ || 6.33 ||
```

What can the gradual practitioner do beyond the fruit of 6.32? Before counting
further attainments the commentary orders the work still to be done on each
ground.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1070–1071.
Compare [Pradhan, pp. 355](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=187) and [Gokhale, p. 94, VI.34](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `nava-prakārāḥ` | masculine nominative plural | having nine modes or grades |
| `doṣāḥ` | masculine nominative plural | faults; here, afflictive factors to be abandoned |
| `hi` | indeclinable | for, indeed; introduces the explanatory ground |
| `bhūmau bhūmau` | feminine locative singular repeated distributively | in each ground or level |
| `tathā` | indeclinable | likewise, in the same manner |
| `guṇāḥ` | masculine nominative plural | qualities; the opposing Path-factors |
| `mṛdu-madhya-adhimātrāṇām` | genitive plural compound | of the mild, medium, and strong grades |
| `punaḥ` | indeclinable | again; marks recursive subdivision |
| `mṛdu-ādi-bhedataḥ` | masculine ablative singular compound | because of differentiation beginning with mild |

```text
# tokens: nava-prakārāḥ doṣāḥ hi bhūmau bhūmau tathā guṇāḥ mṛdu-madhya-adhimātrāṇām punaḥ mṛdu-ādi-bhedataḥ
```

## 4. Grammar

The repeated locative singular *bhūmau bhūmau* distributes the judgment over
grounds. *Tathā* carries the first predicate across to *guṇāḥ*. The genitive
plural supplies what is divided, *punaḥ* repeats the division and *-taḥ* gives
the reason for nine. The initial agreement variable links the predicate to
*doṣāḥ*.

```nltk-fcfg
% start S
# tokens: nava-prakārāḥ doṣāḥ hi bhūmau bhūmau tathā guṇāḥ mṛdu-madhya-adhimātrāṇām punaḥ mṛdu-ādi-bhedataḥ
S[SEM=<(?first & ?second & ?reason)>] -> FIRST[SEM=?first] SECOND[SEM=?second] REASON[SEM=?reason]
FIRST[SEM=<?nine(?fault)>] -> NINE[CASE=nom,NUM=?n,SEM=?nine] FAULT[CASE=nom,NUM=?n,SEM=?fault] HI PLACE[CASE=loc,NUM=sg] PLACE[CASE=loc,NUM=sg]
SECOND[SEM=<?like(?quality)>] -> LIKE[SEM=?like] QUALITY[CASE=nom,NUM=pl,SEM=?quality]
REASON[SEM=<?why(?three)>] -> THREE[CASE=gen,NUM=pl,SEM=?three] AGAIN WHY[FORM=tas,SEM=?why]
NINE[CASE=nom,NUM=pl,SEM=<\x.Nine(x)>] -> 'nava-prakārāḥ'
FAULT[CASE=nom,NUM=pl,SEM=<faults>] -> 'doṣāḥ'
HI -> 'hi'
PLACE[CASE=loc,NUM=sg] -> 'bhūmau'
LIKE[SEM=<\x.Nine(x)>] -> 'tathā'
QUALITY[CASE=nom,NUM=pl,SEM=<qualities>] -> 'guṇāḥ'
THREE[CASE=gen,NUM=pl,SEM=<grades>] -> 'mṛdu-madhya-adhimātrāṇām'
AGAIN -> 'punaḥ'
WHY[FORM=tas,SEM=<\x.DividedAgain(x)>] -> 'mṛdu-ādi-bhedataḥ'
```

```nltk-dep
'doṣāḥ' -> 'nava-prakārāḥ' | 'hi' | 'bhūmau' | 'guṇāḥ' | 'mṛdu-ādi-bhedataḥ'
'guṇāḥ' -> 'tathā'
'mṛdu-ādi-bhedataḥ' -> 'mṛdu-madhya-adhimātrāṇām' | 'punaḥ'
```

## 5. Translation

### Literal Translation

> For faults are ninefold on each and every ground, and so too the qualities,
> because the mild, medium and intense are each divided again beginning with the
> mild.

### Bhāṣya-informed study translation

> On every ground up to the summit of existence there are nine grades of fault
> and likewise nine of the opposing qualities, the uninterrupted Paths and the
> Paths of liberation. Each of the three grades, mild, medium and intense,
> divides again into mild, medium and intense.

## 6. Philosophical Translation

The same distinction orders both sides. Their orders of efficacy run in opposite
directions. The slightest light suffices to break gross darkness. Only when the
light is strongest can the last subtle darkness disappear.

## 7. Technical Vocabulary

**`Nava-prakāra` — nine grades**

The nine grades result from recursively applying one threefold distinction:

| Primary grade | Internal grades |
|---|---|
| mild (*mṛdu*) | mild-mild, mild-medium, mild-strong |
| medium (*madhya*) | medium-mild, medium-medium, medium-strong |
| strong (*adhimātra*) | strong-mild, strong-medium, strong-strong |

This is an ordered qualitative matrix, not a numerical measurement.

**`Bhūmi` — each ground**

Here **bhūmi** is a ground or level within the graded path-field. The repeated
locative gives distributive force. The Bhāṣya extends the recurrence as far as
the summit of existence (*bhavāgra*).

**`Doṣa` — fault or affliction**

**Doṣa** denotes the fault or afflictive factor to be abandoned. The Bhāṣya
treats the early object as coarse and powerful, while the final residue is mild
but subtle. Magnitude and difficulty of discrimination must therefore be
distinguished.

**`Guṇa` — opposing Path quality**

The Bhāṣya specifies the positive series as the qualities called
**ānantarya-mārga** and **vimukti-mārga**: the uninterrupted Path that effects
abandonment and the liberation Path that possesses the resulting disconnection.
Each pair is graded within the ninefold progression.

**Inverse correspondence — Path grade and fault grade**

The Bhāṣya pairs Path-power and affliction in reverse order:

| Path-grade | Affliction abandoned |
|---|---|
| mild-mild | strong-strong |
| mild-medium | strong-medium |
| mild-strong | strong-mild |
| medium-mild | medium-strong |
| medium-medium | medium-medium |
| medium-strong | medium-mild |
| strong-mild | mild-strong |
| strong-medium | mild-medium |
| strong-strong | mild-mild |

The strongest Path cannot be present at the outset; once it is present, the
strongest affliction cannot remain. The order must therefore be developmental
rather than a direct matching of equal strengths.

**Coarse and subtle — order of removal**

Vasubandhu compares the process to cleaning cloth: coarse dirt is removed before
subtle dirt. He also compares it to illumination: slight light dispels coarse
darkness, while stronger light is required to eliminate subtle darkness. The
final task is difficult not because its affliction is greater, but because its
residue is finer.

The closing comparison adds a small measure of *trivṛt* drawing out long
accumulated bodily faults and a momentary small lamp dispelling vast darkness.
The running wording `trivṛtkarṣavat ... opaghātavacya` is damaged, so the
medicinal image remains a provisional construal, distinct from the two earlier
analogies.

**Bright and dark dharmas — causal asymmetry**

The Bhāṣya says that bright or wholesome dharmas are powerful whereas dark or
unwholesome dharmas are weak. This explains why even a momentary mild Noble Path
can uproot a strong affliction reinforced throughout beginningless saṃsāra. How
can the power of a moment of the Path exceed that of an affliction reinforced
for so long? The comparison requires a measure of efficacy distinct from
duration.

## 8. Logical Determination

Read the two ninefold series on an arbitrary single ground. `Opposes` takes Path
grade first and fault grade second. The prose supplies this relation. Only the
middle pair coincides.

```nltk-sem
first : Nine(faults)
second : Nine(qualities)
reason : DividedAgain(grades)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Nine(faults) & Nine(qualities) & DividedAgain(grades))
# THEORY inverse
# EXPECT inverse T
(Opposes(lowlow,highhigh) & Opposes(highhigh,lowlow))
# THEORY same
# EXPECT same F
(Opposes(highhigh,highhigh) & Opposes(lowlow,lowlow))
```

```nltk-valuation
faults => faults
qualities => qualities
grades => grades
lowlow => lowlow
highhigh => highhigh
Nine => {faults,qualities}
DividedAgain => {grades}
Opposes => {(lowlow,highhigh),(lowmid,highmid),(lowhigh,highlow),(midlow,midhigh),(midmid,midmid),(midhigh,midlow),(highlow,lowhigh),(highmid,lowmid),(highhigh,lowlow)}
```

## 9. Interpretive Note

The verse establishes the division. The Bhāṣya specifies what opposes what. Keep
both claims distinct when reading the last ninth in 6.44.

## 10. OWL++ Seed

```text
Class: Ground
  SanskritLabel: bhūmi
Class: NinefoldGrade
Class: PrimaryGrade
Class: InternalGrade
Class: MildGrade
  SanskritLabel: mṛdu
Class: MediumGrade
  SanskritLabel: madhya
Class: StrongGrade
  SanskritLabel: adhimātra
Class: Fault
  SanskritLabel: doṣa
Class: PathQuality
  SanskritLabel: guṇa
Class: UninterruptedPath
  SanskritLabel: ānantaryamārga
Class: LiberationPath
  SanskritLabel: vimuktimārga
Class: CoarseResidue
Class: SubtleResidue

ObjectProperty: occursInGround
ObjectProperty: hasPrimaryGrade
ObjectProperty: hasInternalGrade
ObjectProperty: opposes
ObjectProperty: abandons
ObjectProperty: revealsNext
ObjectProperty: strongerThan
ObjectProperty: subtlerThan

Fault occursInGround Ground
PathQuality occursInGround Ground
NinefoldGrade hasPrimaryGrade PrimaryGrade
NinefoldGrade hasInternalGrade InternalGrade
PathQuality opposes Fault
UninterruptedPath abandons Fault
LiberationPath revealsNext SubtleResidue

KārikāRule: EveryGround has nine grades of Fault and nine grades of PathQuality.
BhāṣyaRule: Path grades and fault grades are paired in inverse order.
BhāṣyaRule: Increasing Path strength removes increasingly subtle residual faults.
```
