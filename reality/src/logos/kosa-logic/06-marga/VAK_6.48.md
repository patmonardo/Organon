# VAK_6.48 — Final Liberation Path and Eight Noble Meditative Grounds

## 1. Sanskrit (Devanāgarī)

```sanskrit
ध्यानात्सामन्तकाद्वान्त्यो मुक्तिमार्गस्त्रिभूजये ।
नोर्ध्वं सामन्तकादार्यैरष्टाभिः स्वोर्ध्वभूजयः ॥ ६.४८ ॥
```

## 2. Sanskrit (IAST)

```text
dhyānāt sāmantakād vāntyo muktimārgas tribhūjaye |
nordhvaṃ sāmantakād āryair aṣṭābhiḥ svordhvabhūjayaḥ || 6.48 ||
```

[6.47](VAK_6.47_bhasya.md#3-continuous-translation) asked whether
**all** the liberation Paths arise from access. The first answer here
turns on *antyaḥ*, “the last.” The second returns to the question of
range left open by the discussion of *anāgamya*.

The reading follows `vakobhau.txt` lines 1100–1101 with joined
*muktimārga-* and external sandhi. Compare
[Pradhan, pp. 367–368](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=193)
and [Gokhale, p. 94, VI.49](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The [running text](VAK_6.48_bhasya.md#2-continuous-sanskrit) has
*vā 'ntyo mukti mārgas* and glosses the expression as *paścimo
vimuktimārgaḥ*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **dhyānāt** | neuter ablative singular | from the dhyāna proper, glossed *maulāt* |
| **sāmantakāt** | neuter ablative singular | from its access concentration |
| **vā** | disjunctive particle | or |
| **antyaḥ** | masculine nominative singular | last in the series |
| **mukti-mārgaḥ** | masculine nominative singular | liberation Path |
| **tri-bhū-jaye** | masculine locative singular | in conquering the three grounds |
| **na** | negative particle | excludes the access alternative above that limit |
| **ūrdhvam** | adverb | above the conquest of the three |
| **sāmantakāt** | neuter ablative singular | from access, repeated under negation |
| **āryaiḥ** | instrumental plural | by noble [attainments], glossed *anāsravaiḥ* |
| **aṣṭābhiḥ** | numeral, instrumental plural | by eight |
| **sva-ūrdhva-bhū-jayaḥ** | masculine nominative singular | conquest of the ground proper to each and of higher grounds |

```text
# tokens: dhyānāt sāmantakāt vā antyaḥ mukti-mārgaḥ tri-bhū-jaye na ūrdhvam sāmantakāt āryaiḥ aṣṭābhiḥ sva-ūrdhva-bhū-jayaḥ
```

## 4. Grammar

**What arises, and from where?** *Antyaḥ* agrees with *mukti-mārgaḥ*.
*Vā + antyaḥ* gives *vāntyaḥ*, then *vāntyo* before *m*. Final
*-ḥ* in *mārgaḥ* gives *-s* before *tri-*. The commentary supplies
*bhavati* with the two ablatives. *Vā* offers alternative origins for
a given last Path. Across practitioners both are possible.

**What does the negative exclude?** *Na + ūrdhvam* gives *nordhvam*.
Repeat “the last liberation Path arises” with the second *sāmantakāt*.
The prose supplies *tribhūmijayād* as the limit after which the
alternative ceases and *maulād eva* as the remaining possibility.
The two occurrences of *sāmantakāt* have the same meaning. The
locative and the adverb put them under different conditions.

**What can be conquered?** *Āryaiḥ* becomes *āryair* before *aṣṭābhiḥ*.
The verse changes from ablative sources of arising to instrumental
means of conquest. *Sva + ūrdhva* gives *svordhva-*.
The prose restores the coordination with *svasyā ūrdhvāyāś ca bhūmeḥ*,
“of its own ground and of a higher one.”

```nltk-fcfg
% start S
# tokens: dhyānāt sāmantakāt vā antyaḥ mukti-mārgaḥ tri-bhū-jaye na ūrdhvam sāmantakāt āryaiḥ aṣṭābhiḥ sva-ūrdhva-bhū-jayaḥ
S[SEM=<(?choice(?path)(?pos)(?three) & ?above(?path)(?pos) & ?range)>] -> ALTERNATIVES[SEM=?choice] SUBJECT[PATH=?path,POS=?pos] LIMIT[CASE=loc,NUM=sg,SEM=?three] EXCLUSION[SEM=?above] CONQUEST[SEM=?range]
ALTERNATIVES[SEM=<?or(?full)(?access)>] -> DHYANA[CASE=abl,NUM=sg,SEM=?full] ACCESS[CASE=abl,NUM=sg,SEM=?access] OR[SEM=?or]
SUBJECT[PATH=?kind,POS=?last] -> LAST[CASE=nom,NUM=?n,GEN=?g,SEM=?last] PATH[CASE=nom,NUM=?n,GEN=?g,SEM=?kind]
EXCLUSION[SEM=<?no(?upper)(?access)>] -> NEG[SEM=?no] ABOVE[SEM=?upper] ACCESS[CASE=abl,NUM=sg,SEM=?access]
CONQUEST[SEM=<(?count(?class) & ?win(?class))>] -> NOBLE[CASE=ins,NUM=pl,SEM=?class] EIGHT[CASE=ins,NUM=pl,SEM=?count] WIN[CASE=nom,NUM=sg,SEM=?win]
DHYANA[CASE=abl,NUM=sg,SEM=<fundamental>] -> 'dhyānāt'
ACCESS[CASE=abl,NUM=sg,SEM=<access>] -> 'sāmantakāt'
OR[SEM=<\x y p t g.(CanArise(p,t,g,x) & CanArise(p,t,g,y))>] -> 'vā'
LAST[CASE=nom,NUM=sg,GEN=m,SEM=<last>] -> 'antyaḥ'
PATH[CASE=nom,NUM=sg,GEN=m,SEM=<liberation>] -> 'mukti-mārgaḥ'
LIMIT[CASE=loc,NUM=sg,SEM=<three>] -> 'tri-bhū-jaye'
NEG[SEM=<\g x p t.-CanArise(p,t,g,x)>] -> 'na'
ABOVE[SEM=<above>] -> 'ūrdhvam'
NOBLE[CASE=ins,NUM=pl,SEM=<noble>] -> 'āryaiḥ'
EIGHT[CASE=ins,NUM=pl,SEM=<\x.Count(x,eight)>] -> 'aṣṭābhiḥ'
WIN[CASE=nom,NUM=sg,SEM=<\x.all y.(Member(y,x) -> (Range(y,own) & Range(y,higher)))>] -> 'sva-ūrdhva-bhū-jayaḥ'
```

```nltk-dep
'mukti-mārgaḥ' -> 'dhyānāt' | 'antyaḥ' | 'tri-bhū-jaye' | 'na' | 'sva-ūrdhva-bhū-jayaḥ'
'dhyānāt' -> 'sāmantakāt' | 'vā'
'na' -> 'ūrdhvam' | 'sāmantakāt'
'sva-ūrdhva-bhū-jayaḥ' -> 'āryaiḥ'
'āryaiḥ' -> 'aṣṭābhiḥ'
```

## 5. Translation

### Literal Translation

> In conquering three grounds the last liberation Path [arises] from
> dhyāna or from access. Above [the three it does] not [arise] from
> access. By the eight noble [attainments there is] conquest of their
> own and higher grounds.

### Bhāṣya-informed study translation

> In gaining dispassion from the Desire Realm, the first dhyāna or
> the second, the last liberation Path can arise from the fundamental
> dhyāna or its access concentration. Above these three it cannot arise
> from access. Each of the eight noble meditative grounds enables
> dispassion from its own and higher grounds.

## 6. Philosophical Translation

Two practitioners may complete the same work of liberation while
differing in their capacity to enter the dhyāna proper. For one the
last Path can arise in the concentration already reached. For another
it can arise in the concentration entered at that very transition.
What makes each Path the last is the work it completes.

## 7. Technical Vocabulary

**`Tribhūjaya / triṣu dhyāneṣu` — two ways of counting three**

Count from what is left behind and the third ground is the second
dhyāna. Count the dhyānas whose access and fundamental concentrations
are compared and the third is the third dhyāna.

| Ground from which dispassion is gained | Last liberation Path may arise from |
|---|---|
| Desire Realm | Access to the first dhyāna or the first dhyāna proper |
| First dhyāna | Access to the second dhyāna or the second dhyāna proper |
| Second dhyāna | Access to the third dhyāna or the third dhyāna proper |

**`Indriyabheda / upekṣendriyasāmānya` — difference and commonality of faculty**

For these three dhyānas the faculty differs between access and the
fundamental attainment. The commentary says *kaścit*, “someone.”
A change of faculty can be difficult enough to prevent entry into
the dhyāna proper. Above the three the faculty of equanimity is
common to both. The last liberation Path then arises from the
fundamental attainment alone. The context remains the conquest of
a lower ground through access introduced in 6.47.

**`Āryair aṣṭābhiḥ` — which eight?**

| What is counted | Common members | Eighth member |
|---|---|---|
| Eight rebirth grounds above the Desire Realm | Four dhyānas and the first three formless grounds | Summit of existence |
| Eight noble meditative grounds additional to *anāgamya* | Four dhyānas and the first three formless grounds | Intermediate dhyāna |

The prose names the groups. [8.05](../08-samapatti/VAK_8.05.md)
explains why the summit has no uncontaminated mode. The summit can
still be a ground **from which** dispassion is gained. Lower grounds
are excluded here because dispassion from them has already been gained.

**`Satyālambana / satyākāra` — Support and aspect**

Both supramundane Path functions take the Truths as Support and
therefore proceed under the aspects of the Truths. That causal
connection is explicit in *satyālambanatvāt*. The reason given
for excluding lower grounds is separately *vītarāgatvāt*.

## 8. Logical Determination

`CanArise` records an available origin for the last liberation Path.
The conjunction of two possibilities translates *vā* at the level
of what can happen across cases. A single occurrence has one origin.
The verse excludes access above the three. The commentary explicitly
affirms the fundamental attainment there.

`Range` gives directions relative to each noble ground. The tests
check the actual members behind the two counts of eight. The model
keeps the question of what a Path takes as Support independent of
the question of its meditative ground.

```nltk-sem
choice : (CanArise(liberation,last,three,fundamental) & CanArise(liberation,last,three,access))
limit : -CanArise(liberation,last,above,access)
range : (Count(noble,eight) & (all y.(Member(y,noble) -> (Range(y,own) & Range(y,higher)))))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CanArise(liberation,last,three,fundamental) & CanArise(liberation,last,three,access) & -CanArise(liberation,last,above,access) & Count(noble,eight) & (all y.(Member(y,noble) -> (Range(y,own) & Range(y,higher)))))
# THEORY above_three
# EXPECT above_three T
(CanArise(liberation,last,above,fundamental) & SharedFaculty(above,equanimity))
# THEORY same_eight
# EXPECT same_eight F
(all x.(Member(x,noble) <-> Member(x,rebirth)))
# THEORY lower
# EXPECT lower T
(all x.(Member(x,noble) -> (AlreadyFree(x,lower) & -Range(x,lower))))
# THEORY truths
# EXPECT truths T
(all x.(Supramundane(x) -> (TakesAsSupport(x,truths) & TruthAspects(x))))
```

```nltk-valuation
liberation => liberation
last => last
three => three
above => above
fundamental => fundamental
access => access
noble => noble
eight => eight
rebirth => rebirth
own => own
higher => higher
lower => lower
equanimity => equanimity
truths => truths
CanArise => {(liberation,last,three,fundamental),(liberation,last,three,access),(liberation,last,above,fundamental)}
SharedFaculty => {(above,equanimity)}
Count => {(noble,eight),(rebirth,eight)}
Member => {(first,rebirth),(second,rebirth),(third,rebirth),(fourth,rebirth),(space,rebirth),(consciousness,rebirth),(nothingness,rebirth),(summit,rebirth),(first,noble),(second,noble),(third,noble),(fourth,noble),(space,noble),(consciousness,noble),(nothingness,noble),(intermediate,noble)}
Range => {(first,own),(first,higher),(second,own),(second,higher),(third,own),(third,higher),(fourth,own),(fourth,higher),(space,own),(space,higher),(consciousness,own),(consciousness,higher),(nothingness,own),(nothingness,higher),(intermediate,own),(intermediate,higher)}
AlreadyFree => {(first,lower),(second,lower),(third,lower),(fourth,lower),(space,lower),(consciousness,lower),(nothingness,lower),(intermediate,lower)}
Supramundane => {uninterrupted,liberation}
TakesAsSupport => {(uninterrupted,truths),(liberation,truths)}
TruthAspects => {uninterrupted,liberation}
```

## 9. Interpretive Note

In 6.47 the same ground could sustain a Path reaching many grounds.
Here the converse question becomes concrete. Can a Path with the
same function arise on different grounds? At the last moment of
each of the first three conquests the answer is yes.

For the Organon reading of the Copular Middle, consider the first
dhyāna. It can be the concentration in which one completes dispassion
from the Desire Realm. In the next conquest it is itself the ground
from which dispassion is gained. The name stays the same while its
place in the judgment changes. And when we ask what a supramundane
Path takes as Support, the answer is the Truths. The name of a
dhyāna alone answers none of these questions unambiguously.

## 10. OWL++ Seed

```text
Class: LastLiberationPath
Class: AccessConcentration
  SanskritLabel: sāmantaka
Class: FundamentalConcentration
  SanskritLabel: maula
Class: FirstThreeConquests
Class: HigherConquests
Class: NobleMeditativeGround
Class: SupramundanePath

ObjectProperty: permitsOriginOfLastPath
ObjectProperty: enablesDispassionFrom
ObjectProperty: takesAsSupport
ObjectProperty: proceedsUnder

FirstThreeConquests permitsOriginOfLastPath AccessConcentration
FirstThreeConquests permitsOriginOfLastPath FundamentalConcentration
HigherConquests permitsOriginOfLastPath FundamentalConcentration
NobleMeditativeGround enablesDispassionFrom OwnGround
NobleMeditativeGround enablesDispassionFrom HigherGround
SupramundanePath takesAsSupport Truths
SupramundanePath proceedsUnder TruthAspects

KārikāRule: Above the three conquests the last liberation Path cannot arise from access.
BhāṣyaRule: Lower grounds are excluded because dispassion from them is already attained.
ProjectRule: A ground can be the origin of one Path and the ground conquered in another case.
```
