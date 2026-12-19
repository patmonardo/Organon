# VAK_5.37 — When Do Views Stand Apart?

## 1. Sanskrit (Devanāgarī)

```sanskrit
तथौघयोगा दृष्टीनां पृथग्भावस्तु पाटवात् ।
नास्रवेष्वसहायानां न किलास्यानुकूलता ॥ ५.३७ ॥
```

## 2. Sanskrit (IAST)

```text
tathaughayogā dṛṣṭīnāṃ pṛthagbhāvas tu pāṭavāt |
nāsraveṣv asahāyānāṃ na kilāsyānukūlatā || 5.37 ||
```

Begin with the three groups in [5.35](VAK_5.35.md) and
[5.36](VAK_5.36.md). Point to a view. Where did we count it?
Now ask where we counted **views as such**.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *tathā* | adverb answering *yathā* | in the same way |
| *ogha-yogāḥ* | coordinative compound, nominative masculine plural | the *oghas* and *yogas* |
| *dṛṣṭīnām* | genitive feminine plural | of views |
| *pṛthak-bhāvaḥ* | nominative masculine singular | standing apart |
| *tu* | adversative particle | however |
| *pāṭavāt* | ablative neuter singular of *pāṭava* | because of sharpness |
| *na* | negative particle | denies separate standing |
| *āsraveṣu* | locative masculine plural | among the *āsravas* |
| *asahāyānām* | adjective, genitive feminine plural with *dṛṣṭīnām* | of views without companions |
| *na* | negative particle | denies suitability |
| *kila* | reportative particle | so we are told |
| *āsya-anukūlatā* | abstract noun, nominative feminine singular | suitability for making [beings] stay |

```text
# tokens: tathā ogha-yogāḥ dṛṣṭīnām pṛthak-bhāvaḥ tu pāṭavāt na āsraveṣu asahāyānām na kila āsya-anukūlatā
```

## 4. Grammar

**Where does the sentence begin?** In the prose. *Yathā … tathā*,
“as … so,” joins the two voices. Read *tathaughayogā* as *tathā*
and *ogha-yogāḥ*. Borrow *veditavyāḥ*, “are to be understood,” from
the commentator. At the end of the passage he says it again, this
time putting *yogāḥ* alone under the rule given for the *oghas*.

**What stands apart?** The grammatical subject is singular,
*pṛthagbhāvaḥ*, “separate standing.” Whose? *Dṛṣṭīnām*, “of views.”
On what ground? *Pāṭavāt*. The ablative supplies the reason. *Tu*
warns us how far we can carry the opening “likewise.”

**Give each negative a predicate.** In *nāsraveṣu* recover *na* and
*āsraveṣu*. There is no noun here for the negative to qualify until
we carry *pṛthagbhāvaḥ* down from the first line. The second *na*
has its own noun, *anukūlatā*, “suitability.”

| Read | Supply | Result |
|---|---|---|
| *na āsraveṣu* | *dṛṣṭīnāṃ pṛthagbhāvaḥ* | Views have no separate standing here. |
| *asahāyānāṃ na kila …* | *dṛṣṭīnām* | Views **on their own** are said to lack the requisite suitability. |

**Who is alone?** The two genitive plurals belong together. The
Bhāṣya restates them in the nominative as *kevalā dṛṣṭayaḥ*, “views
alone” (normalized). Resolve *kilāsyānukūlatā* here as *kila* +
*āsya-anukūlatā* in light of the gloss *āsayanti*, “they make stay.”
The promised explanation comes in [5.40](VAK_5.40_bhasya.md#3-continuous-translation).

```nltk-fcfg
% start S
# tokens: tathā ogha-yogāḥ dṛṣṭīnām pṛthak-bhāvaḥ tu pāṭavāt na āsraveṣu asahāyānām na kila āsya-anukūlatā
S[SEM=<(?a & ?b)>] -> CHANGE[NUM=?n,GEN=?g,REF=?v,SEM=?a] LIMIT[NUM=?n,GEN=?g,REF=?v,SEM=?b]
CHANGE[NUM=?n,GEN=?g,REF=?v,SEM=<(Separate(flood,?v) & Separate(yoke,?v) & Grounds(?r,division))>] -> LIKE PAIR[CASE=nom,NUM=pl] VIEWS[CASE=gen,NUM=?n,GEN=?g,SEM=?v] STATUS[CASE=nom,NUM=sg] BUT SHARP[CASE=abl,SEM=?r]
LIMIT[NUM=?n,GEN=?g,REF=?v,SEM=<(-Separate(?i,?v) & ReportedUnsuitable(?v,?a,?s))>] -> NEG INFLUX[CASE=loc,NUM=pl,SEM=?i] ALONE[CASE=gen,NUM=?n,GEN=?g,SEM=?a] NEG REPORT SETTLE[CASE=nom,NUM=sg,SEM=?s]
LIKE -> 'tathā'
PAIR[CASE=nom,NUM=pl] -> 'ogha-yogāḥ'
VIEWS[CASE=gen,NUM=pl,GEN=f,SEM=<views>] -> 'dṛṣṭīnām'
STATUS[CASE=nom,NUM=sg] -> 'pṛthak-bhāvaḥ'
BUT -> 'tu'
SHARP[CASE=abl,NUM=sg,SEM=<sharpness>] -> 'pāṭavāt'
NEG -> 'na'
INFLUX[CASE=loc,NUM=pl,SEM=<influx>] -> 'āsraveṣu'
ALONE[CASE=gen,NUM=pl,GEN=f,SEM=<unaided>] -> 'asahāyānām'
REPORT -> 'kila'
SETTLE[CASE=nom,NUM=sg,SEM=<remaining>] -> 'āsya-anukūlatā'
```

```nltk-dep
'ogha-yogāḥ' -> 'tathā'
'pṛthak-bhāvaḥ' -> 'ogha-yogāḥ' | 'dṛṣṭīnām' | 'tu' | 'pāṭavāt' | 'āsraveṣu'
'āsraveṣu' -> 'na' | 'āsya-anukūlatā'
'āsya-anukūlatā' -> 'asahāyānām' | 'na' | 'kila'
```

## 5. Translation

### Literal Translation

> Likewise the *oghas* and *yogas*. Views, however, stand apart because
> of their sharpness. No [such standing] among the *āsravas*. Without
> companions they are said to be unsuited to making [beings] stay.

### Bhāṣya-informed study translation

> Count the *oghas* and *yogas* as you counted the *āsravas*, with one
> change. Because of their sharpness, views form a class of their own
> in each of the first two divisions. Among the *āsravas* they have no
> separate class. Views alone, we are told, are ill suited to keeping
> beings in saṃsāra.

## 6. Philosophical Translation

> I can distinguish a view from everything that accompanies it. Can I
> also attribute to the view alone the power by which I persist in it?

This is the Organon question raised by *asahāyānām*. The verse asks
whether views alone favor remaining in saṃsāra. The experience of
holding fast to a view gives us a case to examine.

## 7. Technical Vocabulary

- *Dṛṣṭi* here means an afflicted view. Compare *darśana*, Seeing
  the Truths, in [5.04](VAK_5.04_bhasya.md#3-continuous-translation).
- *Pāṭava* and the gloss *paṭutva* give sharpness as the reason.
  The word says nothing here about the truth of the view.
- *Pṛthagbhāva* names separate standing in an enumeration.
  *Asahāya* asks what views can do without companions.
- *Miśrīkṛtya* is an absolutive, “having mixed.” It describes how
  the teachers place views in the earlier groups.
- *Āsrava*, *ogha* and *yoga* retain their Sanskrit names here.
  The [Workbook](../workbooks/05-anusaya/VAK_5.37-WORKBOOK.md#the-names-under-review)
  compares their operations before we settle on English terms.

## 8. Logical Determination

**Produce the fourth class.** Take the instructions in the order in
which the Bhāṣya gives them. Copy the division from 5.35–36. Apply
“except for the views” in both places. Keep what you removed.

| Source in the *āsrava* count | Before | Views removed | Remaining in each new division |
|---|---:|---:|---:|
| Desire | 41 | 12 | 29 |
| Existence | 52 | 24 | 28 |
| Ignorance | 15 | 0 | 15 |

The new class contains the twelve and the twenty-four. We can check
those numbers independently. From [5.03](VAK_5.03.md) and
[5.04](VAK_5.04.md), the four groups abandoned through Seeing have
5, 2, 2 and 3 views respectively. That gives [twelve per realm](VAK_5.05_bhasya.md#L81-L88). Form
and Formless together contribute twenty-four. The four classes thus
contain 29 + 28 + 36 + 15 = 108 factors in either division.

**What has the calculation proved?** We can account for every view
under both arrangements. We could do the same arithmetic with any
chosen subset. The count alone cannot tell us why we should choose
views.

**Try to derive the division.** The Bhāṣya appeals to sharpness twice.
For *ogha* and *yoga* it gives this as the ground for distinguishing
views. For *āsrava* there is an intervening judgment. Sharpness is
said to make views **on their own** ill suited to keeping beings in
saṃsāra. Under this explanation they count together with other factors.
To get from sharpness to that judgment we still owe an account of how
a view operates. The commentary reports the judgment with *kila*.

The model distinguishes membership, separate standing and the reported
reason. Its identifiers *influx*, *flood* and *yoke* follow the existing
chapter tests. They leave the English study vocabulary open.

```nltk-sem
change : (Separate(flood,views) & Separate(yoke,views) & Grounds(sharpness,division))
limit : (-Separate(influx,views) & ReportedUnsuitable(views,unaided,remaining))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Separate(flood,views) & Separate(yoke,views) & Grounds(sharpness,division) & -Separate(influx,views) & ReportedUnsuitable(views,unaided,remaining))

# THEORY parallel
# EXPECT parallel T
all x.(Separate(flood,x) <-> Separate(yoke,x))

# THEORY absent
# EXPECT absent F
all x.(-Separate(influx,x) -> -Member(influx,x))

# THEORY included
# EXPECT included T
Member(influx,views) & -Separate(influx,views) & Mixed(influx,views)

# THEORY two_sources
# EXPECT two_sources T
FromGroup(views,desire) & FromGroup(views,existence)

# THEORY two_uses
# EXPECT two_uses T
Grounds(sharpness,division) & ReportedGrounds(sharpness,unsuitability) & ReportedGrounds(unsuitability,mixed_placement)

# THEORY overreach
# EXPECT overreach F
all x.(ReportedUnsuitable(views,unaided,x) -> ReportedUnsuitable(views,accompanied,x))

# THEORY same
# EXPECT same F
all x.(Separate(influx,x) <-> Separate(flood,x))
```

```nltk-valuation
desire => desire
existence => existence
flood => flood
ignorance => ignorance
influx => influx
remaining => remaining
sharpness => sharpness
unaided => unaided
views => views
yoke => yoke
division => division
unsuitability => unsuitability
mixed_placement => mixed_placement
Separate => {(influx,desire), (influx,existence), (influx,ignorance), (flood,desire), (flood,existence), (flood,views), (flood,ignorance), (yoke,desire), (yoke,existence), (yoke,views), (yoke,ignorance)}
Grounds => {(sharpness,division)}
ReportedGrounds => {(sharpness,unsuitability), (unsuitability,mixed_placement)}
ReportedUnsuitable => {(views,unaided,remaining)}
Mixed => {(influx,views)}
accompanied => accompanied
Member => {(influx,views), (influx,desire), (influx,existence), (influx,ignorance)}
FromGroup => {(views,desire), (views,existence)}
Size => {(desire,count_29), (existence,count_28), (views,count_36), (ignorance,count_15)}
```

## 9. Interpretive Note

**An Organon experiment.** Return to [5.33](VAK_5.33_bhasya.md#3-continuous-translation).
I take one view as supreme. I cling to it. I elevate myself through
it. Suppose I change my view to its opposite and repeat the last two
acts. What has changed, and what keeps me returning to the dispute?

Here we can begin a genetic inquiry. Reconstruct the act of taking a
view as mine, then ask which part of the account survives if we remove
attachment and conceit. The [Distillation](../workbooks/05-anusaya/VAK_5.37-DISTILLATION.md)
treats this as an experiment. The Bhāṣya of 5.37 leaves the companions
unnamed.

## 10. OWL++ Seed

```text
Claim: ViewsCountApart
    Scope: Ogha, Yoga
    Subject: AfflictedViews
    Predicate: countedSeparately
    Ground: Sharpness

Claim: ViewsAlone
    Scope: ReportedExplanationOfAsrava
    Subject: UnaccompaniedViews
    Predicate: illSuitedTo
    Object: KeepingBeingsInSamsara
    Ground: Sharpness

Claim: ViewsCountTogether
    Scope: Asrava
    Subject: AfflictedViews
    Predicate: countedWithOthers
    Ground: ViewsAlone
```

These are study claims. Their [warrants](../workbooks/05-anusaya/VAK_5.37-WORKBOOK.md)
distinguish the division we can reconstruct from the explanation we
are asked to examine.
