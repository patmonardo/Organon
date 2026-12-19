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

Read the opening *tataḥ* across the verse boundary. Its antecedent is the
Satkāya-view that ended [5.32](VAK_5.32.md#4-grammar). *Tasmāt* then takes
up the neuter *antagrahaṇam*, grasping an extreme.

At *tato dṛśaḥ* the Bhāṣya gives a precise instruction, *āmarśa iti
vartate*. Carry *āmarśa* forward from *śīlāmarśaḥ*. Now *dṛśaḥ* is a
genitive. What is overvalued this time? The view.

The locative *svadṛṣṭau* belongs to both *rāgaḥ* and *mānaḥ*, joined by
*ca*. *Anyatra* shifts the reference of hostility elsewhere. *Iti* closes
the account that began with delusion in the preceding verse.

```nltk-fcfg
% start S
# tokens: tataḥ anta-grahaṇam tasmāt śīla-āmarśaḥ tataḥ dṛśaḥ rāgaḥ sva-dṛṣṭau mānaḥ ca dveṣaḥ anyatra iti anukramaḥ
S[SEM=<(?a & ?b & ?c)>] -> VIEWS[SEM=?a] PAIR[SEM=?b] TURN[SEM=?c] END ORDER[CASE=nom,NUM=sg]
VIEWS[SEM=<(Next(satkaya,?x) & Next(?x,?o) & Next(?o,?v))>] -> THEN EXTREME[CASE=nom,SEM=?x] FROM[CASE=abl] OBSERVANCE[CASE=nom,SEM=?o] THEN VIEW[CASE=gen,SEM=?v]
PAIR[SEM=<(Directed(?a,?x) & Directed(?m,?x))>] -> ATTACHMENT[CASE=nom,SEM=?a] OWN[CASE=loc,SEM=?x] CONCEIT[CASE=nom,SEM=?m] AND
TURN[SEM=<Directed(?h,?y)>] -> HOSTILITY[CASE=nom,SEM=?h] ELSE[SEM=?y]
THEN -> 'tataḥ'
EXTREME[CASE=nom,GEN=n,SEM=<extreme>] -> 'anta-grahaṇam'
FROM[CASE=abl,NUM=sg] -> 'tasmāt'
OBSERVANCE[CASE=nom,SEM=<observance>] -> 'śīla-āmarśaḥ'
VIEW[CASE=gen,NUM=sg,SEM=<overviews>] -> 'dṛśaḥ'
ATTACHMENT[CASE=nom,SEM=<attachment>] -> 'rāgaḥ'
OWN[CASE=loc,NUM=sg,SEM=<own>] -> 'sva-dṛṣṭau'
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

> From that, grasping an extreme. From that, overvaluation of discipline. Then
> [overvaluation] of view. Attachment and conceit with regard to one's own
> view, hostility elsewhere. Such is the sequence.

### Bhāṣya-informed study translation

> From Satkāya-view comes grasping an extreme. From that comes overvaluation
> of discipline and observance, then overvaluation of views. One clings to
> one's own view and takes pride in it. Hostility turns elsewhere. Such is the
> order in which the ten afflictions arise.

## 6. Philosophical Translation

> Once the Bases have been appropriated as self, that constructed self
> demands an absolute fate: permanence or annihilation. The extreme is then
> converted from a speculative determination into a promised practice of
> purification. The practice is elevated into the supreme doctrine; the
> doctrine becomes an object of possessive adhesion and a ground of comparative
> elevation; and whatever contradicts it is determined as hostile. Cognitive
> error has thereby become practical program, identity, status, and conflict.

The stages are not interchangeable. Holding a view, clinging to it, elevating
oneself through it, and hating its contrary are distinct relations generated
in an intelligible order.

## 7. Technical Vocabulary

**`Antagrāhadṛṣṭi` — extreme view**

The Bhāṣya expands `antagrahaṇa` as grasping the posited self under the extremes
of permanence (`śāśvata`) or annihilation (`uccheda`). The extreme presupposes
the self-construction produced in VAK 5.32.

**`Śīlavrataparāmarśa` — attachment to discipline and observance**

The full Bhāṣya term behind the verse's `śīlāmarśa`. It arises because one
expects purification through precisely the extreme one has grasped.

**`Dṛṣṭiparāmarśa` — attachment to views**

The Bhāṣya's explicit resolution of `tato dṛśaḥ`, carrying `āmarśa` forward.
What promised purity is now grasped as foremost or supreme.

**`Abhiṣvaṅga` — affective adhesion**

The ground of `rāga` toward one's own view: the view is no longer merely judged
true but clung to as one's own.

**`Unnati-gamana` — movement into elevation**

The ground of `māna`: the adopted view becomes a basis upon which one raises
oneself comparatively.

**`Pratyanīka` — opposed or counterposed**

How the main Bhāṣya explanation determines the other view that becomes the
object of hostility.

**`Pravṛttikrama` — order of arising**

The Bhāṣya's characterization of the entire ten-affliction sequence. It marks
a genetic intelligibility and need not mean that every empirical occurrence
must mechanically instantiate every stage.

## 8. Logical Determination

Once I take the Bases as self, what becomes of this self? I can claim it
lasts forever or that it ends absolutely. The crucial step is to expect
purification from holding to the extreme I have chosen. What I trust to
purify me I then judge supreme. These are the two overvaluations.

What has changed when I call it **my** view? I cling to it. I elevate myself
by it. One view now sustains two different afflictions. The conjunction *ca*
gives them a common reference. It leaves their timing open.

Where is “elsewhere”? On the first reading I resent another person's
opposing view. On the second I have changed my mind and resent the view I
myself once held. The second reading keeps the Support in my own continuum.
Each explains the tenth affliction. Counting both as additional stages would
give us eleven.

```nltk-sem
views : (Next(satkaya,extreme) & Next(extreme,observance) & Next(observance,overviews))
pair : (Directed(attachment,own) & Directed(conceit,own))
turn : Directed(hostility,elsewhere)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Next(satkaya,extreme) & Next(extreme,observance) & Next(observance,overviews) & Directed(attachment,own) & Directed(conceit,own) & Directed(hostility,elsewhere))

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
Mine => {own, discarded}
HeldNow => {own}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya presents a `pravṛttikrama`, grounding each
affliction's emergence in a prior determination. Self-view leads to an extreme
view. That extreme is treated as a means of purity, and what promises purity
is grasped as supreme. Attachment and conceit arise in relation to one's own
view; hostility takes an opposed view as Support in the principal explanation.

**Alternative interpretation of `anyatra`.** The principal reading directs
hostility toward an opposed view held by another. The unnamed `apare` instead
place its Support among views in one's own continuum: one view is adopted and
another rejected, and hostility is directed at the rejected view. The
Sanskrit locatives are compressed; the [Chinese Kośa parallel](https://buddhism.lib.ntu.edu.tw/FULLTEXT/sutra/chi_pdf/sutra12/T29n1558.pdf)
supports adopting and rejecting one's own views. This technical alternative
remains distinct from the principal reading.

**The production of opposition.** The opposed view is not initially present as
an enemy. It acquires that determination only after one's own view has become
possessed, elevated, and identity-bearing:

```text
other view
    → contrary of my supreme view
        → threat to my elevation
            → object of hostility
```

This is a determinate production of the hostile object, not merely a subjective
feeling added to a ready-made external object.

**Yoga–Organon reconstruction.** The Path must undo more than the terminal
hostility. Because each Product has become the ground of the next operation,
liberation requires tracing the dependency backward—from antagonism through
identity-investment and absolutized practice to the false self-determination
and original non-comprehension that generated the series.

## 10. OWL++ Seed

```text
Class: AfflictiveSequence
Class: View
Class: SelfView
Class: ExtremeView
Class: AbsolutizedPractice
Class: ViewAttachment
Class: AffectiveDetermination

ObjectProperty: arisesFrom
ObjectProperty: expectsPurityThrough
ObjectProperty: graspsAsSupreme
ObjectProperty: clingsTo
ObjectProperty: elevatesSelfThrough
ObjectProperty: determinesAsOpposed
ObjectProperty: isHostileToward

Rule: SelfView(?s)
    AND graspsSelfAsPermanentOrAnnihilated(?s, ?e)
    -> ExtremeView(?e)

Rule: ExtremeView(?e)
    AND expectsPurityThrough(?a, ?e)
    -> AbsolutizedPractice(?a)

Rule: AbsolutizedPractice(?a)
    AND graspsAsSupreme(?v, ?a)
    -> ViewAttachment(?v)

Rule: clingsTo(?agent, ?view)
    -> AttachmentToOwnView(?agent, ?view)

Rule: elevatesSelfThrough(?agent, ?view)
    -> ConceitThroughOwnView(?agent, ?view)

Rule: determinesAsOpposed(?agent, ?otherView)
    AND clingsTo(?agent, ?ownView)
    -> RiskOfHostility(?agent, ?otherView)
```

The last rule remains a risk inference rather than a deterministic prediction.
The seed records the generated dependency structure while preserving the
distinct relation at every stage.
