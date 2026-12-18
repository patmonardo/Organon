# VAK_4.61 — Twelve Volitions That End Black Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
धर्मक्षान्तिषु वैराग्ये चानन्तर्यपथाष्टके ।
या चेतना द्वादशधा कर्म कृष्णक्षयाय तत् ॥ ४.६१ ॥
```

## 2. Sanskrit (IAST)

```iast
dharmakṣāntiṣu vairāgye cānantaryapathāṣṭake /
yā cetanā dvādaśadhā karma kṛṣṇakṣayāya tat // 4.61 //
```

Padapāṭha-style separation:

```iast
dharma-kṣāntiṣu vairāgye ca ānantarya-patha-aṣṭake /
yā cetanā dvādaśadhā karma kṛṣṇa-kṣayāya tat //
```

The Bhāṣya identifies the four kṣāntis as `dharmajñānakṣānti` on the Path of
Seeing and the eight paths as uninterrupted paths of detachment from the Desire
Realm.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dharmakṣāntiṣu` | locative feminine plural compound | in the dharma-knowledge kṣāntis |
| `vairāgye` | locative neuter singular | in detachment; here detachment from the Desire Realm |
| `ānantaryapathāṣṭake` | locative neuter singular compound | in the set of eight uninterrupted paths |
| `yā` | nominative feminine singular relative pronoun | whatever; the volition which |
| `cetanā` | nominative feminine singular | volition |
| `dvādaśadhā` | adverb | twelvefold |
| `karma` | nominative neuter singular | karma |
| `kṛṣṇakṣayāya` | dative masculine singular compound | for the exhaustion of black karma |
| `tat` | nominative neuter singular correlative pronoun | that is [the karma] |

**`dharmajñānakṣānti`**

The four dharma-knowledge kṣāntis are Path-of-Seeing moments corresponding
to the four truths. Their associated volitions participate in abandoning
black karma.

**`ānantaryamārga`**

An uninterrupted path is the active abandoning phase immediately connected
with the liberation-path that follows. Here the first eight moments of
detachment from the Desire Realm are counted.

**`kṣaya / prahāṇa`**

The kārikā says exhaustion; the Bhāṣya glosses the function as abandonment.
The target is a determinate karmic class, not an entity annihilated without
analysis.

```text
# tokens: dharma-kṣāntiṣu vairāgye ca ānantarya-patha-aṣṭake yā cetanā dvādaśadhā karma kṛṣṇa-kṣayāya tat
```

## 4. Grammar

**The twelvefold volition**

```text
dharma-kṣāntiṣu
kāma-vairāgye ca
ānantarya-patha-aṣṭake
yā cetanā
sā dvādaśadhā [bhavati]
```

> The volition present in the dharma-knowledge kṣāntis and in the eight
> uninterrupted paths of detachment from the Desire Realm is twelvefold.

The locatives state the path-moments in which the volition occurs. The number
is the sum of four and eight.

**Its karmic function**

```text
tat [cetanā-rūpam]
karma
kṛṣṇa-kṣayāya [bhavati]
```

> That karma is for the exhaustion of black karma.

The dative expresses the target and direction of the path-volition's activity.

The two locatives delimit the occurrences of volition. Resolve *yā ... tat* across
the shift from feminine *cetanā* to neuter *karma*. The dative supplies the aim.

```nltk-fcfg
% start S
# tokens: dharma-kṣāntiṣu vairāgye ca ānantarya-patha-aṣṭake yā cetanā dvādaśadhā karma kṛṣṇa-kṣayāya tat
S[SEM=<(?moments & ?aim)>] -> MOMENTS[SEM=?moments, TWELVE_VOLITIONS=?ref_twelve_volitions] AIM[SEM=?aim, TWELVE_VOLITIONS=?ref_twelve_volitions]
MOMENTS[SEM=<(Includes(?twelve_volitions,?acceptances) & Includes(?twelve_volitions,?first_eight) & Count(?twelve_volitions,?twelve))>, TWELVE_VOLITIONS=?twelve_volitions] -> ACCEPTANCES[CASE=loc, NUM=pl, SEM=?acceptances] DETACHMENT[CASE=loc, NUM=sg] AND[FORM=particle] EIGHT[CASE=loc, NUM=sg, SEM=?first_eight] REL[CASE=nom, NUM=sg] VOLITION[CASE=nom, NUM=sg, SEM=?twelve_volitions] COUNT[FORM=adverb, SEM=?twelve]
ACCEPTANCES[CASE=loc, NUM=pl, SEM=<acceptances>] -> 'dharma-kṣāntiṣu'
DETACHMENT[CASE=loc, NUM=sg] -> 'vairāgye'
AND[FORM=particle] -> 'ca'
EIGHT[CASE=loc, NUM=sg, SEM=<first_eight>] -> 'ānantarya-patha-aṣṭake'
REL[CASE=nom, NUM=sg] -> 'yā'
VOLITION[CASE=nom, NUM=sg, SEM=<twelve_volitions>] -> 'cetanā'
COUNT[FORM=adverb, SEM=<twelve>] -> 'dvādaśadhā'
AIM[SEM=<(Exhausts(?twelve_volitions,?black))>, TWELVE_VOLITIONS=?twelve_volitions] -> ACT[CASE=nom, NUM=sg] PURPOSE[CASE=dat, NUM=sg, SEM=?black] RESUME[CASE=nom, NUM=sg, VOLITIONS=?twelve_volitions]
ACT[CASE=nom, NUM=sg] -> 'karma'
PURPOSE[CASE=dat, NUM=sg, SEM=<black>] -> 'kṛṣṇa-kṣayāya'
RESUME[CASE=nom, NUM=sg, VOLITIONS=<twelve_volitions>] -> 'tat'
```

```nltk-dep
'cetanā' -> 'dharma-kṣāntiṣu' | 'vairāgye' | 'ca' | 'ānantarya-patha-aṣṭake' | 'yā' | 'dvādaśadhā' | 'kṛṣṇa-kṣayāya'
'kṛṣṇa-kṣayāya' -> 'karma' | 'tat'
```

## 5. Translation

### Literal Translation
> The volition in the dharma-kṣāntis and in the eight uninterrupted paths of
> detachment is twelvefold; that karma is for the exhaustion of black karma.

### Bhāṣya-informed study translation

> Volition in the dharma-knowledge kṣāntis and the eight uninterrupted paths of
> detachment is twelvefold; this karma serves to exhaust black karma.
## 6. Philosophical Translation

> The volition in the dharma-kṣāntis and in the eight uninterrupted paths of detachment is twelvefold; that karma is for the exhaustion of black karma.

## 7. Technical Vocabulary

**The twelvefold derivation**

```text
Path of Seeing
    4 dharma-knowledge kṣāntis

detachment from the Desire Realm
    first 8 uninterrupted paths

total
    12 cetanās
```

**`cetanā` as karma**

The verse explicitly identifies the relevant karma as volition:

```text
cetanā
    occurring in a determinate Path moment
    → anāsrava karma
    → abandonment-function
```

This does not say that every form of karma is reducible without remainder to
one undifferentiated volition. It identifies the karmic factor operative here.

**Why only the first eight uninterrupted paths**

The ninth uninterrupted path of detachment from the Desire Realm is assigned a
different target in VAK 4.62. The arithmetic is therefore doctrinal, not merely
convenient.

**The initial question rejected**

The Bhāṣya asks:

```text
does every anāsrava karma
exhaust all three productive karmic classes?
```

and answers no. Exhaustive activity has a differentiated extension.

**Black karma as target**

The twelve volitions are classified by function rather than by a future
pleasant or painful maturation:

```text
ordinary karma
    named through the vipāka it generates

path karma
    named through the karma it abandons
```

## 8. Logical Determination

**Typed negative efficacy**

```text
PATH_STAGE(P)
    → VOLITION(C)
    → TARGET_OF_ABANDONMENT(C, K)
```

For this verse:

```text
4 SEEING_PATH_VOLITIONS
    + 8 DESIRE_REALM_DETACHMENT_VOLITIONS
    → ABANDON(BLACK_KARMA)
```

**No indiscriminate universal rule**

```text
ANASRAVA(K)
    does not entail
EXHAUSTS(K, every productive karma)
```

The specific path-location determines the target.

**Positive operation of negation**

```text
absence of reproductive kleśa-ground
    → does not yield inactivity

instead
    → determinate cetanā
    → active abandonment of black karma
```

**Ground and counter-ground**

```text
black karma
    grounded in afflictive practical production

anāsrava path-volition
    counter-ground whose actuality removes that production
```

The counter-ground is specified by its target-relation.

The Bhāṣya supplies four acceptances on the Path of Seeing and eight uninterrupted
paths of detachment from desire. Save the ninth path for IV.62.

```nltk-sem
moments : Includes(twelve_volitions,acceptances) & Includes(twelve_volitions,first_eight) & Count(twelve_volitions,twelve)
aim : Exhausts(twelve_volitions,black)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Includes(twelve_volitions,acceptances) & Includes(twelve_volitions,first_eight) & Count(twelve_volitions,twelve)) & (Exhausts(twelve_volitions,black))

# THEORY partition
# EXPECT partition T
Count(acceptances,four) & Count(first_eight,eight)

# THEORY premature_ninth
# EXPECT premature_ninth F
Includes(twelve_volitions,first_eight) & Includes(twelve_volitions,ninth)
```

```nltk-valuation
twelve_volitions => twelve_volitions_d
acceptances => acceptances_d
first_eight => first_eight_d
twelve => twelve_d
black => black_d
four => four_d
eight => eight_d
ninth => ninth_d
Includes => {(twelve_volitions_d,acceptances_d), (twelve_volitions_d,first_eight_d)}
Count => {(twelve_volitions_d,twelve_d), (acceptances_d,four_d), (first_eight_d,eight_d)}
Exhausts => {(twelve_volitions_d,black_d)}
```

## 9. Interpretive Note

**Translation note.** The exact identities of the four and eight, the restriction to
detachment from the Desire Realm, and the gloss of exhaustion as abandonment are
supplied by the Bhāṣya. The Bhāṣya identifies the four as `dharmajñānakṣānti`
moments on the Path of Seeing and the eight as uninterrupted paths in detachment
from the Desire Realm. This twelvefold volition abandons black karma; not every
outflow-free karma exhausts all three productive classes.

**`Tadabhāva` requires a method of removal**

If kleśa is the Ground of crooked, corrupting, or staining activity, its
absence cannot be understood merely as verbally prefixing `a-` to the result.
VAK 4.61 gives the practical mediation:

```text
path-stage
    → uncontaminated volition
    → abandonment-operation
    → non-being of the targeted karmic determination
```

The absence is achieved and structured.

**Practical Dharma theory becomes surgical**

The Path does not vaguely “purify karma.” It supplies different operations for
different targets. VAK 4.61 isolates the twelve operations directed against
black karma; VAK 4.62 continues the distribution.

**Cetanā is now explicitly operational**

Earlier we asked whether `cetanā` is the Concept dividing into manifest and
nonmanifest karma. This verse does not settle that whole architectural
question, but it confirms that volition can itself be the path-karma performing
karmic exhaustion.

**Rational and Practical Karma meet in the Path**

The target must first be discriminated correctly; then a determinate practical
operation removes it. Knowing the Ground and transforming the Ground become
two moments of one Path.

This is the Organon contact. The initial rejection, arithmetic, Path locations,
and abandonment target belong to the Bhāṣya; the counter-ground formulation is
project synthesis.

**Former Philosophical Translation.**
> Liberating activity is not an empty negation of karma in general. Each
> path-volition is a positive determination whose function is the removal of a
> corresponding practical determination. Four seeing-path operations and eight
> uninterrupted operations of detachment from the Desire Realm together constitute a
> twelvefold activity directed specifically against black karma. Negation is
> therefore rational because it is internally differentiated by what negates,
> what is negated, and the stage at which the relation becomes actual.

The Path operates upon the karmic circuit through determinate volition.

## 10. OWL++ Seed

```text
Class: Karma
Class: BlackKarma
Class: KarmaWithoutInfluxes
Class: Volition
Class: PathVolition
Class: DharmaKnowledgeKshanti
Class: PathOfSeeing
Class: DesireRealmDetachment
Class: UninterruptedPath
Class: FirstEightUninterruptedPaths
Class: Abandonment
Class: KarmicExhaustion

ObjectProperty: occursInPathStage
ObjectProperty: hasVolition
ObjectProperty: targetsForAbandonment
ObjectProperty: performsAbandonment
ObjectProperty: conducesTo

BlackKarma SubClassOf Karma
KarmaWithoutInfluxes SubClassOf Karma
PathVolition SubClassOf Volition
DharmaKnowledgeKshanti SubClassOf PathOfSeeing
FirstEightUninterruptedPaths SubClassOf UninterruptedPath

Rule: FourKshantiVolitionsTargetBlackKarma
    PathVolition(?c)
    and occursInPathStage(?c, DharmaKnowledgeKshanti)
    -> targetsForAbandonment(?c, BlackKarma)

Rule: EightDesireRealmDetachmentVolitionsTargetBlackKarma
    PathVolition(?c)
    and occursInPathStage(?c, FirstEightUninterruptedPaths)
    -> targetsForAbandonment(?c, BlackKarma)

Rule: TargetedPathVolitionPerformsAbandonment
    PathVolition(?c)
    and targetsForAbandonment(?c, ?k)
    -> performsAbandonment(?c, ?k)

Constraint: TwelvefoldCount
    four DharmaKnowledgeKshanti volitions
    plus eight FirstEightUninterruptedPaths volitions
    equals twelve PathVolitions

Constraint: AnasravaExhaustionIsTyped
    KarmaWithoutInfluxes
    does not indiscriminately exhaust every Karma

Constraint: NegationIsPositiveOperation
    Abandonment
    is enacted by determinate PathVolition
    and is not empty inactivity
```

The seed models karmic exhaustion as a stage-specific operation with a typed
target of abandonment.
