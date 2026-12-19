# VAK_5.46 — Upakleśa Beyond the Kleśas

## 1. Sanskrit (Devanāgarī)

```sanskrit
येऽप्यन्ये चैतसाः क्लिष्टाः संस्कारस्कन्धसंज्ञिताः ।
क्लेशेभ्यस्तेऽप्युपक्लेशास्ते तु न क्लेशसंज्ञिताः ॥ ५.४६ ॥
```

## 2. Sanskrit (IAST)

```text
ye 'py anye caitasāḥ kliṣṭāḥ saṃskāraskandha-saṃjñitāḥ |
kleśebhyas te 'py upakleśās te tu na kleśa-saṃjñitāḥ || 5.46 ||
```

VAK 5.46 begins the `upakleśa` discussion after VAK 5.45 completes the
fetter and bond classifications. The closing 5.45 Bhāṣya establishes
`upakleśa` as a broad Consciousness-afflicting designation that includes
every kleśa; 5.46 identifies additional
afflicted mental factors.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ye ... te` | nominative plural masculine relative-correlative pair | those which ... they |
| `api` | additive particle | also |
| `anye` | nominative plural masculine | other, distinct |
| `caitasāḥ` | nominative plural masculine | mental factors associated with consciousness |
| `kliṣṭāḥ` | nominative plural masculine | afflicted or defiled |
| `saṃskāra-skandha-saṃjñitāḥ` | nominative plural masculine compound | designated as included in the Base of formations |
| `kleśebhyaḥ` | ablative plural masculine | apart from or other than the kleśas |
| `upakleśāḥ` | nominative plural masculine | secondary afflictions, including factors beyond the kleśas |
| `tu` | adversative particle | but, however |
| `na kleśa-saṃjñitāḥ` | negation with nominative plural compound | not designated as kleśas |

The governing construction is `anye kleśebhyaḥ`, “other than the kleśas.”
The ablative is separative, not causal; the verse does not say that these
factors arise from kleśas.

```text
# tokens: ye api anye caitasāḥ kliṣṭāḥ saṃskāra-skandha-saṃjñitāḥ kleśebhyaḥ te api upakleśāḥ te tu na kleśa-saṃjñitāḥ
```

## 4. Grammar

**Wait for the ablative.** *Ye … te* means “those which … they.” The cluster
of masculine plurals describes mental factors. To complete *anye*, “other,”
carry it across the line to *kleśebhyaḥ*, “other than the kleśas.”

There are two occurrences of *te*. The first takes up the whole relative
clause. The second keeps that subject and changes what we say of it. *Na*
governs the designation *kleśa-saṃjñitāḥ*.

```nltk-fcfg
% start S
# tokens: ye api anye caitasāḥ kliṣṭāḥ saṃskāra-skandha-saṃjñitāḥ kleśebhyaḥ te api upakleśāḥ te tu na kleśa-saṃjñitāḥ
S[SEM=<(?s0 & ?s1 & ?s2)>] -> RELATIVE[SEM=?s0] INCLUDED[SEM=?s1] EXCLUDED[SEM=?s2]
RELATIVE[SEM=<(Afflicted(?others) & InBase(?others,formations))>] -> WHICH[CASE=nom,NUM=pl] ALSO OTHER[CASE=nom,NUM=pl] FACTORS[CASE=nom,NUM=pl,SEM=?others] AFFLICTED[CASE=nom,NUM=pl] WITHINBASE[CASE=nom,NUM=pl] FROM[CASE=abl,NUM=pl]
INCLUDED[SEM=<Secondary(?others)>] -> THEM[CASE=nom,NUM=pl,SEM=?others] TOO SECONDARY[CASE=nom,NUM=pl]
EXCLUDED[SEM=<-Principal(?others)>] -> THEY[CASE=nom,NUM=pl,SEM=?others] BUT NEG DESIGNATED[CASE=nom,NUM=pl]
WHICH[CASE=nom,NUM=pl] -> 'ye'
ALSO -> 'api'
OTHER[CASE=nom,NUM=pl] -> 'anye'
FACTORS[CASE=nom,NUM=pl,SEM=<others>] -> 'caitasāḥ'
AFFLICTED[CASE=nom,NUM=pl] -> 'kliṣṭāḥ'
WITHINBASE[CASE=nom,NUM=pl] -> 'saṃskāra-skandha-saṃjñitāḥ'
FROM[CASE=abl,NUM=pl] -> 'kleśebhyaḥ'
THEM[CASE=nom,NUM=pl,SEM=<others>] -> 'te'
TOO -> 'api'
SECONDARY[CASE=nom,NUM=pl] -> 'upakleśāḥ'
THEY[CASE=nom,NUM=pl,SEM=<others>] -> 'te'
BUT -> 'tu'
NEG -> 'na'
DESIGNATED[CASE=nom,NUM=pl] -> 'kleśa-saṃjñitāḥ'
```

```nltk-dep
'caitasāḥ' -> 'upakleśāḥ' | 'kleśa-saṃjñitāḥ' | 'ye' | 'api' | 'anye' | 'kliṣṭāḥ' | 'saṃskāra-skandha-saṃjñitāḥ' | 'kleśebhyaḥ'
'upakleśāḥ' -> 'te' | 'api'
'kleśa-saṃjñitāḥ' -> 'te' | 'tu' | 'na'
```

## 5. Translation

### Literal Translation

> Other afflicted mental factors designated as belonging to the Base of
> formations, distinct from the kleśas, are also secondary afflictions. They
> are not called kleśas.

### Bhāṣya-informed study translation

> Afflicted mental factors in the Base of formations other than the kleśas
> also count as secondary afflictions. Those further factors do not bear the
> name kleśa.

## 6. Philosophical Translation

> The afflicted field does not divide into two mutually exclusive classes.
> `Upakleśa` names the broader function of afflicting Consciousness: every
> kleśa therefore satisfies it. Yet the same functional
> extension also contains afflicted mental factors that lack the stricter
> doctrinal status named by `kleśa`. Inclusion under a broad operative
> predicate does not erase difference under a narrower classifier. Nor does
> the chapter claim to exhaust the broader field; it selects two subgroups for
> the analysis that follows.

This reconstruction preserves the source's overlapping extensions and does
not import genetic relations that are established only for particular factors
in later verses.

## 7. Technical Vocabulary

**`Kleśa` — affliction**

The stricter doctrinal class established earlier in the chapter. The Bhāṣya
states that every kleśa also counts as an upakleśa under the Consciousness-afflicting
function.

**`Upakleśa` — secondary affliction**

A broader functional designation grounded in `cittopakleśana`, afflicting Consciousness.
“Secondary affliction” remains a useful conventional rendering only if it does
not imply that all upakleśas are non-kleśas or that the term itself encodes
causal derivation.

**`Cittopakleśana` — afflicting Consciousness**

The Bhāṣya's explicit reason why kleśas themselves fall within the broader
upakleśa class.

**`Caitasa` / `caitasika` — mental factor**

A dharma associated with consciousness in a cognitive event. The other upakleśas named
by the verse are afflicted caitasikas rather than members of the stricter
kleśa class.

**`Saṃskāra-skandha-saṃgṛhīta` — included in the Base of formations**

The Base classification of these additional afflicted mental factors. This is
a classificatory inclusion, not by itself an account of causal origin.

**`Kliṣṭa` — afflicted or defiled**

The shared ethical-afflictive status of the additional caitasikas. Being
afflicted is necessary to the present class but does not entail the stricter
designation `kleśa`.

**`Kṣudravastuka` — Minor Topics**

The text in which, according to the Bhāṣya, these additional upakleśas
are listed. This passage selects only a portion for discussion.

**`Paryavasthāna` — envelopment**

One of the two locally selected subgroups to be explained next, beginning in
VAK 5.47. The 5.46 prose reads `paryasthāna` in the working witness; the
next question reads `paryavasthāna`.

**`Kleśa-mala` — afflictive stain**

The second subgroup selected for the coming local analysis. It is introduced
as a scope category, not yet fully enumerated in this verse.

## 8. Logical Determination

**Which way does the inclusion run?** Begin with the last sentence of 5.45.
Every kleśa afflicts Consciousness and so counts as an upakleśa. Now add a
further case such as envy. It too afflicts Consciousness. The designation
kleśa does not follow.

One example suffices to defeat the converse. The Bhāṣya then limits the next
discussion to envelopments and stains. A choice of examples cannot by itself
delimit the full extension of the term.

```nltk-sem
relative : (Afflicted(others) & InBase(others,formations))
included : Secondary(others)
excluded : -Principal(others)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Afflicted(others) & InBase(others,formations)) & Secondary(others) & -Principal(others))

# THEORY inclusion
# EXPECT inclusion T
all x.(Principal(x) -> Secondary(x))

# THEORY converse
# EXPECT converse F
all x.(Secondary(x) -> Principal(x))
```

```nltk-valuation
formations => formations
others => others
Afflicted => {others}
InBase => {(others,formations)}
Secondary => {others, attachment, envy}
Principal => {attachment}
```

## 9. Interpretive Note

**Source determination.** VAK 5.45 ends by saying that anuśayas have already
been treated and that upakleśas must now be explained. Before enumerating them,
the Bhāṣya defines the breadth of the term and the narrower scope of the coming
discussion.

**Overlap, not disjointness.** The central relation is:

```text
all kleśas are upakleśas
    because all afflict Consciousness

some upakleśas are not kleśas
    because additional afflicted caitasikas share that function
```

Thus `upakleśa` is broader in extension under its stated functional criterion.
Calling it “secondary” must not conceal that every primary kleśa also belongs
to this broader designation.

**Correction of causal overreading.** `Kleśebhyaḥ` is governed by `anye` and
marks separation. VAK 5.46 does not define upakleśas as effects generated from
root afflictions. Later verses may connect particular factors to specific
afflictive origins, but those relations must be recorded where the source
actually states them.

**Organon interpretation.** The passage requires overlapping, rationale-bearing
Views rather than a rigid inheritance tree:

```text
KleśaView
    classifier: stricter doctrinal status

UpakleśaView
    classifier: Consciousness-afflicting function

ChapterFiveScope
    projection: paryavasthāna and kleśa-mala subsets
```

The proposed Dataset would preserve both membership and the reason for membership. This
is an Organon architectural consequence of the Bhāṣya's classifications, not
an attempt to replace Abhidharma terminology with software ontology.

## 10. OWL++ Seed

```text
Class: MentalFactor
Class: AfflictedMentalFactor
    SubClassOf: MentalFactor
Class: Upaklesa
Class: Klesa
    SubClassOf: Upaklesa
Class: AdditionalUpaklesa
    SubClassOf: AfflictedMentalFactor
    SubClassOf: Upaklesa
Class: SamskaraBaseMember
Class: Paryavasthana
    SubClassOf: Upaklesa
Class: KlesaMala
    SubClassOf: Upaklesa
Class: DiscussionScope
Class: TextualSource

ObjectProperty: includedInBase
    Domain: MentalFactor

ObjectProperty: discussedIn
    Domain: AfflictedMentalFactor
    Range: TextualSource

ObjectProperty: selectedByScope
    Domain: DiscussionScope
    Range: AfflictedMentalFactor

DataProperty: afflictsConsciousness
    Domain: MentalFactor
    Range: Boolean

Rule: AfflictedMentalFactor(?x)
    AND includedInBase(?x, SamskaraBase)
    AND NotDesignatedAs(?x, Klesa)
    -> AdditionalUpaklesa(?x)

Constraint: Upaklesa(?x)
    doesNotEntail NotDesignatedAs(?x, Klesa)

Constraint: DistinctFromClass(?x, Klesa)
    doesNotEntail ArisesFrom(?x, Klesa)

View: ChapterFiveUpaklesaSelection
    Scope: {Paryavasthana, KlesaMala}
    Preserves: FactorIdentity, BaseMembership, ConsciousnessAffliction,
               DoctrinalDesignation, SourceReference, ScopeProvenance
```

The seed represents `Kleśa` and `Upakleśa` as overlapping classifications and
explicitly blocks the unsupported inference from grammatical separation to
causal derivation.
