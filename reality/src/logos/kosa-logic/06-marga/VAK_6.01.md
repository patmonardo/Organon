# VAK_6.01 — Abandonment Already Taught; Status of the Two Paths

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्लेशप्रहाणमाख्यातं सत्यदर्शनभावनात् ।
द्विविधो भावनामार्गो दर्शनाख्यस्त्वनास्रवः ॥ ६.१ ॥
```

## 2. Sanskrit (IAST)

```text
kleśa-prahāṇam ākhyātaṃ satya-darśana-bhāvanāt |
dvividho bhāvanā-mārgo darśanākhyas tv anāsravaḥ || 6.1 ||
```

The [Bhāṣya](VAK_6.01_bhasya.md#2-continuous-sanskrit) puts a question
between the two halves of this verse. Having distinguished the afflictions
according to how they are abandoned, what can we say of the two Paths
themselves? Are they with influx or without influx?

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kleśa-prahāṇam` | nominative singular neuter compound | abandonment of the afflictions |
| `ākhyātam` | nominative singular neuter past passive participle of `ā-√khyā` | has been declared or explained |
| `satya-darśana-bhāvanāt` | ablative singular compound | through seeing the truths and through cultivation |
| `dvividhaḥ` | nominative singular masculine | twofold |
| `bhāvanā-mārgaḥ` | nominative singular masculine | Path of Cultivation |
| `darśana-ākhyaḥ` | nominative singular masculine | the Path called Seeing |
| `tu` | contrastive particle | but, whereas |
| `anāsravaḥ` | nominative singular masculine | without influx, uncontaminated |

Read *kleśa-prahāṇam ākhyātam* with the running text [327|04]. The
separate kārikā in `vakobhau.txt` has *kleśaprahāṇāmākhyātaṃ*. Conversely,
the separate kārikā preserves the long *ā* of *darśanākhya-* where the
running text [327|07] reads *darśanakhya-*. The analysis below gives the
words before external sandhi.

```text
# tokens: kleśa-prahāṇam ākhyātam satya-darśana-bhāvanāt dvividhaḥ bhāvanā-mārgaḥ darśana-ākhyaḥ tu anāsravaḥ
```

## 4. Grammar

**What has already been taught?** The Bhāṣya opens with *uktam*, “it has
been said.” Then *tad api ca*, “and that too,” leads into the verse.
Expand *kleśa-prahāṇam* as *kleśānāṃ
prahāṇam*, “abandonment of the afflictions.” The participle *ākhyātam*
agrees with neuter singular *prahāṇam*. Its final *-m* appears as *-ṃ*
before *satya-*. The afflictions enter here inside the compound.

**By what means?** Read *satya-darśana* together. The next question at
[327|11] takes it up as *satya-darśanāt*, “through seeing the truths.”
Here the single ablative ending of *satya-darśana-bhāvanāt* governs the
pair taken together. Compare *-bhāvanāt* here with *bhāvanā-* in
*bhāvanā-mārgaḥ*. In the latter, *mārgaḥ* carries the inflection.
The Bhāṣya unpacks the pair distributively in
*darśana-heyāḥ bhāvanā-heyāḥ ca kleśāḥ*, “afflictions to be abandoned
through Seeing and those to be abandoned through Cultivation.” Compare the
explicit instrumental dual *dṛg-bhāvanābhyām* in [5.06](../05-anusaya/VAK_5.06.md#4-grammar).

**Where does the subject change?** Resolve the prose *tāv idānīṃ* as
*tau idānīm*, “now those two.” Plural *kleśāḥ* gives way to masculine
dual *darśana-bhāvanā-mārgau*. The alternatives *anāsravau* and *sāsravau*
agree with *mārgau*. Impersonal *vaktavyam*, “it must be said,” introduces
the issue marked by *kim* and closed by *iti*. The answer reverses the
order and gives each Path its own singular predicate.

| Verse in sandhi | Restore | Predication |
|---|---|---|
| *dvividho bhāvanā-mārgo* | *dvividhaḥ bhāvanā-mārgaḥ* | Twofold is the Path of Cultivation. |
| *darśanākhyas tv anāsravaḥ* | *darśana-ākhyaḥ [mārgaḥ] tu anāsravaḥ* | The [Path] named Seeing, however, is without influx. |

Both *-o* endings in the first row restore to *-aḥ* before the voiced
consonants *bh* and *d*. In *darśana + ākhyaḥ* the two vowels coalesce
to *ā*. Before *tu* the ending *-aḥ* becomes *-as*, then *tu* becomes
*tv* before *anāsravaḥ*.
Supply *mārgaḥ* only in interpretation. The chart reads eight tokens.
*Tu* marks the contrast. The explicit restriction *eva* comes in the
Bhāṣya, in *lokottara eva*.

```nltk-fcfg
% start S
# tokens: kleśa-prahāṇam ākhyātam satya-darśana-bhāvanāt dvividhaḥ bhāvanā-mārgaḥ darśana-ākhyaḥ tu anāsravaḥ
S[SEM=<(?recall & ?cult & ?see)>] -> RECALL[SEM=?recall] CULT[SEM=?cult] SEE[SEM=?see]
RECALL[SEM=<(?said(?act) & ?means(?act))>] -> ABANDONMENT[CASE=nom,NUM=?n,GEN=?g,SEM=?act] REPORT[FORM=ppp,CASE=nom,NUM=?n,GEN=?g,SEM=?said] MEANS[CASE=abl,NUM=sg,SEM=?means]
CULT[SEM=<?pred(?path)>] -> DIVISION[CASE=nom,NUM=?n,GEN=?g,SEM=?pred] PATH[CASE=nom,NUM=?n,GEN=?g,SEM=?path]
SEE[SEM=<?pred(?path)>] -> NAMED[CASE=nom,NUM=?n,GEN=?g,SEM=?path] TURN[FORCE=contrast] STATUS[CASE=nom,NUM=?n,GEN=?g,SEM=?pred]
ABANDONMENT[CASE=nom,NUM=sg,GEN=n,SEM=<abandonment>] -> 'kleśa-prahāṇam'
REPORT[FORM=ppp,CASE=nom,NUM=sg,GEN=n,SEM=<\x.Reported(x)>] -> 'ākhyātam'
MEANS[CASE=abl,NUM=sg,SEM=<\x.(Through(x,seeingtruths) & Through(x,cultivation))>] -> 'satya-darśana-bhāvanāt'
DIVISION[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Twofold(x)>] -> 'dvividhaḥ'
PATH[CASE=nom,NUM=sg,GEN=m,SEM=<cultivationpath>] -> 'bhāvanā-mārgaḥ'
NAMED[CASE=nom,NUM=sg,GEN=m,SEM=<seeingpath>] -> 'darśana-ākhyaḥ'
TURN[FORCE=contrast] -> 'tu'
STATUS[CASE=nom,NUM=sg,GEN=m,SEM=<\x.WithoutInflux(x)>] -> 'anāsravaḥ'
```

```nltk-dep
'ākhyātam' -> 'kleśa-prahāṇam' | 'satya-darśana-bhāvanāt' | 'dvividhaḥ' | 'anāsravaḥ'
'dvividhaḥ' -> 'bhāvanā-mārgaḥ'
'anāsravaḥ' -> 'darśana-ākhyaḥ' | 'tu'
```

## 5. Translation

### Literal Translation

> The abandonment of the afflictions has been explained as occurring through
> seeing the truths and through cultivation. The Path of Cultivation is
> twofold, whereas the Path called Seeing is uncontaminated.

### Bhāṣya-informed study translation

> The abandonment of afflictions has been declared through seeing the truths
> and through cultivation. The Path of Cultivation is twofold, mundane and
> supramundane; the Path called Seeing, however, is without influx and solely
> supramundane.

## 6. Philosophical Translation

> We have learned how the afflictions are abandoned. What power must a
> Path possess to accomplish that abandonment? Cultivation can be mundane
> or supramundane. Seeing counters affliction across all three Realms
> and abandons the nine seeing-abandonable kinds in a single act. A
> mundane Path lacks this power.

In the Organon reading, the Understanding determines the Path as a
conditioned Concept through the reach and efficacy of its counteraction.
The further question of practical knowing as Idea belongs to the project's
reading of Jñāna and Samāpatti.

## 7. Technical Vocabulary

**`Kleśa-prahāṇa` — abandonment of affliction**

The accomplished removal analyzed in Chapter 5 through seeing and cultivation.
Chapter 6 now determines the Paths capable of those operations.

**`Satya-darśana` — seeing the truths**

Direct discriminative seeing of what had not previously been seen. Its Path
does not merely represent truth but functions against the afflictions
abandoned through that seeing.

**`Bhāvanā` — cultivation**

Development or repeated actualization. The Bhāṣya prevents its automatic
identification with uncontaminated practice by dividing its Path into mundane
and supramundane forms.

**`Bhāvanā-mārga` — Path of Cultivation**

```text
laukika-bhāvanā-mārga
lokottara-bhāvanā-mārga
```

Its twofoldness concerns the status and efficacy of cultivation, not two
unrelated meanings of the word.

**`Darśana-mārga` — Path of Seeing**

Solely supramundane in this account. It counters affliction across the three
Realms and abandons the nine seeing-abandonable kinds at once.

**`Anāsrava` — without influx, uncontaminated**

The kārikā's predicate of the Path of Seeing. It indicates that the Path is
not governed by the influx-structure it opposes.

**`Sāsrava` — with influx, contaminated**

The Bhāṣya's explicit alternative in the question whether the two Paths are
`anāsrava` or `sāsrava`. The answer assigns an uncontaminated status to the
Path of Seeing while allowing a mundane form of cultivation.

**`Laukika` — mundane**

A possible status of the cultivation Path. Its counteractive capacity is real
but does not include the distinctive operation assigned to seeing.

**`Lokottara` — supramundane**

A status common to Seeing and one form of Cultivation. The Bhāṣya gives
two grounds for restricting Seeing to this status.

**`Traidhātuka-pratipakṣatva` — being a counteragent across the three Realms**

The abstract suffix *-tva* names the function of being a counteragent.
The ablative *-tvāt* makes that function a reason in the argument.

**`Sakṛt-prahāṇa` and `śakti` — abandonment at once and effective capacity**

The Path of Seeing abandons the nine seeing-abandonable kinds in one decisive
operation. The mundane Path lacks this `śakti`, power or capacity.

## 8. Logical Determination

**What determines the Path of Seeing?** The verse says *anāsravaḥ*,
“without influx.” The Bhāṣya says *lokottara eva*, “solely supramundane.”
Why *eva*? Read the two ablatives joined by *ca* as grounds for this
restriction.

| Bhāṣya [327\|08–10] | What it determines |
|---|---|
| *traidhātuka-pratipakṣa-tvāt* | **Range.** Because Seeing acts as counteragent across all three Realms. |
| *nava-prakārāṇāṃ darśana-heyānāṃ sakṛt-prahāṇāt ca* | **Operation.** Because Seeing abandons all nine seeing-abandonable kinds in a single act. |

In *sakṛt-prahāṇāc ca*, restore *-āt ca*. The two genitive plurals specify
what is abandoned. Compare [5.64](../05-anusaya/VAK_5.64.md#3-lexical-analysis),
where *parijñāḥ nava* counts nine completed abandonments bearing a name.
Here the nine are on the side of the afflictions.

**What is denied?** In *na hi laukikasya eṣā śaktir asti*, the subject is
*eṣā śaktiḥ*, “this power.” The genitive *laukikasya [mārgasya]* identifies
the Path to which that power is denied. A mundane Path of Cultivation
remains possible. It lacks the power to abandon those nine at once.

**Does “solely supramundane” identify Seeing uniquely?** Consider
supramundane Cultivation. It satisfies *lokottara* too. The restriction
runs from Seeing to its admissible status. Reversing it would erase one
of the two forms of Cultivation.

The chart derives only the three verse clauses. *Through* records the
two means taught for abandonment in general. Which applies to a particular
case is a further question, as [5.06](../05-anusaya/VAK_5.06.md#8-logical-determination)
shows. In the finite reading of the prose, *Admits* pairs a Path with a
status. *AbandonsAtOnce* relates Seeing to its object. *LacksPowerAtOnce*
records the explicit denial for that same object. The *this_power* test
checks whether any admitted status would deprive a Path of the very
operation attributed to it. This lets us test the reason separately
from the stated restriction *eva*.

```nltk-sem
recall : (Reported(abandonment) & (Through(abandonment,seeingtruths) & Through(abandonment,cultivation)))
cultivation : Twofold(cultivationpath)
seeing : WithoutInflux(seeingpath)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Reported(abandonment) & (Through(abandonment,seeingtruths) & Through(abandonment,cultivation))) & Twofold(cultivationpath) & WithoutInflux(seeingpath))

# THEORY two_forms
# EXPECT two_forms T
Admits(cultivationpath,mundane) & Admits(cultivationpath,supramundane)
all x.(Twofold(x) <-> (Admits(x,mundane) & Admits(x,supramundane)))

# THEORY eva
# EXPECT eva T
Admits(seeingpath,supramundane) & all x.(Admits(seeingpath,x) -> (x = supramundane))

# THEORY grounds
# EXPECT grounds T
Counteracts(seeingpath,threerealms) & AbandonsAtOnce(seeingpath,nineseeingkinds)

# THEORY this_power
# EXPECT this_power T
LacksPowerAtOnce(mundane,nineseeingkinds) & -exists x y z.(Admits(x,y) & AbandonsAtOnce(x,z) & LacksPowerAtOnce(y,z))

# THEORY both_twofold
# EXPECT both_twofold F
Twofold(cultivationpath) & Twofold(seeingpath)

# THEORY converse
# EXPECT converse F
all x.(Admits(x,supramundane) -> (x = seeingpath))
```

```nltk-valuation
abandonment => abandonment
seeingtruths => seeingtruths
cultivation => cultivation
cultivationpath => cultivationpath
seeingpath => seeingpath
mundane => mundane
supramundane => supramundane
threerealms => threerealms
nineseeingkinds => nineseeingkinds
Reported => {abandonment}
Through => {(abandonment,seeingtruths), (abandonment,cultivation)}
Twofold => {cultivationpath}
WithoutInflux => {seeingpath}
Admits => {(cultivationpath,mundane), (cultivationpath,supramundane), (seeingpath,supramundane)}
Counteracts => {(seeingpath,threerealms)}
AbandonsAtOnce => {(seeingpath,nineseeingkinds)}
LacksPowerAtOnce => {(mundane,nineseeingkinds)}
```

## 9. Interpretive Note

**From a designation to a power.** Listen for the echo of *ā-√khyā*.
The prose recalls how abandonment receives the designation *parijñā*
(*parijñākhyāṃ labhate*). The first half of the verse reports what has
been taught (*ākhyātam*). The second names a Path (*darśanākhyaḥ*).
Only when we ask what the Path so named can accomplish do we reach the
closing *eṣā śaktiḥ*, “this power.”

**The individual Path.** For an individual practitioner, the question is what
the Path presently cultivated can counteract and whether it can perform this
decisive abandonment. The twofold cultivation classification alone does not
settle that person's attainment. This is an Organon question prompted by the
Bhāṣya's capacity test; 6.01 does not describe a practitioner's sequence.

**Triadic comparison.** The project's comparisons of Buddhi–Ahaṃkāra–Manas,
Cognition–Name-and-Form–Mind, and Reason–Judgment–Understanding can test how a
path is individuated, how its field is constituted, and how a decisive change
becomes possible. Here the Kośa supplies only the two Paths, their statuses,
and Seeing's two grounds of efficacy. Any mapping among the three triads must
be established from their own passages; none is named or equated by 6.01.

**Organon interpretation.** Path is the conditioned Concept at the terminus
of Anuśaya:Mārga: its determinate efficacy is intelligible to the
Understanding. The subsequent Jñāna:Samāpatti movement takes up practical
knowing and truth as Idea. A later Dataset should model Path-status through
typed efficacy assertions:

```text
PathCapacityAssertion
    concernsPath
    hasMundaneStatus
    hasCounteractiveRange
    hasAbandonmentOperation
    hasEffectiveCapacity
    supportedBy SourceSpan
```

This project-level representation follows the Bhāṣya's functional grounds;
it does not attribute Organon architecture to Vasubandhu.

## 10. OWL++ Seed

This provisional Organon sketch generalizes the argument about Seeing.
The rule for an arbitrary Path goes beyond the local test in §8.

```text
Class: Marga
Class: DarsanaMarga
    SubClassOf: Marga
Class: BhavanaMarga
    SubClassOf: Marga
Class: LaukikaMarga
    SubClassOf: Marga
Class: LokottaraMarga
    SubClassOf: Marga
Class: AnasravaMarga
    SubClassOf: Marga
Class: AfflictionKind
Class: Domain
Class: PathCapacityAssertion

ObjectProperty: concernsPath
    Domain: PathCapacityAssertion
    Range: Marga

ObjectProperty: hasCounteractiveRange
    Domain: Marga
    Range: Domain

ObjectProperty: abandonsAfflictionKind
    Domain: Marga
    Range: AfflictionKind

ObjectProperty: hasEffectiveCapacity
    Domain: Marga
    Range: PathOperation

Axiom: DarsanaMarga SubClassOf LokottaraMarga
Axiom: DarsanaMarga SubClassOf AnasravaMarga

Assertion: BhavanaMarga hasPermittedStatus LaukikaMarga
Assertion: BhavanaMarga hasPermittedStatus LokottaraMarga
Assertion: DarsanaMarga hasCounteractiveRange AllThreeDomains
Assertion: DarsanaMarga abandonsAtOnce NineSeeingAbandonableKinds

Rule: CounteragentToAllThreeDomains(?path)
      AND AbandonsAtOnce(?path, NineSeeingAbandonableKinds)
    -> LokottaraMarga(?path)

Constraint: LaukikaMarga(?path)
    prohibits hasEffectiveCapacity(
        ?path,
        AbandonmentAtOnceOfNineSeeingAbandonableKinds
    )

View: OpeningMargaCapacityMap
    Preserves: PathIdentity, MundaneOrSupramundaneStatus,
               CounteractiveRange, AbandonmentClass,
               AbandonmentMode, EffectiveCapacity, SourceProvenance
```

The design question is how to preserve both the range of a counteragent
and the operation it can perform when assigning a status to a Path.
