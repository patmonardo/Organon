# VAK_5.35 — Desire and Existence Āsravas

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामे सपर्यवस्थानाः क्लेशाः कामास्रवो विना ।
मोहेनानुशया एव रूपारूप्ये भवास्रवः ॥ ५.३५ ॥
```

## 2. Sanskrit (IAST)

```text
kāme saparyavasthānāḥ kleśāḥ kāmāsravo vinā |
mohenānuśayā eva rūpārūpye bhavāsravaḥ || 5.35 ||
```

[5.34](VAK_5.34.md#8-logical-determination) asked what brings an
affliction into operation. Here the same anuśayas enter several
classifications. The verse begins with two of the three influxes.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kāme` | locative singular | in the Desire Realm |
| `sa-paryavasthānāḥ` | nominative plural compound | together with the enveloping afflictions |
| `kleśāḥ` | nominative plural masculine | afflictions |
| `kāma-āsravaḥ` | nominative singular masculine | the influx of desire |
| `vinā mohena` | indeclinable governing instrumental | apart from delusion or ignorance |
| `anuśayāḥ eva` | nominative plural with restrictive particle | the anuśayas alone |
| `rūpa-ārūpye` | locative singular of the compound | in Form and Formless taken together |
| `bhava-āsravaḥ` | nominative singular masculine | the influx of existence |

The singular collective predicates `kāmāsravaḥ` and `bhavāsravaḥ` gather
plural afflictive factors under new functional classifications.

```text
# tokens: kāme sa-paryavasthānāḥ kleśāḥ kāma-āsravaḥ vinā mohena anuśayāḥ eva rūpa-ārūpye bhava-āsravaḥ
```

## 4. Grammar

### Where does the first sentence end?

Try stopping at *vinā*, “apart from.” Apart from what? The answer
is the first word of the next line, *mohena*, the instrumental singular
of *moha*. Open *mohenānuśayā* into *mohena* and *anuśayāḥ* before
*eva*. One word completes the first clause and the next begins the
second. The [Bhāṣya](VAK_5.35_bhasya.md#2-continuous-sanskrit) actually
stops to count the forty-one between these two words.

What must we repeat? *Vinā moheneti vartate* means “the expression
‘apart from delusion’ carries over.” Read the two clauses side by side.

| Where? | What is included? | What is left out? | What do they constitute? |
|---|---|---|---|
| *kāme* | *sa-paryavasthānāḥ kleśāḥ* | *vinā mohena* | *kāmāsravaḥ* |
| *rūpārūpye* | *anuśayāḥ eva* | [*vinā mohena*] | *bhavāsravaḥ* |

The exclusion carries over. The prefix *sa-*, “together with,” stays
in the first clause. In the second, *eva* restricts the count to the
anuśayas alone. This is the word the objection will test.

### How many realms does a singular name?

Both *kāme* and *rūpārūpye* are locative singular. In the second
we read *rūpa* and *ārūpya* together as a collective. The [locative
dual](https://www.ibc-elibrary.thanhsiang.org/files/public/Sanskrit_Grammar.pdf#page=1) would end in *-ayoḥ*. Compare the plural *rūpārūpyeṣu*
in [2.66](../02-indriya/VAK_2.66.md#3-lexical-analysis). Here the
commentator unpacks the collective by counting twenty-six in each
realm. Why put them together? That is the next verse’s question.

The factors in each clause are plural. Each of the two predicates
naming an influx is singular. Supply “constitute” in English.

```nltk-fcfg
% start S
# tokens: kāme sa-paryavasthānāḥ kleśāḥ kāma-āsravaḥ vinā mohena anuśayāḥ eva rūpa-ārūpye bhava-āsravaḥ
S[SEM=<(?a & ?b & ?c)>] -> LOWER[SEM=?a] OMIT[SEM=?b] UPPER[SEM=?c]
LOWER[SEM=<(Counts(?i,?r,?f) & Adds(?i,?w))>] -> DESIRE[CASE=loc,NUM=sg,SEM=?r] WITH[CASE=nom,NUM=?n,SEM=?w] FACTORS[CASE=nom,NUM=?n,SEM=?f] FIRST[CASE=nom,NUM=sg,SEM=?i]
OMIT[SEM=<(Excludes(desire_influx,?x) & Excludes(existence_influx,?x))>] -> EXCEPT IGNORANCE[CASE=ins,SEM=?x]
UPPER[SEM=<(Counts(?i,?r,?f) & ?o(?i,?f))>] -> LATENT[CASE=nom,NUM=pl,SEM=?f] ONLY[SEM=?o] HIGHER[CASE=loc,NUM=sg,SEM=?r] SECOND[CASE=nom,NUM=sg,SEM=?i]
DESIRE[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
WITH[CASE=nom,NUM=pl,SEM=<envelopments>] -> 'sa-paryavasthānāḥ'
FACTORS[CASE=nom,NUM=pl,SEM=<afflictions>] -> 'kleśāḥ'
FIRST[CASE=nom,NUM=sg,SEM=<desire_influx>] -> 'kāma-āsravaḥ'
EXCEPT -> 'vinā'
IGNORANCE[CASE=ins,NUM=sg,SEM=<ignorance>] -> 'mohena'
LATENT[CASE=nom,NUM=pl,SEM=<anusayas>] -> 'anuśayāḥ'
ONLY[SEM=<\x y.Only(x,y)>] -> 'eva'
HIGHER[CASE=loc,NUM=sg,SEM=<higher>] -> 'rūpa-ārūpye'
SECOND[CASE=nom,NUM=sg,SEM=<existence_influx>] -> 'bhava-āsravaḥ'
```

```nltk-dep
'kleśāḥ' -> 'kāme' | 'sa-paryavasthānāḥ'
'kāma-āsravaḥ' -> 'kleśāḥ' | 'mohena' | 'bhava-āsravaḥ'
'mohena' -> 'vinā'
'bhava-āsravaḥ' -> 'anuśayāḥ'
'anuśayāḥ' -> 'eva' | 'rūpa-ārūpye'
```

## 5. Translation

### Literal Translation

> In Desire, the afflictions together with the enveloping afflictions
> constitute the influx of desire, apart from delusion. The anuśayas alone
> in Form and Formless [apart from delusion] constitute the influx of existence.

### Bhāṣya-informed study translation

> In the Desire Realm, set ignorance aside. The remaining afflictions,
> together with the enveloping afflictions, constitute the influx of desire.
> In Form and Formless, again set ignorance aside. The remaining anuśayas
> alone constitute the influx of existence.

## 6. Philosophical Translation

> Set ignorance aside for the moment. What remains to be reckoned in
> Desire includes the afflictions that envelop me. In Form and Formless
> I can still ask what accompanies my afflicted Consciousness. I must
> ask a further question before giving each accompaniment a place of
> its own in the count.

This first-person reading anticipates the objection in the commentary.
The verse itself speaks of realms and classes of affliction.

## 7. Technical Vocabulary

**Āsrava — influx**

The opening prose names three influxes. The first two take their names
from desire and existence. The third is ignorance. For the sense of
flowing see [5.40](VAK_5.40_bhasya.md#3-continuous-translation).

**Moha and avidyā — delusion and ignorance**

The commentary uses *avidyā* in explaining what *vinā mohena* removes
from each count. To exclude ignorance from an enumeration is one thing.
To abandon ignorance through Seeing or Cultivation is another.

**Paryavasthāna — enveloping affliction**

The ten enter the reckoning in Desire. When the objector names two
in the higher realms, look for *styāna* and *auddhatya*, sluggishness
and agitation. See the [terminology note](VAK_5.35_bhasya.md#5-translation-and-interpretation)
on *middha*.

**Dravya — factor counted here**

For example, the five kinds of ignorance correspond to different ways
of abandoning ignorance. They do not represent five successive episodes.

**Asvātantrya — lack of independence**

This is the reason the Kāśmīra teachers give for omitting the pair
from the present enumeration. The question is *kasmād iha*, “why here?”

## 8. Logical Determination

### Can ignorance be present and left out?

[2.26](../02-indriya/VAK_2.26.md#5-translation) includes delusion among
the six factors always present in afflicted Consciousness. Here the
first instruction is to leave delusion out. Which judgment about the
individual would be licensed by that subtraction?

Start with the numbers in [5.05](VAK_5.05_bhasya.md#L81-L91).
The five cases of ignorance in each realm are the four to be abandoned
through Seeing the respective Truths and one through Cultivation.

| Realm | Anuśayas | Ignorance set aside | Other anuśayas | Enveloping afflictions added separately | Contribution |
|---|---:|---:|---:|---:|---:|
| Desire | 36 | 5 | 31 | 10 | 41 |
| Form | 31 | 5 | 26 | 0 | 26 |
| Formless | 31 | 5 | 26 | 0 | 26 |

The first influx counts 41. The second counts 26 + 26 = 52.
Where are the fifteen cases of ignorance? We set them aside for the
[third influx](VAK_5.36.md#8-logical-determination). No one has yet
abandoned anything by our doing this arithmetic.

### A second reason to leave something out

The objector names two enveloping afflictions that occur in the higher
realms. The cited *Prakaraṇa* definition even mentions enveloping
afflictions. Why then is the second count still 52?

| Factor | What is granted? | Why no separate entry in the 52? |
|---|---|---|
| Ignorance | Five cases in each higher realm | *Vinā mohena* reserves them for another influx. |
| Sluggishness and agitation | Both occur there. The quotation includes their class. | The Kāśmīra teachers deny them independent standing here. |

These are different reasons. The second reply gives us no warrant
to transfer sluggishness and agitation to the influx of ignorance.

In the model *Excludes* records only the express instruction *vinā
mohena*. *Only* represents *eva*. *Independent* concerns this particular
count. *Occurs* and *Counted* give selected examples. The tests add
the ten enveloping afflictions to the 98 reconstructed from 5.03–05. The [Workbook](../workbooks/05-anusaya/VAK_5.35-WORKBOOK.md)
keeps the objection, the quotation and the reply in separate claims.

```nltk-sem
lower : (Counts(desire_influx,desire,afflictions) & Adds(desire_influx,envelopments))
omit : (Excludes(desire_influx,ignorance) & Excludes(existence_influx,ignorance))
upper : (Counts(existence_influx,higher,anusayas) & Only(existence_influx,anusayas))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Counts(desire_influx,desire,afflictions) & Adds(desire_influx,envelopments) & Excludes(desire_influx,ignorance) & Excludes(existence_influx,ignorance) & Counts(existence_influx,higher,anusayas) & Only(existence_influx,anusayas))

# THEORY scope
# EXPECT scope T
all x.(Excludes(desire_influx,x) <-> Excludes(existence_influx,x))

# THEORY extra
# EXPECT extra F
Adds(existence_influx,envelopments) & Adds(desire_influx,envelopments)

# THEORY objection
# EXPECT objection T
Occurs(higher,sluggishness) & Occurs(higher,agitation)

# THEORY presence
# EXPECT presence F
all x.(Occurs(higher,x) -> Independent(higher,x))

# THEORY reply
# EXPECT reply T
all x.(Extra(x) -> (Occurs(higher,x) & -Independent(higher,x)))

# THEORY restriction
# EXPECT restriction T
Only(existence_influx,anusayas) & -Only(desire_influx,anusayas)

# THEORY personally_absent
# EXPECT personally_absent F
all x.(Excludes(desire_influx,x) -> -Occurs(desire,x))

# THEORY two_reasons
# EXPECT two_reasons T
all x.(Extra(x) -> (-Counted(existence_influx,x) & -Excludes(existence_influx,x)))

# THEORY neglected
# EXPECT neglected F
all x.(Occurs(higher,x) -> Counted(existence_influx,x))

# THEORY two
# EXPECT two T
Size(desire_influx,count_41) & Size(existence_influx,count_52)
```

```nltk-valuation
afflictions => afflictions
anusayas => anusayas
desire => desire
desire_influx => desire_influx
envelopments => envelopments
existence_influx => existence_influx
count_52 => count_52
count_41 => count_41
higher => higher
ignorance => ignorance
agitation => agitation
sluggishness => sluggishness
Counts => {(desire_influx,desire,afflictions), (existence_influx,higher,anusayas)}
Adds => {(desire_influx,envelopments)}
Excludes => {(desire_influx,ignorance), (existence_influx,ignorance)}
Only => {(existence_influx,anusayas)}
Counted => {(existence_influx,attachment), (desire_influx,sluggishness), (desire_influx,agitation)}
Occurs => {(desire,ignorance), (higher,ignorance), (desire,sluggishness), (desire,agitation), (higher,sluggishness), (higher,agitation), (higher,attachment)}
Extra => {sluggishness, agitation}
Independent => {(higher,attachment)}
Size => {(desire_influx,count_41), (existence_influx,count_52)}
```

## 9. Interpretive Note

### The living individual and the Subjective Wheel

[4.01](../04-karma/VAK_4.01_bhasya.md#3-continuous-translation) asks
how the world comes to be differentiated through the actions of beings.
[5.01](VAK_5.01_bhasya.md#L50-L60) returns to those very actions and
asks what gives them continuing efficacy. Here the question can be put
in the first person. When I leave ignorance out of an account of my
attachment, have I discovered a moment of attachment free of ignorance?

[2.26](../02-indriya/VAK_2.26.md#L86) gives a reason to answer no.
The act of classifying and the act of abandoning have different
subjects. The commentator leaves five cases out of a sum. It is the
practitioner who must abandon ignorance.

This is our [Organon reading of the Subjective Wheel](../essays/technical-expressions-vol-iii.md#scope).
It anticipates the question of what flows in [5.40](VAK_5.40_bhasya.md#L52-L53).
The later explanation names the continuum. Nothing in the arithmetic
requires us to posit a permanent self as its owner.

## 10. OWL++ Seed

Keep the context of each claim. The quotation speaks of a class of
factors. The reply addresses separate membership in an enumeration.

```text
Class: AfflictiveFactor
Class: Realm
Class: Influx
Class: Enumeration

ObjectProperty: occursInRealm
ObjectProperty: countedSeparatelyIn
ObjectProperty: excludedByInstruction
ObjectProperty: lacksIndependenceIn

Claim: Exclusion
    excludedByInstruction(Ignorance, DesireInflux)
    excludedByInstruction(Ignorance, ExistenceInflux)

Claim: Objection
    occursInRealm(Sluggishness, HigherRealms)
    occursInRealm(Agitation, HigherRealms)

Claim: KashmirReply
    lacksIndependenceIn(Sluggishness, ExistenceInfluxCount)
    lacksIndependenceIn(Agitation, ExistenceInfluxCount)
```

For the evidence and the links between these claims, use the
[Workbook](../workbooks/05-anusaya/VAK_5.35-WORKBOOK.md).
