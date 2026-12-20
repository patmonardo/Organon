# VAK_6.15 — Prajñā and the Establishment of Recollection

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रज्ञा श्रुतादिमयी अन्ये संसर्गालम्बनाः क्रमः ।
यथोत्पत्ति चतुष्कं तु विपर्यासविपक्षतः ॥ ६.१५ ॥
```

## 2. Sanskrit (IAST)

```text
prajñā śrutādimayī anye saṃsargālambanāḥ kramaḥ |
yathotpatti catuṣkaṃ tu viparyāsavipakṣataḥ || 6.15 ||
```

[6.14](VAK_6.14.md) asked what constitutes the body under
examination. The Bhāṣya now asks the same question of the
establishments of recollection themselves. The first answer
is a single word, *prajñā*. What, then, accounts for the
presence of *smṛti* in the name?

The separate verse (`vakobhau.txt`, lines 1034–1035) keeps
*śrutādimayī anye* apart. The running exposition in
[Pradhan, pp. 341–343](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=180)
also treats the two separately. For the continuous reading
*śrutādimayy anye* and a different ending in the next compound
see [Gokhale, p. 93, VI.16](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *prajñā* | feminine nominative singular | Prajñā, the discriminative comprehension that examines |
| *śruta-ādi-mayī* | feminine nominative singular adjective in *-mayī* | formed through hearing and the rest |
| *anye* | nominative plural masculine in the prose expansion | the other [dharmas] |
| *saṃsarga-ālambanāḥ* | nominative plural in the local reading | association and Support, the two further applications |
| *kramaḥ* | masculine nominative singular | sequence |
| *yathā-utpatti* | indeclinable compound | according to arising |
| *catuṣkam* | neuter nominative singular collective | the set of four |
| *tu* | connective particle | marks a change of question |
| *viparyāsa-vipakṣataḥ* | adverbial ablative in *-tas* | because of opposition to the inversions |

```text
# tokens: prajñā śruta-ādi-mayī anye saṃsarga-ālambanāḥ kramaḥ yathā-utpatti catuṣkam tu viparyāsa-vipakṣataḥ
```

## 4. Grammar

**Four elliptical judgments.** Supply the first subject from
*tatra svabhāvasmṛtyupasthānam*, “of these, the establishment
of recollection by intrinsic nature.” The answer *prajñā* is
a predicate noun. The commentator then asks *kīdṛśī prajñā*,
“Prajñā of what kind?” The feminine *śrutādimayī* agrees with
*prajñā*. Later the same formation appears in the neuter plural
*śrutacintābhāvanāmayāni* agreeing with *smṛtyupasthānāni*.

**Whom does *anye* pick out?** The form could stand for two
other neuter establishments or for other masculine plural
dharmas. The local lemma ends in *-āḥ* and its first gloss
reads *anye tat-sahabhuvo dharmāḥ*, “the other dharmas arising
together with it.” The next gloss turns to what Prajñā takes
as Support. The grammar follows this plural construction.
Gokhale reads *saṃsargālambanāt*, an ablative giving the
grounds for extending the name. Pradhan p. 342 n. 1 records
that alternative. The two constructions should be distinguished
even where the exposition yields the same two applications.

**Sequence and number.** At the verse boundary *kramaḥ* awaits
*yathotpatti* (*yathā + utpatti*). The commentary takes them
together and asks why arising follows this order. With
*catuṣkaṃ tu* the question becomes “Why exactly four?”
The final *-taḥ* supplies the reason. The prose resolves it
with *pratipakṣeṇa*, “by way of counteraction.”

The grammar represents the four predications without supplying
a spoken copula. It reserves the full lists of sources and
inversions for the Bhāṣya. The dependency tree uses *prajñā*
as the head of the coordinated judgments.

```nltk-fcfg
% start S
# tokens: prajñā śruta-ādi-mayī anye saṃsarga-ālambanāḥ kramaḥ yathā-utpatti catuṣkam tu viparyāsa-vipakṣataḥ
S[SEM=<(?nature & ?other & ?order & ?count)>] -> NATURE[SEM=?nature] OTHERS[SEM=?other] ORDER[SEM=?order] NUMBER[SEM=?count]
NATURE[SEM=<(Nature(establishment,?p) & ?kind(?p))>] -> WISDOM[CASE=nom,NUM=?n,GEN=?g,SEM=?p] FORMED[CASE=nom,NUM=?n,GEN=?g,SEM=?kind]
OTHERS[SEM=<?uses(?d)>] -> OTHER[CASE=nom,NUM=?n,GEN=?g,SEM=?d] APPLICATIONS[CASE=nom,NUM=?n,GEN=?g,SEM=?uses]
ORDER[SEM=<?rule(?o)>] -> SEQUENCE[CASE=nom,NUM=sg,SEM=?o] ACCORDING[SEM=?rule]
NUMBER[SEM=<?why(?set)>] -> FOUR[CASE=nom,NUM=sg,GEN=n,SEM=?set] TURN REASON[FORM=tas,SEM=?why]
WISDOM[CASE=nom,NUM=sg,GEN=f,SEM=<prajna>] -> 'prajñā'
FORMED[CASE=nom,NUM=sg,GEN=f,SEM=<\x.FirstSource(x,hearing)>] -> 'śruta-ādi-mayī'
OTHER[CASE=nom,NUM=pl,GEN=m,SEM=<others>] -> 'anye'
APPLICATIONS[CASE=nom,NUM=pl,GEN=m,SEM=<\x.(NamedBy(x,association) & NamedBy(x,support))>] -> 'saṃsarga-ālambanāḥ'
SEQUENCE[CASE=nom,NUM=sg,SEM=<sequence>] -> 'kramaḥ'
ACCORDING[SEM=<\x.Follows(x,arising)>] -> 'yathā-utpatti'
FOUR[CASE=nom,NUM=sg,GEN=n,SEM=<fourfold>] -> 'catuṣkam'
TURN -> 'tu'
REASON[FORM=tas,SEM=<\x.ExplainedBy(x,counteraction)>] -> 'viparyāsa-vipakṣataḥ'
```

```nltk-dep
'prajñā' -> 'śruta-ādi-mayī' | 'anye' | 'kramaḥ' | 'catuṣkam'
'anye' -> 'saṃsarga-ālambanāḥ'
'kramaḥ' -> 'yathā-utpatti'
'catuṣkam' -> 'tu' | 'viparyāsa-vipakṣataḥ'
```

## 5. Translation

### Literal Translation

> [By intrinsic nature it is] Prajñā formed through hearing and
> the rest. The others [bear the name] by association and as
> Support. The order accords with arising. The set of four,
> however, is due to opposition to the inversions.

### Bhāṣya-informed study translation

> In its intrinsic nature the establishment of recollection is
> Prajñā formed through hearing, reflection or cultivation.
> The name extends to the dharmas that arise together with
> Prajñā and to those it takes as Support. The establishments
> are taught in the order in which they arise. There are four
> because each counters a corresponding inversion.

## 6. Philosophical Translation

> I examine the body. What enables me to retain it as I have
> seen it? The very discernment through which I see it gives
> recollection its footing. The body in turn is that upon
> which recollection comes to stand.

This Organon reading follows the change from *anayā*, “through
this,” to *atra*, “here.” The first points to Prajñā. The
second points to the Support. The distinction matters whenever
the same name is given to an activity and its object.

## 7. Technical Vocabulary

**Anupaśyanā — contemplation.** The commentary moves from
contemplation to *anupaśyī*, the one who contemplates. It
asks what enables that person to see. Its answer identifies
the operation of Prajñā within the examination of [6.14](VAK_6.14.md).

**Saṃsarga — association.** *Tat-sahabhuvaḥ* specifies the
other dharmas that arise together with Prajñā. This is a
relation of co-arising. Hearing, reflection and cultivation
answer a different question about how Prajñā is formed.
Compare [6.05](VAK_6.05.md).

**Ālambana — Support.** In the example of food and body,
food conditions the arising of the body. The body is the
Support of recollection. The two relations have different
terms and different directions.

**Viparyāsa and vipakṣa — inversion and counterforce.**
The four are named for their Supports. Their number is
explained by the work each does against an inversion. Read
the mapping with [the discussion of inversions in 5.09](../05-anusaya/VAK_5.09.md).

## 8. Logical Determination

**Which question does each threefold division answer?**

| Question | Alternatives |
|---|---|
| What bears the name? | Prajñā itself, co-arising dharmas, the Support |
| How is Prajñā formed? | Hearing, reflection, cultivation |
| Whose continuum supplies the Support? | One's own, another's, both |

In the derived formula *others* denotes the remaining applications
collectively. The model assigns association to a co-arising factor
and Support to the body in a particular contemplation. Calling
the body an establishment of recollection does not entail that
the body is Prajñā.

**Which way does the explanation run?** In the Vaibhāṣika
account recollection sustains the operation of Prajñā. In the
preferred account Prajñā enables recollection to become established.
The predicates below record the two accounts separately. The
third relation, *TakesSupport*, answers where recollection stands.

**Why four?** Read *yathākramam* across the two series.

| Establishment | Inversion countered |
|---|---|
| Body | Taking the impure as pure |
| Feeling | Taking suffering as pleasure |
| Consciousness | Taking the impermanent as permanent |
| Dharmas | Taking what lacks self as self |

The last establishment can take dharmas separately or examine
several headings together. A Support drawn from both continua
can still concern body alone. The number of continua and the
number of headings are independent.

```nltk-sem
nature : (Nature(establishment,prajna) & FirstSource(prajna,hearing))
applications : (NamedBy(others,association) & NamedBy(others,support))
order : Follows(sequence,arising)
number : ExplainedBy(fourfold,counteraction)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Nature(establishment,prajna) & FirstSource(prajna,hearing) & NamedBy(others,association) & NamedBy(others,support) & Follows(sequence,arising) & ExplainedBy(fourfold,counteraction))
# THEORY formation
# EXPECT formation T
(FormedFrom(prajna,hearing) & FormedFrom(prajna,reflection) & FormedFrom(prajna,cultivation))
# THEORY contemplation
# EXPECT contemplation T
(Nature(contemplation,prajna) & Enables(prajna,seeing))
# THEORY association
# EXPECT association T
(Coarises(factor,prajna) & NamedBy(factor,association))
# THEORY vaibhasika
# EXPECT vaibhasika T
(VaibhasikaSustains(recollection,prajna) & Predominates(recollection,vaibhasika))
# THEORY preferred
# EXPECT preferred T
(CommentaryEstablishes(prajna,recollection) & Recalls(recollection,asseen))
# THEORY food
# EXPECT food T
(Conditions(food,body) & TakesSupport(recollection,body) & NamedBy(body,support))
# THEORY name_implies_nature
# EXPECT name_implies_nature F
all x.((Heading(x) & NamedBy(x,support)) -> Nature(x,prajna))
# THEORY continua
# EXPECT continua T
all x.(Heading(x) -> (Range(x,own) & Range(x,another) & Range(x,both)))
# THEORY sequence
# EXPECT sequence T
(Next(body,feeling) & Next(feeling,citta) & Next(citta,dharmas))
# THEORY inversions
# EXPECT inversions T
(Counters(body,purity) & Counters(feeling,pleasure) & Counters(citta,permanence) & Counters(dharmas,selfhood))
# THEORY unmixed
# EXPECT unmixed T
all x.(Heading(x) -> Permits(x,one))
# THEORY mixed
# EXPECT mixed T
(Permits(dharmas,two) & Permits(dharmas,three) & Permits(dharmas,four) & all x y.((Permits(x,y) & -(y = one)) -> (x = dharmas)))
# THEORY both_implies_mixed
# EXPECT both_implies_mixed F
all x.(Range(x,both) -> Permits(x,two))
```

```nltk-valuation
establishment => establishment
prajna => prajna
hearing => hearing
others => others
association => association
support => support
sequence => sequence
arising => arising
fourfold => fourfold
counteraction => counteraction
reflection => reflection
cultivation => cultivation
contemplation => contemplation
seeing => seeing
factor => factor
recollection => recollection
vaibhasika => vaibhasika
asseen => asseen
Predominates => {(recollection,vaibhasika)}
Recalls => {(recollection,asseen)}
body => body
food => food
own => own
another => another
both => both
feeling => feeling
citta => citta
dharmas => dharmas
purity => purity
pleasure => pleasure
permanence => permanence
selfhood => selfhood
one => one
two => two
three => three
four => four
Nature => {(establishment,prajna),(contemplation,prajna)}
FirstSource => {(prajna,hearing)}
NamedBy => {(others,association),(others,support),(factor,association),(body,support)}
Follows => {(sequence,arising)}
ExplainedBy => {(fourfold,counteraction)}
FormedFrom => {(prajna,hearing),(prajna,reflection),(prajna,cultivation)}
Enables => {(prajna,seeing)}
Coarises => {(factor,prajna)}
VaibhasikaSustains => {(recollection,prajna)}
CommentaryEstablishes => {(prajna,recollection)}
Conditions => {(food,body)}
TakesSupport => {(recollection,body)}
Heading => {body,feeling,citta,dharmas}
Range => {(body,own),(body,another),(body,both),(feeling,own),(feeling,another),(feeling,both),(citta,own),(citta,another),(citta,both),(dharmas,own),(dharmas,another),(dharmas,both)}
Next => {(body,feeling),(feeling,citta),(citta,dharmas)}
Counters => {(body,purity),(feeling,pleasure),(citta,permanence),(dharmas,selfhood)}
Permits => {(body,one),(feeling,one),(citta,one),(dharmas,one),(dharmas,two),(dharmas,three),(dharmas,four)}
```

*Permits* counts headings considered together. The final
counterexample uses body. It admits both continua and still
takes only one heading. The model tests permission to combine
headings, leaving the selection of particular combinations open.

## 9. Interpretive Note

Return to [6.12](VAK_6.12.md#8-logical-determination).
Recollection of breathing was identified as Prajñā, and the
power of recollection explained its name. Here the commentary
takes up the further question of how recollection itself can
be faithful to what was seen. The hinge is *yathādṛṣṭasya*,
“of what was seen, just as it was seen.” In this reading the
quality of the original discernment matters to what one can
subsequently recall.

## 10. OWL++ Seed

```text
Class: EstablishmentOfRecollection
  SanskritLabel: smṛtyupasthāna

Class: IntrinsicEstablishment
  SubClassOf: EstablishmentOfRecollection
  EquivalentTo: hasIntrinsicNature some DiscriminativeComprehension

Class: AssociatedEstablishment
  SubClassOf: EstablishmentOfRecollection
  EquivalentTo: coArisesWith some DiscriminativeComprehension

Class: SupportEstablishment
  SubClassOf: EstablishmentOfRecollection
  EquivalentTo: isSupportFor some DiscriminativeComprehension

Class: DiscriminativeComprehension
Class: CognitiveSupport
Class: HearingProducedPrajñā
  SubClassOf: DiscriminativeComprehension
Class: ReflectionProducedPrajñā
  SubClassOf: DiscriminativeComprehension
Class: CultivationProducedPrajñā
  SubClassOf: DiscriminativeComprehension

Class: BodyEstablishment
  SubClassOf: EstablishmentOfRecollection
  Facts:
    takesSupport Body
    countersInversion PurityInversion

Class: FeelingEstablishment
  SubClassOf: EstablishmentOfRecollection
  Facts:
    takesSupport Feeling
    countersInversion PleasureInversion

Class: CittaEstablishment
  SubClassOf: EstablishmentOfRecollection
  Facts:
    takesSupport Citta
    countersInversion PermanenceInversion

Class: DharmaEstablishment
  SubClassOf: EstablishmentOfRecollection
  Facts:
    permitsSupport DharmaField
    permitsSupport CombinedFields
    countersInversion SelfInversion

ObjectProperty: hasIntrinsicNature
ObjectProperty: coArisesWith
ObjectProperty: isSupportFor
  InverseOf: takesSupport
ObjectProperty: permitsSupport
ObjectProperty: takesSupport
ObjectProperty: countersInversion
ObjectProperty: arisesAfter

BodyEstablishment arisesAfter none
FeelingEstablishment arisesAfter BodyEstablishment
CittaEstablishment arisesAfter FeelingEstablishment
DharmaEstablishment arisesAfter CittaEstablishment

Constraint: Every EstablishmentOfRecollection has an intrinsic cognitive determination, an associated complex, or a Support determination.
Constraint: The fourfold division is functionally grounded in opposition to four inversions.
ProjectRule: PracticalMeaning = genesis + operation + associates + Support + opposed error + counterforce.
```
