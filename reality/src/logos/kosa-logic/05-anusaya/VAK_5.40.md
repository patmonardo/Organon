# VAK_5.40 — The Operations Named by Āsrava, Ogha, Yoga, and Upādāna

## 1. Sanskrit (Devanāgarī)

```sanskrit
आसयन्त्यास्रवन्त्येते हरन्ति श्लेषयन्त्यथ ।
उपगृह्णन्ति चेत्येषामास्रवादिनिरुक्तयः ॥ ५.४० ॥
```

## 2. Sanskrit (IAST)

```text
āsayanty āsravanty ete haranti śleṣayanty atha |
upagṛhṇanti cety eṣām āsravādi-niruktayaḥ || 5.40 ||
```

Read the verse once and count the verbs. Read the Bhāṣya and
count the names. Why do we get five the first time and four the
second? Then ask why the commentator wants to improve the explanation
he has just given.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *āsayanti* | third plural present causative of *√ās* | they make [beings] stay |
| *āsravanti* | third plural present active of *ā-√sru* | they flow |
| *ete* | nominative masculine plural demonstrative | these anuśayas |
| *haranti* | third plural present active of *√hṛ* | they carry away |
| *śleṣayanti* | third plural present causative of *√śliṣ* | they fasten, bind |
| *atha* | connective particle | then, further |
| *upagṛhṇanti* | third plural present active of *upa-√grah* | they take hold |
| *ca* | conjunction | and |
| *iti* | particle closing the cited expressions | thus |
| *eṣām* | genitive plural demonstrative | of these |
| *āsrava-ādi-niruktayaḥ* | nominative feminine plural compound | explanations of the names beginning with *āsrava* |

For *āsayanti* compare the causative *āsayati* under *ās* in
[Cappeller](https://www.gretil.uni-goettingen.de/gretil/6_sres/2_dict/cappse_u.htm).
The commentary supplies *saṃsāre*, “in saṃsāra.”

```text
# tokens: āsayanti āsravanti ete haranti śleṣayanti atha upagṛhṇanti ca iti eṣām āsrava-ādi-niruktayaḥ
```

## 4. Grammar

**Recover the subject after the verbs.** The first two words end
in *-y* before a vowel. Restore *āsayanti*, *āsravanti*, then read
*ete*. We already met “these” in [5.39](VAK_5.39.md#4-grammar).
The anuśayas make beings stay. The anuśayas themselves flow. If we
say only “they make beings stay and flow,” who seems to be flowing?

**Continue across the line.** In *śleṣayanty atha* restore the
same ending, *-nti*. Pick up *upagṛhṇanti* on the next line.
All five verbs share the plural subject. The Bhāṣya puts *iti*
after the first pair together, then after each remaining verb.
That gives the division 2 + 1 + 1 + 1.

**Where does the explanation end?** Open *cety eṣām* in two steps.
*Ca* and *iti* give *ceti*. Before *eṣām* the final *i* becomes *y*.
Close the list of verbs at *iti*. We now have a genitive, *eṣām*,
and a feminine plural noun, *niruktayaḥ*. Supply “such are the
explanations.” The noun agrees in number with the several explanations.
It has its own gender.

**Now change just one ending.** In the preferred explanation in the
prose, resolve *āsravaty ebhiḥ saṃtatir viṣayeṣu* as follows.

| Form | Question | Answer |
|---|---|---|
| *āsravati* | How many subjects does the verb require here? | Third person singular, “it flows” |
| *ebhiḥ* | Through what? | Through these very factors, instrumental plural |
| *saṃtatiḥ* | What flows? | The continuum, nominative singular |
| *viṣayeṣu* | In relation to what? | Conditions, locative plural |

The *y* of *āsravanty ete* and the *y* of *āsravaty ebhiḥ* look
alike. Look for the *n*. Losing it changes who can be the subject.

```nltk-fcfg
% start S
# tokens: āsayanti āsravanti ete haranti śleṣayanti atha upagṛhṇanti ca iti eṣām āsrava-ādi-niruktayaḥ
S[SEM=<(?a & ?b & ?c)>] -> FIRST[NUM=?n,REF=?x,SEM=?a] REST[NUM=?n,REF=?x,SEM=?b] CLOSE[NUM=?n,REF=?x,SEM=?c]
FIRST[NUM=?n,REF=?x,SEM=<(MakesStay(?x,beings) & Flows(verse,?x))>] -> STAY[NUM=?n,FORM=caus] FLOW[NUM=?n] THESE[CASE=nom,NUM=?n,SEM=?x]
REST[NUM=?n,REF=?x,SEM=<(CarriesAway(?x) & Binds(?x) & TakesHold(?x))>] -> CARRY[NUM=?n] FASTEN[NUM=?n,FORM=caus] THEN TAKE[NUM=?n] AND
CLOSE[NUM=?n,REF=?x,SEM=<NamesBeginWith(?x,?term)>] -> ITI OF[CASE=gen,NUM=?n] EXPLANATIONS[CASE=nom,NUM=pl,GEN=f,SEM=?term]
STAY[NUM=pl,FORM=caus] -> 'āsayanti'
FLOW[NUM=pl] -> 'āsravanti'
THESE[CASE=nom,NUM=pl,SEM=<factors>] -> 'ete'
CARRY[NUM=pl] -> 'haranti'
FASTEN[NUM=pl,FORM=caus] -> 'śleṣayanti'
THEN -> 'atha'
TAKE[NUM=pl] -> 'upagṛhṇanti'
AND -> 'ca'
ITI -> 'iti'
OF[CASE=gen,NUM=pl] -> 'eṣām'
EXPLANATIONS[CASE=nom,NUM=pl,GEN=f,SEM=<asrava>] -> 'āsrava-ādi-niruktayaḥ'
```

```nltk-dep
'āsrava-ādi-niruktayaḥ' -> 'eṣām' | 'iti' | 'āsayanti'
'āsayanti' -> 'ete' | 'āsravanti' | 'haranti' | 'śleṣayanti' | 'upagṛhṇanti'
'upagṛhṇanti' -> 'atha' | 'ca'
```

## 5. Translation

### Literal Translation

> These make [beings] stay. They flow, carry away, bind and then
> take hold. Such are the explanations of their names beginning
> with *āsrava*.

### Bhāṣya-informed study translation

> These anuśayas keep beings in saṃsāra and themselves flow. Both
> verbs explain *āsrava*. They carry away, hence *ogha*. They bind,
> hence *yoga*. They take hold, hence *upādāna*. Such are the
> explanations of their names beginning with *āsrava*.

## 6. Philosophical Translation

> I feel the strength of the current when I try to go against it.
> When I let the effort slacken, how easily I return to the very
> Condition I had turned away from.

This is our reading of the boat simile in the prose. The verse
itself has yet to introduce the boat or the continuum.

## 7. Technical Vocabulary

| Term | Study rendering | Distinction to retain |
|---|---|---|
| *Nirukti* | Explanatory derivation | The author can give a derivation and still prefer a further account. |
| *Āsrava* | That through which the continuum flows toward Conditions | “In” and “out” both require a standpoint. Find the subject first. |
| *Saṃtati* | Continuum | Subject of the singular *āsravati*. |
| *Pratisrotas / anusrotas* | Against / with the current | The direction changes for one and the same boat. |
| *Ogha* | What carries one away | The gloss appeals to overwhelming force. |
| *Yoga* | What binds one | Mild manifestation is compatible with binding to suffering. |
| *Upādāna* | Appropriation, taking hold | Ask what is taken up. Compare [5.38](VAK_5.38.md#8-logical-determination). |

## 8. Logical Determination

**How can what keeps us in place also carry us along?** Give each
verb its complement. Beings remain in saṃsāra. In the first account
the afflictive factors flow. In the preferred account the continuum
flows toward Conditions through those factors. Remaining in saṃsāra
never required remaining fixed on one Condition.

**What does the boat show?** To account for a change of direction
we might look for a second exertion opposed to the first. In the
simile the current was operative while the boat was going upstream.
The slackening of that very effort suffices here for the current
to carry the boat along. The text does not say that ease by itself
is evidence of affliction.

**Are the two divisions identical?** Compare the
[count in 5.37](VAK_5.37.md#8-logical-determination). Suppose you
are given the four numbers 29, 28, 36 and 15 without any headings.
Can you decide whether the list is of *oghas* or *yogas*? Now add
the observation that a factor binds someone to suffering even when
it is mild. This tells you which explanation is in play.

**Where does repetition belong?** At the end of the prose the
short phrase *ābhīkṣṇyānuṣaṅgato vā* gives a second reason for
*yoga*. Close that account at *vā*. *Kāmādyupādānāt* then gives
the reason for *upādāna*. Compare the [readings and evidence](VAK_5.40_bhasya.md#5-translation-and-interpretation).

The formal reading keeps the verse and the preferred explanation
distinct. The false readings exchange their subjects, demand extreme
intensity for every bond, or move the alternative to the next name.

```nltk-sem
first : (MakesStay(factors,beings) & Flows(verse,factors))
rest : (CarriesAway(factors) & Binds(factors) & TakesHold(factors))
close : NamesBeginWith(factors,asrava)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(MakesStay(factors,beings) & Flows(verse,factors) & CarriesAway(factors) & Binds(factors) & TakesHold(factors) & NamesBeginWith(factors,asrava))

# THEORY paired
# EXPECT paired T
Explains(stay,asrava) & Explains(flow,asrava) & Explains(carry,ogha) & Explains(fasten,yoga) & Explains(take,upadana)

# THEORY preferred
# EXPECT preferred T
Flows(preferred,continuum) & Through(preferred,factors) & Toward(preferred,conditions)

# THEORY exchanged
# EXPECT exchanged F
Flows(verse,continuum) | Flows(preferred,factors)

# THEORY same_boat
# EXPECT same_boat T
Guided(boat,upstream) & Carried(boat,downstream) & Slackens(downstream,effort) & Requires(upstream,effort)

# THEORY intensity
# EXPECT intensity F
all x.(BindsTo(x,suffering) -> Extreme(x))

# THEORY alternative
# EXPECT alternative T
Ground(force,ogha) & Ground(bondage,yoga) & Alternative(repeated_clinging,yoga) & Ground(appropriating,upadana)

# THEORY displaced
# EXPECT displaced F
exists x.(Alternative(x,upadana) & Alternative(x,yoga))
```

```nltk-valuation
factors => factors
beings => beings
verse => verse
preferred => preferred
continuum => continuum
conditions => conditions
asrava => asrava
ogha => ogha
yoga => yoga
upadana => upadana
stay => stay
flow => flow
carry => carry
fasten => fasten
take => take
boat => boat
upstream => upstream
downstream => downstream
effort => effort
suffering => suffering
force => force
bondage => bondage
repeated_clinging => repeated_clinging
appropriating => appropriating
MakesStay => {(factors,beings)}
Flows => {(verse,factors), (preferred,continuum)}
Through => {(preferred,factors)}
Toward => {(preferred,conditions)}
CarriesAway => {factors}
Binds => {factors}
TakesHold => {factors}
NamesBeginWith => {(factors,asrava)}
Explains => {(stay,asrava), (flow,asrava), (carry,ogha), (fasten,yoga), (take,upadana)}
Guided => {(boat,upstream)}
Carried => {(boat,downstream)}
Requires => {(upstream,effort)}
Slackens => {(downstream,effort)}
BindsTo => {(mild_case,suffering)}
Extreme => {}
Ground => {(force,ogha), (bondage,yoga), (appropriating,upadana)}
Alternative => {(repeated_clinging,yoga)}
```

## 9. Interpretive Note

**An Organon question about the Instrument.** Go back to the
[example of the moon](../workbooks/BASIS-AND-SUPPORT.md#begin-with-the-act).
The Eye Faculty provides a Basis. Visible Form is its Condition.
This visible Form can be taken as Support. Now ask why, having
looked away, I find myself turning back to it.

The preferred explanation introduces a movement of the continuum
toward Conditions. The instrumental *ebhiḥ* identifies the factors
through which it flows. That grammatical case does not identify the
factors with the sensory Instrument, or tell us how the Great Elements
ground the Faculty. The question of that ground remains open.

See the [Workbook](../workbooks/05-anusaya/VAK_5.40-WORKBOOK.md)
and [Distillation](../workbooks/05-anusaya/VAK_5.40-DISTILLATION.md).

## 10. OWL++ Seed

```text
Claim: FlowInTheVerse
    Subject: Anusayas
    Predicate: flow

Claim: FlowInThePreferredExplanation
    Subject: Continuum
    Predicate: flowsToward
    Object: Conditions
    Through: Anusayas

Claim: BindingWithoutExtremeManifestation
    Subject: Yoga
    Predicate: bindsTo
    Object: ManifoldSuffering
    AlternativeExplanation: RepeatedClinging
```

These claims preserve the two voices of the text. The change of
subject would disappear if we stored only a single label for flow.
