# VAK_6.50 — Knowing After Exhaustion and Right View

## 1. Sanskrit (Devanāgarī)

```sanskrit
यद्यकोप्यः क्षयज्ञानादनुत्पादमतिर्न चेत् ।
क्षयज्ञानमशैक्षी वा दृष्टिः सर्वस्य सार्हतः ॥ ६.५० ॥
```

## 2. Sanskrit (IAST)

```text
yady akopyaḥ kṣayajñānād anutpādamatir na cet |
kṣayajñānam aśaikṣī vā dṛṣṭiḥ sarvasya sā 'rhataḥ || 6.50 ||
```

The Bhāṣya returns to [6.45](VAK_6.45.md). What arises immediately
after the first Knowing of exhaustion? The answer turns on *akopyaḥ*.
A second question, whether an immovable arhat ever has right View,
accounts for the final three words.

The standalone `vakobhau.txt`, lines 1104–1105, has *anutpādamatiḥ na*
and *aśaikṣo*. The study follows the continuous *anutpādamatir na* of
[Gokhale, p. 94, VI.51](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
For feminine *aśaikṣī* compare Gokhale, [Pradhan, p. 369](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=194)
and the running quotation [369|01]. The [prose](VAK_6.50_bhasya.md#2-continuous-sanskrit)
twice supplies *aśaikṣī samyagdṛṣṭiḥ*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **yadi** | conditional particle | if |
| **akopyaḥ** | masculine nominative singular | immovable, predicated of the arhat |
| **kṣaya-jñānāt** | neuter ablative singular | immediately after Knowing of exhaustion |
| **anutpāda-matiḥ** | feminine nominative singular | cognition of non-arising, glossed *anutpādajñāna* |
| **na cet** | negation and conditional particle | if [the arhat is] not [immovable] |
| **kṣaya-jñānam** | neuter nominative singular | another occurrence of Knowing of exhaustion |
| **aśaikṣī** | feminine nominative singular adjective | beyond training, qualifying View |
| **vā** | disjunctive particle | or |
| **dṛṣṭiḥ** | feminine nominative singular | View, specified as right View |
| **sarvasya** | masculine genitive singular determiner | of every |
| **sā** | feminine nominative singular demonstrative | that [View] |
| **arhataḥ** | masculine genitive singular of *arhant-* | of an arhat |

```text
# tokens: yadi akopyaḥ kṣaya-jñānāt anutpāda-matiḥ na cet kṣaya-jñānam aśaikṣī vā dṛṣṭiḥ sarvasya sā arhataḥ
```

## 4. Grammar

**What is supplied twice?** *Yadi + akopyaḥ* gives *yady akopyaḥ*.
The prose expands the condition as *akopyadharmā ced arhan bhavati*.
The ablative *kṣayajñānāt* becomes *kṣayajñānād* before the following
vowel. Its temporal force comes from *samanantaram* and the supplied
verb *utpadyate*, “arises.” Recover that same ablative and verb after
*na cet*. The new nominative *kṣayajñānam* names the successor.
The recurrence is of a kind of Knowing, with two distinct occurrences.

**Where does the negation fall?** *Anutpādamatiḥ* becomes
*anutpādamatir* before *na*. The Bhāṣya quotes *na cet* separately
and restores *na ced akopyadharmā bhavati*. The negation belongs to
the condition. *Vā* presents two possible answers in this second case.
It intervenes between *aśaikṣī* and the noun *dṛṣṭiḥ* it qualifies.

**What does “that” resume?** Both *matiḥ* and *dṛṣṭiḥ* are feminine.
Agreement alone leaves two candidates. In the prose the question
*kiṃ … sā naivotpadyate* asks whether that cognition never arises
for the immovable arhat. The reply names *samyagdṛṣṭiḥ* after Knowing
of non-arising. This fixes *sā* as View. *Sarvasya … arhataḥ* encloses
the pronoun and extends the answer to every arhat.

```nltk-fcfg
% start S
# tokens: yadi akopyaḥ kṣaya-jñānāt anutpāda-matiḥ na cet kṣaya-jñānam aśaikṣī vā dṛṣṭiḥ sarvasya sā arhataḥ
S[SEM=<((all x.(?arhat(x) -> ((?stable(x) -> CanFollow(x,?from,?next)) & (?neg(?stable)(x) -> ?choices(x)(?from))))) & ?all(?arhat)(?view))>] -> IF TEST[CASE=nom,GEN=m,NUM=sg,SEM=?stable] AFTER[CASE=abl,NUM=sg,SEM=?from] FIRST[CASE=nom,NUM=sg,SEM=?next] ELSE[SEM=?neg] OPTIONS[SEM=?choices,VIEW=?view,GEN=?g,NUM=?n] EVERY[CASE=gen,GEN=?a,NUM=?b,SEM=?all] THAT[CASE=nom,GEN=?g,NUM=?n,REF=?view] ARHAT[CASE=gen,GEN=?a,NUM=?b,SEM=?arhat]
ELSE[SEM=?neg] -> NEG[SEM=?neg] IFAGAIN
OPTIONS[SEM=<?or(?repeat)(?view)>,VIEW=?view,GEN=?g,NUM=?n] -> REPEAT[CASE=nom,GEN=n,NUM=sg,SEM=?repeat] BEYOND[CASE=nom,GEN=?g,NUM=?n] OR[SEM=?or] VIEW[CASE=nom,GEN=?g,NUM=?n,SEM=?view]
IF -> 'yadi'
TEST[CASE=nom,GEN=m,NUM=sg,SEM=<\x.Immovable(x)>] -> 'akopyaḥ'
AFTER[CASE=abl,GEN=n,NUM=sg,SEM=<exhaustion>] -> 'kṣaya-jñānāt'
FIRST[CASE=nom,GEN=f,NUM=sg,SEM=<nonarising>] -> 'anutpāda-matiḥ'
NEG[SEM=<\P x.-P(x)>] -> 'na'
IFAGAIN -> 'cet'
REPEAT[CASE=nom,GEN=n,NUM=sg,SEM=<exhaustion>] -> 'kṣaya-jñānam'
BEYOND[CASE=nom,GEN=f,NUM=sg] -> 'aśaikṣī'
OR[SEM=<\a b x y.(CanFollow(x,y,a) & CanFollow(x,y,b))>] -> 'vā'
VIEW[CASE=nom,GEN=f,NUM=sg,SEM=<rightview>] -> 'dṛṣṭiḥ'
EVERY[CASE=gen,GEN=m,NUM=sg,SEM=<\P y.all x.(P(x) -> Available(x,y))>] -> 'sarvasya'
THAT[CASE=nom,GEN=f,NUM=sg,REF=<rightview>] -> 'sā'
ARHAT[CASE=gen,GEN=m,NUM=sg,SEM=<\x.Arhat(x)>] -> 'arhataḥ'
```

```nltk-dep
'anutpāda-matiḥ' -> 'akopyaḥ' | 'kṣaya-jñānāt' | 'kṣaya-jñānam'
'akopyaḥ' -> 'yadi'
'kṣaya-jñānam' -> 'cet' | 'dṛṣṭiḥ'
'cet' -> 'na'
'dṛṣṭiḥ' -> 'aśaikṣī' | 'vā' | 'sā'
'sā' -> 'sarvasya' | 'arhataḥ'
```

The dependency tree places both genitives under *sā* to keep their
surface order. The feature grammar unifies them and links *sā* to
View using the reference resolved by the commentary.

## 5. Translation

### Literal Translation

> If [the arhat is] immovable, after Knowing of exhaustion [arises]
> cognition of non-arising. If not, [there arises] Knowing of
> exhaustion or View beyond training. That [View is] every arhat's.

### Bhāṣya-informed study translation

> For an immovable arhat, Knowing of non-arising immediately follows
> Knowing of exhaustion. Otherwise, either Knowing of exhaustion arises
> again or right View beyond training arises. That View can arise for
> every arhat.

## 6. Philosophical Translation

“I have done what was to be done.” What would warrant adding,
“I shall never have to do it again”? The first judgment already
expresses completion. The possibility of falling away bears on
the second. The distinction concerns what the completed course
entitles the practitioner to know.

## 7. Technical Vocabulary

**`Kṣayajñāna / anutpādamati` — completion and non-arising**

In [6.45](VAK_6.45.md) the first Knowing of exhaustion is the last
liberation Path. Here *anutpādamati* is glossed as *anutpādajñāna*.
[7.07](../07-jnana/VAK_7.07_bhasya.md#2-continuous-sanskrit) gives
the content in terms of the four tasks. Suffering has been fully
known, origin abandoned, cessation realized and the Path cultivated.
Knowing of non-arising adds that none of these tasks has to be
performed again. That later formulation informs §6 above.

**`Akopyadharman / parihāṇisaṃbhava` — immovability and possible falling away**

The prose gives a reason in the ablative, *parihāṇisaṃbhavāt*.
The possibility of falling away excludes Knowing of non-arising in
the second case. No actual fall is asserted. The scope of falling
away from arhatship becomes a matter of dispute in
[6.58](VAK_6.58_bhasya.md).

**`Aśaikṣī samyagdṛṣṭi` — right View beyond training**

[7.01](../07-jnana/VAK_7.01_bhasya.md#2-continuous-sanskrit)
distinguishes both Knowings from View. The commentary here gives
two ways right View can enter the sequence.

| Arhat | Immediately after Knowing of exhaustion | After Knowing of non-arising |
|---|---|---|
| Immovable | Knowing of non-arising | Knowing of non-arising again or right View |
| Falling away possible | Knowing of exhaustion again or right View | This case does not reach Knowing of non-arising |

## 8. Logical Determination

`CanFollow(x,y,z)` means that for arhat x a cognition of kind z can
immediately follow one of kind y. Each alternative licensed by *vā*
is possible. The conjunction joins permissions for different courses.
An individual next moment has one cognition. `Available` leaves the
position in the course open.

The finite model represents both cases. The extra checks constrain
the first successor for the immovable arhat, exclude Knowing of
non-arising when falling away is possible and test the two *kadācit*
alternatives supplied by the Bhāṣya. The last test deliberately moves
“every” into the question about the immediately following moment.

```nltk-sem
immovable : (all x.((Arhat(x) & Immovable(x)) -> CanFollow(x,exhaustion,nonarising)))
otherwise : (all x.((Arhat(x) & -Immovable(x)) -> (CanFollow(x,exhaustion,exhaustion) & CanFollow(x,exhaustion,rightview))))
scope : (all x.(Arhat(x) -> Available(x,rightview)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x.(Arhat(x) -> ((Immovable(x) -> CanFollow(x,exhaustion,nonarising)) & (-Immovable(x) -> (CanFollow(x,exhaustion,exhaustion) & CanFollow(x,exhaustion,rightview)))))) & (all x.(Arhat(x) -> Available(x,rightview))))
# THEORY first
# EXPECT first T
(all x y.((Arhat(x) & Immovable(x) & CanFollow(x,exhaustion,y)) -> (y=nonarising)))
# THEORY exclusion
# EXPECT exclusion T
(all x.(Arhat(x) -> ((-Immovable(x) <-> MayFall(x)) & (MayFall(x) -> -Available(x,nonarising)))))
# THEORY later
# EXPECT later T
(all x.((Arhat(x) & Immovable(x)) -> (CanFollow(x,nonarising,nonarising) & CanFollow(x,nonarising,rightview))))
# THEORY access
# EXPECT access T
(all x y z.(CanFollow(x,y,z) -> (Available(x,y) & Available(x,z))))
# THEORY immediate
# EXPECT immediate F
(all x.(Arhat(x) -> CanFollow(x,exhaustion,rightview)))
```

```nltk-valuation
exhaustion => exhaustion
nonarising => nonarising
rightview => rightview
Arhat => {fixed,other}
Immovable => {fixed}
MayFall => {other}
CanFollow => {(fixed,exhaustion,nonarising),(fixed,nonarising,nonarising),(fixed,nonarising,rightview),(other,exhaustion,exhaustion),(other,exhaustion,rightview)}
Available => {(fixed,exhaustion),(fixed,nonarising),(fixed,rightview),(other,exhaustion),(other,rightview)}
```

## 9. Interpretive Note

**The Copular Middle — Sat / Asat.** In [6.49](VAK_6.49.md#9-interpretive-note)
the question was “an exit from what?” Here put the negative in three
different places.

1. Right View does **not immediately follow** Knowing of exhaustion for
   the immovable arhat.
2. Right View **never arises** for the immovable arhat.
3. The work already accomplished **need not be done again**.

The Bhāṣya invites the second judgment as a question and answers it
with *sarvasya*, “of every [arhat].” The first judgment stands. The
third belongs to the account of non-arising in 7.07. The work need
never be repeated, yet the Knowing that it need never be repeated
can itself arise again. The two occurrences of *kadācit* make room
for precisely that recurrence.

This is the Organon reading of the End. What is finished is a task.
Knowing and View still have a course.

## 10. OWL++ Seed

```text
Class: Arhat
Class: ImmovableArhat
  SanskritLabel: akopyadharman
Class: ArhatCapableOfFallingAway
Class: KnowingOfExhaustion
  SanskritLabel: kṣayajñāna
Class: KnowingOfNonArising
  SanskritLabel: anutpādajñāna
Class: RightViewBeyondTraining
  SanskritLabel: aśaikṣī samyagdṛṣṭi

ObjectProperty: immediatelyFollowedBy
ObjectProperty: mayBeFollowedBy
ObjectProperty: availableTo
ObjectProperty: excludes

ExhaustionKnowingOfImmovableArhat immediatelyFollowedBy KnowingOfNonArising
ExhaustionKnowingOfOtherArhat mayBeFollowedBy KnowingOfExhaustion
ExhaustionKnowingOfOtherArhat mayBeFollowedBy RightViewBeyondTraining
KnowingOfNonArising mayBeFollowedBy KnowingOfNonArising
KnowingOfNonArising mayBeFollowedBy RightViewBeyondTraining
RightViewBeyondTraining availableTo EveryArhat
PossibilityOfFallingAway excludes KnowingOfNonArising

KārikāRule: Right View beyond training is available to every arhat.
BhāṣyaRule: After Knowing of non-arising either that Knowing or right View may arise.
ProjectRule: Distinguish repetition of Knowing from repetition of the task known as complete.
```
