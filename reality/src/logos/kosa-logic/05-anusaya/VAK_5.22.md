# VAK_5.22 — Four Ways to Answer a Question

## 1. Sanskrit (Devanāgarī)

```sanskrit
एकांशतो व्याकरणं विभज्य परिपृच्छ्य च ।
स्थाप्यं च मरणोत्पत्तिविशिष्टात्मान्यतादिवत् ॥ ५.२२ ॥
```

## 2. Sanskrit (IAST)

```text
ekāṃśato vyākaraṇaṃ vibhajya paripṛcchya ca |
sthāpyaṃ ca maraṇotpatti-viśiṣṭātmānyatādivat || 5.22 ||
```

The verse distinguishes four forms of responsible answer. The immediate
occasion is lexical: the ethically indeterminate `avyākṛta` of VAK 5.19–5.21
must not be confused with a question called `avyākṛta` because it is to be set
aside.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ekāṃśataḥ` | indeclinable adverb | categorically, from one determinate side |
| `vyākaraṇam` | nominative or accusative singular neuter | answer, exposition, determinate declaration |
| `vibhajya` | absolutive of `vi-√bhaj` | after dividing or distinguishing |
| `paripṛcchya` | absolutive of `pari-√prach` | after questioning in return |
| `sthāpyam` | gerundive of `√sthā` | to be set aside as presently framed |
| `maraṇa` | compound member | death |
| `utpatti` | compound member | arising, renewed birth |
| `viśiṣṭa` | compound member | superior, distinguished |
| `ātma-anyatā` | compound member | otherness of self; clarified through being and Bases |
| `ādi-vat` | indeclinable compound | as in these and similar examples |

The final compound gives the four examples in order. The Bhāṣya clarifies the
last as the question whether a being is other than or non-other than the
Bases.

```text
# tokens: ekāṃśataḥ vyākaraṇam vibhajya paripṛcchya ca sthāpyam ca maraṇa utpatti viśiṣṭa ātma-anyatā ādi-vat
```

## 4. Grammar

Read *vyākaraṇam* with each of the first three expressions. *Ekāṃśataḥ* says
how one answers. The two absolutives say what one does first. *Vibhajya*
divides the cases. *Paripṛcchya* puts a question back to the speaker.

At *sthāpyam* the construction changes. The Bhāṣya expands it as
*sthāpanīyaḥ praśnaḥ*. The question itself is to be set aside. The ending
*-vat* introduces examples. Read the long compound in the order given by the
prose, one example for each response.

```nltk-fcfg
% start S
# tokens: ekāṃśataḥ vyākaraṇam vibhajya paripṛcchya ca sthāpyam ca maraṇa utpatti viśiṣṭa ātma-anyatā ādi-vat
S[SEM=<?m(?a,?b,?c,?d)>] -> METHODS[SEM=?m] CASES[FIRST=?a,SECOND=?b,THIRD=?c,FOURTH=?d]
METHODS[SEM=<\w x y z.(Reply(w,?a) & Reply(x,?b) & Reply(y,?c) & Reply(z,?d))>] -> DIRECT[SEM=?a] ANSWER[GEN=n,NUM=sg] DIVIDE[FORM=abs,SEM=?b] ASK[FORM=abs,SEM=?c] AND DEFER[FORM=gerundive,SEM=?d] AND
CASES[FIRST=?a,SECOND=?b,THIRD=?c,FOURTH=?d] -> DEATH[SEM=?a] BIRTH[SEM=?b] RANK[SEM=?c] SELF[SEM=?d] LIKE
DIRECT[SEM=<categorical>] -> 'ekāṃśataḥ'
ANSWER[NUM=sg,GEN=n] -> 'vyākaraṇam'
DIVIDE[FORM=abs,SEM=<divide>] -> 'vibhajya'
ASK[FORM=abs,SEM=<ask_back>] -> 'paripṛcchya'
AND -> 'ca'
DEFER[FORM=gerundive,SEM=<set_aside>] -> 'sthāpyam'
DEATH[SEM=<death>] -> 'maraṇa'
BIRTH[SEM=<rebirth>] -> 'utpatti'
RANK[SEM=<rank>] -> 'viśiṣṭa'
SELF[SEM=<otherness>] -> 'ātma-anyatā'
LIKE -> 'ādi-vat'
```

```nltk-dep
'vyākaraṇam' -> 'ekāṃśataḥ' | 'vibhajya' | 'paripṛcchya' | 'sthāpyam' | 'ādi-vat'
'paripṛcchya' -> 'ca'
'sthāpyam' -> 'ca'
'ādi-vat' -> 'maraṇa' | 'utpatti' | 'viśiṣṭa' | 'ātma-anyatā'
```

## 5. Translation

### Literal Translation

> An answer is given categorically, after dividing the cases or after
> questioning in return. A question may also be set aside. So with death,
> arising, superiority, the otherness of self and the like.

### Bhāṣya-informed study translation

> One answers categorically, distinguishes cases, asks a question in return,
> or sets the question aside. The respective examples concern death, rebirth,
> relative superiority and whether a being is distinct from the Bases.

## 6. Philosophical Translation

> Reason must determine a question before it determines an answer. Where the
> matter is complete, it asserts; where one apparent subject conceals distinct
> conditions, it divides; where a relational predicate lacks its correlate, it
> asks in return; where the proposed substantial subject is unestablished,
> it sets the question aside. Suspension here is neither ignorance nor
> indecision. It is the positive judgment that the requested predication cannot
> truthfully be made in the form offered.

The four operations are:

```text
assert
    complete determination

distinguish
    internally differentiated determination

return-question
    missing relational determination

set aside
    unestablished substantial subject in the initial example
```

Right answer is the correspondence between answer-form and the logical form
of the matter.

## 7. Technical Vocabulary

**Two senses of `avyākṛta`**

```text
avyākṛta-dharma
    ethically indeterminate

avyākṛta-praśna
    a question left undeclared because it must be set aside
```

The identity of the Sanskrit word does not imply identity of logical function.
This distinction motivates the Bhāṣya's transition to the four answer modes.

**`Ekāṃśa-vyākaraṇa` — categorical answer**

The Bhāṣya's initial example asks whether all beings will die. The determination
admits the direct answer that they will. The Ābhidharmikas further associate
this mode with convergence upon the relevant meaning.

**`Vibhajya-vyākaraṇa` — answer after division**

Renewed arising requires distinction: those with defilement arise again;
those without it do not. The expanded Bhāṣya illustrates recursive analysis
from dharmas through time, Base, ethical status, abstention, its root, and
disclosing or non-disclosing form.

**`Paripṛcchya-vyākaraṇa` — answer through counter-question**

“Is a human superior?” lacks a comparison class. Relative to gods, inferior;
relative to bad destinies, superior. The counter-question elicits the missing
correlate rather than evading judgment.

**`Sthāpanīya-praśna` — question to be set aside**

Whether a being is other than or non-other than the Bases presupposes a
real entity capable of entering those alternatives. The Bhāṣya denies that
such an entity has been established, comparing the question to predicating a
complexion of a barren woman's son.

**Alternative teacher and Ābhidharmika analyses**

The Bhāṣya records disagreement about whether some examples are categorical
or divisive and about whether setting aside counts as an answer. The fourfold
scheme therefore requires judgment; it is not a surface-syntactic algorithm.

**Mahāsāṅghika sūtra tradition**

The final cited recension supplies its own examples of the four modes. This
supports the sūtra-grounded status of the scheme while preserving differences
in scholastic application.

## 8. Logical Determination

“Will all beings die?” Both people in the example will die. Only one will be
reborn. So a second speaker can answer “Will all be reborn?” categorically.
No. Now ask of those who die which will be reborn. The answer must
distinguish those who still have afflictions from those free of them.

“Is a human superior?” leaves out the term of comparison. Ask for it and the
answer can change. The last example assumes an independently existing being
whose identity with the Bases could be decided. Setting that question aside
answers a question about the presupposition. It leaves both proposed
alternatives unasserted.

```nltk-sem
methods : \w x y z.(Reply(w,categorical) & Reply(x,divide) & Reply(y,ask_back) & Reply(z,set_aside))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Reply(death,categorical) & Reply(rebirth,divide) & Reply(rank,ask_back) & Reply(otherness,set_aside))

# THEORY death
# EXPECT death T
all x.(Being(x) -> Dies(x))

# THEORY universal
# EXPECT universal F
all x.(Being(x) -> Reborn(x))

# THEORY division
# EXPECT division T
all x.((Being(x) & Dies(x)) -> (Reborn(x) <-> Afflicted(x)))

# THEORY relative
# EXPECT relative T
Superior(god,human) & Superior(human,lower)

# THEORY absolute
# EXPECT absolute F
all x.(Comparator(x) -> Superior(human,x))

# THEORY withheld
# EXPECT withheld T
Reply(otherness,set_aside) & -Affirmed(identity) & -Affirmed(difference)
```

```nltk-valuation
ask_back => ask_back
categorical => categorical
death => death
difference => difference
divide => divide
god => god
human => human
identity => identity
lower => lower
otherness => otherness
rank => rank
rebirth => rebirth
set_aside => set_aside
Reply => {(death,categorical), (rebirth,divide), (rank,ask_back), (otherness,set_aside)}
Being => {first, second}
Dies => {first, second}
Reborn => {first}
Afflicted => {first}
Comparator => {god, lower}
Superior => {(god,human), (human,lower)}
Affirmed => {death}
```

## 9. Interpretive Note

VAK 5.22 gives the theoretical side of Path an explicit discipline. Theory is
not a stock of propositions mechanically applied to every prompt. It is the
capacity to determine what form of judgment the object and question can bear.
The answer is true only when its form has been generated from the form of the
matter.

This is also Hegelian dialectic properly understood. Dialectic is not the
external production of a contradiction followed by a compromise. It follows
the determination until its own form shows whether it can be asserted,
internally divided, completed through a missing relation, or rejected because
its presupposed subject is void.

```text
immediate judgment
    is tested by its own determinacy

internal difference
    is articulated rather than suppressed

missing relation
    is made explicit

false presupposition
    receives determinate negation
```

The Aṣṭāṅga–Bhūmi relation can now be refined:

```text
Aṣṭāṅga as Path in itself
    contains the rational forms of adequate judgment and response

Bhūmi as Path in appearance
    is the concrete situation in which the correct form must be enacted
```

Knowing the four modes abstractly is not yet Path. Path appears when the
appropriate mode is actually selected for this question, this interlocutor,
and this objective matter. Conversely, no successful-looking reply counts as
Path if its form falsifies the matter it answers.

All four fundamental determinations organize the response:

```text
hetu
    the question's logical form and presupposition generating the answer-mode

phala
    the determinate answer, division, counter-question, or setting-aside

āśraya
    Basis in which this question and answer operate; an Organon extension

ālambana
    Support taken by the questioning cognition; distinct from its Condition
```

When the proposed substantial being is not established, the source sets its
question aside. When the matter asked about requires division, the answer
must divide. When the objective relation lacks its correlate, a
counter-question supplies it. The resulting `phala` is therefore generated by
the actual `hetu` of the question-form rather than imposed from outside.

This is Absolute Logic at the scale of dialogue: Reason does not merely answer
an externally given form. It determines whether that form is adequate, repairs
it where possible, and refuses to actualize a false presupposition. The Product
is the responsible answer whose form and content have become one determination.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is the fourfold
answer scheme, the distinction between the two senses of `avyākṛta`, the
Bhāṣya's recursive analysis, and its explicit debates over classification.

## 10. OWL++ Seed

```ttl
vak:VAK_5_22 a vak:Karika ;
    rdfs:label "VAK 5.22" ;
    vak:continues vak:VAK_5_21 ;
    vak:hasTopic vak:FourAnswerModes,
                 vak:QuestionFormDetermination .

vak:FourAnswerModes
    vak:includes vak:CategoricalAnswer,
                 vak:DividedAnswer,
                 vak:CounterQuestion,
                 vak:SetAside .

vak:CategoricalAnswer
    vak:requires vak:CompleteUnconditionalDetermination .

vak:DividedAnswer
    vak:requires vak:ConditionallyDifferentiatedMatter .

vak:CounterQuestion
    vak:requires vak:MissingRelationalCorrelate .

vak:EvasiveRequesterExchange
    vak:uses vak:CounterQuestionWithoutSuppliedDivision .

vak:SetAside
    vak:illustratedBy vak:BeingApartFromBasesQuestion,
                      vak:WorldLimitQuestion .

vak:ExplicitSetAsideDeclaration
    vak:answers vak:QuestionOfAnswerability .

vak:EthicallyIndeterminateDharma
    owl:distinctFrom vak:SetAsideQuestion .

vak:ResponsibleAnswerProduct
    vak:generatedBy vak:QuestionFormAsHetu ;
    vak:hasResultFunction vak:PhalaFunction ;
    vak:hasBasis vak:AsrayaFunction ;
    vak:takesSupport vak:AlambanaFunction .
```

The seed treats answer-mode selection as a judgment about the question itself.
It distinguishes lack of knowledge from a positive determination that the
question cannot be answered as framed.
