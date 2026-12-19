# VAK_5.34 — Conditions for an Affliction to Arise

## 1. Sanskrit (Devanāgarī)

```sanskrit
अप्रहीणादनुशयाद्विषयात् प्रत्युपस्थितात् ।
अयोनिशो मनस्कारात् क्लेशः संपूर्णकारणः ॥ ५.३४ ॥
```

## 2. Sanskrit (IAST)

```text
aprahīṇād anuśayād viṣayāt pratyupasthitāt |
ayoniśo manaskārāt kleśaḥ saṃpūrṇakāraṇaḥ || 5.34 ||
```

[5.33](VAK_5.33.md#8-logical-determination) gave an order of arising.
What brings one affliction into operation on this occasion?

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `aprahīṇāt` | ablative singular past passive participle with negative prefix | from what has not been abandoned |
| `anuśayāt` | ablative singular masculine | from an anuśaya, here the unabandoned afflictive cause |
| `viṣayāt` | ablative singular masculine | from a Condition |
| `pratyupasthitāt` | ablative singular past passive participle | from what has become present |
| `ayoniśaḥ` | adverbial form | unwisely, without proceeding according to the proper ground or source |
| `manaskārāt` | ablative singular masculine | from attention or mental application |
| `kleśaḥ` | nominative singular masculine | affliction arising in this causal account |
| `saṃpūrṇa-kāraṇaḥ` | nominative singular masculine compound | whose causes are complete |

Read the three ablative phrases with the verb *utpadyate*, “arises,”
supplied by the commentary. The last compound qualifies *kleśaḥ*.

```text
# tokens: aprahīṇāt anuśayāt viṣayāt pratyupasthitāt ayoniśaḥ manaskārāt kleśaḥ saṃpūrṇa-kāraṇaḥ
```

## 4. Grammar

Start with the last two words. *Kleśaḥ* and *saṃpūrṇakāraṇaḥ* are
masculine nominative singular. Expand the possessive compound as
*saṃpūrṇāni kāraṇāni yasya*, “whose causes are complete.” What bears
that description? The affliction.

Now ask *from what* it arises. Five words have ablative endings.
They give three answers.

| Phrase before sandhi | How the words go together |
|---|---|
| *aprahīṇāt anuśayāt* | The participle precedes its noun. Which anuśaya? One that remains unabandoned. |
| *viṣayāt pratyupasthitāt* | The participle follows its noun. Which Condition? One that has become present. |
| *ayoniśaḥ manaskārāt* | The adverb says how one attends. Only *manaskārāt* is ablative here. |

Before the vowel of *anuśayāt* and the voiced *v* of *viṣayāt*, final
*t* becomes *d*. Thus the first pair reads *aprahīṇād anuśayād*. Before
*m* the adverb appears as *ayoniśo*. Read *manaskārāt* with the other
two ablative nouns across the line break.

### Where does the sentence end?

Read the [running Sanskrit](VAK_5.34_bhasya.md#2-continuous-sanskrit).
It stops quoting the verse at *kleśaḥ*. After the example and the
three powers the prose ends with *yaḥ*. Now supply the last word of
the verse. The relative pronoun and *saṃpūrṇakāraṇaḥ* agree with
*kleśaḥ*. The word that closes the verse also limits the generalization
in the commentary.

```nltk-fcfg
% start S
# tokens: aprahīṇāt anuśayāt viṣayāt pratyupasthitāt ayoniśaḥ manaskārāt kleśaḥ saṃpūrṇa-kāraṇaḥ
S[SEM=<(Qualified(?k,?q) & ?a & ?b & ?c)>] -> CAUSE[SEM=?a] CONDITION[SEM=?b] APPLICATION[SEM=?c] AFFLICTION[CASE=nom,NUM=?n,GEN=?g,SEM=?k] COMPLETE[CASE=nom,NUM=?n,GEN=?g,SEM=?q]
CAUSE[SEM=<Power(?x,?p)>] -> LEFT[CASE=abl,NUM=?n,GEN=?g,SEM=?x] LATENT[CASE=abl,NUM=?n,GEN=?g,SEM=?p]
CONDITION[SEM=<Power(?x,?p)>] -> OBJECT[CASE=abl,NUM=?n,GEN=?g,SEM=?p] HERE[CASE=abl,NUM=?n,GEN=?g,SEM=?x]
APPLICATION[SEM=<Power(?x,?p)>] -> UNWISE[SEM=?x] ATTENTION[CASE=abl,SEM=?p]
LEFT[CASE=abl,NUM=sg,GEN=m,SEM=<unabandoned>] -> 'aprahīṇāt'
LATENT[CASE=abl,NUM=sg,GEN=m,SEM=<cause>] -> 'anuśayāt'
OBJECT[CASE=abl,NUM=sg,GEN=m,SEM=<condition>] -> 'viṣayāt'
HERE[CASE=abl,NUM=sg,GEN=m,SEM=<present>] -> 'pratyupasthitāt'
UNWISE[SEM=<unwise>] -> 'ayoniśaḥ'
ATTENTION[CASE=abl,NUM=sg,SEM=<application>] -> 'manaskārāt'
AFFLICTION[CASE=nom,NUM=sg,GEN=m,SEM=<affliction>] -> 'kleśaḥ'
COMPLETE[CASE=nom,NUM=sg,GEN=m,SEM=<full>] -> 'saṃpūrṇa-kāraṇaḥ'
```

```nltk-dep
'anuśayāt' -> 'aprahīṇāt'
'kleśaḥ' -> 'anuśayāt' | 'viṣayāt' | 'manaskārāt' | 'saṃpūrṇa-kāraṇaḥ'
'viṣayāt' -> 'pratyupasthitāt'
'manaskārāt' -> 'ayoniśaḥ'
```

## 5. Translation

### Literal Translation

> From an unabandoned anuśaya, from a Condition now present, from unwise
> attention, [arises] an affliction whose causes are complete.

### Bhāṣya-informed study translation

> When its causes are complete, an affliction arises from an unabandoned
> anuśaya, a Condition now present and unwise attention to that Condition.

## 6. Philosophical Translation

> What I have yet to abandon, what now comes before me, and how I
> attend to it all enter into the arising of attachment. The presence
> of a Thing answers only one of these questions.

This reading follows the complete case. The Bhāṣya immediately asks us
to consider how much of it carries over to an arhat liable to fall away.

## 7. Technical Vocabulary

**`Kāraṇa` and `hetu` — cause in two uses**

The prose opens with three *kāraṇas*. When it assigns a power to each,
*hetu* names the cause in the first position. Keep this difference in
view when the commentator later says *na hetubalena*.

**`Aprahīṇa` and `aparijñāta` — unabandoned and not fully comprehended**

The verse uses the first word. The example adds the second. Both
qualify the same anuśaya of attachment.

**`Pratyupasthita-viṣaya` — Condition now present**

The example speaks of dharmas conducive to an outbreak of sensual
attachment. *Ābhāsagatāḥ* says they have come into view.

**`Ayoniśo manaskāra` — unwise attention**

The manner of attending supplies the third contribution. *Tatra* in
the example ties the attention to the dharmas just presented.

**`Saṃpūrṇakāraṇa` — having all its causes**

The adjective describes the affliction under consideration. The prose
uses it to specify how far the example of sensual attachment extends.

**`Yathākramam` — in the same order**

Read the terms of *hetu-viṣaya-prayoga-balāni* back against the three
ablatives. This tells us which power belongs to which contribution.
It gives no interval of time between their operations.

## 8. Logical Determination

I see something that can occasion sensual attachment. Which of the
three questions can I answer so far?

| Question | Answer in the example | Power assigned by the Bhāṣya |
|---|---|---|
| What remains unabandoned? | The anuśaya of attachment | *hetubala*, power of the cause |
| What has come into view? | Dharmas conducive to sensual attachment | *viṣayabala*, power of the Condition |
| How am I attending to them? | Unwisely | *prayogabala*, power of application |

I can answer the middle question. Even if I also know that the
anuśaya remains unabandoned, the manner of attention still matters.
Try changing just that one feature. The three causes are no longer
complete. Have we thereby established that no affliction arose?

The [Distillation](../workbooks/05-anusaya/VAK_5.34-DISTILLATION.md)
varies something subtler. Keep attention unwise but direct it to
something else. *Tatra* requires a match. In the test, *Presented*
and *AttendsUnwisely* must share both the occasion and the Condition.

### Test the converse

Take the complete case first. The example ends with the arising
of sensual attachment. Now reverse the question. If an affliction
has arisen, must all three powers have operated?

The closing report supplies a counterexample **if we grant it**.
It credits Condition-power alone in the case of an arhat liable to
fall away. Denying the power of the cause here leaves intact the
distinction between the three *kāraṇas* and the first of them as
*hetu*. Compare the [challenge in 6.58](../06-marga/VAK_6.58_bhasya.md#L359-L369).

| Case | What can we establish? | What remains open? |
|---|---|---|
| Sensual attachment in the example | The three powers are present and attachment arises. | Whether this account covers every occurrence. |
| Our exercise with attention changed | The three are incomplete. | Whether an affliction arises. |
| Our exercise with attention directed elsewhere | The two references fail to match. | Whether an affliction arises. |
| The reported arhat case | An arising is attributed to Condition-power alone. | Whether the account of regression is accepted. |

The attention test covers the example and our two variations. The
arhat report supplies no such pair to compare. *Power* gives the
ordered correspondence. *Operative* records which
powers each case credits. *Arises* records a stated arising, including
the report for the purpose of testing the converse. *OutcomeGiven*
limits judgments about occurrence to the cases that supply one.
For both variations the model tests completeness alone. The report
contains no independent description of the arhat’s manner of attention.

```nltk-sem
scope : Qualified(affliction,full)
cause : Power(unabandoned,cause)
condition : Power(present,condition)
application : Power(unwise,application)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Qualified(affliction,full) & Power(unabandoned,cause) & Power(present,condition) & Power(unwise,application))

# THEORY swapped
# EXPECT swapped F
Power(present,application) & Power(unwise,condition)

# THEORY complete
# EXPECT complete T
all x.(Complete(x) <-> (Operative(x,cause) & Operative(x,condition) & Operative(x,application)))

# THEORY example
# EXPECT example T
Complete(sensual) & OutcomeGiven(sensual) & Arises(sensual)

# THEORY attention
# EXPECT attention T
Operative(changed,cause) & Operative(changed,condition) & -Complete(changed) & -OutcomeGiven(changed)

# THEORY tatra
# EXPECT tatra T
all x.(Operative(x,application) <-> exists y.(Presented(x,y) & AttendsUnwisely(x,y)))

# THEORY unrelated
# EXPECT unrelated F
all x.((Operative(x,cause) & exists y.Presented(x,y) & exists z.AttendsUnwisely(x,z)) -> Complete(x))

# THEORY occasion
# EXPECT occasion F
all x.(Operative(x,condition) -> Complete(x))

# THEORY ordinary
# EXPECT ordinary T
all x.((OutcomeGiven(x) & Complete(x)) -> Arises(x))

# THEORY converse
# EXPECT converse F
all x.((OutcomeGiven(x) & Arises(x)) -> Complete(x))

# THEORY reported
# EXPECT reported T
OutcomeGiven(fall) & Arises(fall) & Operative(fall,condition) & -Operative(fall,cause)
```

```nltk-valuation
affliction => affliction
full => full
application => application
cause => cause
changed => changed
condition => condition
fall => fall
present => present
sensual => sensual
unabandoned => unabandoned
unwise => unwise
Qualified => {(affliction,full)}
Power => {(unabandoned,cause), (present,condition), (unwise,application)}
Operative => {(sensual,cause), (sensual,condition), (sensual,application), (changed,cause), (changed,condition), (diverted,cause), (diverted,condition), (fall,condition)}
Presented => {(sensual,occasioning_dharmas), (changed,occasioning_dharmas), (diverted,dish)}
AttendsUnwisely => {(sensual,occasioning_dharmas), (diverted,insult)}
Complete => {sensual}
OutcomeGiven => {sensual, fall}
Arises => {sensual, fall}
```

## 9. Interpretive Note

**What does “in order” order?** At the close of [5.33](VAK_5.33_bhasya.md#3-continuous-translation)
*pravṛttikrama* names an order of arising among ten afflictions.
Here *yathākramam* aligns three phrases with three powers in the
account of one arising. Reading the second as a chronology would
put more into the text than the correspondence gives us.

**What is the Condition doing?** The [Support Matrix](VAK_5.31.md#8-logical-determination)
asked which Cognition can take a given dharma as Support. *Viṣaya*
here identifies what presents itself on an occasion of attachment.
Knowing that a Cognition can take a dharma as Support leaves open
whether the dharma has come before this person now.

**What does the example establish?** The passage names the anuśaya
of attachment as the first contribution and sensual attachment as
what arises. [5.02](VAK_5.02_bhasya.md#3-continuous-translation)
takes up the distinct question of how anuśaya and affliction are related.
Keep that question open when reading this example.

## 10. OWL++ Seed

The [Workbook](../workbooks/05-anusaya/VAK_5.34-WORKBOOK.md) records
the claims, their speakers and the dispute. This sketch keeps the
three roles attached to a single occasion. Attention must be directed
to the Condition presented on **that** occasion.

```text
Class: Occasion
Class: Anusaya
Class: Condition
Class: Attention
Class: Affliction

Rule: Occasion(?x)
    AND hasAnusaya(?x, ?a)
    AND unabandoned(?a)
    AND presents(?x, ?v)
    AND hasAttention(?x, ?m)
    AND attendsTo(?m, ?v)
    AND unwise(?m)
    -> completeCauses(?x)

Rule: completeCauses(?x)
    AND manifestationOn(?k, ?x)
    -> afflictionWithCompleteCauses(?k)
```

The report about falling away belongs to a named argument in the
Workbook. A liability to fall away supplies no instance of
*manifestationOn* by itself.
