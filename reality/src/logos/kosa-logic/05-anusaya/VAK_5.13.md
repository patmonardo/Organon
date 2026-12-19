# VAK_5.13 — Higher-Domain Supports and Co-Arising

## 1. Sanskrit (Devanāgarī)

```sanskrit
नवोर्ध्वालम्बना एषां दृष्टिद्वयविवर्जिताः ।
प्राप्तिवर्ज्याः सहभुवो येऽप्येभिस्तेऽपि सर्वगाः ॥ ५.१३ ॥
```

## 2. Sanskrit (IAST)

```text
navordhvālambanā eṣāṃ dṛṣṭi-dvaya-vivarjitāḥ |
prāpti-varjyāḥ sahabhuvo ye 'py ebhis te 'pi sarvagāḥ || 5.13 ||
```

The verse further determines the `sarvatraga` classification introduced in
VAK 5.12: nine anuśayas can range upward, and most dharmas co-arising with a
universal anuśaya share its universal status.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `nava` | cardinal numeral | nine |
| `ūrdhva-ālambanāḥ` | nominative plural masculine | having a higher domain as Support |
| `eṣām` | genitive plural pronoun | of these [eleven universal anuśayas] |
| `dṛṣṭi-dvaya-vivarjitāḥ` | nominative plural masculine | excluding the two views |
| `prāpti-varjyāḥ` | nominative plural masculine | excluding acquisitions |
| `saha-bhuvaḥ` | nominative plural masculine | co-arisen; arising together |
| `ebhiḥ` | instrumental plural pronoun | with these [universal anuśayas] |
| `ye ... te` | correlative pronouns, nominative plural | whichever ... those |
| `sarvagāḥ` | nominative plural masculine | universal; universally ranging |

Padaccheda: `nava | ūrdhva-ālambanāḥ | eṣām |
dṛṣṭi-dvaya-vivarjitāḥ | prāpti-varjyāḥ | saha-bhuvaḥ |
ye | api | ebhiḥ | te | api | sarvagāḥ`.

The initial sandhi is decisive:

```text
nava + ūrdhva-ālambanāḥ
    → navordhvālambanāḥ
```

It is not to be divided as `na vā ūrdhvālambanāḥ`. The Bhāṣya confirms the
numeral by identifying “the other nine anuśayas.”

```text
# tokens: nava ūrdhva-ālambanāḥ eṣām dṛṣṭi-dvaya-vivarjitāḥ prāpti-varjyāḥ saha-bhuvaḥ ye api ebhiḥ te api sarvagāḥ
```

## 4. Grammar

Separate *nava* from *ūrdhvālambanāḥ*. The partitive genitive *eṣām* points
back to the eleven of 5.12. *Dṛṣṭi-dvaya-vivarjitāḥ* tells us which two to
leave out when counting the nine.

The second exclusion belongs to another sentence. Read *ye … te* together.
Which dharmas? Those that arise together with them. The instrumental *ebhiḥ*
goes with *sahabhuvaḥ*. The Bhāṣya resumes the universally ranging anuśayas
here. *Prāpti-varjyāḥ* excepts acquisitions from the co-arising dharmas.

```nltk-fcfg
% start S
# tokens: nava ūrdhva-ālambanāḥ eṣām dṛṣṭi-dvaya-vivarjitāḥ prāpti-varjyāḥ saha-bhuvaḥ ye api ebhiḥ te api sarvagāḥ
S[SEM=<(?a & ?b)>] -> SUBSET[SEM=?a] EXTENSION[SEM=?b]
SUBSET[SEM=<(Omitting(?s,?e,?k) & CanTake(?k,?r))>] -> NINE[SEM=?k] HIGH[NUM=?n,SEM=?r] THESE[CASE=gen,SEM=?s] WITHOUT[NUM=?n,SEM=?e]
EXTENSION[SEM=<all x.((Coarises(x,?g) & -(x = ?e)) -> Universal(x))>] -> EXCEPT[NUM=?n,SEM=?e] TOGETHER[NUM=?n] REL[NUM=?n] ALSO WITH[CASE=ins,SEM=?g] CORR[NUM=?n] ALSO PRED[NUM=?n]
NINE[SEM=<nine>] -> 'nava'
HIGH[NUM=pl,SEM=<higher>] -> 'ūrdhva-ālambanāḥ'
THESE[CASE=gen,NUM=pl,SEM=<eleven>] -> 'eṣām'
WITHOUT[NUM=pl,SEM=<two_views>] -> 'dṛṣṭi-dvaya-vivarjitāḥ'
EXCEPT[NUM=pl,SEM=<acquisition>] -> 'prāpti-varjyāḥ'
TOGETHER[NUM=pl] -> 'saha-bhuvaḥ'
REL[NUM=pl] -> 'ye'
ALSO -> 'api'
WITH[CASE=ins,SEM=<universal_group>] -> 'ebhiḥ'
CORR[NUM=pl] -> 'te'
PRED[NUM=pl] -> 'sarvagāḥ'
```

```nltk-dep
'ūrdhva-ālambanāḥ' -> 'nava' | 'sarvagāḥ'
'nava' -> 'eṣām' | 'dṛṣṭi-dvaya-vivarjitāḥ'
'saha-bhuvaḥ' -> 'prāpti-varjyāḥ' | 'ye' | 'ebhiḥ'
'sarvagāḥ' -> 'saha-bhuvaḥ' | 'te'
'ye' -> 'api'
'te' -> 'api'
```

## 5. Translation

### Literal Translation

> Of these, nine—excluding the two views—have higher [domains] as their
> Support. Whatever [dharmas] arise together with these, excluding
> acquisitions, are also universal.

### Bhāṣya-informed study translation

> Of the eleven, nine can take a higher realm as Support. The exceptions are
> satkāya-view and extreme-grasping view. Dharmas arising together with
> universally ranging anuśayas also range universally, with the exception of
> acquisitions.

## 6. Philosophical Translation

> Universality is neither confinement to one level nor absence of every
> boundary. Nine universal anuśayas can direct their determining relation
> beyond their present domain toward a higher one. The two views are excluded
> on the stated ground of self-appropriation, which the Brahmā case challenges.
> Within an actual afflicted event,
> universality also belongs to the co-arisen complex, though not to the
> acquisition relation. A determination may therefore extend vertically and
> communicate its character through a concrete conjunction, but only under
> rules that specify what can cross a realm and what can inherit a function.

VAK 5.13 differentiates:

```text
Support range across domains
    from
shared status within a co-arisen event
    from
possession through acquisition
```

These are three relations, not three expressions for the same fact.

## 7. Technical Vocabulary

**`Ūrdhvālambana` — having a higher domain as Support**

The nine can take one or two different higher realms as `ālambana`, according
to the Bhāṣya. Their same-realm universality from VAK 5.12 therefore does not
exhaust their possible Support range.

**The two excluded views**

The Bhāṣya identifies them as `satkāyadṛṣṭi`, the view that the five
appropriated Bases are self or mine, and `antagrāhadṛṣṭi`, extreme-view. The inherited account
holds that the former requires apprehension as self or mine and that the
latter arises upon that self-appropriation.

**`Visabhāgadhātu-sarvatraga` — universal with respect to a different realm**

This Bhāṣya expression complements `sabhāgadhātu-sarvatraga` in VAK 5.12.
Sameness or difference of realm specifies the direction of the
`ālambana` relation; it does not introduce an unconditioned universality.

**`Mithyājñāna` — erroneous Knowing**

The Ābhidharmikas use this expression for the judgment about Brahmā. The
ensuing question asks how two judgments with the same Support can differ in
their status as views. See the [textual
reservation](VAK_5.13_bhasya.md#5-translation-and-interpretation) about the
reply.

**`Sahabhu` — co-arisen**

A dharma arising together with a universal anuśaya participates in the same
afflicted event. The verse extends universal status to such dharmas subject to
the explicit exception.

**`Prāpti` — acquisition**

The relation by which a dharma is acquired or possessed. The Bhāṣya excludes
acquisitions from universal status because an acquisition and what is acquired
do not share a single result.

**`Sarvatraga-hetu` — universal-cause relation**

The prose following the verse distinguishes being a universal anuśaya from
functioning as a cause through the universal-cause relation. Classification
and causal office overlap without being identical.

## 8. Logical Determination

Someone in the Desire Realm thinks Brahmā permanent. Has that person taken
Brahmā as self or mine? The Ābhidharmikas deny this further step. Their
answer matters because extreme-grasping view presupposes that appropriation.
The model keeps the two excluded views out of the higher range.

Now change the question. Can an anuśaya range universally without yet acting
as a universal cause? The Bhāṣya gives a future anuśaya and then a present
or past companion for the converse. It asks us to complete the remaining
cases. Try a present anuśaya for both and a future companion for neither.

```nltk-sem
subset : (Omitting(eleven,two_views,nine) & CanTake(nine,higher))
extension : all x.((Coarises(x,universal_group) & -(x = acquisition)) -> Universal(x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Omitting(eleven,two_views,nine) & CanTake(nine,higher) & all x.((Coarises(x,universal_group) & -(x = acquisition)) -> Universal(x)))

# THEORY excluded
# EXPECT excluded T
-Higher(suffering,satkaya) & -Higher(suffering,extreme)

# THEORY brahma
# EXPECT brahma F
all x.(PermanentFor(x,brahma) -> MineFor(x,brahma))

# THEORY unrestricted
# EXPECT unrestricted F
all x.(Coarises(x,universal_group) -> Universal(x))

# THEORY first
# EXPECT first T
UniversalAnusaya(future) & -Cause(future)

# THEORY second
# EXPECT second T
-UniversalAnusaya(companion) & Cause(companion)

# THEORY completion
# EXPECT completion T
UniversalAnusaya(present) & Cause(present) & -UniversalAnusaya(later_companion) & -Cause(later_companion)
```

```nltk-valuation
acquisition => acquisition
brahma => brahma
companion => companion
eleven => eleven
extreme => extreme
future => future
higher => higher
later_companion => later_companion
nine => nine
present => present
satkaya => satkaya
suffering => suffering
two_views => two_views
universal_group => universal_group
Omitting => {(eleven,two_views,nine)}
CanTake => {(nine,higher)}
Higher => {(suffering,denial), (suffering,overviews), (suffering,observance), (suffering,doubt), (suffering,ignorance), (origin,denial), (origin,overviews), (origin,doubt), (origin,ignorance)}
PermanentFor => {(speaker,brahma)}
MineFor => {(speaker,bases)}
Coarises => {(acquisition,universal_group), (companion,universal_group), (later_companion,universal_group)}
Universal => {future, present, companion, later_companion}
UniversalAnusaya => {future, present}
Cause => {present, companion}
```

## 9. Interpretive Note

VAK 5.13 transforms the `ālambana` determination from a flat field into a
directed architecture. In VAK 5.12 the whole of one's own realm established
horizontal scope. Here nine anuśayas can cross upward into a different realm:

```text
determination in present realm
    → higher-domain Support
```

This is not the Subject escaping every condition. It is a determinate form in
one level taking another level as its objective display. The two excluded
views reveal why range depends upon logical constitution: because their form
requires appropriation as self or mine, their `ālambana` cannot be extended by
mere analogy to every cognition concerning a higher being.

The Brahmā objection is especially important for the Organon. A classification
cannot be saved simply by redescribing its counterexample. If one cognition is
called `dṛṣṭi` and another, apparently analogous cognition, `mithyājñāna`, the
differentiating ground must be made explicit. Determinate Reason demands the
rule of the distinction.

The second half shows how the Product is internally articulated. A universal
anuśaya is not an isolated atom; in manifestation it is a structured event
whose co-arisen moments share its operative scope. But `prāpti` proves that
participation, acquisition, and causal function cannot be flattened into one
relation:

```text
type of determination
Support range of determination
co-arisen participation
acquired possession
causal function
```

The Concrete Universal is thus neither a detached generality nor the simple
sum of its members. It is the rule immanent in an event-complex, communicated
through specified relations and checked by determinate exceptions. The
Product becomes genuinely concrete because its moments share a determination
without losing their different functions.

This is Organon reconstruction. The textual basis is the Bhāṣya's
cross-realm analysis, its co-arising rule, its exclusion of acquisition, and
the question about the ground of the inherited distinction.

## 10. OWL++ Seed

```ttl
vak:VAK_5_13 a vak:Karika ;
    rdfs:label "VAK 5.13" ;
    vak:continues vak:VAK_5_12 ;
    vak:hasTopic vak:HigherDomainSupportRange,
                 vak:CoArisenUniversality .

vak:NineHigherDomainSupportAnusayas
    vak:selectedFrom vak:ElevenUniversalAnusayas ;
    vak:excludes vak:SatkayaDrsti,
                 vak:AntagrahaDrsti ;
    vak:hasSupportRange vak:HigherOrDifferentDomain .

vak:AbhidharmikaExceptionRationale a vak:AttributedDoctrine ;
    vak:requires vak:SelfOrMineAppropriation ;
    vak:challengedBy vak:BrahmaCounterexample .

vak:VasubandhuChallenge a vak:MethodologicalDemand ;
    vak:requires vak:DemonstrationOfClassificatoryDifference .

vak:CoArisenUniversalityRule a vak:ClassificationRule ;
    vak:requires vak:CoArisingWithUniversalAnusaya ;
    vak:excludes vak:Acquisition ;
    vak:produces vak:UniversalStatus .

vak:UniversalAnusayaType
    owl:distinctFrom vak:UniversalCauseFunction .
```

The seed preserves higher-realm range, co-arisen participation, acquisition,
and causal function as distinct relations. It does not use a category label as
its own proof.
