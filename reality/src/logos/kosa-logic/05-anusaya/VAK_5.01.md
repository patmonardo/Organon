# VAK_5.01 — The Root of Conditioned Existence

## 1. Sanskrit (Devanāgarī)

```sanskrit
मूलं भवस्यानुशयाः षड् रागः प्रतिघस्तथा ।
मानोऽविद्या च दृष्टिश्च विचिकित्सा च ते पुनः ॥ ५.१ ॥
```

## 2. Sanskrit (IAST)

```text
mūlaṃ bhavasyānuśayāḥ ṣaḍ rāgaḥ pratighas tathā |
māno 'vidyā ca dṛṣṭiś ca vicikitsā ca te punaḥ || 5.1 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| mūlam | noun; neuter; nominative singular (lemma: mūla) | root; collective predicate of the anuśayas |
| bhavasya | noun; masculine; genitive singular (lemma: bhava) | of existence, here conditioned existence |
| anuśayāḥ | noun; masculine; nominative plural (lemma: anuśaya) | the six anuśayas, subject of the first judgment |
| ṣaṭ | numeral | six; introduces the enumeration |
| rāgaḥ | noun; masculine; nominative singular (lemma: rāga) | attachment, first member |
| pratighaḥ | noun; masculine; nominative singular (lemma: pratigha) | hostility, second member |
| tathā | indeclinable | likewise; continues the enumeration |
| mānaḥ | noun; masculine; nominative singular (lemma: māna) | conceit, third member |
| avidyā | noun; feminine; nominative singular (lemma: avidyā) | ignorance, fourth member |
| ca | indeclinable | and; coordinates the listed members |
| dṛṣṭiḥ | noun; feminine; nominative singular (lemma: dṛṣṭi) | view, fifth member |
| vicikitsā | noun; feminine; nominative singular (lemma: vicikitsā) | doubt, sixth member |
| te | pronoun; masculine; nominative plural (lemma: tad) | these anuśayas, recalled for further division |
| punaḥ | indeclinable | in turn; leaves the division open |

Sandhi and word division: *bhavasyānuśayāḥ* = *bhavasya anuśayāḥ*;
*pratighas tathā* = *pratighaḥ tathā*; *māno 'vidyā* = *mānaḥ avidyā*;
*dṛṣṭiś ca* = *dṛṣṭiḥ ca*. The repeated *ca* is represented once in the
table because it has the same coordinating function at each occurrence.

The technical term `anuśaya` remains visible in the translation. “Latent
tendency” would decide too early how anuśaya is related to an occurrent
`kleśa`, precisely the problem that the chapter must investigate.

```text
# tokens: mūlam bhavasya anuśayāḥ ṣaṭ rāgaḥ pratighaḥ tathā mānaḥ avidyā ca dṛṣṭiḥ ca vicikitsā ca te punaḥ
```

## 4. Grammar

Read *bhavasya* with *mūlam*. Of what are the anuśayas the root? Of
conditioned existence. The plural subject *anuśayāḥ* takes a singular
predicate noun *mūlam*. The six share one function.

The Bhāṣya asks *kati?* (how many?) and *katame?* (which ones?). *Ṣaṭ*
answers the first question and the six names answer the second. The plural
*te* gathers them up again. Read *te punaḥ* into
[5.02](VAK_5.02.md#4-grammar) to find its predicate *uktāḥ*.

```nltk-fcfg
% start S
# tokens: mūlam bhavasya anuśayāḥ ṣaṭ rāgaḥ pratighaḥ tathā mānaḥ avidyā ca dṛṣṭiḥ ca vicikitsā ca te punaḥ
S[SEM=<(?r & ?list)>] -> GROUND[NUM=?n,SEM=?r] ENUM[SEM=?list] OPEN[NUM=?n]
GROUND[NUM=?n,SEM=<Root(?a,?b)>] -> ROOT[CASE=nom,NUM=sg] OF[CASE=gen,SEM=?b] SUBJECT[CASE=nom,NUM=?n,SEM=?a]
ENUM[SEM=<(Count(anusaya,?c) & Member(?a) & Member(?b) & Member(?d) & Member(?e) & Member(?f) & Member(?g))>] -> COUNT[SEM=?c] NAME[SEM=?a] NAME[SEM=?b] LIKEWISE NAME[SEM=?d] JOIN[SEM=?e] JOIN[SEM=?f] JOIN[SEM=?g]
JOIN[SEM=?x] -> NAME[SEM=?x] AND
NAME[SEM=?x] -> ITEM[CASE=nom,NUM=sg,SEM=?x]
OPEN[NUM=?n] -> RESUME[CASE=nom,NUM=?n] AGAIN
ROOT[CASE=nom,NUM=sg,GEN=n] -> 'mūlam'
OF[CASE=gen,SEM=<existence>] -> 'bhavasya'
SUBJECT[CASE=nom,NUM=pl,SEM=<anusaya>] -> 'anuśayāḥ'
COUNT[SEM=<six>] -> 'ṣaṭ'
ITEM[CASE=nom,NUM=sg,SEM=<attachment>] -> 'rāgaḥ'
ITEM[CASE=nom,NUM=sg,SEM=<hostility>] -> 'pratighaḥ'
LIKEWISE -> 'tathā'
ITEM[CASE=nom,NUM=sg,SEM=<conceit>] -> 'mānaḥ'
ITEM[CASE=nom,NUM=sg,SEM=<ignorance>] -> 'avidyā'
AND -> 'ca'
ITEM[CASE=nom,NUM=sg,SEM=<view>] -> 'dṛṣṭiḥ'
ITEM[CASE=nom,NUM=sg,SEM=<doubt>] -> 'vicikitsā'
RESUME[CASE=nom,NUM=pl] -> 'te'
AGAIN -> 'punaḥ'
```

```nltk-dep
'mūlam' -> 'bhavasya' | 'anuśayāḥ'
'anuśayāḥ' -> 'ṣaṭ' | 'te'
'ṣaṭ' -> 'rāgaḥ'
'rāgaḥ' -> 'pratighaḥ' | 'mānaḥ' | 'avidyā' | 'dṛṣṭiḥ' | 'vicikitsā'
'pratighaḥ' -> 'tathā'
'avidyā' -> 'ca'
'dṛṣṭiḥ' -> 'ca'
'vicikitsā' -> 'ca'
'te' -> 'punaḥ'
```

## 5. Translation

### Literal Translation

> The anuśayas are the root of existence. The six are attachment and
> likewise hostility, conceit, ignorance, view and doubt. These, in turn—

### Bhāṣya-informed study translation

> The anuśayas are the root of conditioned existence. The six are
> attachment, hostility, conceit, ignorance, view and doubt. These, in turn—

## 6. Philosophical Translation

> Conditioned existence is not reproduced by action considered in isolation.
> Karma acquires accumulation, direction, and world-producing efficacy under
> the governance of anuśaya. The chapter therefore moves behind manifest
> action to the afflictive determination through which action becomes capable
> of sustaining a continuum. This ground is first articulated in six forms:
> attachment, resistant aversion, conceit, non-knowing, view, and doubt; their
> internal differentiation remains to follow.

The [Bhāṣya](VAK_5.01_bhasya.md#3-continuous-translation) describes ten
functions of an active affliction. It strengthens the root, sustains the
continuum, prepares the field, produces a homogeneous outflow, brings forth
karmic existence and gathers its own requisites. It deludes one about the
Support, turns the stream of Cognition, leads one away from the wholesome
side and strengthens the bond by keeping one from passing beyond the realm.

## 7. Technical Vocabulary

**`Anuśaya` — technical term retained**

The kārikā calls the anuśayas the root of `bhava`; the Bhāṣya says that karma
accumulates under their power. A provisional semantic range is underlying
afflictive disposition, persistent adherence, or afflictive tendency. None is
yet adopted as an exhaustive translation.

**`Kleśa pravartamāna` — active affliction**

The Bhāṣya changes vocabulary when it introduces the ten functions: “an
active kleśa” performs them. This closely relates kleśa and anuśaya but does
not, in this passage alone, establish either their simple identity or a final
latent-versus-manifest ontology.

**`Bhava` — conditioned existence or becoming**

Here `bhava` is the conditioned existence that karma brings into
manifestation, not abstract Being.

**`Mūla` — root**

The commentary determines the metaphor functionally: without anuśaya, karma
cannot accumulate into the capacity to generate further existence.

**The six initial forms**

```text
rāga        attachment or passion
pratigha    aversion, resistance, hostility
māna        conceit or comparative self-estimation
avidyā      non-knowing or ignorance
dṛṣṭi       binding view
vicikitsā   doubt or irresolution
```

The list is initial rather than final. `Te punaḥ` expressly announces a
further articulation.

**Bhāṣya terms governing this unit**

| Term | Commentary determination |
|---|---|
| `anuśayavaśa` | governance or power of the anuśayas |
| `upacaya` | accumulation through which karma becomes productive |
| `bhavābhinirvartana` | bringing conditioned existence into manifestation |
| `saṃtati` | the continuum established by active affliction |
| `karmabhava` | karmic existence brought forth by active affliction |
| `vijñānasrotas` | stream of Cognition bent by affliction; distinct from Consciousness (*citta*) |
| `kuśalapakṣa` | wholesome side from which affliction causes departure |
| `bandhana` | binding, the culminative function of active affliction |

The transmitted Bhāṣya reading around `svasaṃbhāraṃ arigṛhṇāti` is textually
uncertain in the local witness. Its general placement among the ten functions
is retained, but no silent emendation is made here.

## 8. Logical Determination

Could karma produce renewed existence without the anuśayas? The Bhāṣya says
it could not. Try the converse. Must every action under their influence be
capable of producing renewed existence?

The model puts two actions under that influence and gives only the first
this capacity. Both satisfy the condition the Bhāṣya states. The second
defeats the converse.

```nltk-sem
ground : Root(anusaya,existence)
enum : (Count(anusaya,six) & Member(attachment) & Member(hostility) & Member(conceit) & Member(ignorance) & Member(view) & Member(doubt))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Root(anusaya,existence) & Count(anusaya,six) & Member(attachment) & Member(hostility) & Member(conceit) & Member(ignorance) & Member(view) & Member(doubt))

# THEORY six_names
# EXPECT six_names T
all x.(Member(x) <-> ((x = attachment) | (x = hostility) | (x = conceit) | (x = ignorance) | (x = view) | (x = doubt)))

# THEORY necessary
# EXPECT necessary T
all x.(CanProduce(x,existence) -> Under(x,anusaya))

# THEORY converse
# EXPECT converse F
all x.(Under(x,anusaya) -> CanProduce(x,existence))
```

```nltk-valuation
anusaya => anusaya
attachment => attachment
conceit => conceit
doubt => doubt
existence => existence
hostility => hostility
ignorance => ignorance
six => six
view => view
Root => {(anusaya,existence)}
Count => {(anusaya,six)}
Member => {attachment, hostility, conceit, ignorance, view, doubt}
Under => {(first,anusaya), (second,anusaya)}
CanProduce => {(first,existence)}
```

## 9. Interpretive Note

VAK 4.127 ended by placing conditioned wholesome cultivation under liberation
as its unsurpassed end. VAK 5.01 now returns to the opposite structure: why
does conditioned action repeatedly acquire the power to produce another
existence at all?

The Bhāṣya supplies the answer in a strict transition:

```text
Karma
    determining activity and its accumulated efficacy

Anuśaya
    the afflictive ground under whose governance
    karma becomes reproductively effective

Mārga
    the still-future systematic abandonment
    of this organization of bondage
```

For the Organon, anuśaya may provisionally be approached as determination
persisting beneath and through overt activity. But the textual relation must
govern the reconstruction: the chapter itself has not yet licensed a fixed
substance called a “latent tendency,” nor has it reduced anuśaya without
remainder to active kleśa.

The most important positive result is therefore relational:

```text
anuśaya determines the efficacy of karma
karma realizes the reproductive force of anuśaya
their mediated operation sustains bhava
```

This is an Organon formulation of the Bhāṣya's causal account, not terminology
attributed directly to Vasubandhu.

## 10. OWL++ Seed

```ttl
vak:VAK_5_01 a vak:Karika ;
    rdfs:label "VAK 5.01" ;
    vak:opensChapter vak:AnusayaNirdesa ;
    vak:continues vak:VAK_4_127 ;
    vak:hasTopic vak:AnusayaAsRootOfBhava,
                 vak:SixInitialAnusayas .

vak:AnusayaAsRootOfBhava a vak:GroundRelation ;
    vak:ground vak:Anusaya ;
    vak:grounded vak:Bhava ;
    vak:mediatedBy vak:KarmicAccumulation .

vak:Karma
    vak:accumulatesUnderPowerOf vak:Anusaya ;
    vak:becomesCapableOfProducing vak:Bhava .

vak:SixInitialAnusayas a vak:Enumeration ;
    vak:hasMember vak:Raga,
                  vak:Pratigha,
                  vak:Mana,
                  vak:Avidya,
                  vak:Drsti,
                  vak:Vicikitsa ;
    vak:continuedIn vak:VAK_5_02 .

vak:ActiveKlesa
    vak:performsFunction vak:StrengtheningRoot,
                         vak:EstablishingContinuum,
                         vak:PreparingField,
                         vak:ProducingOutflow,
                         vak:BringingForthKarmicExistence,
                         vak:TakingUpSupportingAccumulation,
                         vak:DeludingRegardingCognitiveSupport,
                         vak:BendingVijnanaStream,
                         vak:DepartingFromWholesomeSide,
                         vak:BindingContinuum .
```

The model keeps `vak:Anusaya` and `vak:ActiveKlesa` distinct pending the
chapter's explicit determination of their relation. The enumeration must also
remain revisable when VAK 5.02 divides the initial six.
