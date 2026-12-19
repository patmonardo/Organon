# VAK_5.33 — From Self-View to Attachment and Hostility

## 1. Sanskrit (Devanāgarī)

```sanskrit
ततोऽन्तग्रहणं तस्माच्छीलामर्शस्ततो दृशः ।
रागः स्वदृष्टौ मानश्च द्वेषोऽन्यत्रेत्यनुक्रमः ॥ ५.३३ ॥
```

## 2. Sanskrit (IAST)

```text
tato 'ntagrahaṇaṃ tasmāc chīlāmarśas tato dṛśaḥ |
rāgaḥ svadṛṣṭau mānaś ca dveṣo 'nyatrety anukramaḥ || 5.33 ||
```

The verse completes the genetic sequence of the ten anuśayas begun in VAK
5.32. The Bhāṣya calls the whole series their `pravṛttikrama`, their order of
arising or manifestation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `tataḥ` | ablatival adverb | from that, thereafter |
| `anta-grahaṇam` | nominative singular neuter | grasping an extreme |
| `tasmāt` | ablative singular pronoun | from that |
| `śīla-āmarśaḥ` | nominative singular masculine, abbreviated expression | overvaluation of discipline and observance |
| `dṛśaḥ` | genitive singular of `dṛś` with `āmarśa` understood | of view, hence overvaluation of views |
| `rāgaḥ` | nominative singular masculine | attachment |
| `sva-dṛṣṭau` | locative singular feminine | with respect to one's own view |
| `mānaḥ` | nominative singular masculine | conceit or self-elevation |
| `dveṣaḥ` | nominative singular masculine | hostility or aversion |
| `anyatra` | locative adverb | elsewhere; toward what is other or opposed |
| `iti anukramaḥ` | closing nominal statement | such is the sequence |

The Bhāṣya explicitly carries `āmarśa` forward in the compressed `tato dṛśaḥ`,
yielding `dṛṣṭiparāmarśa`, overvaluation of views.

```text
# tokens: tataḥ anta-grahaṇam tasmāt śīla-āmarśaḥ tataḥ dṛśaḥ rāgaḥ sva-dṛṣṭau mānaḥ ca dveṣaḥ anyatra iti anukramaḥ
```

## 4. Grammar

The last word of [5.32](VAK_5.32.md#4-grammar) and the first word here
are both *tataḥ*, “from that.” Move back one step each time. At the end
of 5.32 Satkāya-view arises from false view. Here grasping an extreme
arises from Satkāya-view. The Bhāṣya supplies the ablative
*satkāyadṛṣṭeḥ*. It also supplies the genitive *ātmanaḥ*. Whose
permanence or annihilation is in question? That of the supposed self.

### What carries forward?

1. In *tasmāc chīlāmarśaḥ* restore *tasmāt*, “from that.” Its antecedent
   is *antagrahaṇam*, the grasping of an extreme. In the explanation
   *yam eva antaṃ gṛhṇāti … tena* means “whichever extreme one grasps …
   by that very one.” Either choice can fill the same grammatical place.
2. At *tato dṛśaḥ* the commentary says *āmarśa iti vartate*. Carry the
   word *āmarśa* forward. Read *dṛśaḥ* as genitive singular, “of view.”
   Without the supplied noun we lose a whole member of the ten.
3. The prose now asks us to follow the same thing once more. *Yena*
   names that **through which** one expects purity. *Tasya* picks it up
   as what one takes to be supreme. The change of case marks a change
   in the judgment made about it.

### One view in two cases

The verse gives the locative *svadṛṣṭau*, “regarding one’s own view,”
to both *rāgaḥ* and *mānaḥ*, joined by *ca*. The prose distinguishes
their relations to that view.

| Sanskrit | Form | What does the person do? |
|---|---|---|
| *tasyām abhiṣvaṅgāt* | feminine locative, “in it” | Clings to the view. |
| *tayā ca unnati-gamanāt* | feminine instrumental, “by it” | Elevates oneself by means of the view. |

The feminine pronouns both resume *dṛṣṭi*. At *dveṣo ’nyatra* restore
*dveṣaḥ anyatra*. The adverb says “elsewhere.” It leaves room for the
[two explanations](VAK_5.33_bhasya.md#3-continuous-translation) of
whose view is meant. Separate *anyatrety anukramaḥ* into *anyatra iti
anukramaḥ*. The closing *iti* reaches back to the delusion of 5.32.

```nltk-fcfg
% start S
# tokens: tataḥ anta-grahaṇam tasmāt śīla-āmarśaḥ tataḥ dṛśaḥ rāgaḥ sva-dṛṣṭau mānaḥ ca dveṣaḥ anyatra iti anukramaḥ
S[SEM=<(?a & ?b & ?c)>] -> VIEWS[SEM=?a] PAIR[SEM=?b] TURN[SEM=?c] END ORDER[CASE=nom,NUM=sg]
VIEWS[SEM=<(Next(satkaya,?x) & Next(?x,?o) & Next(?o,?v))>] -> THEN EXTREME[CASE=nom,GEN=?g,NUM=?n,SEM=?x] FROM[CASE=abl,GEN=?g,NUM=?n] OBSERVANCE[CASE=nom,SEM=?o] THEN VIEW[CASE=gen,SEM=?v]
PAIR[SEM=<(Directed(?a,?x) & Directed(?m,?x))>] -> ATTACHMENT[CASE=nom,SEM=?a] OWN[CASE=loc,NUM=sg,GEN=f,SEM=?x] CONCEIT[CASE=nom,SEM=?m] AND
TURN[SEM=<Directed(?h,?y)>] -> HOSTILITY[CASE=nom,SEM=?h] ELSE[SEM=?y]
THEN -> 'tataḥ'
EXTREME[CASE=nom,GEN=n,NUM=sg,SEM=<extreme>] -> 'anta-grahaṇam'
FROM[CASE=abl,GEN=n,NUM=sg] -> 'tasmāt'
OBSERVANCE[CASE=nom,SEM=<observance>] -> 'śīla-āmarśaḥ'
VIEW[CASE=gen,NUM=sg,SEM=<overviews>] -> 'dṛśaḥ'
ATTACHMENT[CASE=nom,SEM=<attachment>] -> 'rāgaḥ'
OWN[CASE=loc,NUM=sg,GEN=f,SEM=<own>] -> 'sva-dṛṣṭau'
CONCEIT[CASE=nom,SEM=<conceit>] -> 'mānaḥ'
AND -> 'ca'
HOSTILITY[CASE=nom,SEM=<hostility>] -> 'dveṣaḥ'
ELSE[SEM=<elsewhere>] -> 'anyatra'
END -> 'iti'
ORDER[CASE=nom,NUM=sg] -> 'anukramaḥ'
```

```nltk-dep
'anta-grahaṇam' -> 'tataḥ' | 'śīla-āmarśaḥ'
'anukramaḥ' -> 'anta-grahaṇam' | 'iti'
'śīla-āmarśaḥ' -> 'tasmāt' | 'dṛśaḥ'
'dṛśaḥ' -> 'tataḥ' | 'rāgaḥ'
'rāgaḥ' -> 'sva-dṛṣṭau' | 'mānaḥ' | 'dveṣaḥ'
'mānaḥ' -> 'ca'
'dveṣaḥ' -> 'anyatra'
```

## 5. Translation

### Literal Translation

> From that, grasping an extreme. From that, overvaluation of discipline. From
> that, [overvaluation] of view. Attachment and conceit with regard to one's own
> view, hostility elsewhere. Such is the sequence.

### Bhāṣya-informed study translation

> From Satkāya-view comes grasping at one extreme or the other.
> From that comes overvaluation of discipline and observance, and
> from that, overvaluation of views. One clings to one’s own view
> and elevates oneself by it. Hostility is directed elsewhere.
> Such is the order in which the ten afflictions come into operation.

## 6. Philosophical Translation

> Having taken the Bases as self, I ask what becomes of me. Shall I last
> forever, or shall I be utterly annihilated? Whichever answer I adopt,
> I can come to believe that holding it will purify me. What promises me
> purity I judge supreme. I cling to the view. By it I raise myself up.
> What I cannot bear may be the very view I once called my own.

The last sentence takes up the second interpretation of *anyatra*.
The first-person exercise is our reading of the sequence.

## 7. Technical Vocabulary

**Antagrāhadṛṣṭi — extreme-grasping view**

*Śāśvata* and *uccheda* give the alternatives of permanence and
annihilation. Both presuppose the self posited in 5.32. In the
[fivefold division of view](VAK_5.07_bhasya.md#3-continuous-translation)
they count together as one kind of view.

**Śīlavrataparāmarśa — overvaluation of discipline and observance**

The prose expands *śīlāmarśa*. Compare 5.07 on taking a non-path for
a path. Here one ascribes the power to purify to holding an extreme.
The passage names no particular rite.

**Dṛṣṭiparāmarśa — overvaluation of views**

*Agrato grahaṇam* means taking something as foremost. This is a
judgment of rank. Keep it distinct from *rāga*, the attachment to
one’s view that comes next.

**Abhiṣvaṅga and unnati — clinging and self-elevation**

The first explains attachment, the second conceit. “This view is
supreme” ranks the view. “I am superior on account of it” ranks the
person who holds it.

**Pratyanīka — opposed**

The first explanation of hostility specifies a view held by someone
else that runs counter to one’s own. The other teachers (*apare*)
ask whether a view in one’s own continuum can occupy this place.

**Pravṛttikrama — order of arising**

The closing sentence names the ten afflictions. The [division in
5.03](VAK_5.03.md#8-logical-determination) tells us which ten. Here we
follow how one comes into operation from another.

## 8. Logical Determination

**What divides, and what follows?** In 5.03 we divided view into five
kinds. In 5.32–33 we encounter all five again, this time in the order
of arising. The two answers to the question about the self occupy a
single place in that order.

| Place among the ten | What comes into operation? | What is at issue? |
|---|---|---|
| 1–2 | Ignorance and doubt | Is this suffering? |
| 3–4 | False view, then Satkāya-view | Suffering is denied. The Bases are taken as self. |
| 5 | Extreme-grasping view | Is that self permanent or annihilated? |
| 6 | Overvaluation of discipline and observance | Holding this position will purify me. |
| 7 | Overvaluation of views | This view is supreme. |
| 8–9 | Attachment and conceit | I cling to my view and elevate myself by it. |
| 10 | Hostility | Which view do I now oppose? |

Try the two extremes in turn. Suppose I hold that the self is
annihilated. Can I cling to that view? Yes. Suppose I hold that it
lasts forever. Can I be hostile to the view that it is annihilated?
Yes again. The choice of extreme tells us the **content** of the
view. To locate attachment and hostility we need to know which view
I claim as my own and what stands opposed to it.

The middle judgments do real work. Expecting purity from a position
attributes an efficacy to it. Taking that position as supreme attributes
a rank to it. Neither judgment yet says that **I** am superior. It takes
the shift from *tasyām* to *tayā* to show how I can use what I value to
raise myself up.

### How far away is “elsewhere”?

On the first reading I resent an opposing view held by someone else.
On the second I have exchanged one view for another. I now resent the
view I discarded. Both readings account for the same tenth affliction.
They disagree about its Support. The second makes it possible for a
view to be mine in the history of my continuum while no longer being
the view I hold.

In the tests *Next* records the order through the five views.
*Directed* records the references in the second line. *Target* distinguishes
the two readings of *anyatra*. For the [exercise](../workbooks/05-anusaya/VAK_5.33-DISTILLATION.md),
*Trial* pairs each possible choice with attachment to that choice and
hostility to the contrary view. These are two examples under the first
reading. The Bhāṣya leaves the content of the opposed view open.

```nltk-sem
views : (Next(satkaya,extreme) & Next(extreme,observance) & Next(observance,overviews))
pair : (Directed(attachment,own) & Directed(conceit,own))
turn : Directed(hostility,elsewhere)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Next(satkaya,extreme) & Next(extreme,observance) & Next(observance,overviews) & Directed(attachment,own) & Directed(conceit,own) & Directed(hostility,elsewhere))

# THEORY alternatives
# EXPECT alternatives T
Content(extreme,permanence) & Content(extreme,annihilation) & -(permanence = annihilation)

# THEORY exchange
# EXPECT exchange T
all x.(Content(extreme,x) -> (Trial(x,attachment,x) & Trial(x,conceit,x) & exists y.(Opposite(x,y) & Trial(x,hostility,y))))

# THEORY fixed
# EXPECT fixed F
all x.all y.(Trial(x,attachment,y) -> (y = permanence))

# THEORY two
# EXPECT two T
Directed(attachment,own) & Directed(conceit,own)

# THEORY one_response
# EXPECT one_response F
all x.(Directed(x,own) -> (x = attachment))

# THEORY first
# EXPECT first T
Target(first,opponent) & -Mine(opponent)

# THEORY other
# EXPECT other T
Target(others,discarded) & Mine(discarded) & -HeldNow(discarded)

# THEORY outsider
# EXPECT outsider F
all r.all x.(Target(r,x) -> -Mine(x))

# THEORY two_views
# EXPECT two_views T
Next(extreme,observance) & Next(observance,overviews)
```

```nltk-valuation
annihilation => annihilation
permanence => permanence
attachment => attachment
conceit => conceit
discarded => discarded
elsewhere => elsewhere
extreme => extreme
first => first
hostility => hostility
observance => observance
opponent => opponent
others => others
overviews => overviews
own => own
satkaya => satkaya
Next => {(satkaya,extreme), (extreme,observance), (observance,overviews)}
Directed => {(attachment,own), (conceit,own), (hostility,elsewhere)}
Target => {(first,opponent), (others,discarded)}
Content => {(extreme,permanence), (extreme,annihilation)}
Opposite => {(permanence,annihilation), (annihilation,permanence)}
Trial => {(permanence,attachment,permanence), (permanence,conceit,permanence), (permanence,hostility,annihilation), (annihilation,attachment,annihilation), (annihilation,conceit,annihilation), (annihilation,hostility,permanence)}
Mine => {own, discarded}
HeldNow => {own}
```

## 9. Interpretive Note

**The word “my.”** Two people might agree that a view is supreme.
One clings to it, another uses it to exalt himself. The Bhāṣya gives
us different reasons for calling the first relation attachment and
the second conceit. A single person can do both.

**Organon reading.** Change only the ownership of the rejected view.
If I once held it myself, what does my present hostility reveal about
the grounds on which I rejected it? The [Workbook](../workbooks/05-anusaya/VAK_5.33-WORKBOOK.md)
leaves that question open. The text identifies a possible Support of
hostility. We still need a reason to judge the rejected view false.

## 10. OWL++ Seed

```text
Class: View
Class: ExtremeGraspingView
    SubClassOf: View
Class: OvervaluationOfDisciplineAndObservance
Class: OvervaluationOfViews
Class: Attachment
Class: Conceit
Class: Hostility

ObjectProperty: expectsPurityThrough
ObjectProperty: graspsAsSupreme
ObjectProperty: clingsTo
ObjectProperty: elevatesSelfThrough
ObjectProperty: isHostileToward

Rule: ExtremeGraspingView(?view)
    AND expectsPurityThrough(?person, ?view)
    -> overvaluesAsMeansOfPurity(?person, ?view)

Rule: overvaluesAsMeansOfPurity(?person, ?view)
    AND graspsAsSupreme(?person, ?view)
    -> overvaluesAsForemost(?person, ?view)

Rule: holds(?person, ?view)
    AND clingsTo(?person, ?view)
    -> attachedToOwnView(?person, ?view)

Rule: holds(?person, ?view)
    AND elevatesSelfThrough(?person, ?view)
    -> conceitedOnAccountOfView(?person, ?view)
```

Keep *isHostileToward* open for each interpretation of *anyatra*.
The contents of two views can be opposed even when their holders feel
no hostility. [5.34](VAK_5.34_bhasya.md#3-continuous-translation) asks
what conditions bring an affliction into operation.
