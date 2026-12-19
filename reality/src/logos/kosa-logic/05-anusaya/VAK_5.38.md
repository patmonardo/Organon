# VAK_5.38 — Four Appropriations and Ignorance

## 1. Sanskrit (Devanāgarī)

```sanskrit
यथोक्ता एव साविद्या द्विधा दृष्टिविवेचनात् ।
उपादानानि अविद्या तु ग्राहिका नेति मिश्रिता ॥ ५.३८ ॥
```

## 2. Sanskrit (IAST)

```text
yathoktā eva sāvidyā dvidhā dṛṣṭivivecanāt |
upādānāni avidyā tu grāhikā neti miśritā || 5.38 ||
```

In [5.37](VAK_5.37.md#8-logical-determination) we set the views
apart. Now we must reach into that very group and take six out.
Meanwhile the fifteen cases of ignorance lose their separate heading.
Follow the two operations before counting the result.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *yathā-uktāḥ* | participial expression, nominative masculine plural | as just described |
| *eva* | restrictive particle | those very ones |
| *sa-avidyāḥ* | adjective, nominative masculine plural | with ignorance included |
| *dvidhā* | adverb | in two |
| *dṛṣṭi-vivecanāt* | ablative neuter singular | by separating the views |
| *upādānāni* | predicate noun, nominative neuter plural | appropriations |
| *avidyā* | nominative feminine singular | ignorance |
| *tu* | adversative particle | however |
| *grāhikā* | feminine agent noun, nominative singular | one that grasps |
| *na* | negative particle | denies grasping |
| *iti* | closes the thought giving the reason | on this ground |
| *miśritā* | past passive participle, nominative feminine singular | mixed in |

```text
# tokens: yathā-uktāḥ eva sa-avidyāḥ dvidhā dṛṣṭi-vivecanāt upādānāni avidyā tu grāhikā na iti miśritā
```

## 4. Grammar

**Which noun is missing?** Go back one sentence in the Bhāṣya.
*Oghavad yogā veditavyāḥ* ends 5.37. Pick up *yogāḥ* as the
masculine plural subject of *yathoktāḥ*. The particle *eva* insists
on the identity of the material. We have those very *yogas* again.

**Hear ignorance twice.** The first time, it is tucked inside an
adjective. Resolve *sāvidyā* here as *sa-avidyāḥ*, “with ignorance.”
The prose opens the compound twice with *sahāvidyayā*. Undo that
sandhi and we have *saha* with the instrumental *avidyayā*. Once
with desire and once with existence. The second time, *avidyā tu*,
ignorance stands on its own as the subject of a new sentence.

**Where does the first sentence end?** Carry *dvidhā* into
*dṛṣṭivivecanāt*. What we divide in two is the group of views.
Read one word into the next line and stop at *upādānāni*. This
neuter plural names what the masculine plural *yogāḥ* now count as.
The commentator stops at exactly this point to do the reckoning.

**What does the negative deny?** Separate *neti* into *na* and *iti*.

> *Avidyā tu grāhikā na* — “Ignorance, however, does not grasp.”
>
> *Iti miśritā* — “For that reason it is mixed in.”

Both *grāhikā* and *miśritā* agree with *avidyā*. The first tells
us what is denied of ignorance. The second tells us what the
classifiers do with it. The object of grasping comes from the prose
immediately before the verse resumes, *bhavagrahaṇāt*.

```nltk-fcfg
% start S
# tokens: yathā-uktāḥ eva sa-avidyāḥ dvidhā dṛṣṭi-vivecanāt upādānāni avidyā tu grāhikā na iti miśritā
S[SEM=<(?a & ?b)>] -> DIVISION[REF=?i,SEM=?a] EXPLANATION[REF=?i,SEM=?b]
DIVISION[REF=?i,SEM=<(Recast(?y,?r) & Includes(?r,?i) & Split(?v,?t))>] -> STATED[CASE=nom,NUM=?n,GEN=m,SEM=?y] EXACT WITH[CASE=nom,NUM=?n,GEN=m,SEM=?i] TWO[SEM=?t] SPLIT[CASE=abl,NUM=sg,SEM=?v] RESULT[CASE=nom,NUM=?n,GEN=n,SEM=?r]
EXPLANATION[REF=?i,SEM=<(-Grasps(?i,existence) & Mixed(?i))>] -> SUBJECT[CASE=nom,NUM=?n,GEN=?g,SEM=?i] BUT GRASPER[CASE=nom,NUM=?n,GEN=?g] NEG REASON MIXED[CASE=nom,NUM=?n,GEN=?g]
STATED[CASE=nom,NUM=pl,GEN=m,SEM=<yokes>] -> 'yathā-uktāḥ'
EXACT -> 'eva'
WITH[CASE=nom,NUM=pl,GEN=m,SEM=<ignorance>] -> 'sa-avidyāḥ'
TWO[SEM=<two>] -> 'dvidhā'
SPLIT[CASE=abl,NUM=sg,SEM=<views>] -> 'dṛṣṭi-vivecanāt'
RESULT[CASE=nom,NUM=pl,GEN=n,SEM=<appropriations>] -> 'upādānāni'
SUBJECT[CASE=nom,NUM=sg,GEN=f,SEM=<ignorance>] -> 'avidyā'
BUT -> 'tu'
GRASPER[CASE=nom,NUM=sg,GEN=f] -> 'grāhikā'
NEG -> 'na'
REASON -> 'iti'
MIXED[CASE=nom,NUM=sg,GEN=f] -> 'miśritā'
```

```nltk-dep
'upādānāni' -> 'yathā-uktāḥ' | 'dṛṣṭi-vivecanāt' | 'miśritā'
'yathā-uktāḥ' -> 'eva' | 'sa-avidyāḥ'
'dṛṣṭi-vivecanāt' -> 'dvidhā'
'miśritā' -> 'avidyā'
'avidyā' -> 'tu' | 'grāhikā'
'grāhikā' -> 'na' | 'iti'
```

## 5. Translation

### Literal Translation

> Those very [*yogas*] as stated, with ignorance included, are the
> appropriations upon dividing the views in two. Ignorance, however,
> is mixed in on the ground that it does not grasp.

### Bhāṣya-informed study translation

> To obtain the four appropriations, take the *yogas* just described.
> Include ignorance with desire and with existence, and divide the
> views in two. Ignorance is counted with the others because it does
> not grasp existence.

## 6. Philosophical Translation

> I give up something I enjoy. I take this very relinquishment to
> guarantee my purity. What have I taken hold of in giving it up?

This is our Organon exercise on the second example in the Bhāṣya.

## 7. Technical Vocabulary

| Term | Study rendering | What to watch |
|---|---|---|
| *Upādāna* | Appropriation | Ask what grasps and what is grasped. |
| *Kāmopādāna* | Appropriation of desire | The first group receives the five cases of ignorance in Desire. |
| *Ātmavādopādāna* | Appropriation of a doctrine of self | The second receives the ten higher cases. Its new name can mislead us about its members. |
| *Dṛṣṭyupādāna* | Appropriation of views | Thirty views remain after the division. |
| *Śīlavratopādāna* | Appropriation of discipline and observance | The six concern the efficacy attributed to a practice. |
| *Asaṃprakhyāna* | Non-discernment | The characteristic assigned to ignorance. |
| *Apaṭutva* | Lack of sharpness | Compare the *paṭutva* of views in [5.37](VAK_5.37_bhasya.md#4-argument-and-doctrinal-determination). |
| *Chandarāga* | Desire and attachment | Read with the locative naming what they are directed toward. |

## 8. Logical Determination

**Can we produce the four classes?** Begin with the four *yogas*.
Distribute the fifteen cases of ignorance by realm. We now have
three groups. Divide the thirty-six views and we have four again.

| Appropriation | From 5.37 | Result |
|---|---|---:|
| Desire | 29 + 5 from Desire | 34 |
| Doctrine of self | 28 + 10 from Form and Formless | 38 |
| Views | 36 less the six taken out | 30 |
| Discipline and observance | 2 in each of three realms | 6 |

**Why six?** The two classes of people in the examples might tempt
us to multiply two by three. Check [5.04](VAK_5.04.md#8-logical-determination)
and [5.08](VAK_5.08_bhasya.md#L84-L109). The two occurrences in each
realm differ in how the view is abandoned. One is abandoned through
Seeing suffering, the other through Seeing the Path. The householder and the person who has gone
forth illustrate how the view misleads. They supply no rule assigning
one person to each mode of abandonment.

**Which group contains the self-view?** The thirty-eight under
*ātmavāda* consist of attachment, conceit, ignorance and doubt.
Every one of the thirty-six views has already gone elsewhere.
The [view of self or mine](VAK_5.07_bhasya.md#L67-L84) is among
the thirty. The name of a class alone cannot tell us what it contains.

**Why does ignorance lose its place?** In [5.36](VAK_5.36.md#8-logical-determination)
the question was what serves as root. Here it is what grasps existence.
Ignorance lacks sharpness and is said to be no grasper. To infer
grasping from being root would require a premise the passage never gives.

**What does the closing citation change?** In the count I can point
to a view and say, “This is one of the thirty.” Now read *sūtre tu*
and follow the argument to *kāmādiṣu*. If I appropriate that very
view, the view is what my desire and attachment are directed toward.
Which of these two questions does the number thirty answer?

The model retains the count and the two mistaken means–end judgments.
*TakenAsMeans* records what the person believes. The false readings
test the scope of the claims in this model.

```nltk-sem
division : (Recast(yokes,appropriations) & Includes(appropriations,ignorance) & Split(views,two))
explanation : (-Grasps(ignorance,existence) & Mixed(ignorance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Recast(yokes,appropriations) & Includes(appropriations,ignorance) & Split(views,two) & -Grasps(ignorance,existence) & Mixed(ignorance))

# THEORY root
# EXPECT root T
RootOf(ignorance,them_all) & -Grasps(ignorance,existence)

# THEORY implied
# EXPECT implied F
all x.(RootOf(x,them_all) -> Grasps(x,existence))

# THEORY redistribution
# EXPECT redistribution T
Goes(desire_ignorance,desire) & Goes(higher_ignorance,self_doctrine)

# THEORY single
# EXPECT single F
exists x.(Goes(desire_ignorance,x) & Goes(higher_ignorance,x))

# THEORY division
# EXPECT division T
Goes(remaining_views,views) & Goes(observance,discipline)

# THEORY four
# EXPECT four T
all x.(Heading(x) <-> exists y.Goes(y,x))

# THEORY fifth
# EXPECT fifth F
Heading(ignorance) & Includes(appropriations,ignorance)

# THEORY practices
# EXPECT practices T
TakenAsMeans(householder,fasting,heaven) & TakenAsMeans(renunciant,avoidance,purity)

# THEORY exchanged
# EXPECT exchanged F
TakenAsMeans(householder,fasting,purity) | TakenAsMeans(renunciant,avoidance,heaven)
```

```nltk-valuation
appropriations => appropriations
desire => desire
desire_ignorance => desire_ignorance
discipline => discipline
higher_ignorance => higher_ignorance
ignorance => ignorance
observance => observance
remaining_views => remaining_views
self_doctrine => self_doctrine
two => two
views => views
yokes => yokes
existence => existence
them_all => them_all
householder => householder
fasting => fasting
heaven => heaven
renunciant => renunciant
avoidance => avoidance
purity => purity
Recast => {(yokes,appropriations)}
Includes => {(appropriations,ignorance)}
Split => {(views,two)}
Grasps => {(appropriations,existence)}
Mixed => {ignorance}
RootOf => {(ignorance,them_all)}
TakenAsMeans => {(householder,fasting,heaven), (renunciant,avoidance,purity)}
Goes => {(desire_yoke,desire), (desire_ignorance,desire), (existence_yoke,self_doctrine), (higher_ignorance,self_doctrine), (remaining_views,views), (observance,discipline)}
Heading => {desire, self_doctrine, views, discipline}
Size => {(desire,count_34), (self_doctrine,count_38), (views,count_30), (discipline,count_6)}
```

## 9. Interpretive Note

**A question for the Subjective Wheel.** In [Loka 3.28](../03-loka/VAK_3.28_bhasya.md#L486-L502)
we followed Craving into appropriation and appropriation into the
accumulation of karma productive of renewed existence. Here we can
ask the living individual a more exact question. When I keep an
observance because I am convinced it will purify me, where in that
account is the observance, where is the view and where is my attachment
to it?

The [Distillation](../workbooks/05-anusaya/VAK_5.38-DISTILLATION.md)
tries varying one of these at a time. The comparison with 3.28 is
our proposal for study. The verse itself ends at *miśritā*.

## 10. OWL++ Seed

```text
Claim: IgnoranceIncluded
    Scope: AppropriationCount
    Subject: Ignorance
    Predicate: countedWithOthers
    Ground: DoesNotGraspExistence

Claim: SixViewsCountApart
    Scope: AppropriationCount
    Subject: OvervaluationOfDisciplineAndObservance
    Predicate: countedSeparately
    Grounds: OpposesPath, MisleadsBothGroups

Claim: AppropriatingAView
    Scope: ReadingOfSutraConclusionWithLoka328
    Subject: DesireAndAttachment
    Predicate: directedToward
    Object: View
```

The [Workbook](../workbooks/05-anusaya/VAK_5.38-WORKBOOK.md) records
the textual warrants. Keep the third claim distinct from the first
two when asking what a member of the enumeration is.
