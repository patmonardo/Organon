# VAK_6.49 — Mundane Paths and Comparative Aspects

## 1. Sanskrit (Devanāgarī)

```sanskrit
विमुक्त्यानन्तर्यपथा लौकिकास्तु यथाक्रमम् ।
शान्ताद्युदाराद्याकाराः उत्तराधरगोचराः ॥ ६.४९ ॥
```

## 2. Sanskrit (IAST)

```text
vimuktyānantaryapathā laukikās tu yathākramam |
śāntādyudārādyākārāḥ uttarādharagocarāḥ || 6.49 ||
```

The verse names liberation first. Its order governs how to read the
three pairs. The uninterrupted Path still precedes the liberation Path
in the course of abandonment.

The study follows `vakobhau.txt`, lines 1102–1103, retaining the pause
after *-ākārāḥ* as in [Pradhan, p. 368](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=194).
The running quotation at [368|12] has *uktara-*. Read *uttara-* with
the standalone verse, Pradhan, [Gokhale, p. 94, VI.50](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
and the prose *uttarāṃ bhūmim*. The [Bhāṣya study](VAK_6.49_bhasya.md#2-continuous-sanskrit)
retains the transcription.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **vimukti-ānantarya-pathāḥ** | masculine nominative plural compound | Paths of liberation and uninterrupted Paths, in that order |
| **laukikāḥ** | masculine nominative plural adjective | mundane, qualifying both |
| **tu** | adversative particle | shifts from the supramundane Paths of 6.48 |
| **yathā-kramam** | indeclinable | respectively, in the order given |
| **śānta-ādi-udāra-ādi-ākārāḥ** | masculine nominative plural possessive compound | having aspects beginning with peaceful and coarse respectively |
| **uttara-adhara-gocarāḥ** | masculine nominative plural possessive compound | having the higher and lower grounds respectively as fields |

```text
# tokens: vimukti-ānantarya-pathāḥ laukikāḥ tu yathā-kramam śānta-ādi-udāra-ādi-ākārāḥ uttara-adhara-gocarāḥ
```

## 4. Grammar

**One compound names both Paths.** *Vimukti + ānantarya* gives
*vimuktyānantarya-*. *-Pathāḥ* loses the visarga before *l* in
*laukikāḥ*. Before *tu*, *laukikāḥ* becomes *laukikās*. The two
compounds in the second line agree with the plural subject. No finite
verb is expressed. The prose supplies *ākārayanti*, “they regard
[the ground] under an aspect.”

**Two occurrences of ādi.** Read *śānta + ādi* and *udāra + ādi*.
The first *-i* becomes *-y-* before *u*, the second before the *ā*
of *ākāra*. The verse reads *udāra* here. The prose gives
*audārika* for the head of the second series. That gloss warrants
“coarse” in this passage. The grammar keeps the form of the verse.

**One distribution across three pairs.** *Yathākramam* pairs the first
Path with the first series and the first field, the second Path with
the second of each. After explaining the aspects, the prose says
*te punar yathākramam* before quoting the fields. The second use
makes the scope of the first explicit.

```nltk-fcfg
% start S
# tokens: vimukti-ānantarya-pathāḥ laukikāḥ tu yathā-kramam śānta-ādi-udāra-ādi-ākārāḥ uttara-adhara-gocarāḥ
S[SEM=<(?mundane(?p) & ?mundane(?q) & ?order(?p)(?q)(?a)(?b)(?x)(?y))>] -> PATHS[CASE=nom,NUM=?n,GEN=?g,FIRST=?p,SECOND=?q] MUNDANE[CASE=nom,NUM=?n,GEN=?g,SEM=?mundane] BUT[FORCE=contrast] ORDER[SEM=?order] ASPECTS[CASE=nom,NUM=?n,GEN=?g,FIRST=?a,SECOND=?b] FIELDS[CASE=nom,NUM=?n,GEN=?g,FIRST=?x,SECOND=?y]
PATHS[CASE=nom,NUM=pl,GEN=m,FIRST=<liberation>,SECOND=<uninterrupted>] -> 'vimukti-ānantarya-pathāḥ'
MUNDANE[CASE=nom,NUM=pl,GEN=m,SEM=<\p.Mundane(p)>] -> 'laukikāḥ'
BUT[FORCE=contrast] -> 'tu'
ORDER[SEM=<\p q a b x y.(Regards(p,x,a) & Regards(q,y,b))>] -> 'yathā-kramam'
ASPECTS[CASE=nom,NUM=pl,GEN=m,FIRST=<peaceful>,SECOND=<coarse>] -> 'śānta-ādi-udāra-ādi-ākārāḥ'
FIELDS[CASE=nom,NUM=pl,GEN=m,FIRST=<higher>,SECOND=<lower>] -> 'uttara-adhara-gocarāḥ'
```

```nltk-dep
'vimukti-ānantarya-pathāḥ' -> 'laukikāḥ' | 'tu' | 'yathā-kramam'
'yathā-kramam' -> 'śānta-ādi-udāra-ādi-ākārāḥ' | 'uttara-adhara-gocarāḥ'
```

The dependency tree gives the distributive adverb both series as
dependents. The feature grammar opens the compounds internally and
uses their ordered members to construct the two judgments.

## 5. Translation

### Literal Translation

> But the mundane Paths of liberation and uninterrupted [action] have,
> respectively, aspects beginning with the peaceful and the coarse,
> and the higher and lower [grounds] as their fields.

### Bhāṣya-informed study translation

> Mundane liberation Paths take the higher ground as their field and
> regard it under aspects beginning with peacefulness. Mundane
> uninterrupted Paths take the lower ground as their field and regard
> it under aspects beginning with coarseness.

## 6. Philosophical Translation

Can this ground itself provide a way out of it? The uninterrupted
Path regards the lower ground as a thick wall. The liberation Path
regards the higher ground as an exit. An exit always answers a further
question. From what does it afford release?

## 7. Technical Vocabulary

**`Gocara / ākāra` — field and aspect**

*Gocara* names the ground considered. *Ākāra* gives the respect in
which it is considered. The Bhāṣya's accusatives *uttarāṃ bhūmim*
and *adharāṃ bhūmim* name the fields. The forms in *-taḥ*, such as
*śāntataḥ*, express “as peaceful” and so on. Compare the Truths as
Support (*ālambana*) and their aspects at the close of [6.48](VAK_6.48_bhasya.md).

**`Viparyaya` — reversal**

| Uninterrupted Path, lower ground | Reason given for the lower aspect | Liberation Path, higher ground |
|---|---|---|
| *audārika*, coarse | Unpeaceful, requiring greater formative activity | *śānta*, peaceful |
| *duḥkhila*, painful | Lacking excellence, adverse through greater *dauṣṭhulya* or rigidity | *praṇīta*, excellent |
| *sthūlabhittika*, like a thick wall | One cannot get out of the ground by means of that very ground | *niḥsaraṇa*, an exit |

The verse lists the positive series first. The explanation starts
from the difficulties on the lower ground and obtains the positive
series by reversal. *Saṃbhavataḥ* qualifies the higher aspects as
applicable. The list gives the available aspects without requiring
one act of cognition to exhibit all three.

**`Tayaiva` — by that very [ground]**

The instrumental *tayā* resumes *bhūmi*, and *eva* singles it out.
The wall comparison turns on the means of escape. What one must
leave cannot, in this comparison, itself serve as the way out.

## 8. Logical Determination

`Regards(p,g,a)` gives a Path, its relative field and an available
aspect. The grammar derives the two leading aspects. The commentary
adds the other four and pairs the contraries. `Before` records the
order of the Path functions from the preceding discussion.

The final two tests are an Organon application to the adjacent
conquests of [6.48](VAK_6.48.md#7-technical-vocabulary). `ExitFrom(x,y)`
means that x affords an exit from y in the comparison. Hold x fixed
at the first dhyāna and change y. The generalization that an exit
from one ground must provide an exit from itself fails.

```nltk-sem
scope : (Mundane(liberation) & Mundane(uninterrupted))
order : (Regards(liberation,higher,peaceful) & Regards(uninterrupted,lower,coarse))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Mundane(liberation) & Mundane(uninterrupted) & Regards(liberation,higher,peaceful) & Regards(uninterrupted,lower,coarse))
# THEORY sequence
# EXPECT sequence T
(Before(uninterrupted,liberation) & -Before(liberation,uninterrupted))
# THEORY triads
# EXPECT triads T
(Regards(liberation,higher,excellent) & Regards(liberation,higher,exit) & Regards(uninterrupted,lower,painful) & Regards(uninterrupted,lower,wall))
# THEORY reversal
# EXPECT reversal T
(all x y.(Contrary(x,y) -> (Regards(uninterrupted,lower,x) & Regards(liberation,higher,y))))
# THEORY distribution
# EXPECT distribution T
(all p g a.(Regards(p,g,a) -> (((p=liberation) & (g=higher)) | ((p=uninterrupted) & (g=lower)))))
# THEORY adjacent
# EXPECT adjacent T
(ExitFrom(first,desire) & -ExitFrom(first,first) & ExitFrom(second,first))
# THEORY absolute
# EXPECT absolute F
(all x y.(ExitFrom(x,y) -> ExitFrom(x,x)))
```

```nltk-valuation
liberation => liberation
uninterrupted => uninterrupted
higher => higher
lower => lower
peaceful => peaceful
coarse => coarse
excellent => excellent
painful => painful
exit => exit
wall => wall
first => first
second => second
desire => desire
Mundane => {liberation,uninterrupted}
Before => {(uninterrupted,liberation)}
Regards => {(liberation,higher,peaceful),(liberation,higher,excellent),(liberation,higher,exit),(uninterrupted,lower,coarse),(uninterrupted,lower,painful),(uninterrupted,lower,wall)}
Contrary => {(coarse,peaceful),(painful,excellent),(wall,exit)}
ExitFrom => {(first,desire),(second,first)}
```

## 9. Interpretive Note

**The Copular Middle — Sat / Asat.** In the Organon reading, keep
the first dhyāna before us through two judgments.

- The first dhyāna **is** an exit from the Desire Realm.
- The first dhyāna **is not** an exit from the first dhyāna.

The subject remains the same. Even the word “exit” remains. What
changes is the ground from which release is sought. The second judgment
leaves intact the release attained in the first conquest.
Precisely because the first dhyāna has become available, it can now
be considered as the ground to be left behind. In this sense the End
of one movement of the DharmaChakra becomes the beginning of another.

*Sat / Asat* names the project's question about the copula. Neither
word occurs in this verse. The textual basis for this reading is
*tayaiva* together with the reversal of wall and exit. Compare
[6.40](VAK_6.40_bhasya.md#5-translation-and-interpretation), where the
prose explicitly relates *sat* and *asat* to wholesome and unwholesome
action. The comparison here remains within the mundane Path.

## 10. OWL++ Seed

```text
Class: MundaneLiberationPath
Class: MundaneUninterruptedPath
Class: RelativeGround
Class: Aspect
  SanskritLabel: ākāra
Class: CognitiveField
  SanskritLabel: gocara

ObjectProperty: hasCognitiveField
ObjectProperty: apprehendsUnderAspect
ObjectProperty: isContraryOf
ObjectProperty: precedes
ObjectProperty: affordsExitFrom

MundaneUninterruptedPath precedes MundaneLiberationPath
MundaneLiberationPath hasCognitiveField HigherGround
MundaneUninterruptedPath hasCognitiveField LowerGround
MundaneLiberationPath apprehendsUnderAspect PeacefulAspect
MundaneUninterruptedPath apprehendsUnderAspect CoarseAspect
CoarseAspect isContraryOf PeacefulAspect
PainfulAspect isContraryOf ExcellentAspect
WallAspect isContraryOf ExitAspect
FirstDhyana affordsExitFrom DesireRealm
SecondDhyana affordsExitFrom FirstDhyana

KārikāRule: Yathākramam aligns Path, aspect series and cognitive field.
BhāṣyaRule: The higher aspects are given by reversal of the lower ones.
ProjectRule: An exit from a ground is relative to the ground from which release is sought.
```
