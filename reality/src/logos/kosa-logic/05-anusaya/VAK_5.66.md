# VAK_5.66 — Meditative Bases of the Nine Parijñās

## 1. Sanskrit (Devanāgarī)

```sanskrit
अनागम्यफलं सर्वा ध्यानानां पञ्च वाथवा ।
अष्टौ सामन्तकस्यैका मौलारूप्यत्रयस्य च ॥ ५.६६ ॥
```

## 2. Sanskrit (IAST)

```text
anāgamya-phalaṃ sarvā dhyānānāṃ pañca vāthavā |
aṣṭau sāmantakasyaikā maulārūpya-trayasya ca || 5.66 ||
```

VAK 5.64–5.65 established what the nine parijñās are. VAK 5.66 now relates
those completed abandonments to the meditative bases whose Paths can yield
them as fruits.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anāgamya-phalam` | nominative singular neuter compound, predicative | fruit of the preliminary concentration below the first dhyāna |
| `sarvāḥ` | nominative plural feminine | all nine parijñās |
| `dhyānānām` | genitive plural neuter | of the fundamental dhyānas |
| `pañca` | numeral | five parijñās, on the Vaibhāṣika account |
| `vā athavā` | disjunctive particles | or, alternatively |
| `aṣṭau` | numeral | eight parijñās, according to Bhadanta Ghoṣaka |
| `sāmantakasya` | genitive singular neuter | of the preliminary concentration for the Essence of infinite space |
| `ekā` | nominative singular feminine | one parijñā |
| `maula-ārūpya-trayasya` | genitive singular compound | of the three fundamental formless attainments |
| `ca` | conjunction | and |

`Phala` expresses a result relation, not identity: the meditative basis
supports a Path whose result is a determinate parijñā.

```text
# tokens: anāgamya-phalam sarvāḥ dhyānānām pañca vā athavā aṣṭau sāmantakasya ekā maula-ārūpya-trayasya ca
```

## 4. Grammar

**Which word does “eight” complete?** Restore *sarvāḥ* before *dhyānānām*.
The genitive asks for the fruits of the dhyānas. Resolve *vāthavā* into *vā
athavā* and carry the question across the line to *aṣṭau*. Five and eight
are rival answers.

Resolve *sāmantakasyaikā* as *sāmantakasya ekā*. Supply *ekā* again after
the final *ca*. The second genitive refers to a group of three attainments.
The number of kinds of fruit remains one.

```nltk-fcfg
% start S
# tokens: anāgamya-phalam sarvāḥ dhyānānām pañca vā athavā aṣṭau sāmantakasya ekā maula-ārūpya-trayasya ca
S[SEM=<(?s0 & ?s1 & ?s2)>] -> ALLFRUITS[SEM=?s0] DISPUTE[SEM=?s1] OTHER[SEM=?s2]
ALLFRUITS[SEM=<Yield(?approach,?nine)>] -> FRUIT[CASE=nom,NUM=sg,GEN=n,SEM=?approach] EVERY[CASE=nom,NUM=pl,GEN=f,SEM=?nine]
DISPUTE[SEM=<(Reported(vaibhasika,?five) & Reported(ghosaka,?eight))>] -> DHYANAS[CASE=gen,NUM=pl] FIVE[SEM=?five] OR ELSE EIGHT[SEM=?eight]
OTHER[SEM=<(Yield(?space,?one) & Yield(?formless,?one))>] -> PRELIMINARY[CASE=gen,NUM=sg,SEM=?space] ONE[CASE=nom,NUM=sg,GEN=f,SEM=?one] FUNDAMENTAL[CASE=gen,NUM=sg,SEM=?formless] AND
FRUIT[CASE=nom,NUM=sg,GEN=n,SEM=<approach>] -> 'anāgamya-phalam'
EVERY[CASE=nom,NUM=pl,GEN=f,SEM=<nine>] -> 'sarvāḥ'
DHYANAS[CASE=gen,NUM=pl] -> 'dhyānānām'
FIVE[SEM=<five>] -> 'pañca'
OR -> 'vā'
ELSE -> 'athavā'
EIGHT[SEM=<eight>] -> 'aṣṭau'
PRELIMINARY[CASE=gen,NUM=sg,SEM=<space>] -> 'sāmantakasya'
ONE[CASE=nom,NUM=sg,GEN=f,SEM=<one>] -> 'ekā'
FUNDAMENTAL[CASE=gen,NUM=sg,SEM=<formless>] -> 'maula-ārūpya-trayasya'
AND -> 'ca'
```

```nltk-dep
'anāgamya-phalam' -> 'dhyānānām' | 'ekā' | 'sarvāḥ'
'dhyānānām' -> 'pañca' | 'vā' | 'athavā' | 'aṣṭau'
'ekā' -> 'sāmantakasya' | 'maula-ārūpya-trayasya' | 'ca'
```

## 5. Translation

### Literal Translation

> All are fruits of *anāgamya*. Five or else eight are fruits of the
> dhyānas. One belongs to the preliminary stage and one to the three
> fundamental formless attainments.

### Bhāṣya-informed study translation

> All nine *parijñās* can be fruits of *anāgamya*. The fundamental dhyānas
> yield five in the Vaibhāṣika account or eight in Ghoṣaka’s. The approach
> to the Essence of infinite space yields one. The three fundamental
> formless attainments also yield one kind of completion.

## 6. Philosophical Translation

> Completed abandonment and its meditative basis are different determinations.
> One basis can support Paths yielding many completions, while several bases
> can share one possible fruit. The widest assignment belongs to anāgamya;
> fundamental and formless bases receive more restricted sets. The five/eight
> dispute concerns attribution of a recognized completion to a basis, not the
> existence of the completion or the ninefold system itself.

The Bhāṣya gives the ground for Ghoṣaka's additional three. A
systematic account would have to derive the distribution across
transitional and fundamental states, including that disputed case.

## 7. Technical Vocabulary

**`Anāgamya` — preliminary concentration below the first dhyāna**

A meditative basis capable of supporting Paths whose fruits include all nine
parijñās. The passage asserts this full range without separately explaining a
general abstract reason for it.

**`Maula-dhyāna` — fundamental dhyāna**

On the Vaibhāṣika account, a basis for five higher-realm parijñās:

```text
higher-realm suffering + origin seeing-abandonment
higher-realm cessation seeing-abandonment
higher-realm Path seeing-abandonment
destruction of attachment to form
complete exhaustion of all fetters
```

**The Vaibhāṣika five**

These five have as their nature abandonment of afflictions belonging to the
form and formless realms. Desire Realm abandonment is excluded because it
is assigned as a fruit of anāgamya.

**Bhadanta Ghoṣaka's eight**

Ghoṣaka adds the three Desire Realm seeing-abandonment parijñās. Even one
already free from Desire Realm passion can obtain through the Path of seeing
a fresh undefiled acquisition of disconnection
(`anāsrava-visaṃyoga-prāpti-lābha`).

**`Avarabhāgīya-prahāṇa-parijñā` — lower-part-fetter abandonment**

Excluded even from Ghoṣaka's eight and stated to be exclusively a fruit of
anāgamya. Hence his alternative does not erase the distinction between
anāgamya and fundamental dhyāna.

**`Dhyānāntara` — intermediate dhyāna**

Explicitly treated like the dhyānas for the present fruit-distribution.

**`Ākāśānantyāyatana-sāmantaka` — preliminary concentration for the Essence of infinite space**

Its single parijñā-fruit is `rūparāga-kṣaya`, destruction of attachment to
form.

**The three `maula-ārūpyas` — fundamental formless attainments**

Each has the same single possible parijñā-fruit:
`sarva-saṃyojana-paryādāna`, complete exhaustion of all fetters. The prose
does not assign three different fruits to the three bases.

## 8. Logical Determination

**What accounts for the difference of three?** Both accounts allow the five
higher completions. Ghoṣaka adds the three Desire Realm completions of
Seeing even for a practitioner already free of desire. His reason is the new
uncontaminated acquisition of disconnection. The completion for abandonment
of the lower fetters still belongs to *anāgamya* alone.

Now compare the two single fruits. The approach to infinite space yields
exhaustion of attachment to form. The three fundamental formless attainments
yield complete exhaustion of the fetters. Equal counts need not name the
same fruit.

```nltk-sem
allfruits : Yield(approach,nine)
dispute : (Reported(vaibhasika,five) & Reported(ghosaka,eight))
other : (Yield(space,one) & Yield(formless,one))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Yield(approach,nine) & (Reported(vaibhasika,five) & Reported(ghosaka,eight)) & (Yield(space,one) & Yield(formless,one)))

# THEORY two_results
# EXPECT two_results T
Fruit(space,form_attachment) & Fruit(formless,all_fetters)

# THEORY same_fruit
# EXPECT same_fruit F
exists x.(Fruit(space,x) & Fruit(formless,x))
```

```nltk-valuation
all_fetters => all_fetters
approach => approach
eight => eight
five => five
form_attachment => form_attachment
formless => formless
ghosaka => ghosaka
nine => nine
one => one
space => space
vaibhasika => vaibhasika
Yield => {(approach,nine), (space,one), (formless,one)}
Reported => {(vaibhasika,five), (ghosaka,eight)}
Fruit => {(space,form_attachment), (formless,all_fetters)}
```

## 9. Interpretive Note

**A new classificatory axis.** VAK 5.64–5.65 classified parijñās by abandoned
range and Path-mode. VAK 5.66 asks which meditative basis can support the Path
whose fruit each completion is. Content and production-basis must remain
distinct.

**Stable ontology, disputed attribution.** Vaibhāṣikas and Ghoṣaka accept the
nine parijñās. Their disagreement concerns whether three Desire Realm
seeing-completions can also count as fruits of fundamental dhyāna.

**Internal confirmation of VAK 5.63.** Ghoṣaka's account requires fresh
undefiled acquisition of disconnection by one already free from lower
passion. This is intelligible only when acquisition of disconnection differs
from renewed destruction.

**No inferred theory of anāgamya.** The text assigns all nine to anāgamya but
does not here explain that breadth through its supposed transitional
structure. Such an account may be comparative interpretation, but it is not
Bhāṣya-confirmed in this unit.

**Organon interpretation.** A semantic Dataset should represent the fruit
mapping as an attributed ternary relation:

```text
PathFruitAssertion
    hasMeditativeBasis
    supportsPath
    yieldsParijñā
    assertedBy DoctrinalPosition
    supportedBy SourceSpan
```

This retains shared entities while allowing incompatible attribution counts
without corrupting the ontology.

## 10. OWL++ Seed

```text
Class: Parijna
Class: MeditativeBasis
Class: Path
Class: PathFruitAssertion
Class: DoctrinalPosition
Class: Anagamya
    SubClassOf: MeditativeBasis
Class: FundamentalDhyana
    SubClassOf: MeditativeBasis
Class: IntermediateDhyana
    SubClassOf: MeditativeBasis
Class: FormlessPreliminary
    SubClassOf: MeditativeBasis
Class: FundamentalFormlessAttainment
    SubClassOf: MeditativeBasis

ObjectProperty: hasMeditativeBasis
    Domain: PathFruitAssertion
    Range: MeditativeBasis

ObjectProperty: supportsPath
    Domain: MeditativeBasis
    Range: Path

ObjectProperty: yieldsParijna
    Domain: PathFruitAssertion
    Range: Parijna

ObjectProperty: assertedBy
    Domain: PathFruitAssertion
    Range: DoctrinalPosition

Assertion: AnagamyaFruitSet hasMemberCount 9
Assertion: AnagamyaFruitSet covers AllNineParijnas

Assertion: FundamentalDhyanaFruitSet hasMemberCount 5
    assertedBy: VaibhasikaPosition

AlternativeAssertion: FundamentalDhyanaFruitSet hasMemberCount 8
    assertedBy: BhadantaGhosaka

Assertion: LowerPartFetterAbandonment exclusivelyFruitOf Anagamya
Assertion: IntermediateDhyana followsFruitRuleOf FundamentalDhyana
Assertion: InfiniteSpacePreliminary yieldsParijna RupaRagaKsayaParijna
Assertion: ThreeFundamentalFormlessBases yieldParijna AllFetterExhaustionParijna

Constraint: DifferentFruitCountAssertions
    require DistinctDoctrinalPositionProvenance

Constraint: FreshDisconnectionAcquisition(?event)
    doesNotEntail RepeatedAfflictionDestruction(?event)

View: ParijnaMeditativeBasisMap
    Preserves: MeditativeBasis, SupportedPath, ParijnaFruit,
               FruitCount, DoctrinalPosition, DisconnectionAcquisition,
               SourceProvenance
```

The seed preserves the verse's exact relational question: not what a parijñā
is, but from which meditative basis its Path can yield it as fruit.
