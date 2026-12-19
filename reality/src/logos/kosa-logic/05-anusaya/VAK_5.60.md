# VAK_5.60 — Four Grounds of Affliction's Exhaustion

## 1. Sanskrit (Devanāgarī)

```sanskrit
आलम्बनपरिज्ञानात् तदालम्बनसंक्षयात् ।
आलम्बनप्रहाणाच्च प्रतिपक्षोदयात् क्षयः ॥ ५.६० ॥
```

## 2. Sanskrit (IAST)

```text
ālambana-parijñānāt tad-ālambana-saṃkṣayāt |
ālambana-prahāṇāc ca pratipakṣodayāt kṣayaḥ || 5.60 ||
```

VAK 5.60 opens an analysis of affliction-exhaustion. It rejects the assumption
that every affliction disappears precisely when its own Support is directly
known and distinguishes four grounds of exhaustion.

**Textual caution.** At the kārikā line corresponding to `ālambana-prahāṇāt`,
the working Bhāṣya e-text prints `ālambanagrahāṇāc ca`; its immediately
following prose explanation requires abandonment of the Support. The
kārikā witness is preserved above, and the research witness remains unaltered.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ālambana-parijñānāt` | ablative singular neuter compound | through complete knowledge of the Support |
| `tad-ālambana-saṃkṣayāt` | ablative singular masculine compound | through exhaustion of what takes that as its Support |
| `ālambana-prahāṇāt` | ablative singular neuter compound | through abandonment of the Support |
| `ca` | conjunction | and |
| `pratipakṣa-udayāt` | ablative singular masculine compound | through arising of the counteragent |
| `kṣayaḥ` | nominative singular masculine | exhaustion or destruction of the affliction |

`Tad-ālambana` is relational: “taking that as Support.” The factor
that takes the Support remains distinct from the Support it takes.
The Bhāṣya identifies its same-domain and different-domain
universal-affliction context.

```text
# tokens: ālambana-parijñānāt tad-ālambana-saṃkṣayāt ālambana-prahāṇāt ca pratipakṣa-udayāt kṣayaḥ
```

## 4. Grammar

**Four ablatives, one result.** Start with the last word, *kṣayaḥ*,
exhaustion. Work back through *udayāt*, *prahāṇāt*, *saṃkṣayāt* and
*parijñānāt*. Restore *-prahāṇāt ca* behind *-prahāṇāc ca*. Each gives an
answer to “through what?”

In *tad-ālambana* ask what the demonstrative picks out. The prose says that
other afflictions take the one at issue as Support. In *ālambana-prahāṇa* it
is the Support of the affliction at issue that is abandoned. The direction
changes.

```nltk-fcfg
% start S
# tokens: ālambana-parijñānāt tad-ālambana-saṃkṣayāt ālambana-prahāṇāt ca pratipakṣa-udayāt kṣayaḥ
S[SEM=<(?s0 & ?s1)>] -> SEEING[SEM=?s0] PRACTICE[SEM=?s1]
SEEING[SEM=<(Ground(seeing,?comprehension) & Ground(seeing,?taker) & Ground(seeing,?support))>] -> COMPREHENSION[CASE=abl,NUM=sg,SEM=?comprehension] TAKER[CASE=abl,NUM=sg,SEM=?taker] SUPPORT[CASE=abl,NUM=sg,SEM=?support] AND
PRACTICE[SEM=<Ground(cultivation,?counteragent)>] -> COUNTERAGENT[CASE=abl,NUM=sg,SEM=?counteragent] EXHAUSTION[CASE=nom,NUM=sg]
COMPREHENSION[CASE=abl,NUM=sg,SEM=<comprehension>] -> 'ālambana-parijñānāt'
TAKER[CASE=abl,NUM=sg,SEM=<taker>] -> 'tad-ālambana-saṃkṣayāt'
SUPPORT[CASE=abl,NUM=sg,SEM=<support>] -> 'ālambana-prahāṇāt'
AND -> 'ca'
COUNTERAGENT[CASE=abl,NUM=sg,SEM=<counteragent>] -> 'pratipakṣa-udayāt'
EXHAUSTION[CASE=nom,NUM=sg] -> 'kṣayaḥ'
```

```nltk-dep
'kṣayaḥ' -> 'ālambana-parijñānāt' | 'pratipakṣa-udayāt'
'ālambana-parijñānāt' -> 'tad-ālambana-saṃkṣayāt' | 'ālambana-prahāṇāt' | 'ca'
```

## 5. Translation

### Literal Translation

> Exhaustion occurs through full comprehension of the Support, through
> exhaustion of what has that as its Support, through abandonment of the
> Support, and through the arising of the counteragent.

### Bhāṣya-informed study translation

> An affliction is exhausted through full comprehension of its Support,
> through exhaustion of what takes that affliction as Support, through
> abandonment of its Support, or through the arising of its counteragent.

## 6. Philosophical Translation

> An affliction is not always removed by directly knowing its cognitive
> Support. It may cease when that Support is comprehensively known, but
> it may also lose its standing through exhaustion of a Support-taking
> afflictive complex, through removal of its Support, or through the
> arising of a contrary Path-operation. Abandonment is therefore determined by
> the relation that sustains the affliction, not by one universal act of
> replacing ignorance with information.

The affliction is neither an isolated atom nor merely a false proposition. Its
persistence is situated in a structured field of Supports, Support-taking
factors, realms, abandonment classes, and counteragents.

## 7. Technical Vocabulary

**`Ālambana` — Support**

What an affliction takes in this passage. The Support relation remains
distinct from Basis (`āśraya`) and Condition (`viṣaya`) in the
project's controlled vocabulary.

**`Ālambana-parijñāna` — complete knowledge of the Support**

The mode applying to afflictions abandoned by seeing suffering and origin
that take own-level Supports, and also to the stated cases with
uncontaminated Supports. The prose allocates this ground without
giving a further mechanism here.

**`Tad-ālambana-saṃkṣaya` — exhaustion of what has that as Support**

The mode assigned to universal afflictions of a different realm. The Bhāṣya
grounds their abandonment through exhaustion of the same-realm universal
factors participating in the relevant Support relation. This specialized
direction must not be generalized beyond the stated case without evidence.

**`Ālambana-prahāṇa` — abandonment of the Support**

The mode applying to afflictions with contaminated Supports abandoned
by seeing cessation and the Path. Their exhaustion is mediated by
abandonment of the afflictions they take as Supports.

**`Pratipakṣodaya` — arising of the counteragent**

The mode applying to cultivation-abandonable afflictions. When the Path that
opposes a particular grade of affliction arises, that grade is abandoned.

**`Darśana-heya` — to be abandoned through seeing**

The first three modes are distributed among specified subclasses of these
afflictions according to their Supports and realm relations.

**`Bhāvanā-heya` — to be abandoned through cultivation**

Exhausted through the arising of its corresponding counteragent. The
prose previews a very weak counteragent for a very strong affliction;
the full graded matching is deferred.

**`Visabhāgadhātu-sarvatraga` and `sabhāgadhātu-sarvatraga`**

Universal afflictions belonging respectively to a different realm and the
same realm. Their Support relation supplies the specialized mediated case
under `tad-ālambana-saṃkṣaya`.

## 8. Logical Determination

**Put the affliction under examination in the middle.** In the second case a
universally ranging affliction directed to its own Realm takes the one
directed to another Realm as Support. Exhaust the former and the latter too
is abandoned. In the third case the affliction under examination itself
takes another affliction as Support. Abandon that Support and the dependent
affliction goes too.

Seeing covers the first three cases. Only the first expressly makes full
comprehension of the affliction’s own Support the ground. Cultivation brings
the counteragent appropriate to the grade. A rule demanding direct
comprehension in every case would lose the point of the opening question.

```nltk-sem
seeing : (Ground(seeing,comprehension) & Ground(seeing,taker) & Ground(seeing,support))
practice : Ground(cultivation,counteragent)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Ground(seeing,comprehension) & Ground(seeing,taker) & Ground(seeing,support)) & Ground(cultivation,counteragent))

# THEORY directions
# EXPECT directions T
TakesAsSupport(same_realm,other_realm) & AbandonmentGrounds(same_realm,other_realm) & TakesAsSupport(contaminated_range,pure_range) & AbandonmentGrounds(pure_range,contaminated_range)

# THEORY one_direction
# EXPECT one_direction F
all x.all y.(TakesAsSupport(x,y) -> AbandonmentGrounds(x,y))
```

```nltk-valuation
comprehension => comprehension
contaminated_range => contaminated_range
counteragent => counteragent
cultivation => cultivation
other_realm => other_realm
pure_range => pure_range
same_realm => same_realm
seeing => seeing
support => support
taker => taker
Ground => {(seeing,comprehension), (seeing,taker), (seeing,support), (cultivation,counteragent)}
TakesAsSupport => {(same_realm,other_realm), (contaminated_range,pure_range)}
AbandonmentGrounds => {(same_realm,other_realm), (pure_range,contaminated_range)}
```

## 9. Interpretive Note

**The Bhāṣya begins with a problem.** For different-realm universal
afflictions and specified cessation/Path seeing-abandonables, knowing the
Support and abandoning the affliction do not coincide. This counterexample
forces the fourfold account.

**Direct and mediated removal.** In the first mode complete knowledge
of the Support is assigned as the ground. In the second and third, the target is
exhausted through alteration of a relational structure in which it stands.
Indirect abandonment is therefore principled, not accidental.

**Seeing and cultivation remain distinct.** The first three modes concern
specified seeing-abandonables. The fourth shifts explicitly to cultivation-
abandonables and the arising of their counteragent paths.

**No speculative four-stage process.** The coordinated ablatives can tempt a
developmental reading, but the prose supplies a case-distribution rather than
a single chronology. The four modes should remain alternatives indexed by
affliction type and relation.

**Organon interpretation.** A source-preserving semantic model requires an
exhaustion assertion with qualified roles:

```text
ExhaustionAssertion
    concernsAffliction
    hasExhaustionMode
    hasSupport
    hasAbandonmentClass
    hasRealmRelation
    hasCounteragent
    supportedBy SourceSpan
```

This project architecture prevents every error from being modeled as deletion
following proposition-correction; it is not terminology attributed to the
source.

## 10. OWL++ Seed

```text
Class: Affliction
Class: Support
Class: PathOperation
Class: CounteragentPath
Class: ExhaustionAssertion
Class: ExhaustionMode
Class: SupportKnowledgeMode
    SubClassOf: ExhaustionMode
Class: SupportTakerExhaustionMode
    SubClassOf: ExhaustionMode
Class: SupportAbandonmentMode
    SubClassOf: ExhaustionMode
Class: CounteragentArisingMode
    SubClassOf: ExhaustionMode
Class: AbandonmentClass
Class: SeeingAbandonable
    SubClassOf: AbandonmentClass
Class: CultivationAbandonable
    SubClassOf: AbandonmentClass

ObjectProperty: concernsAffliction
    Domain: ExhaustionAssertion
    Range: Affliction

ObjectProperty: hasExhaustionMode
    Domain: ExhaustionAssertion
    Range: ExhaustionMode

ObjectProperty: hasSupport
    Domain: Affliction
    Range: Support

ObjectProperty: takesAsSupport
    Domain: Affliction
    Range: Affliction

ObjectProperty: hasAbandonmentClass
    Domain: Affliction
    Range: AbandonmentClass

ObjectProperty: hasCounteragent
    Domain: Affliction
    Range: CounteragentPath

Rule: CultivationAbandonable(?k)
      AND Arises(?p)
      AND CounteragentFor(?p, ?k)
    -> ExhaustedThrough(?k, CounteragentArisingMode)

Rule: SpecifiedSeeingAbandonable(?k)
      AND CompletelyKnown(?o)
      AND hasSupport(?k, ?o)
    -> ExhaustedThrough(?k, SupportKnowledgeMode)

Constraint: Exhausted(?k)
    doesNotEntail ItsSupportPresentlyKnown(?k)

Constraint: ExhaustionAssertion(?a)
    hasExactlyOneExhaustionModeForSpecifiedCase true

View: RelationIndexedAfflictionExhaustion
    Preserves: AfflictionIdentity, Support, SupportTakingRelation,
               AbandonmentClass, RealmRelation, Counteragent,
               ExhaustionMode, SourceProvenance
```

The seed preserves the decisive result: the ground of exhaustion is selected
by the affliction's precise relational position, not by Support-knowledge
alone.
