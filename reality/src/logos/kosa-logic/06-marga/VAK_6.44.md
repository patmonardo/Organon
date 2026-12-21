# VAK_6.44 — The Diamond-Like Final Uninterrupted Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
आभवाग्राष्टभागक्षिदर्हत्त्वे प्रतिपन्नकः ।
नवमस्याप्यानन्तर्यपथे वज्रोपमश्च सः ॥ ६.४४ ॥
```

## 2. Sanskrit (IAST)

```text
ā-bhavāgrāṣṭa-bhāga-kṣid arhattve pratipannakaḥ |
navamasyāpy ānantarya-pathe vajropamaś ca saḥ || 6.44 ||
```

The non-returner remains the subject until the last *saḥ*. There the commentary
changes from naming a practitioner to naming a Path.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1092–1093.
Compare [Pradhan, pp. 364–365](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=192) and [Gokhale, p. 94, VI.45](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The standalone *pratipannakaḥ* agrees with Pradhan and the prose against
*pratipakṣakaḥ* in the running quotation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **ā-bhavāgra-** | compound prefix with inclusive limit | extending up to the summit of existence |
| **aṣṭa-bhāga-kṣit** | masculine nominative singular agent compound | one who destroys eight portions or grades |
| **arhattve** | neuter locative singular | toward or with respect to arhatship |
| **pratipannakaḥ** | masculine nominative singular | one proceeding, a candidate |
| **navamasya api** | genitive singular plus particle | even [on the Path against] the ninth grade |
| **ānantarya-pathe** | masculine locative singular | on the uninterrupted Path |
| **vajra-upamaḥ** | masculine nominative singular | comparable to a diamond |
| **ca saḥ** | conjunction plus pronoun | and that Path |

```text
# tokens: ā-bhavāgra-aṣṭa-bhāga-kṣit arhattve pratipannakaḥ navamasya api ānantarya-pathe vajra-upamaḥ ca saḥ
```

## 4. Grammar

*Ā-* supplies the inclusive upper limit. Before *arhattve*, final *-t* in
*-kṣit* is voiced to *-d*. The first locative gives the goal, the second the
occasion. *Api* extends *pratipannakaḥ* into the last uninterrupted Path. The
genitive *navamasya* requires *prakārasya* from the prose. The last *saḥ* is
resolved by *sa cānantaryamārgaḥ*.

```nltk-fcfg
% start S
# tokens: ā-bhavāgra-aṣṭa-bhāga-kṣit arhattve pratipannakaḥ navamasya api ānantarya-pathe vajra-upamaḥ ca saḥ
S[SEM=<(?approach & ?extension & ?name)>] -> APPROACH[SEM=?approach] EXTENSION[SEM=?extension] NAME[SEM=?name]
APPROACH[SEM=<?candidate(?goal)(?cut)>] -> CUT[CASE=nom,NUM=?n,SEM=?cut] GOAL[CASE=loc,NUM=sg,SEM=?goal] CANDIDATE[CASE=nom,NUM=?n,SEM=?candidate]
EXTENSION[SEM=<?path(?ninth)>] -> NINTH[CASE=gen,NUM=sg,SEM=?ninth] EVEN PATH[CASE=loc,NUM=sg,SEM=?path]
NAME[SEM=<?diamond(?that)>] -> DIAMOND[CASE=nom,NUM=?n,SEM=?diamond] AND THAT[CASE=nom,NUM=?n,SEM=?that]
CUT[CASE=nom,NUM=sg,SEM=<througheight>] -> 'ā-bhavāgra-aṣṭa-bhāga-kṣit'
GOAL[CASE=loc,NUM=sg,SEM=<arhatship>] -> 'arhattve'
CANDIDATE[CASE=nom,NUM=sg,SEM=<\x y.Candidate(y,x)>] -> 'pratipannakaḥ'
NINTH[CASE=gen,NUM=sg,SEM=<ninth>] -> 'navamasya'
EVEN -> 'api'
PATH[CASE=loc,NUM=sg,SEM=<\x.CandidateAt(x,arhatship)>] -> 'ānantarya-pathe'
DIAMOND[CASE=nom,NUM=sg,SEM=<\x.Diamond(x)>] -> 'vajra-upamaḥ'
AND -> 'ca'
THAT[CASE=nom,NUM=sg,SEM=<finalpath>] -> 'saḥ'
```

```nltk-dep
'pratipannakaḥ' -> 'ā-bhavāgra-aṣṭa-bhāga-kṣit' | 'arhattve' | 'ānantarya-pathe' | 'vajra-upamaḥ'
'ānantarya-pathe' -> 'navamasya'
'navamasya' -> 'api'
'vajra-upamaḥ' -> 'ca' | 'saḥ'
```

## 5. Translation

### Literal Translation

> One destroying portions up through eight at the summit of existence is
> proceeding toward arhatship, even on the uninterrupted Path of the ninth. And
> that Path is diamond-like.

### Bhāṣya-informed study translation

> From the first abandonment in the first dhyāna through the eighth at the
> summit of existence, the non-returner proceeds toward arhatship. Even on the
> uninterrupted Path that abandons the ninth, the practitioner is still a
> candidate. That Path is the diamond-like concentration.

## 6. Philosophical Translation

The last act has the narrowest actual object and the widest power. The strongest
uninterrupted Path can break every latent tendency. Most have already been
broken. Repeating their destruction would make the history of Cultivation
unintelligible.

## 7. Technical Vocabulary

**`Arhattva-pratipannaka` — candidate for arhatship**

The **candidate for arhatship** is the non-returner actively traversing the
final cultivation course. The Bhāṣya makes its span explicit:

```text
first higher-realm cultivation grade abandoned
    → arhatship-candidacy begins
    → progressive abandonment through higher levels
    → eight bhavāgra grades abandoned
    → final ninth-grade uninterrupted Path
    → candidacy continues
```

Candidate-status is determined by the active End of the course, not only by
immediate proximity to completion.

**`Bhavāgra-navamaprakāra` — the ninth summit grade**

The final cultivation-removable grade at the summit of existence is the last
obstruction before arhatship. Its uninterrupted Path performs the final
abandonment, but arhat fruit arises only with the immediately following
liberation Path described in VAK 6.45.

**`Vajropama-samādhi` — diamond-like concentration**

The final uninterrupted Path is called **diamond-like concentration** because it
can break every latent afflictive tendency. The Bhāṣya identifies it as the
strongest of all uninterrupted Paths:

```text
maximal uninterrupted-Path strength
    → capacity adequate to every anuśaya
    → vajropama, diamond-like
```

The diamond image marks irresistible counteractive capacity rather than
decorative hardness or mere chronological finality.

**`Bhinatti / bhettuṃ samarthaḥ` — present breaking and capacity**

Vasubandhu carefully distinguishes what this Path destroys now from what it is
capable of destroying:

```text
actual present target:
    last remaining bhavāgra grade

intrinsic counteractive range:
    every anuśaya
```

Calling it capable of breaking all *anuśayas* does not restore already abandoned
afflictions in order to destroy them again. Universal competence is manifested
through the exact task that remains.

**`Ānantarya / vimukti-mārga` — uninterrupted and liberation Paths**

The final transition preserves the structure established earlier:

```text
ānantarya-mārga
    destroys the final obstruction

vimukti-mārga
    possesses the resulting freedom
```

Maximal Path-power does not collapse action and fruit into one moment.

**`Jñāna-ākāra-ālambana-bheda` — variants by Knowing, aspect, and Support**

The Bhāṣya reports differentiations of diamond-like concentrations by Support,
Knowing aspect, meditative ground, lineage, and faculty. On the preliminary
ground, eight configurations concern suffering and origin, eight cessation and
Path through Dharma-Knowing, thirty-two cessation through Anvaya-Knowing across
eight grounds, and four Path through Anvaya-Knowing: **8 + 8 + 32 + 4 = 52**. An
attributed alternative that treats each ground's counteractive Path separately
adds twenty-eight, yielding eighty. For the three lower formless Essences the
running source gives **28, 24, 20** under the first account and **40, 32, 24**
under the alternative. Further differences follow from lineage and faculty.

The arithmetic is a fine scholastic analysis rather than the minimal doctrinal
core. Its important implication is functional:

```text
many cognitive and meditative configurations
    + same final counteractive function
    → one class: DiamondLikePath
```

## 8. Logical Determination

Quantify over two representative tendencies, one previously broken and the last
remaining one. The same domain tests capacity and present action. The candidate
at this ninth uninterrupted Path has yet to attain the fruit.

```nltk-sem
approach : Candidate(througheight,arhatship)
extension : CandidateAt(ninth,arhatship)
name : Diamond(finalpath)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Candidate(througheight,arhatship) & CandidateAt(ninth,arhatship) & Diamond(finalpath))
# THEORY power
# EXPECT power T
(all x.(Tendency(x) -> CanBreak(finalpath,x)))
# THEORY act
# EXPECT act F
(all x.(Tendency(x) -> BreaksNow(finalpath,x)))
# THEORY last
# EXPECT last T
(BreaksNow(finalpath,last) & -BreaksNow(finalpath,earlier) & -FruitAt(ninth))
```

```nltk-valuation
througheight => througheight
arhatship => arhatship
ninth => ninth
finalpath => finalpath
last => last
earlier => earlier
Candidate => {(througheight,arhatship)}
CandidateAt => {(ninth,arhatship)}
Diamond => {finalpath}
Tendency => {earlier,last}
CanBreak => {(finalpath,earlier),(finalpath,last)}
BreaksNow => {(finalpath,last)}
FruitAt => {}
```

## 9. Interpretive Note

Read back to 6.33. The mildest remaining fault calls for the most intense Path.
What that Path takes as Support in Knowing must still be distinguished from what
it removes. The next verse takes up the fruit.

## 10. OWL++ Seed

```text
Class: NonReturner
Class: CandidateForArhatship
  SanskritLabel: arhattvapratipannaka
Class: SummitOfExistence
  SanskritLabel: bhavāgra
Class: FinalCultivationGrade
Class: FinalUninterruptedPath
Class: DiamondLikeConcentration
  SanskritLabel: vajropamasamādhi
Class: ArhatFruit
Class: UniversalCounteractiveCapacity

ObjectProperty: progressesToward
ObjectProperty: hasAbandonedThrough
ObjectProperty: targets
ObjectProperty: actuallyDestroys
ObjectProperty: capableOfDestroying
ObjectProperty: strongestAmong
ObjectProperty: followedBy
ObjectProperty: establishes

CandidateForArhatship progressesToward ArhatFruit
CandidateForArhatship hasAbandonedThrough EighthBhavagraGrade
FinalUninterruptedPath targets FinalCultivationGrade
FinalUninterruptedPath actuallyDestroys FinalCultivationGrade
FinalUninterruptedPath capableOfDestroying EveryAnusaya
FinalUninterruptedPath strongestAmong AllUninterruptedPaths
FinalUninterruptedPath followedBy FinalLiberationPath
FinalLiberationPath establishes ArhatFruit

KārikāRule: The final ninth-grade uninterrupted Path is diamond-like.
BhāṣyaRule: Diamond-like concentration is capable of breaking every latent affliction but presently destroys only the final remainder.
BhāṣyaRule: Arhat fruit follows only with the next liberation Path.
```
