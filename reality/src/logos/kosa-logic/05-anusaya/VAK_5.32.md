# VAK_5.32 — Bearing Anuśaya and the First Genetic Sequence

## 1. Sanskrit (Devanāgarī)

```sanskrit
द्विधा सानुशयं क्लिष्टमक्लिष्टमनुशायकैः ।
मोहाकाङ्क्षा ततो मिथ्यादृष्टिः सत्कायदृक्ततः ॥ ५.३२ ॥
```

## 2. Sanskrit (IAST)

```text
dvidhā sānuśayaṃ kliṣṭam akliṣṭam anuśāyakaiḥ |
mohākāṅkṣā tato mithyādṛṣṭiḥ satkāyadṛk tataḥ || 5.32 ||
```

The verse first applies the completed Support ordering to the predicate
`sānuśaya`, then opens a genetic account of how the ten anuśayas arise.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dvidhā` | adverb | in two ways |
| `sa-anuśayam` | nominative neuter singular in this clause | bearing anuśaya, predicate of the understood `cittam` |
| `kliṣṭam` | nominative neuter singular, qualifying understood `cittam` | defiled Consciousness |
| `akliṣṭam` | nominative neuter singular, qualifying understood `cittam` | non-defiled Consciousness |
| `anuśāyakaiḥ` | instrumental plural | through anuśayas that actually lie latent or adhere |
| `mohākāṅkṣā` | continuous reading in our text and Pradhan | the Bhāṣya explains how a confused person comes to doubt |
| `mohāt` | ablative singular of `moha` in Gokhale | from delusion |
| `kāṅkṣā` | nominative singular feminine in Gokhale | doubt, explained by `vicikitsā` |
| `tataḥ` | ablatival adverb | from that, thereafter |
| `mithyā-dṛṣṭiḥ` | nominative singular feminine | false view |
| `satkāya-dṛk` | nominative singular feminine, shortened from `satkāya-dṛṣṭi` | Satkāya-view, taking the Bases as self |

The Bhāṣya requires the cautious translation “non-defiled” for `akliṣṭa` here:
such a Consciousness is not conjoined with affliction, yet may still stand as Support for
an unabandoned anuśaya.

```text
# tokens: dvidhā sa-anuśayam kliṣṭam akliṣṭam anuśāyakaiḥ mohāt kāṅkṣā tataḥ mithyā-dṛṣṭiḥ satkāya-dṛk tataḥ
```

## 4. Grammar

Read the first line as two sentences. The Bhāṣya restores *cittam* in
each. The brackets show what we supply in reading the verse.

- *dvidhā sānuśayaṃ kliṣṭam [cittam]* — Defiled [Consciousness] bears
  anuśaya in two ways.
- *akliṣṭam [cittam sānuśayam] anuśāyakaiḥ* — Non-defiled [Consciousness
  bears anuśaya] through those that adhere.

The three forms in *-am* could each stand in the nominative or accusative
neuter singular. Here we have a nominal sentence. *Kliṣṭam* and *akliṣṭam*
qualify the subject in turn. *Sānuśayam* predicates something of each.
Carry that predicate across the break. Leave *dvidhā*, “in two ways,”
with the first clause.

What work does the instrumental plural *anuśāyakaiḥ* do? It answers
“through which anuśayas?” The commentary expands it to *anuśayānaiḥ
eva*, “only through those adhering.” The force of “only” in the study
translation comes from that *eva*.

The opening question in the [Bhāṣya](VAK_5.32_bhasya.md#2-continuous-sanskrit)
makes the change of subject audible. *Yair anuśayaiḥ* asks by virtue of
which anuśayas a Consciousness bears the designation. *Te ’nuśayāḥ*
picks up those very anuśayas as subject of *anuśerate*. Where do they
adhere? *Tasmin citte*, “in that Consciousness.” We must keep the same
pair throughout the question.

### 5.32cd · From what?

The prose interrupts the verse to ask *kathaṃ pravṛttiḥ*, “How do
they come into operation?” The verbs we need now are *utpadyate*,
“arises,” and *pravartate*, “comes into operation.”

The opening has two readings. [Pradhan, p. 304](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=162)
prints *mohākāṅkṣā* as in our Sanskrit above. His note 11 records a
manuscript reading beginning *mohāt*. [Gokhale, V.33, p. 91](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=11)
prints *mohāt kāṅkṣā*. The final *t* of the ablative would stand before
*k*. We therefore have a choice of readings here. Simply dividing the
printed *mohākāṅkṣā* into two words cannot recover that *t*.

The grammar below tests **Gokhale’s reading**. Follow the ablative
through the two occurrences of *tataḥ*, “from that.”

| What arises? | From what? | What the Bhāṣya supplies |
|---|---|---|
| *kāṅkṣā*, doubt | *mohāt*, from delusion | *mūḍhasya*, in the person already confused |
| *mithyādṛṣṭiḥ*, false view | the first *tataḥ* | *vicikitsāyāḥ*, from doubt |
| *satkāyadṛk*, Satkāya-view | the final *tataḥ* | *mithyādṛṣṭeḥ*, from false view |

The last *tataḥ* comes **after** the name of the new view. Read back
past *satkāyadṛk* to find its antecedent. The Bhāṣya makes the direction
explicit in *mithyādṛṣṭeḥ kila satkāyadṛṣṭiḥ pravartate*. Its *kila*
gives us “we are told.”

```nltk-fcfg
% start S
# tokens: dvidhā sa-anuśayam kliṣṭam akliṣṭam anuśāyakaiḥ mohāt kāṅkṣā tataḥ mithyā-dṛṣṭiḥ satkāya-dṛk tataḥ
S[SEM=<(?a & ?b)>] -> BEARING[SEM=?a] ORDER[SEM=?b]
BEARING[SEM=<(Ways(?d,?w) & OnlyBy(?c,?a))>] -> TWICE[SEM=?w] BEARS[CASE=nom,GEN=?g,NUM=?n] DEFILED[CASE=nom,GEN=?g,NUM=?n,SEM=?d] NONDEFILED[CASE=nom,GEN=?g,NUM=?n,SEM=?c] ADHERING[CASE=ins,NUM=pl,SEM=?a]
ORDER[SEM=<(Next(?m,?d) & Next(?d,?f) & Next(?f,?s))>] -> DELUSION[CASE=abl,SEM=?m] DOUBT[CASE=nom,GEN=f,SEM=?d] THEN FALSE[CASE=nom,GEN=f,SEM=?f] SELF[CASE=nom,GEN=f,SEM=?s] THEN
TWICE[SEM=<two>] -> 'dvidhā'
BEARS[CASE=nom,GEN=n,NUM=sg] -> 'sa-anuśayam'
DEFILED[CASE=nom,GEN=n,NUM=sg,SEM=<defiled>] -> 'kliṣṭam'
NONDEFILED[CASE=nom,GEN=n,NUM=sg,SEM=<nondefiled>] -> 'akliṣṭam'
ADHERING[CASE=ins,NUM=pl,SEM=<adherence>] -> 'anuśāyakaiḥ'
DELUSION[CASE=abl,NUM=sg,SEM=<ignorance>] -> 'mohāt'
DOUBT[CASE=nom,GEN=f,SEM=<doubt>] -> 'kāṅkṣā'
THEN -> 'tataḥ'
FALSE[CASE=nom,GEN=f,SEM=<denial>] -> 'mithyā-dṛṣṭiḥ'
SELF[CASE=nom,GEN=f,SEM=<satkaya>] -> 'satkāya-dṛk'
```

```nltk-dep
'sa-anuśayam' -> 'dvidhā' | 'kliṣṭam' | 'akliṣṭam' | 'kāṅkṣā'
'akliṣṭam' -> 'anuśāyakaiḥ'
'kāṅkṣā' -> 'mohāt' | 'mithyā-dṛṣṭiḥ'
'mithyā-dṛṣṭiḥ' -> 'tataḥ' | 'satkāya-dṛk'
'satkāya-dṛk' -> 'tataḥ'
```

## 5. Translation

### Literal Translation

> Defiled [Consciousness] bears anuśaya in two ways, the non-defiled through
> those that adhere. From delusion, doubt. From that, false view. From that,
> Satkāya-view.

### Bhāṣya-informed study translation

> Defiled Consciousness bears anuśaya in two ways. The anuśaya may adhere
> to it, or it may have been abandoned and still be conjoined with it.
> Non-defiled Consciousness bears an anuśaya only when that anuśaya
> adheres by taking it as Support.
> From delusion comes doubt. From doubt arises false view.
> From false view arises Satkāya-view.

## 6. Philosophical Translation

> What warrants saying that a Consciousness bears an affliction? We may
> be able to say of that very affliction that it no longer adheres. In
> that case the judgment rests on its conjunction with the Consciousness.
> Where the Consciousness is non-defiled, the ground must be sought in
> the affliction that takes it as Support and adheres there.
>
> A person hears both sides and hesitates. A mistaken certainty then
> settles the question. What was denied of the Bases gives way to
> something positively asserted of them. One takes them to be self.

## 7. Technical Vocabulary

**`Sānuśaya` — bearing or accompanied by anuśaya**

A broader predicate than actual latent adherence. Its truth must be accompanied
by a statement of its ground.

**`Anuśayāna` — actually lying latent or adhering**

The Bhāṣya's stricter relational determination. An unabandoned anuśaya actually
adheres when it is conjoined with the Consciousness or takes that Consciousness as Support.

**`Ananuśayāna` — not actually adhering**

An anuśaya may no longer satisfy the strict latent relation because it has been
abandoned, while a Consciousness conjoined with it is nevertheless called `sānuśaya`
through accompaniment.

**`Sahitatva` — being accompanied by**

The Bhāṣya's ground for the second way in which defiled Consciousness bears the
`sānuśaya` predicate.

**`Kliṣṭa` and `akliṣṭa` — defiled and non-defiled**

These distinguish whether Consciousness is defiled. They do not alone state whether an
unabandoned anuśaya can take that Consciousness as Support.

**`Kāṅkṣā` and `vicikitsā` — doubt**

The prose names the doubt *vicikitsā*. It gives the two positions
(*pakṣadvayam*) the person has heard. Is this suffering or is it not?

**`Mithyāniścaya` — false ascertainment**

The doubter arrives at a determination and is wrong. The example of
false view is *nāsti duḥkham*, “There is no suffering.”

**`Satkāyadṛṣṭi` — Satkāya-view**

[5.07](VAK_5.07_bhasya.md#3-continuous-translation) gives both “self”
and “mine.” Here *ātmataḥ* selects the first. The person seizes on the
Bases as self. *Abhiniveśa* expresses the tenacity of that grasp.

## 8. Logical Determination

[5.31](VAK_5.31.md#8-logical-determination) let us ask which anuśayas
adhere to a Cognition. Now someone tells us that a Consciousness bears a
particular anuśaya. Can we work backwards and infer that it adheres?

**Keep the anuśaya fixed.** Suppose it is conjoined with a defiled
Consciousness and has been abandoned. It no longer adheres. Why can
we still call that Consciousness *sānuśaya* on its account? The Bhāṣya
answers with a single ablative, *tat-sahita-tvāt*, “because it is
accompanied by it.” Conjunction warrants the designation even here.

| Relation of this anuśaya to this Consciousness | Abandoned? | Does it adhere? | Does the Consciousness bear it? |
|---|---|---|---|
| Conjoined | No | Yes | Yes |
| Conjoined | Yes | No | Yes, through accompaniment |
| Takes it as eligible Support only | No | Yes | Yes |
| Takes it as Support only | Yes | No | No, on the reading below |

The last row tests a genuine difficulty. The [opening reply](VAK_5.32_bhasya.md#2-continuous-sanskrit)
also mentions those taking the Consciousness as Support. In explaining
the verse, the commentator limits the appeal to accompaniment to
*conjoined* anuśayas. The table follows that explanation. Its last
“No” concerns the particular anuśaya in question. Another one might
adhere to the same Consciousness.

**Now take a non-defiled Consciousness.** The first two rows are
unavailable. If it bears this anuśaya, the anuśaya adheres by taking
the Consciousness as Support. Here the inference succeeds. Conversely,
even an unabandoned anuśaya can take a higher level as Support without
adhering there. That limit comes from [5.18](VAK_5.18.md#8-logical-determination).

In the model, *Remains* means unabandoned. *Eligible* picks out the
Support pairs that meet the conditions of 5.18 before we ask about
abandonment. The [Workbook](../workbooks/05-anusaya/VAK_5.32ab-WORKBOOK.md)
separates the commentator’s explanation from our test of its limits.

### 5.32cd · Which judgment has been made?

Listen first for *idam*, “this.” The person in doubt has heard two
positions about **this**. Neither has yet been adopted. Even choosing
the negative answer, “This is not suffering,” would leave open whether
there is suffering elsewhere. Now listen to *nāsti duḥkham*. The
demonstrative has disappeared. “There is no suffering” denies the Truth
itself. Compare [5.07](VAK_5.07_bhasya.md#3-continuous-translation).

**Try the inference.** Imagine two cases. The first does not count as
suffering. The other does. In this interpretation the negative answer
about the first is true and the denial is false. This is our test of the
two sentences. It makes no claim about which dharmas actually constitute
suffering. The Bhāṣya explains the change by *mithyāniścaya*, a false
ascertainment. It never says the doubter first chose the negative answer.

What must be added for Satkāya-view? Go back to the distinction in 5.07
between denying and superimposing. *Skandhān*, “the Bases,” is the
object of *apohya*, “having excluded.” Keep those same Bases in view
through *ātmato ’bhiniveśāt*, “because one fastens on them as self.”
Excluding them from suffering leaves the further act of grasping them
as self to be explained.

In the tests *Next* records the order of afflictions in this account.
The valuation uses *denial* for the example of false view and
*ignorance* for the opening delusion, following the
[tenfold list](VAK_5.03.md#8-logical-determination). *IsSuffering*
applies only to the other example, leaving the first as “this.”
Try the [exercise](../workbooks/05-anusaya/VAK_5.32cd-DISTILLATION.md)
before reading the formulas.

```nltk-sem
bearing : (Ways(defiled,two) & OnlyBy(nondefiled,adherence))
order : (Next(ignorance,doubt) & Next(doubt,denial) & Next(denial,satkaya))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Ways(defiled,two) & OnlyBy(nondefiled,adherence) & Next(ignorance,doubt) & Next(doubt,denial) & Next(denial,satkaya))

# THEORY accompanied
# EXPECT accompanied T
Joined(old,tainted) & Bears(tainted,old) & -Adheres(old,tainted)

# THEORY equivalent
# EXPECT equivalent F
all x.all y.(Bears(x,y) -> Adheres(y,x))

# THEORY conjoined
# EXPECT conjoined T
all x.all y.(Joined(x,y) -> (Adheres(x,y) <-> Remains(x)))

# THEORY grounds
# EXPECT grounds T
all x.all y.(Bears(y,x) <-> (Adheres(x,y) | Joined(x,y)))

# THEORY restricted
# EXPECT restricted T
all x.all y.(Adheres(x,y) <-> (Remains(x) & (Joined(x,y) | (Takes(x,y) & Eligible(x,y)))))

# THEORY association
# EXPECT association F
all x.(Bears(clear,x) -> Joined(x,clear))

# THEORY higher
# EXPECT higher F
all x.all y.((Remains(x) & Takes(x,y)) -> Adheres(x,y))

# THEORY clean
# EXPECT clean T
all x.(Bears(clear,x) -> (Takes(x,clear) & Adheres(x,clear) & -Joined(x,clear)))

# THEORY support
# EXPECT support F
all x.(Takes(x,clear) -> Bears(clear,x))

# THEORY sequence
# EXPECT sequence T
Next(ignorance,doubt) & Next(doubt,denial) & Next(denial,satkaya)

# THEORY immediate
# EXPECT immediate F
Next(doubt,satkaya) & Next(denial,satkaya)

# THEORY scope
# EXPECT scope T
-IsSuffering(this_case) & exists x.(Example(x) & IsSuffering(x))

# THEORY denial_from_one
# EXPECT denial_from_one F
-IsSuffering(this_case) -> -exists x.(Example(x) & IsSuffering(x))
```

```nltk-valuation
adherence => adherence
clear => clear
defiled => defiled
denial => denial
doubt => doubt
ignorance => ignorance
old => old
satkaya => satkaya
tainted => tainted
two => two
nondefiled => nondefiled
Ways => {(defiled,two)}
OnlyBy => {(nondefiled,adherence)}
Joined => {(old,tainted), (current,tainted)}
Remains => {current, active, lower}
Takes => {(active,clear), (abandoned,clear), (active,tainted), (lower,higher)}
Eligible => {(active,clear), (abandoned,clear), (active,tainted)}
Adheres => {(current,tainted), (active,clear), (active,tainted)}
Bears => {(tainted,old), (tainted,current), (tainted,active), (clear,active)}
this_case => first_example
Example => {first_example, other_example}
IsSuffering => {other_example}
Next => {(ignorance,doubt), (doubt,denial), (denial,satkaya)}
```

## 9. Interpretive Note

**Source determination.** The matrix is now applied to the grounds upon which
Consciousness is called `sānuśaya`. The Bhāṣya distinguishes conjunction, Support
relation, actual latent adherence, and accompaniment. It then asks how the ten
anuśayas arise and begins their genetic ordering from ignorance.

**The reason for the judgment.** Two ways of adhering were distinguished
in 5.18. Here *dvidhā* counts two ways of bearing anuśaya. Both ways of
adhering belong under the first. Only the abandoned, conjoined case calls
for a second ground, accompaniment.

**How a view arises.** The first *tataḥ* connects doubt to false view.
The prose explains the transition by false ascertainment. The second
*tataḥ* connects false view to Satkāya-view. Here the prose supplies
grasping at the Bases as self. These explanations have different jobs.
One tells us how a question gets settled. The other tells us what the
person now takes the Bases to be.

**Organon reading.** An account of how someone came to a judgment can
be right even when that judgment is false. The [Workbook](../workbooks/05-anusaya/VAK_5.32cd-WORKBOOK.md)
asks which words explain the judgment and which would warrant it.
[5.33](VAK_5.33_bhasya.md#3-continuous-translation) begins with a new
*tataḥ*. What can be said to last forever or to be annihilated once a
self has been posited?

## 10. OWL++ Seed

```text
Class: Consciousness
Class: DefiledConsciousness
    SubClassOf: Consciousness
Class: NonDefiledConsciousness
    SubClassOf: Consciousness
Class: Anusaya
Class: AttributionGround

ObjectProperty: isConjoinedWith
    Domain: Consciousness
    Range: Anusaya

ObjectProperty: isTakenAsSupportBy
    Domain: Consciousness
    Range: Anusaya

ObjectProperty: bearsAnusayaBy
    Domain: Consciousness
    Range: AttributionGround

ObjectProperty: isEligibleSupportFor
    Domain: Consciousness
    Range: Anusaya

DataProperty: isAbandoned
    Domain: Anusaya
    Range: Boolean

Rule: DefiledConsciousness(?c)
    AND Anusaya(?a)
    AND isAbandoned(?a, true)
    AND isConjoinedWith(?c, ?a)
    -> bearsAnusayaBy(?c, Accompaniment)

Rule: Anusaya(?a)
    AND isAbandoned(?a, false)
    AND [isConjoinedWith(?c, ?a)
         OR (isTakenAsSupportBy(?c, ?a) AND isEligibleSupportFor(?c, ?a))]
    -> bearsAnusayaBy(?c, ActualLatentAdherence)

Process: ErrorGenesis
    Ignorance
    -> Doubt
    -> FalseView
    -> SelfView

Explanation: Doubt -> FalseView
    FalseAscertainment

Explanation: FalseView -> SelfView
    GraspingTheBasesAsSelf
```

The seed records both the ground-sensitive predicate and the mediated error
sequence. No single `hasAffliction` relation can substitute for either.
