# VAK_5.36 — One Existence Āsrava, Separate Ignorance

## 1. Sanskrit (Devanāgarī)

```sanskrit
अव्याकृतान्तर्मुखा हि ते समाहितभूमिकाः ।
अत एकीकृताः मूलमविद्येत्यास्रवः पृथक् ॥ ५.३६ ॥
```

## 2. Sanskrit (IAST)

```text
avyākṛtāntarmukhā hi te samāhitabhūmikāḥ |
ata ekīkṛtāḥ mūlam avidyety āsravaḥ pṛthak || 5.36 ||
```

The break in the argument comes **inside** the second line. Stop at
*ekīkṛtāḥ*. What has just been made one? Now read to *pṛthak*. What
has been set apart?

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *avyākṛta-antarmukhāḥ* | paired adjectives in a compound, nominative masculine plural | ethically indeterminate and turned inward |
| *hi* | explanatory particle | for |
| *te* | demonstrative, nominative masculine plural | those anuśayas |
| *samāhita-bhūmikāḥ* | adjective, nominative masculine plural | belonging to planes of concentration |
| *ataḥ* | adverb of consequence | for this reason |
| *ekīkṛtāḥ* | past passive participle, nominative masculine plural | made one |
| *mūlam* | predicate noun, nominative neuter singular | root |
| *avidyā* | nominative feminine singular | ignorance |
| *iti* | particle closing the cited thought | on this ground |
| *āsravaḥ* | nominative masculine singular | an influx |
| *pṛthak* | adverb | separately, apart |

```text
# tokens: avyākṛta-antarmukhāḥ hi te samāhita-bhūmikāḥ ataḥ ekīkṛtāḥ mūlam avidyā iti āsravaḥ pṛthak
```

## 4. Grammar

**Find the subject of “made one.”** Supply *anuśayāḥ* from the
Bhāṣya’s question. *Te* is masculine plural. A reader thinking of
the two realms might expect a dual, but the participle *ekīkṛtāḥ*
agrees with the many anuśayas. “One” tells us how we count them.
Grammatically they remain plural even as we say they have been made one.

**Where is the third description?** I read *avyākṛtāntarmukhāḥ* as
a compound here. The Bhāṣya gives its two predicates separately,
first *avyākṛtāḥ*, then *antarmukhapravṛttāḥ*.
Add *samāhitabhūmikāḥ* and we have three predicates. *Hi* introduces
the explanation. *Ataḥ* gathers all three up before *ekīkṛtāḥ*.

**Read across the page break.** The prose gives *sarveṣāṃ hi teṣām*,
“for, of them all …” Then the verse resumes with *mūlam avidyā*.
Put the subject first in English. “Ignorance is the root of them all.”
The neuter noun *mūlam* keeps its own gender when predicated of the
feminine *avidyā*. Its ending could also be accusative in isolation.
Here there is no verb taking an object.

**Where does the reason end?** Resolve *avidyety āsravaḥ* into
*avidyā*, *iti* and *āsravaḥ*. Close the thought after “ignorance is the root.”
Only two words remain, *āsravaḥ pṛthak*. Recover the act of setting
apart from the Bhāṣya’s question, *pṛthag vyavasthāpyate*.

```nltk-fcfg
% start S
# tokens: avyākṛta-antarmukhāḥ hi te samāhita-bhūmikāḥ ataḥ ekīkṛtāḥ mūlam avidyā iti āsravaḥ pṛthak
S[SEM=<(?a & ?b)>] -> TOGETHER[SEM=?a] SEPARATE[SEM=?b]
TOGETHER[SEM=<(?pair(?h) & Shared(?h,?c) & Unified(?h))>] -> PAIR[CASE=nom,NUM=?n,GEN=?g,SEM=?pair] FOR THEY[CASE=nom,NUM=?n,GEN=?g,SEM=?h] LEVEL[CASE=nom,NUM=?n,GEN=?g,SEM=?c] HENCE ONE[CASE=nom,NUM=?n,GEN=?g]
SEPARATE[SEM=<(?r & Separate(?kind,?i))>] -> REASON[SEM=?r,REF=?i] INFLUX[CASE=nom,NUM=sg,GEN=m,SEM=?kind] APART
REASON[SEM=<RootOf(?i,them_all)>,REF=?i] -> ROOT[CASE=nom,NUM=sg,GEN=n] IGNORANCE[CASE=nom,NUM=sg,GEN=f,SEM=?i] ITI
PAIR[CASE=nom,NUM=pl,GEN=m,SEM=<\x.(Shared(x,indeterminate) & Shared(x,inward))>] -> 'avyākṛta-antarmukhāḥ'
FOR -> 'hi'
THEY[CASE=nom,NUM=pl,GEN=m,SEM=<higher>] -> 'te'
LEVEL[CASE=nom,NUM=pl,GEN=m,SEM=<concentrated>] -> 'samāhita-bhūmikāḥ'
HENCE -> 'ataḥ'
ONE[CASE=nom,NUM=pl,GEN=m] -> 'ekīkṛtāḥ'
ROOT[CASE=nom,NUM=sg,GEN=n] -> 'mūlam'
IGNORANCE[CASE=nom,NUM=sg,GEN=f,SEM=<ignorance>] -> 'avidyā'
ITI -> 'iti'
INFLUX[CASE=nom,NUM=sg,GEN=m,SEM=<influx>] -> 'āsravaḥ'
APART -> 'pṛthak'
```

```nltk-dep
'te' -> 'avyākṛta-antarmukhāḥ' | 'hi' | 'samāhita-bhūmikāḥ'
'ekīkṛtāḥ' -> 'te' | 'ataḥ' | 'āsravaḥ'
'mūlam' -> 'avidyā' | 'iti'
'āsravaḥ' -> 'mūlam' | 'pṛthak'
```

## 5. Translation

### Literal Translation

> For they are ethically indeterminate, turn inward and belong to planes of
> concentration. Hence they are made one. “Ignorance is the root.”
> On that ground [it is counted as] an influx apart.

### Bhāṣya-informed study translation

> The remaining anuśayas of Form and Formless are ethically indeterminate,
> operate inwardly and belong to planes of concentration. For these three
> reasons they count as one influx of existence. Ignorance is the root
> of them all. For that reason it counts as an influx in its own right.

## 6. Philosophical Translation

> I can count the fifteen cases and still have no answer to the question
> why ignorance stands apart. I have to turn the question around. What
> depends on the very thing I have just counted?

## 7. Technical Vocabulary

- **Ethically indeterminate** (*avyākṛta*). See [5.19](VAK_5.19.md).
  An affliction can be ethically indeterminate.
- **Turned inward** (*antarmukha*). In [5.02](VAK_5.02_bhasya.md#L164-L173)
  one can savor an attainment together with its Basis.
- **Belonging to planes of concentration** (*samāhitabhūmika*).
  The predicate locates the anuśayas. It leaves the distinction between
  Form and Formless intact.
- **Made one** (*ekīkṛta*). Two groups receive one designation,
  *bhavāsrava*, influx of existence.
- **Root** (*mūla*). Read with its genitive. Compare the two uses in
  [5.01](VAK_5.01_bhasya.md#L50-L53) and [5.36](VAK_5.36_bhasya.md#3-continuous-translation).
- **Influx of ignorance** (*avidyāsrava*). The fifteen cases set aside
  in [5.35](VAK_5.35.md#8-logical-determination).

## 8. Logical Determination

**Make two lists.** Write twenty-six entries under Form and twenty-six
under Formless. Put a line between them. Now erase the line. The sum
was fifty-two before and is fifty-two afterwards. What warrants erasing
the line? The Bhāṣya asks us to compare the ethical status, direction
of operation and kind of plane of the two groups. All three agree.

**Recover a third list.** Put back the five cases of ignorance from
each of the three realms. That gives fifteen. A reader who has only
done the arithmetic can already check that 41 + 52 + 15 = 108.
That reader could still ask why we did not leave each case of
ignorance in its own realm.

**Change the question.** Ask what ignorance is to the others. To say
that two groups resemble each other is reversible. If Form resembles
Formless in these respects, Formless resembles Form in them. Try the
same reversal with “ignorance is the root of them all.” The text gives
us no warrant for it. This is why the second argument needs a different
relation.

In the checks below *higher* denotes the two remaining groups in 5.35.
`them_all` holds the place of the Sanskrit pronoun. The model records
the direction of the assertion and leaves its precise scope open.
The tests with a false result reject proposed readings in this model.

```nltk-sem
together : (Shared(higher,indeterminate) & Shared(higher,inward) & Shared(higher,concentrated) & Unified(higher))
separate : (RootOf(ignorance,them_all) & Separate(influx,ignorance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Shared(higher,indeterminate) & Shared(higher,inward) & Shared(higher,concentrated) & Unified(higher) & RootOf(ignorance,them_all) & Separate(influx,ignorance))

# THEORY common
# EXPECT common T
all x.(Shared(higher,x) <-> (Has(form_group,x) & Has(formless_group,x)))

# THEORY grounds
# EXPECT grounds T
Grounds(three_likenesses,union) & Grounds(root_relation,division)

# THEORY exchanged
# EXPECT exchanged F
Grounds(three_likenesses,division) | Grounds(root_relation,union)

# THEORY reversed
# EXPECT reversed F
all x.all y.(RootOf(x,y) -> RootOf(y,x))

# THEORY third
# EXPECT third T
In(desire,ignorance) & In(form,ignorance) & In(formless,ignorance) & Size(ignorance_influx,count_15)
```

```nltk-valuation
concentrated => concentrated
desire => desire
count_15 => count_15
form => form
formless => formless
form_group => form_group
formless_group => formless_group
higher => higher
ignorance => ignorance
ignorance_influx => ignorance_influx
indeterminate => indeterminate
influx => influx
inward => inward
them_all => them_all
three_likenesses => three_likenesses
union => union
root_relation => root_relation
division => division
Shared => {(higher,indeterminate), (higher,inward), (higher,concentrated)}
Has => {(form_group,indeterminate), (form_group,inward), (form_group,concentrated), (formless_group,indeterminate), (formless_group,inward), (formless_group,concentrated)}
Unified => {higher}
RootOf => {(ignorance,them_all)}
Grounds => {(three_likenesses,union), (root_relation,division)}
Separate => {(influx,ignorance)}
In => {(desire,ignorance), (form,ignorance), (formless,ignorance)}
Size => {(ignorance_influx,count_15)}
```

## 9. Interpretive Note

**The Sanskrit question.** The pronoun in “of them all” is the
commentator’s contribution. The Kārikā alone says “ignorance is the
root.” The [translation note](VAK_5.36_bhasya.md#5-translation-and-interpretation)
compares the explicit reference to modes of existence in Xuanzang.

**Organon reading.** Suppose I say, “I have given up the pleasure of
the dish.” Read [5.02](VAK_5.02_bhasya.md#L164-L173) again. Can I
now savor the attainment of being someone who has given it up? In
the study of the Subjective Wheel the question returns to the living
individual. What have I made my own in the very act of turning inward?

Follow the [Workbook](../workbooks/05-anusaya/VAK_5.36-WORKBOOK.md)
and [Distillation](../workbooks/05-anusaya/VAK_5.36-DISTILLATION.md).

## 10. OWL++ Seed

```text
Claim: HigherGroupsCountAsOne
    Subject: HigherAnusayasApartFromIgnorance
    Predicate: groupedInto
    Object: ExistenceInflux
    Ground: ThreefoldLikeness

Claim: IgnoranceCountsApart
    Subject: IgnoranceOfThreeRealms
    Predicate: groupedInto
    Object: IgnoranceInflux
    Ground: IgnoranceIsRoot

Claim: IgnoranceIsRoot
    Subject: Ignorance
    Predicate: isRootOf
    Object: ReferentOfTesam
    Review: AntecedentOpen
```

The [Workbook](../workbooks/05-anusaya/VAK_5.36-WORKBOOK.md) gives
the warrants for these proposed claims. In [5.37](VAK_5.37.md)
views will receive a division of their own. Ask which reason applies there.
