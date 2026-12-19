# VAK_5.09 — Four Inversions and Their Reach

## 1. Sanskrit (Devanāgarī)

```sanskrit
दृष्टित्रयाद्विपर्यासचतुष्कं विपरीततः ।
नितीरणात् समारोपात् संज्ञाचित्ते तु तद्वशात् ॥ ५.९ ॥
```

## 2. Sanskrit (IAST)

```text
dṛṣṭi-trayād viparyāsa-catuṣkaṃ viparītataḥ |
nitīraṇāt samāropāt saṃjñā-citte tu tad-vaśāt || 5.9 ||
```

The verse defines a technically restricted class of inversion. Four
`viparyāsas` arise from three views; Reflection and Consciousness are called
inverted through being governed by those primary view-inversions.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dṛṣṭi-trayāt` | ablative singular compound | from three views |
| `viparyāsa-catuṣkam` | nominative singular neuter compound | the fourfold inversion |
| `viparītataḥ` | ablatival adverb | because of contrariness |
| `nitīraṇāt` | ablative singular | because of decisive determination |
| `samāropāt` | ablative singular | because of superimposition |
| `saṃjñā-citte` | nominative dual neuter | Reflection and Consciousness |
| `tu` | contrastive particle | but, however |
| `tad-vaśāt` | ablative singular compound used adverbially | through being under its power |

Padaccheda: `dṛṣṭi-trayāt | viparyāsa-catuṣkam | viparītataḥ |
nitīraṇāt | samāropāt | saṃjñā-citte | tu | tad-vaśāt`.
The ablative `tad-vaśāt` refers back to the governing view-inversion;
the Bhāṣya names the associated `saṃjñā` and `citta` as its derivative
bearers.

The Bhāṣya supports `nitīraṇa` through the explanatory vocabulary
`nitīraka` and `santīraka`: decisively determining or fixing the cognitive
Support.

```text
# tokens: dṛṣṭi-trayāt viparyāsa-catuṣkam viparītataḥ nitīraṇāt samāropāt saṃjñā-citte tu tad-vaśāt
```

## 4. Grammar

From what do the four arise? *Dṛṣṭi-trayāt*, from three views. Why do these
qualify as inversions? The adverb *viparītataḥ* and the ablatives
*nitīraṇāt* and *samāropāt* supply three grounds.

The singular *viparyāsa-catuṣkam* collects the four into one group. At *tu*
the subject has changed to the dual *saṃjñā-citte*. Supply *viparyāsāv
uktau* from the Bhāṣya, “the two are called inversions.” *Tad-vaśāt*
explains why the name extends to them.

Notice how the commentary argues from case. *Aham* is “I,” *mama* “mine,”
*mayā* “by me,” *mahyam* “for me.” If a new case sufficed to make a new
view, where would one stop?

```nltk-fcfg
% start S
# tokens: dṛṣṭi-trayāt viparyāsa-catuṣkam viparītataḥ nitīraṇāt samāropāt saṃjñā-citte tu tad-vaśāt
S[SEM=<(?s & ?g & ?d)>] -> ORIGIN[SEM=?s] GROUNDS[SEM=?g] EXTENSION[SEM=?d]
ORIGIN[SEM=<From(?x,?s)>] -> SOURCE[CASE=abl,SEM=?s] GROUP[CASE=nom,NUM=sg,SEM=?x]
GROUNDS[SEM=<(Requires(?a) & Requires(?b) & Requires(?c))>] -> WHY[SEM=?a] REASON[CASE=abl,SEM=?b] REASON[CASE=abl,SEM=?c]
EXTENSION[SEM=<(?d & Governs(?v,reflection) & Governs(?v,consciousness))>] -> PAIR[CASE=nom,NUM=du,SEM=?d] BUT POWER[CASE=abl,SEM=?v]
SOURCE[CASE=abl,SEM=<three_views>] -> 'dṛṣṭi-trayāt'
GROUP[CASE=nom,NUM=sg,SEM=<four_inversions>] -> 'viparyāsa-catuṣkam'
WHY[SEM=<contrary>] -> 'viparītataḥ'
REASON[CASE=abl,SEM=<decisive>] -> 'nitīraṇāt'
REASON[CASE=abl,SEM=<imposition>] -> 'samāropāt'
PAIR[CASE=nom,NUM=du,GEN=n,SEM=<(Derivative(reflection) & Derivative(consciousness))>] -> 'saṃjñā-citte'
BUT -> 'tu'
POWER[CASE=abl,SEM=<inverted_view>] -> 'tad-vaśāt'
```

```nltk-dep
'viparyāsa-catuṣkam' -> 'dṛṣṭi-trayāt' | 'viparītataḥ' | 'nitīraṇāt' | 'samāropāt' | 'saṃjñā-citte'
'saṃjñā-citte' -> 'tu' | 'tad-vaśāt'
```

## 5. Translation

### Literal Translation

> From three views, the fourfold inversion, on grounds of contrariety,
> decisive determination and superimposition. Reflection and Consciousness,
> however, [are called inversions] through its power.

### Bhāṣya-informed study translation

> Four inversions derive from three views. Each is wholly contrary to its
> Support, determines it decisively and superimposes something upon it.
> Reflection and Consciousness, however, are called inverted under the power
> of the inverted view.

## 6. Philosophical Translation

> A proper inversion is not merely an incorrect statement. A governing view
> encounters a cognitive Support, determines it decisively under a contrary
> predicate, and superimposes that predicate as the form in which the Support
> is recognized. What is impermanent appears as permanent; suffering as
> pleasure; impurity as purity; non-self as self. Reflection and Consciousness
> then operate under this determination. Error has become formative: it
> organizes how Concrete Existence appears and thereby reproduces itself
> through the very field it has misconstrued.

This gives the genetic movement:

```text
governing view
    → contrary determination of ālambana
        → decisive fixation
            → positive superimposition
                → Reflection and Consciousness under its power
```

## 7. Technical Vocabulary

**`Viparyāsa` — technically proper inversion**

Not every error qualifies. The Bhāṣya requires contrariness, decisive fixing
of the cognitive Support, and positive superimposition.

**The four inversions**

```text
anitya → nitya     impermanent taken as permanent
duḥkha → sukha     suffering taken as pleasure
aśuci → śuci       impure taken as pure
anātman → ātman    non-self taken as self
```

**`Dṛṣṭitraya` — the three generative views**

The eternalist side of extreme-grasping view, overvaluation of views, and satkāya-view.
Annihilationism and false view proceed by negation. Overvaluation of
discipline and observance takes those practices alone to suffice for
purification. The objection concerns their sufficiency. They can contribute
to purification, which explains why the judgment is only partly contrary.

**`Nitīraṇa` — decisive determination**

The cognition does not merely entertain a predicate. It fixes its cognitive
Support under that predicate. This committed determination helps distinguish
inversion from a passing or indeterminate error.

**`Samāropa` — positive superimposition**

Attribution of a determination that does not belong to the Support. It
continues the contrast with `apavāda`, which cancels what does belong.

**`Abhāvamukhapravṛtta` — proceeding through absence**

The Bhāṣya's reason for excluding annihilationism and mithyādṛṣṭi from proper
inversion. Their error is denying or canceling, rather than positively
superimposing the contrary.

**`Dvimukhī` — two-faced**

Satkāya-view is articulated as “I” and “mine.” The possessive side does not
require an independent sixth view; it is a second face of the same
appropriative determination.

**`Saṃjñā` and `citta` — Reflection and Consciousness**

They are derivative inversion-bearers under `tadvaśa`, the power of the
primary view-inversion. The Bhāṣya does not extend ordinary usage to call every
associated factor, such as feeling, an inversion.

## 8. Logical Determination

How do three views yield four inversions? Eternalism takes the impermanent
as permanent. Overvaluation of views contributes two judgments, suffering as
pleasure and the impure as pure. Within satkāya-view the first account takes
the judgment of self. The reply asks whether “mine” belongs here too.

Test the three requirements separately. Denial fails to superimpose. Taking
observance alone to suffice for purification is only partly contrary.
Attachment need make no decisive judgment.

Each of the four contents can be considered under View, Reflection and
Consciousness. That gives twelve positions. Under *tad-vaśāt*, Reflection
and Consciousness receive the name through the power of the inverted view.
Counting twelve independent inversions would erase that dependence.

```nltk-sem
origin : From(four_inversions,three_views)
grounds : (Requires(contrary) & Requires(decisive) & Requires(imposition))
extension : (Derivative(reflection) & Derivative(consciousness) & Governs(inverted_view,reflection) & Governs(inverted_view,consciousness))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(From(four_inversions,three_views) & Requires(contrary) & Requires(decisive) & Requires(imposition) & Derivative(reflection) & Derivative(consciousness) & Governs(inverted_view,reflection) & Governs(inverted_view,consciousness))

# THEORY portions
# EXPECT portions T
Source(eternalism,permanence) & Source(overviews,pleasure) & Source(overviews,purity) & Source(self_view,selfhood)

# THEORY criteria
# EXPECT criteria T
all x.(Primary(x) <-> (Contrary(x) & Decides(x) & Adds(x)))

# THEORY exclusions
# EXPECT exclusions T
-Adds(annihilation) & -Adds(denial) & -Contrary(observance) & (Affliction(attachment) & -Decides(attachment))

# THEORY too_broad
# EXPECT too_broad F
all x.(Decides(x) -> Primary(x))

# THEORY dependent
# EXPECT dependent T
all x.(Derivative(x) -> (Governs(inverted_view,x) & -Primary(x)))

# THEORY independent
# EXPECT independent F
exists x.(Derivative(x) & Primary(x))
```

```nltk-valuation
annihilation => annihilation
attachment => attachment
consciousness => consciousness
contrary => contrary
decisive => decisive
denial => denial
eternalism => eternalism
four_inversions => four_inversions
imposition => imposition
inverted_view => inverted_view
observance => observance
overviews => overviews
permanence => permanence
pleasure => pleasure
purity => purity
reflection => reflection
self_view => self_view
selfhood => selfhood
three_views => three_views
From => {(four_inversions,three_views)}
Requires => {contrary, decisive, imposition}
Derivative => {reflection, consciousness}
Governs => {(inverted_view,reflection), (inverted_view,consciousness)}
Source => {(eternalism,permanence), (overviews,pleasure), (overviews,purity), (self_view,selfhood)}
Primary => {permanence, pleasure, purity, selfhood}
Contrary => {permanence, pleasure, purity, selfhood, denial, annihilation}
Decides => {permanence, pleasure, purity, selfhood, denial, annihilation, observance}
Adds => {permanence, pleasure, purity, selfhood, observance}
Affliction => {attachment}
```

## 9. Interpretive Note

VAK 5.09 shows how the Subject can inhere in an objective display while
misrecognizing its truth. `Ālambana` names the cognitive Support;
Condition and Object remain distinct project terms. The governing
view fixes that Support under an alien predicate, and Reflection
and Consciousness proceed within the resulting appearance.

```text
twofold objective display
    provides the transactional field

view-inversion
    determines how that field appears

Subject under anuśaya
    inhabits and reproduces the appearance

truth-seeing
    must transform the formative determination itself
```

This is why correcting an isolated output is insufficient. The system must
identify the schema that generated the output and reorganize the relation by
which Concrete Existence is recognized.

The Product of Absolute Logic is not created by the inversion. The inversion
is the failure to comprehend that Product in its adequate Concrete Existence:
it substitutes permanence, pleasure, purity, or selfhood for the determinations
actually displayed. Mārga must therefore do more than negate a proposition;
it must restore the Subject's adequate comprehension of the Product.

That is the Interpretation. The textual determination remains narrower:
Vasubandhu defines proper inversion through contrariness, decisive
determination, and superimposition, and makes Reflection and Consciousness
derivative from the governing view.

## 10. OWL++ Seed

```ttl
vak:VAK_5_09 a vak:Karika ;
    rdfs:label "VAK 5.09" ;
    vak:continues vak:VAK_5_08 ;
    vak:defines vak:ProperInversion ;
    vak:hasTopic vak:FourInversions .

vak:ProperInversion a vak:ErrorOperation ;
    vak:requiresCondition vak:Contrariness,
                          vak:DecisiveSupportDetermination,
                          vak:PositiveSuperimposition .

vak:PermanenceInversion
    vak:generatedBy vak:EternalistExtremeView ;
    vak:superimposes vak:Permanence ;
    vak:onSupport vak:ImpermanentDetermination .

vak:PleasureInversion
    vak:generatedBy vak:DrstiParamarsa ;
    vak:superimposes vak:Pleasure ;
    vak:onSupport vak:SufferingDetermination .

vak:PurityInversion
    vak:generatedBy vak:DrstiParamarsa ;
    vak:superimposes vak:Purity ;
    vak:onSupport vak:ImpureDetermination .

vak:SelfInversion
    vak:generatedBy vak:SatkayaDrsti ;
    vak:superimposes vak:Selfhood ;
    vak:onSupport vak:NonSelfDetermination .

vak:RecognitionInversion
    vak:derivativeFrom vak:ViewInversion ;
    vak:governedBy vak:ViewInversion .

vak:ConsciousnessInversion
    vak:derivativeFrom vak:ViewInversion ;
    vak:governedBy vak:ViewInversion .
```

The seed distinguishes the generating view from the derivative inversion of
Reflection and Consciousness. It also encodes positive superimposition rather
than flattening every error into a generic false value.
