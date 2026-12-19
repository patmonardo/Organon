# VAK_5.07 — The Five Views Defined

## 1. Sanskrit (Devanāgarī)

```sanskrit
आत्मात्मीयध्रुवोच्छेदनास्तिहीनाग्रदृष्टयः ।
अहेत्वमार्गे तद्दृष्टिरेतास्ताः पञ्च दृष्टयः ॥ ५.७ ॥
```

## 2. Sanskrit (IAST)

```text
ātmātmīya-dhruvoccheda-nāsti-hīnāgra-dṛṣṭayaḥ |
ahetvamārge tad-dṛṣṭir etās tāḥ pañca dṛṣṭayaḥ || 5.7 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| ātma-ātmīya | compound members; masculine noun and possessive adjective | self or what belongs to self |
| dhruva-uccheda | compound members; adjective and masculine noun | permanence or annihilation |
| na-asti | negative particle with present verb | the judgment “it does not exist” |
| hīna-agra | compound members; adjective and neuter noun | the inferior taken as highest |
| dṛṣṭayaḥ | noun; feminine; nominative plural (lemma: dṛṣṭi) | the views compressed in the first half-verse |
| ahetu | first member of *ahetvamārge*, expanded as locative *ahetau* | what is not a cause |
| amārge | final member bearing the locative singular ending | in what is not a path |
| tad-dṛṣṭiḥ | compound noun; feminine; nominative singular | the view taking those as cause or path |
| etāḥ | pronoun; feminine; nominative plural (lemma: etad) | these just defined |
| tāḥ | pronoun; feminine; nominative plural (lemma: tad) | those five named in 5.03 |
| pañca | numeral | five |
| dṛṣṭayaḥ | noun; feminine; nominative plural (lemma: dṛṣṭi) | the five views resumed in the closing judgment |

The first half-verse compresses several defining contents under the plural
*dṛṣṭayaḥ*. The Bhāṣya distributes them across five named views. The local
source has spacing and transliteration damage near *hīnāgra-dṛṣṭayaḥ*;
the separation here follows the Bhāṣya's syntax without silently changing
the running witness.

```text
# tokens: ātma-ātmīya dhruva-uccheda na-asti hīna-agra dṛṣṭayaḥ ahetu amārge tad-dṛṣṭiḥ etāḥ tāḥ pañca dṛṣṭayaḥ
```

## 4. Grammar

Read the first *dṛṣṭayaḥ* backward through the compound. The Bhāṣya supplies
*vā* twice. Self **or** mine gives one view. Permanence **or** annihilation
gives another. *Nāsti* quotes the judgment “it does not exist.” For
*hīnāgra* the prose restores *hīne*, “in regard to the inferior,” and
*agra*, “supreme.”

The fifth definition turns singular at *tad-dṛṣṭiḥ*. The commentary expands
*ahetvamārge* into two constructions, *ahetau hetudṛṣṭiḥ* and *amārge
mārgadṛṣṭiḥ*. Finally *etāḥ* points to these definitions and *tāḥ* recalls
the names in 5.03. Match them by meaning. The second and third change
places.

```nltk-fcfg
% start S
# tokens: ātma-ātmīya dhruva-uccheda na-asti hīna-agra dṛṣṭayaḥ ahetu amārge tad-dṛṣṭiḥ etāḥ tāḥ pañca dṛṣṭayaḥ
S[SEM=<(?a & ?b & ?c)>] -> DEFINITIONS[SEM=?a] FIFTH[SEM=?b] RESUME[SEM=?c]
DEFINITIONS[SEM=<(Content(satkaya,?a) & Content(extreme,?b) & Content(denial,?c) & Content(overviews,?d))>] -> FIRST[SEM=?a] SECOND[SEM=?b] NEGATION[SEM=?c] VALUE[SEM=?d] VIEWS[NUM=pl]
FIFTH[SEM=<(Takes(observance,?a,cause) & Takes(observance,?b,path))>] -> NONCAUSE[SEM=?a] NONPATH[CASE=loc,SEM=?b] VIEW[NUM=sg,CASE=nom]
RESUME[SEM=<Count(view,?n)>] -> THESE[NUM=?m,GEN=?g] THOSE[NUM=?m,GEN=?g] FIVE[SEM=?n] VIEWS[NUM=?m,GEN=?g]
FIRST[SEM=<self_or_mine>] -> 'ātma-ātmīya'
SECOND[SEM=<lasting_or_cut_off>] -> 'dhruva-uccheda'
NEGATION[SEM=<does_not_exist>] -> 'na-asti'
VALUE[SEM=<inferior_as_best>] -> 'hīna-agra'
VIEWS[CASE=nom,NUM=pl,GEN=f] -> 'dṛṣṭayaḥ'
NONCAUSE[SEM=<noncause>] -> 'ahetu'
NONPATH[CASE=loc,SEM=<nonpath>] -> 'amārge'
VIEW[CASE=nom,NUM=sg,GEN=f] -> 'tad-dṛṣṭiḥ'
THESE[CASE=nom,NUM=pl,GEN=f] -> 'etāḥ'
THOSE[CASE=nom,NUM=pl,GEN=f] -> 'tāḥ'
FIVE[SEM=<five>] -> 'pañca'
```

```nltk-dep
'tāḥ' -> 'etāḥ'
'dṛṣṭayaḥ' -> 'ātma-ātmīya' | 'dhruva-uccheda' | 'na-asti' | 'hīna-agra' | 'tāḥ' | 'pañca'
'etāḥ' -> 'dṛṣṭayaḥ' | 'tad-dṛṣṭiḥ'
'amārge' -> 'ahetu'
'tad-dṛṣṭiḥ' -> 'amārge'
```

## 5. Translation

### Literal Translation

> The views of self or mine, of permanence or annihilation, that “it does not
> exist,” and of the inferior as highest, and the view of cause in a non-cause
> or of path in a non-path. These are those five views.

### Bhāṣya-informed study translation

> One takes the five Bases of appropriation as self or mine, takes what one
> supposes to be self as permanent or subject to annihilation, denies a Truth
> that obtains, takes what is inferior as supreme, or takes a non-cause as
> cause or a non-path as Path. These are the five views.

## 6. Philosophical Translation

> Afflicted cognition fails through determinate forms. It appropriates a
> conditioned complex as self or mine; fixes that supposed self at permanence
> or annihilation; cancels a truth that obtains; raises an inferior
> determination to supremacy; or assigns causal and liberating efficacy to an
> inadequate means. These are not five unrelated false propositions. They are
> five malformed relations through which Concrete Existence is misconstrued:
> false inherence, false extremity, false negation, false rank, and false
> mediation.

The Bhāṣya supplies a fundamental opposition within error:

```text
apavāda
    cancellation of what belongs

samāropa
    imposition of what does not belong
```

Mithyādṛṣṭi is paradigmatically canceling; the other views operate primarily
through superimposition or false elevation.

## 7. Technical Vocabulary

**`Satkāya` — the five Bases of appropriation**

The Bhāṣya analyzes `kāya` as accumulation, collection, or totality and
identifies `satkāya` with the five `upādānaskandhas`. Its unusual explanation
of `sat` through “sinking” or perishing is meant to dislodge notions of
permanence and compact unity.

**`Satkāyadṛṣṭi` — view of self or mine**

The five Bases are taken either as self or as belonging to self. The
commentary stresses that the view concerns the five appropriated Bases,
not a real self or its possessions. The Bases are its Support; it
misconstrues them under “I” and “mine.”

**`Antagrāhadṛṣṭi` — extreme-grasping view**

The very thing construed as self is fixed as permanent or annihilated. The
extremes presuppose the prior appropriation.

**`Mithyādṛṣṭi` — false view as cancellation**

Paradigmatically, the judgment “it does not exist” concerning truths such as
suffering that do obtain. Although every inverted view may broadly be called
false, this one receives the name because its fault is especially marked.

**`Dṛṣṭiparāmarśa` — overvaluation of views**

The Bhāṣya identifies “inferior” as everything sāsrava, since it is abandoned
by noble ones. The error is grasping such a determination as highest.

**`Śīlavrataparāmarśa` — overvaluation of discipline and observance**

It takes a non-cause as cause or a non-path as Path. The Bhāṣya gives examples
of a creator treated as cause of worlds, austerities treated as causes of
heaven, and mere disciplines, vows, or non-Buddhist systems of knowledge
treated as the path to liberation.

The commentary explicitly includes Sāṃkhya and Yoga knowledge among its
polemical examples. That statement belongs to Vasubandhu's Abhidharma
evaluation here. It neither becomes the Organon project's verdict on Yoga
Vidyā nor licenses suppressing the textual disagreement.

**`Apavādikā` and `samāropikā`**

The first cancels an obtaining determination; the second projects or elevates
a determination that does not belong. Diagnosis must recognize both
absence-by-denial and excess-by-imposition.

## 8. Logical Determination

“This is mine.” What does “this” pick out? The Bhāṣya gives the five Bases
of appropriation as Support. The speaker supplies “mine.” Does that judgment
establish ownership?

Now suppose the speaker takes these Bases as self and judges “this self will
last.” *Tasyaiva* carries forward the very thing already taken as self. The
Support stays the same. The further judgment of permanence brings us to
extreme-grasping view.

```nltk-sem
definitions : (Content(satkaya,self_or_mine) & Content(extreme,lasting_or_cut_off) & Content(denial,does_not_exist) & Content(overviews,inferior_as_best))
fifth : (Takes(observance,noncause,cause) & Takes(observance,nonpath,path))
resume : Count(view,five)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Content(satkaya,self_or_mine) & Content(extreme,lasting_or_cut_off) & Content(denial,does_not_exist) & Content(overviews,inferior_as_best) & Takes(observance,noncause,cause) & Takes(observance,nonpath,path) & Count(view,five))

# THEORY personal
# EXPECT personal T
Ascribes(speaker,bases,mine) & Ascribes(speaker,bases,selfhood)

# THEORY same_support
# EXPECT same_support T
exists x.(Ascribes(speaker,x,selfhood) & Ascribes(speaker,x,permanence))

# THEORY ownership
# EXPECT ownership F
all x.(Ascribes(speaker,x,mine) -> Owns(speaker,x))

# THEORY denial
# EXPECT denial T
Obtains(suffering) & Denies(speaker,suffering)

# THEORY swap
# EXPECT swap F
Content(extreme,does_not_exist) & Content(denial,lasting_or_cut_off)
```

```nltk-valuation
bases => bases
cause => cause
denial => denial
does_not_exist => does_not_exist
extreme => extreme
five => five
inferior_as_best => inferior_as_best
lasting_or_cut_off => lasting_or_cut_off
mine => mine
noncause => noncause
nonpath => nonpath
observance => observance
overviews => overviews
path => path
permanence => permanence
satkaya => satkaya
self_or_mine => self_or_mine
selfhood => selfhood
speaker => speaker
suffering => suffering
view => view
Content => {(satkaya,self_or_mine), (extreme,lasting_or_cut_off), (denial,does_not_exist), (overviews,inferior_as_best)}
Takes => {(observance,noncause,cause), (observance,nonpath,path)}
Count => {(view,five)}
Ascribes => {(speaker,bases,mine), (speaker,bases,selfhood), (speaker,bases,permanence)}
Owns => {(speaker,bowl)}
Obtains => {suffering}
Denies => {(speaker,suffering)}
```

## 9. Interpretive Note

VAK 5.07 is exceptionally close to an Organon of error because it defines
failure by the relation malformed. A system may fail by misidentifying its
inherence, fixing a process at an extreme, denying an obtaining determination,
reversing a hierarchy, or assigning a means to a result it cannot produce.

The fifth view returns us directly to the refined `hetu–phala` relation. Its
error is not mere empirical succession. It is failure to comprehend whether
the alleged ground contains and can realize the claimed consequence:

```text
claimed hetu
    does not contain the Reason of the claimed phala

claimed mārga
    cannot realize the telos called mokṣa
```

Here the Product of Absolute Logic is an important Organon horizon. A cause or
Path is adequate only if its development can produce the result it claims.
Mere designation, sincerity, austerity, or repetition cannot supply the
missing mediation.

At the same time, the Bhāṣya's polemical rejection of Sāṃkhya–Yoga knowledge
must not be converted into the final truth of our shared System. It becomes a
reciprocal test:

```text
Kośa asks of Yoga:
    can this knowledge actually realize liberation?

Yoga Vidyā asks of Kośa:
    is the stated Path adequate to its own Absolute ground and telos?
```

Their unity cannot be asserted by resemblance alone. It must be demonstrated
through the developed mediation from Reason to Product, manifestation, and
liberating result. That is Organon reconstruction; the five textual
definitions remain Vasubandhu's own Abhidharma analysis.

## 10. OWL++ Seed

```ttl
vak:VAK_5_07 a vak:Karika ;
    rdfs:label "VAK 5.07" ;
    vak:continues vak:VAK_5_06 ;
    vak:defines vak:FiveAfflictedViews .

vak:SatkayaDrsti a vak:AfflictedView ;
    vak:misdetermines vak:FiveBasesOfAppropriation ;
    vak:usesOperation vak:SelfOrMineAppropriation .

vak:AntagrahaDrsti a vak:AfflictedView ;
    vak:presupposes vak:SupposedSelf ;
    vak:usesOperation vak:PermanenceOrAnnihilationFixation .

vak:MithyaDrsti a vak:AfflictedView ;
    vak:actsOn vak:ObtainingTruth ;
    vak:usesOperation vak:FalseCancellation .

vak:DrstiParamarsa a vak:AfflictedView ;
    vak:actsOn vak:SasravaDetermination ;
    vak:usesOperation vak:InferiorAsSupreme .

vak:SilavrataParamarsa a vak:AfflictedView ;
    vak:usesOperation vak:FalseCausalOrPathAttribution ;
    vak:assertsAdequacyBetween vak:InadequateMeans,
                              vak:ClaimedResult .

vak:FalseCancellation a vak:ErrorOperation ;
    vak:removesWhatBelongs true .

vak:FalseSuperimposition a vak:ErrorOperation ;
    vak:addsWhatDoesNotBelong true .
```

The seed distinguishes five typed failures and preserves the higher
`apavāda`–`samāropa` polarity. It records the causal/Path claim as a relation
whose adequacy must be tested rather than as an isolated false label.
