# VAK_5.41 — Five Divisions and Two View Fetters

## 1. Sanskrit (Devanāgarī)

```sanskrit
संयोजनादिभेदेन पुनस्ते पञ्चधोदिताः ।
द्रव्यामर्शनसामान्याद् दृष्टी संयोजनान्तरम् ॥ ५.४१ ॥
```

## 2. Sanskrit (IAST)

```text
saṃyojanādi-bhedena punas te pañcadhoditāḥ |
dravyāmarśana-sāmānyād dṛṣṭī saṃyojanāntaram || 5.41 ||
```

In [5.40](VAK_5.40.md#4-grammar) we asked what flows. Here the
commentator asks whether a view can still adhere where the fetter
of view has no hold. Try answering before reading the second line.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *saṃyojana-ādi-bhedena* | instrumental singular of *bheda* in compound | by a division beginning with fetters |
| *punaḥ* | adverb | again |
| *te* | masculine nominative plural | those [anuśayas] |
| *pañcadhā* | numeral adverb | in five ways |
| *uditāḥ* | masculine nominative plural, past passive participle of *√vac* | taught, stated |
| *dravya-āmarśana-sāmānyāt* | ablative singular of *sāmānya* in compound | on account of commonality in factors and in taking hold |
| *dṛṣṭī* | feminine nominative dual | the two views |
| *saṃyojana-antaram* | neuter nominative singular, predicate noun | a further fetter |

```text
# tokens: saṃyojana-ādi-bhedena punaḥ te pañcadhā uditāḥ dravya-āmarśana-sāmānyāt dṛṣṭī saṃyojana-antaram
```

## 4. Grammar

**What is repeated?** Resolve *punas te pañcadhoditāḥ* into
*punaḥ te pañcadhā uditāḥ*. Read *te* with *uditāḥ*. The Bhāṣya
fills out the subject as *ta eva anuśayāḥ*, “those very anuśayas.”
What is done again is the teaching. *Pañcadhā* tells us how.

**Where does the first half end?** Stop after *uditāḥ*. The prose
gives five headings, takes up the first, lists nine fetters and
asks why two of those nine are needed for the five views. Only
now read the second half.

**Two of what?** Cover the English. Write a number over each noun.

> *dṛṣṭī saṃyojanāntaram*

Two views, one further fetter. Supply “constitute.” Go back
to [5.03](VAK_5.03.md#4-grammar)
and find the dual *parāmarśau*. Here those two overvaluations
are called *dṛṣṭī*. In the prose *ete … kṛte* means “these two
have been made [a further fetter].” Both words follow the gender
and number of *dṛṣṭī*.

**Which things are alike?** The verse gives a single ablative
ending. The prose uses it twice, first in *dravya-sāmānyāt*,
then in *parāmarśana-sāmānyāt*. In the first comparison put the
two views together on one side and the three on the other. In
the second, compare the two with one another. What do both do?

```nltk-fcfg
% start S
# tokens: saṃyojana-ādi-bhedena punaḥ te pañcadhā uditāḥ dravya-āmarśana-sāmānyāt dṛṣṭī saṃyojana-antaram
S[SEM=<(?a & ?b)>] -> SCHEME[SEM=?a] PAIR[SEM=?b]
SCHEME[SEM=<(Divisions(?s,?n) & BeginsWith(?s,?f))>] -> BY[CASE=ins,SEM=?f] AGAIN THESE[CASE=nom,NUM=?m,GEN=m,SEM=?s] FIVE[SEM=?n] STATED[CASE=nom,NUM=?m,GEN=m]
PAIR[SEM=<(TogetherForm(?p,?f) & ?g)>] -> GROUNDS[CASE=abl,SEM=?g] VIEWS[CASE=nom,NUM=du,GEN=f,SEM=?p] FETTER[CASE=nom,NUM=sg,GEN=n,SEM=?f]
BY[CASE=ins,SEM=<fetters>] -> 'saṃyojana-ādi-bhedena'
AGAIN -> 'punaḥ'
THESE[CASE=nom,NUM=pl,GEN=m,SEM=<anusayas>] -> 'te'
FIVE[SEM=<five>] -> 'pañcadhā'
STATED[CASE=nom,NUM=pl,GEN=m] -> 'uditāḥ'
GROUNDS[CASE=abl,SEM=<(EqualCount(pair,trio) & SharedAct(pair,overvaluing))>] -> 'dravya-āmarśana-sāmānyāt'
VIEWS[CASE=nom,NUM=du,GEN=f,SEM=<pair>] -> 'dṛṣṭī'
FETTER[CASE=nom,NUM=sg,GEN=n,SEM=<overvaluation>] -> 'saṃyojana-antaram'
```

```nltk-dep
'uditāḥ' -> 'saṃyojana-ādi-bhedena' | 'punaḥ' | 'te' | 'pañcadhā' | 'saṃyojana-antaram'
'saṃyojana-antaram' -> 'dravya-āmarśana-sāmānyāt' | 'dṛṣṭī'
```

## 5. Translation

### Literal Translation

> By a division beginning with fetters, those are again stated
> fivefold. On grounds of commonality in factors and in taking
> hold, the two views [constitute] a further fetter.

### Bhāṣya-informed study translation

> Those very anuśayas are taught again in five ways, beginning
> with fetters. The two views of overvaluation together form a
> further fetter. They equal the other three views in number of
> factors and share a way of taking hold.

## 6. Philosophical Translation

> I have a view. I also take it to be the highest. When I ask
> what has taken hold of me, which of these two judgments am
> I examining?

This is a study of the second judgment in the light of
[5.07](VAK_5.07_bhasya.md#3-continuous-translation). It illustrates
one of the two overvaluations. The other concerns what I take to
be a cause or a path.

## 7. Technical Vocabulary

| Term | Study rendering | What to ask |
|---|---|---|
| *Saṃyojana* | Fetter | What binds the person with respect to these dharmas? |
| *Dṛṣṭisaṃyojana* | Fetter of view | Which three views constitute it? |
| *Parāmarśa* | Overvaluation | What standing do I give to what I grasp? |
| *Āmarśana* | Taking hold | What act do the two have in common? |
| *Dravya* | Factor | In how many Realms and divisions does this view occur? |
| *Dṛṣṭyanuśaya* | View-anuśaya | Which of the five views still adheres here? |

## 8. Logical Determination

**How can a view adhere where the fetter of view does not bind?**
Read the [question and answer](VAK_5.41_bhasya.md#3-continuous-translation)
three times. Each time follow a different subject.

1. *Saṃprayukteṣu* describes the **dharmas**. Choose one conjoined
   with overvaluation of views, to be abandoned through Seeing cessation.
2. *Saṃyuktaḥ* describes the **person**. After Knowledge of origination
   and before Knowledge of cessation, attraction can bind this person
   by taking that dharma as Support. Which of the three views in the
   fetter of view can still reach it? The universal ones have been
   abandoned. The others neither take it as Support nor accompany it.
3. *Anuśete* has the **view-anuśaya** as subject. Overvaluation of
   views is itself a view. It still adheres through conjunction under
   the [rule of 5.18](VAK_5.18_bhasya.md#3-continuous-translation).

The tempting inference is “wherever any view adheres, the fetter
of view binds.” We have all five views available for the premise.
Only three can supply the conclusion.

**Where do the two eighteens come from?** Take one Realm first.
Count the divisions in which each view is abandoned through Seeing.
Use [5.04](VAK_5.04.md#8-logical-determination) and
[5.05](VAK_5.05.md#8-logical-determination) to check the extension
to the three Realms.

| View | Suffering | Origination | Cessation | Path | Three Realms |
|---|---:|---:|---:|---:|---:|
| Satkāya-view | 1 | – | – | – | 3 |
| False view | 1 | 1 | 1 | 1 | 12 |
| Extreme-grasping view | 1 | – | – | – | 3 |
| Overvaluation of views | 1 | 1 | 1 | 1 | 12 |
| Overvaluation of discipline and observance | 1 | – | – | 1 | 6 |

The first three give 3 + 12 + 3. The last two give 12 + 6.
In [5.38](VAK_5.38.md#8-logical-determination) only the six
were taken out of the thirty-six. Here the twelve cases of
overvaluation of views join those six.

**Does the count decide the division?** Exchange the two rows of
twelve. Both totals remain eighteen. The new pair loses the act
that the two overvaluations share. This is our test of the two
reasons given in the prose.

**A View as an Aspect.** Try our Organon proposal that an Aspect
is a function within an Essential Relation. I can deny something real
and then take that very denial to be supreme. What I asserted in the first
judgment functions as what is grasped in the second. The appraisal
itself is a view. Now mistake a practice for the Path. A practice
can occupy the place of what is grasped without being a view.

The last two formulas test these examples separately from the
Path case. In `Grasps` the first argument does the grasping.
We use *dṛṣṭi* for “view” throughout the translation and reserve
“Aspect” for the proposed reading.

The finite reading takes one person and one occasion from the
answer. `target` is the chosen dharma. `FetterOf` classifies a
kind of view. `Bound` records a judgment about a person here.

```nltk-sem
scheme : (Divisions(anusayas,five) & BeginsWith(anusayas,fetters))
pair : (TogetherForm(pair,overvaluation) & (EqualCount(pair,trio) & SharedAct(pair,overvaluing)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Divisions(anusayas,five) & BeginsWith(anusayas,fetters)) & (TogetherForm(pair,overvaluation) & (EqualCount(pair,trio) & SharedAct(pair,overvaluing))))

# THEORY division
# EXPECT division T
TogetherForm(trio,view_fetter) & Size(trio,eighteen) & Size(pair,eighteen)

# THEORY occasion
# EXPECT occasion T
Arisen(origin_knowledge) & -Arisen(cessation_knowledge) & Support(attraction,target) & Bound(person,attraction,target) & -Bound(person,view_fetter,target)

# THEORY adherence
# EXPECT adherence T
exists x.(View(x) & FetterOf(x,overvaluation) & Conjoined(x,target) & Unabandoned(x) & Adheres(x,target))

# THEORY inference
# EXPECT inference F
all x.((View(x) & Adheres(x,target)) -> Bound(person,view_fetter,target))

# THEORY count_alone
# EXPECT count_alone F
all x.(EqualCount(x,trio) -> SharedAct(x,overvaluing))

# THEORY view_of_view
# EXPECT view_of_view T
exists x.exists y.(View(x) & View(y) & Grasps(x,y) & -(x = y))

# THEORY grasped_is_view
# EXPECT grasped_is_view F
all x.all y.((View(x) & Grasps(x,y)) -> View(y))
```

```nltk-valuation
anusayas => anusayas
five => five
fetters => fetters
pair => pair
trio => trio
overvaluation => overvaluation
view_fetter => view_fetter
overvaluing => overvaluing
eighteen => eighteen
person => person
attraction => attraction
target => target
origin_knowledge => origin_knowledge
cessation_knowledge => cessation_knowledge
Divisions => {(anusayas,five)}
BeginsWith => {(anusayas,fetters)}
TogetherForm => {(pair,overvaluation), (trio,view_fetter)}
Size => {(pair,eighteen), (trio,eighteen), (exchanged,eighteen)}
EqualCount => {(pair,trio), (exchanged,trio)}
SharedAct => {(pair,overvaluing)}
View => {satkaya, denial, extreme, overviews, observance}
FetterOf => {(satkaya,view_fetter), (denial,view_fetter), (extreme,view_fetter), (overviews,overvaluation), (observance,overvaluation)}
Arisen => {origin_knowledge}
Support => {(attraction,target)}
Bound => {(person,attraction,target)}
Conjoined => {(overviews,target)}
Unabandoned => {overviews}
Adheres => {(overviews,target)}
Grasps => {(overviews,denial), (observance,practice)}
```

## 9. Interpretive Note

**An Organon experiment with persistence.** In the
[boat of 5.40](../workbooks/05-anusaya/VAK_5.40-DISTILLATION.md)
I can hold my place against the current. The bank appears stationary
to me. Has the current ceased to act? I can test that by lifting
the oars.

Here I can leave a number unchanged while losing the very operation
that warranted the grouping. What evidence would let me recognize
the persistence of an activity through a change in its appearance?
This is our question about *svadharma*. The [proposed word division](VAK_5.41_bhasya.md#5-translation-and-interpretation)
in the commentary uses *svabhāva* of the two views.

See the [Workbook](../workbooks/05-anusaya/VAK_5.41-WORKBOOK.md)
and [Distillation](../workbooks/05-anusaya/VAK_5.41-DISTILLATION.md).

## 10. OWL++ Seed

```text
Claim: BoundThroughSupport
    Subject: Person
    Predicate: boundBy
    Object: FetterOfAttraction
    WithRespectTo: SelectedDharma
    Stage: AfterKnowledgeOfOriginationBeforeKnowledgeOfCessation

Claim: ViewAdheresThroughConjunction
    Subject: OvervaluationOfViews
    Predicate: adheresTo
    Object: SelectedDharma
    Through: Conjunction
    Stage: AfterKnowledgeOfOriginationBeforeKnowledgeOfCessation

Claim: ViewFetterDoesNotBindHere
    Subject: Person
    Predicate: boundBy
    Object: FetterOfView
    Polarity: Negative
    WithRespectTo: SelectedDharma
    Stage: AfterKnowledgeOfOriginationBeforeKnowledgeOfCessation
```
