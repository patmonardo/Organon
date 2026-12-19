# VAK_5.38 — Four Appropriations and Ignorance

## 1. Sanskrit (Devanāgarī)

```sanskrit
यथोक्ता एव साविद्या द्विधा दृष्टिविवेचनात् ।
उपादानानि अविद्या तु ग्राहिका नेति मिश्रिता ॥ ५.३८ ॥
```

## 2. Sanskrit (IAST)

```text
yathoktā eva sāvidyā dvidhā dṛṣṭivivecanāt |
upādānāni avidyā tu grāhikā neti miśritā || 5.38 ||
```

VAK 5.38 reclassifies the yokes of VAK 5.37 as four appropriations. Ignorance
is mixed into the appropriation-complexes, while the former view-yoke is
divided into appropriation through views and appropriation through discipline
and observance.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `yathā-uktāḥ eva` | nominative plural masculine with restrictive particle | precisely those previously stated, namely the yokes |
| `sa-avidyāḥ` | nominative plural masculine compound | together with ignorance |
| `dvidhā` | indeclinable adverb | in two, twofold |
| `dṛṣṭi-vivecanāt` | ablative singular neuter compound | through separation of the views |
| `upādānāni` | nominative plural neuter | appropriations or graspings |
| `avidyā tu` | nominative singular feminine with adversative particle | ignorance, however |
| `grāhikā` | nominative singular feminine agent adjective | grasping or seizing |
| `na iti` | negation followed by reason-marking `iti` | on the ground that it is not |
| `miśritā` | nominative singular feminine past passive participle | mixed or included in combination |


`Upādāna`, from `upa-ā-√dā`, denotes taking up, laying hold of, or
appropriating. Here it names a functional classification of afflictions, not a
new set of underlying dharmas.

```text
# tokens: yathā-uktāḥ eva sa-avidyāḥ dvidhā dṛṣṭi-vivecanāt upādānāni avidyā tu grāhikā na iti miśritā
```

## 4. Grammar

Supply *yogāḥ*, the yokes of [5.37](VAK_5.37.md#4-grammar), with the
masculine plural *yathoktāḥ*. Read *sāvidyāḥ* as *sa-avidyāḥ*, “with
ignorance.” The prose tells us where to include it. The neuter plural
*upādānāni* names what the groups become.

What is divided in two? Attach *dvidhā* to *dṛṣṭivivecanāt*. The division is
within the yoke of views. Read the ablative as the reason why there are
still four appropriations once ignorance loses its separate place.

Then *avidyā tu* starts a fresh clause. Now ignorance itself is the feminine
singular subject. Read *na* back with *grāhikā*. The thought enclosed by
*iti* is “ignorance does not grasp.” *Miśritā* gives the consequence, “it is
mixed in.”

```nltk-fcfg
% start S
# tokens: yathā-uktāḥ eva sa-avidyāḥ dvidhā dṛṣṭi-vivecanāt upādānāni avidyā tu grāhikā na iti miśritā
S[SEM=<(?a & ?b)>] -> DIVISION[REF=?i,SEM=?a] EXPLANATION[REF=?i,SEM=?b]
DIVISION[REF=?i,SEM=<(Recast(?y,?r) & Includes(?r,?i) & Split(?v,?t))>] -> STATED[CASE=nom,NUM=?n,GEN=?g,SEM=?y] EXACT WITH[CASE=nom,NUM=?n,GEN=?g,SEM=?i] TWO[SEM=?t] SPLIT[CASE=abl,SEM=?v] RESULT[CASE=nom,NUM=?n,GEN=n,SEM=?r]
EXPLANATION[REF=?i,SEM=<(-Grasper(?i) & Mixed(?i))>] -> SUBJECT[CASE=nom,NUM=?n,GEN=?g,SEM=?i] BUT GRASPER[CASE=nom,NUM=?n,GEN=?g] NEG REASON MIXED[CASE=nom,NUM=?n,GEN=?g]
STATED[CASE=nom,NUM=pl,GEN=m,SEM=<yokes>] -> 'yathā-uktāḥ'
EXACT -> 'eva'
WITH[CASE=nom,NUM=pl,GEN=m,SEM=<ignorance>] -> 'sa-avidyāḥ'
TWO[SEM=<two>] -> 'dvidhā'
SPLIT[CASE=abl,NUM=sg,SEM=<views>] -> 'dṛṣṭi-vivecanāt'
RESULT[CASE=nom,NUM=pl,GEN=n,SEM=<appropriations>] -> 'upādānāni'
SUBJECT[CASE=nom,NUM=sg,GEN=f,SEM=<ignorance>] -> 'avidyā'
BUT -> 'tu'
GRASPER[CASE=nom,NUM=sg,GEN=f] -> 'grāhikā'
NEG -> 'na'
REASON -> 'iti'
MIXED[CASE=nom,NUM=sg,GEN=f] -> 'miśritā'
```

```nltk-dep
'upādānāni' -> 'yathā-uktāḥ' | 'dṛṣṭi-vivecanāt' | 'miśritā'
'yathā-uktāḥ' -> 'eva' | 'sa-avidyāḥ'
'dṛṣṭi-vivecanāt' -> 'dvidhā'
'miśritā' -> 'avidyā'
'avidyā' -> 'tu' | 'grāhikā'
'grāhikā' -> 'na' | 'iti'
```

## 5. Translation

### Literal Translation

> Those very [yokes] just stated, together with ignorance, are the
> appropriations through the division of views in two. Ignorance, however, is
> mixed in because it is no grasper.

### Bhāṣya-informed study translation

> The yokes become four appropriations when ignorance is included with desire
> and existence and the views are divided in two. Ignorance is mixed in
> because it cannot grasp existence on its own.

## 6. Philosophical Translation

> Under the relation of appropriation, the afflictive inventory is
> repartitioned according to grasping existence. Ignorance was counted
> separately as a root in 5.36; here the Bhāṣya says it does not grasp by
> itself, so it is counted in mixture. Six discipline-and-observance views
> receive their own class because their path claims mislead householders and
> renunciants. The Organon can record these as distinct classificatory
> relations without assigning a new nature to any factor.

The same factor can be a separate root under one relation and counted in
mixture under another without contradiction.

## 7. Technical Vocabulary

**`Upādāna` — appropriation or grasping**

An afflictive operation of taking hold of existence or of a determination.
The Bhāṣya explains the term through `bhava-grahaṇa`, grasping existence.

**`Kāmopādāna` — appropriation of desire**

The desire-yoke recombined with Desire Realm ignorance: thirty-four items,
consisting of twenty instances of attachment, hostility, conceit, and ignorance,
four doubts, and ten paryavasthānas.

**`Ātmavādopādāna` — appropriation of self-doctrine**

The existence-yoke recombined with higher-domain ignorance: thirty-eight
items, consisting of thirty instances of attachment, conceit, and ignorance and
eight doubts. The technical class-name should not be expanded into a claim
that every member is itself a formulated self-view.

**`Dṛṣṭyupādāna` — appropriation through views**

Thirty views remaining after the six discipline-and-observance views have been
extracted from the view-yoke.

**`Śīlavratopādāna` — appropriation through discipline and observance**

The six discipline-and-observance views treated separately because they oppose
the Path and deceive both householders and renunciants.

**`Grāhikā` — grasping or seizing power**

The operative criterion for a separate appropriation class in this explanation.
The Bhāṣya says ignorance is not a grasper because it is non-discerning and
unsharp.

**`Asaṃprakhyāna-lakṣaṇa` — characterized by non-discernment**

The Bhāṣya's determination of ignorance. Along with its lack of sharpness,
this is the stated reason ignorance is not a separate grasper.

**`Mārgapratidvandvitva` — opposition to the Path**

One reason for isolating discipline-and-observance appropriation. It installs
an ineffective practice in the functional place of the Path.

**`Ubhayapakṣavipralambhana` — deception of both parties**

The second reason. Householders mistake fasting and similar observances for a
path to heaven; renunciants mistake mere abstention from desired objects for
the attainment of purification.

**Exact appropriation counts**

```text
kāmopādāna             34
ātmavādopādāna         38
dṛṣṭyupādāna           30
śīlavratopādāna         6
```

## 8. Logical Determination

Follow ignorance first. Put the five Desire cases back with the 29 of the
desire yoke. Put the ten higher cases with the 28 of the existence yoke. The
second group now bears a new name, appropriation of a doctrine of self. What
made ignorance a separate influx in 5.36? It was the root. What would make
it a separate appropriation? It would have to grasp existence on its own.

Now follow the views. Which six are singled out? Look back to
[5.04](VAK_5.04.md#8-logical-determination). Overvaluation of discipline and
observance occurs in two classes, Seeing suffering and Seeing the Path, in
each of three realms. That leaves thirty other views.

Why separate these six? Someone fasts in the expectation of heaven. Someone
else renounces pleasing things in the expectation of purity. What unites the
cases is the judgment that this particular practice secures the end.

The closing sūtra citation changes the question again. It asks what actually
takes possession of Consciousness. Keep the account of desire and attachment
in that passage distinct from the enumeration of factors.

```nltk-sem
division : (Recast(yokes,appropriations) & Includes(appropriations,ignorance) & Split(views,two))
explanation : (-Grasper(ignorance) & Mixed(ignorance))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Recast(yokes,appropriations) & Includes(appropriations,ignorance) & Split(views,two) & -Grasper(ignorance) & Mixed(ignorance))

# THEORY root
# EXPECT root T
Root(ignorance) & -Grasper(ignorance) & Mixed(ignorance)

# THEORY redistribution
# EXPECT redistribution T
Goes(desire_ignorance,desire) & Goes(higher_ignorance,self_doctrine)

# THEORY single
# EXPECT single F
exists x.(Goes(desire_ignorance,x) & Goes(higher_ignorance,x))

# THEORY division
# EXPECT division T
Goes(remaining_views,views) & Goes(observance,discipline)

# THEORY four
# EXPECT four T
all x.(Heading(x) <-> exists y.Goes(y,x))

# THEORY fifth
# EXPECT fifth F
Heading(ignorance) & Includes(appropriations,ignorance)
```

```nltk-valuation
appropriations => appropriations
desire => desire
desire_ignorance => desire_ignorance
discipline => discipline
higher_ignorance => higher_ignorance
ignorance => ignorance
observance => observance
remaining_views => remaining_views
self_doctrine => self_doctrine
two => two
views => views
yokes => yokes
Recast => {(yokes,appropriations)}
Includes => {(appropriations,ignorance)}
Split => {(views,two)}
Grasper => {attachment}
Mixed => {ignorance}
Root => {ignorance}
Goes => {(desire_yoke,desire), (desire_ignorance,desire), (existence_yoke,self_doctrine), (higher_ignorance,self_doctrine), (remaining_views,views), (observance,discipline)}
Heading => {desire, self_doctrine, views, discipline}
Size => {(desire,count_34), (self_doctrine,count_38), (views,count_30), (discipline,count_6)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya begins with the four yokes, redistributes
ignorance into the desire- and existence-based complexes, and divides the
view-yoke into two. The result is not five appropriations but four, because
ignorance lacks independent grasping power.

**Root and grasper.** VAK 5.36 separated ignorance as the root of the
afflictions. VAK 5.38 does not revoke that determination; it applies the
criterion of grasping to the same factor:

```text
ignorance is separately classified as a root
    ≠
ignorance independently grasps existence
```

The Bhāṣya explicitly denies the second proposition and places ignorance
among the appropriations in mixture. Any account of how ignorance conditions
another factor's grasping would require a further source argument.

**The counterfeit Path.** The six discipline-and-observance views become a
separate class because the Bhāṣya says they oppose the Path and mislead both
householders and renunciants:

```text
fasting and similar acts → taken as a path to heaven
avoidance of desired objects → expected to yield purification
```

The examples differ in content but share a mistaken means–end claim. The
formal relation is an Organon interpretation of the two source examples.

**Organon interpretation.** A proposed Dataset should distinguish root
status, inclusion in mixture, and independent grasping:

```text
Avidyā
    isMixedInto AppropriationComplex
    isNotAnIndependentGrasper

ŚīlavrataView
    mistakes ObservanceForPath
    opposes Path
```

This is a project-level relation model. The cited sūtra usage at the end of
the Bhāṣya complicates any claim that the scriptural names always carry the
full 108-factor extension: desire yoke and appropriation are there discussed
in terms of desire-attachment. The scholastic counts and cited usage should
remain distinct in the record.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: Ignorance
    SubClassOf: AfflictiveFactor
Class: Appropriation
Class: DesireAppropriation
    SubClassOf: Appropriation
Class: SelfDoctrineAppropriation
    SubClassOf: Appropriation
Class: ViewAppropriation
    SubClassOf: Appropriation
Class: DisciplineObservanceAppropriation
    SubClassOf: Appropriation
Class: Practice
Class: Path

ObjectProperty: mixedInto
ObjectProperty: opposesPath
ObjectProperty: takesAsPath

DataProperty: hasSharpness
DataProperty: hasDiscernment
DataProperty: hasMemberCount

Fact: hasMemberCount(DesireAppropriation, 34)
Fact: hasMemberCount(SelfDoctrineAppropriation, 38)
Fact: hasMemberCount(ViewAppropriation, 30)
Fact: hasMemberCount(DisciplineObservanceAppropriation, 6)

Rule: Ignorance(?x)
    AND hasDiscernment(?x, false)
    AND hasSharpness(?x, low)
    -> mixedInto(?x, DesireOrSelfDoctrineAppropriation)
    AND NOT independentGrasper(?x)

Rule: DisciplineObservanceView(?x)
    AND takesAsPath(?x, ?observance)
    -> opposesPath(?x, ActualPath)

Constraint: RootOfAfflictions(?x)
    doesNotEntail independentGrasper(?x)

View: AppropriationClassification
    Projects: UnderlyingAfflictiveField
    Preserves: FactorIdentity, Domain, Count, Rationale, Provenance
```

This is a project-level sketch, not executable OWL. It does not infer that
ignorance causally conditions each act of appropriation from this unit alone.

The sketch records ignorance in mixture without inventing an independent
ignorance appropriation. It also records the two mistaken path claims given
for discipline-and-observance views.
