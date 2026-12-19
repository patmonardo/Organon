# VAK_5.65 — Nine Parijñās Completed

## 1. Sanskrit (Devanāgarī)

```sanskrit
अन्या अवरभागीयरूपसर्वास्रवक्षयाः ।
तिस्रः परिज्ञाः षट् क्षान्तिफलं ज्ञानस्य शेषिताः ॥ ५.६५ ॥
```

## 2. Sanskrit (IAST)

```text
anyā avarabhāgīya-rūpa-sarvāsrava-kṣayāḥ |
tisraḥ parijñāḥ ṣaṭ kṣānti-phalaṃ jñānasya śeṣitāḥ || 5.65 ||
```

VAK 5.64 enumerated six parijñās whose substance is abandonment of seeing-
abandonable afflictions. VAK 5.65 supplies the remaining three cultivation-
Path completions and distinguishes fruits of Acceptance from fruits of Knowing.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anyāḥ` | nominative plural feminine | the other, remaining parijñās |
| `avarabhāgīya-kṣayaḥ` | nominative singular masculine compound | destruction or abandonment of the lower fetters |
| `rūpa-kṣayaḥ` | nominative singular masculine compound | destruction of the form-influx, specified as destruction of attachment to form |
| `sarvāsrava-kṣayaḥ` | nominative singular masculine compound | destruction of all influxes |
| `tisraḥ parijñāḥ` | nominative plural feminine | three parijñās |
| `ṣaṭ` | numeral | six |
| `kṣānti-phalam` | nominative singular neuter used collectively | fruit of Acceptance |
| `jñānasya` | genitive singular neuter | of knowledge |
| `śeṣitāḥ` | nominative plural feminine | the remaining ones |

The first pāda compactly coordinates three `kṣaya` compounds with the three
remaining parijñās. Their precise technical expansions are fixed by the
Bhāṣya.

```text
# tokens: anyāḥ avarabhāgīya-rūpa-sarvāsrava-kṣayāḥ tisraḥ parijñāḥ ṣaṭ kṣānti-phalam jñānasya śeṣitāḥ
```

## 4. Grammar

**Read from the right.** The plural ending of *-kṣayāḥ* distributes
exhaustion across three members. The prose supplies the omitted nouns. Read
“lower” with fetters and “form” with influx. *Tisraḥ parijñāḥ* reaches back
across the line to *anyāḥ*.

At *ṣaṭ* begin counting the nine again. The neuter singular *kṣānti-phalam*
is a collective predicate for six. Supply “fruit” once more after the
genitive *jñānasya*. The remaining three are the three just introduced.

```nltk-fcfg
% start S
# tokens: anyāḥ avarabhāgīya-rūpa-sarvāsrava-kṣayāḥ tisraḥ parijñāḥ ṣaṭ kṣānti-phalam jñānasya śeṣitāḥ
S[SEM=<(?s0 & ?s1 & ?s2)>] -> FINAL[SEM=?s0] SIX[SEM=?s1] THREE[SEM=?s2]
FINAL[SEM=<(Final(lower_fetters) & Final(form_influx) & Final(all_influxes))>] -> REMAINING[CASE=nom,NUM=pl,GEN=f] EXHAUSTIONS[CASE=nom,NUM=pl,GEN=m] LEXTHREE[CASE=nom,NUM=pl,GEN=f] COMPLETIONS[CASE=nom,NUM=pl,GEN=f]
SIX[SEM=<FruitOf(?six,?acceptance)>] -> FIRSTSIX[SEM=?six] ACCEPTANCE[CASE=nom,NUM=sg,GEN=n,SEM=?acceptance]
THREE[SEM=<FruitOf(?three,?knowing)>] -> KNOWING[CASE=gen,NUM=sg,SEM=?knowing] LASTTHREE[CASE=nom,NUM=pl,GEN=f,SEM=?three]
REMAINING[CASE=nom,NUM=pl,GEN=f] -> 'anyāḥ'
EXHAUSTIONS[CASE=nom,NUM=pl,GEN=m] -> 'avarabhāgīya-rūpa-sarvāsrava-kṣayāḥ'
LEXTHREE[CASE=nom,NUM=pl,GEN=f] -> 'tisraḥ'
COMPLETIONS[CASE=nom,NUM=pl,GEN=f] -> 'parijñāḥ'
FIRSTSIX[SEM=<six>] -> 'ṣaṭ'
ACCEPTANCE[CASE=nom,NUM=sg,GEN=n,SEM=<acceptance>] -> 'kṣānti-phalam'
KNOWING[CASE=gen,NUM=sg,SEM=<knowing>] -> 'jñānasya'
LASTTHREE[CASE=nom,NUM=pl,GEN=f,SEM=<three>] -> 'śeṣitāḥ'
```

```nltk-dep
'parijñāḥ' -> 'kṣānti-phalam' | 'śeṣitāḥ' | 'anyāḥ' | 'avarabhāgīya-rūpa-sarvāsrava-kṣayāḥ' | 'tisraḥ'
'kṣānti-phalam' -> 'ṣaṭ'
'śeṣitāḥ' -> 'jñānasya'
```

## 5. Translation

### Literal Translation

> The other three full comprehensions are the exhaustions of the lower
> [fetters], of the form [influx] and of all influxes. Six are the fruit of
> Acceptance, the remainder of Knowing.

### Bhāṣya-informed study translation

> Three more *parijñās* complete the nine. They mark exhaustion of the lower
> fetters, of the influx of form and of all influxes. The first six are
> fruits of Acceptance. The remaining three are fruits of Knowing.

## 6. Philosophical Translation

> Completed abandonment advances through three remaining ranges: release from
> the fetters binding one to the lower part, release from the form-influx and
> attachment to form, and complete exhaustion of every influx and fetter. The
> counting follows not realm alone but the operative structure of removal:
> distinct counteragents yield distinct cultivation-completions. Acceptance and
> knowledge name related contributors to the result without becoming
> identical; the result-language follows their ordered association and shared
> fruit.

The nine parijñās are thus completed disconnections classified through
abandonment-mode, range, counteragent, and result-designation.

## 7. Technical Vocabulary

**`Avarabhāgīya-prahāṇa` — abandonment of the lower fetters**

The seventh parijñā. `Avarabhāgīya` refers to the technically established
fetters binding the practitioner to the lower range, not vaguely to “lower
tendencies.”

**`Rūpāsrava-prahāṇa` — abandonment of the form-influx**

The Bhāṣya's exact expansion of the compressed `rūpa-kṣaya`. This is the
eighth parijñā and is named `rūparāga-kṣaya-parijñā`, the completed abandonment
of attachment to form.

**`Sarvāsrava-prahāṇa` — abandonment of all influxes**

The ninth and terminal parijñā. In connection with the remaining formless-
range influxes, the prose names it `sarva-saṃyojana-paryādāna-parijñā`, the
complete exhaustion of all fetters.

**`Atulya-pratipakṣatva` — having non-identical counteragents**

The Bhāṣya's reason that cultivation-abandonments of the form and formless
ranges count as separate parijñās even though the corresponding higher-realm
seeing-abandonments were grouped. The unit of completion follows the structure
of counteraction, not realm-count alone.

**`Kṣānti-phala` — fruit of Acceptance**

Designation of the six parijñās whose nature is abandonment of seeing-
abandonable afflictions. It should not be construed as though Acceptance acted
in isolation from knowledge.

**`Jñāna-parivāra` — retinue of knowledge**

The Acceptances stand in the entourage of the Knowings. The Bhāṣya compares
the transferred usage to applying the king's designation to the royal
retinue (`rājopacāra`).

**`Jñānaika-phalatva` — sharing one fruit with knowledge**

The second stated reason for calling the six fruits of Acceptance. Acceptance and
knowledge converge upon one result while remaining distinct Path-factors.

**`Jñāna-phala` — fruit of knowledge**

The remaining three parijñās, because they are fruits of the path of
cultivation (`bhāvanā-mārga-phala`).

## 8. Logical Determination

**Why separate the higher Realms here?** In 5.64 Seeing gave a single higher
series. In Cultivation the corresponding afflictions have different
counteragents. Exhaustion of attachment to form and exhaustion of all
fetters therefore receive separate designations.

**How can Acceptance yield full comprehension?** Recall the transfer of the
name from cause to fruit in 5.63. The commentary adduces two reasons.
Acceptance belongs to the retinue of Knowing, as a king’s attendants can
share a designation with the king. The two also share a fruit. Neither
reason requires that the two moments coincide.

```nltk-sem
final : (Final(lower_fetters) & Final(form_influx) & Final(all_influxes))
six : FruitOf(six,acceptance)
three : FruitOf(three,knowing)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Final(lower_fetters) & Final(form_influx) & Final(all_influxes)) & FruitOf(six,acceptance) & FruitOf(three,knowing))

# THEORY joint
# EXPECT joint T
Associated(acceptance,knowing) & SharedFruit(acceptance,knowing)

# THEORY collapse
# EXPECT collapse F
(acceptance = knowing) | FruitOf(three,acceptance)
```

```nltk-valuation
acceptance => acceptance
all_influxes => all_influxes
form_influx => form_influx
knowing => knowing
lower_fetters => lower_fetters
six => six
three => three
Final => {lower_fetters, form_influx, all_influxes}
FruitOf => {(six,acceptance), (three,knowing)}
Associated => {(acceptance,knowing)}
SharedFruit => {(acceptance,knowing)}
```

## 9. Interpretive Note

**The final triad is technically precise.** The Bhāṣya replaces the loose
“form-related destruction” with abandonment of the form-influx and destruction
of attachment to form. The final member is strengthened through its formal
designation as exhaustion of all fetters.

**Why cultivation divisions differ.** Form and formless seeing-abandonments
were collectively counted in VAK 5.64. Their cultivation-abandonments separate
because their counteragents are not alike. Relation to the effective remedy,
not parallel wording or realm alone, governs the parijñā unit.

**Acceptance is not isolated from knowledge.** The Bhāṣya answers an anticipated
problem with two relations: retinue and shared fruit. Calling the six
`kṣānti-phala` therefore depends on structured association rather than an
unqualified causal slogan.

**Completed ninefold system.** The nine coordinate afflictive range, truth-class,
mode of abandonment, counteragent, disconnection, and result-designation.
They are neither nine propositions nor nine repeated destructions.

**Organon interpretation.** A later Dataset should make the completion rule
and naming grounds explicit:

```text
ParijñāCompletion
    exhausts AfflictiveRange
    hasAbandonmentMode
    requiresCounteragent
    hasResultDesignation
    designationGroundedBy RelationSet
    supportedBy SourceSpan
```

This formalization preserves the Bhāṣya's actual criteria and is not
attributed to Vasubandhu as his own technical notation.

## 10. OWL++ Seed

```text
Class: ParijnaCompletion
Class: SeeingParijna
    SubClassOf: ParijnaCompletion
Class: CultivationParijna
    SubClassOf: ParijnaCompletion
Class: AfflictiveRange
Class: Counteragent
Class: ResultDesignation
Class: DesignationGround

Individual: LowerPartFetterAbandonment
    Types: CultivationParijna
Individual: FormInfluxAbandonment
    Types: CultivationParijna
Individual: AllInfluxAbandonment
    Types: CultivationParijna

ObjectProperty: exhaustsAfflictiveRange
    Domain: ParijnaCompletion
    Range: AfflictiveRange

ObjectProperty: requiresCounteragent
    Domain: ParijnaCompletion
    Range: Counteragent

ObjectProperty: hasResultDesignation
    Domain: ParijnaCompletion
    Range: ResultDesignation

ObjectProperty: designationGroundedBy
    Domain: ResultDesignation
    Range: DesignationGround

Assertion: LowerPartFetterAbandonment hasOrdinal 7
Assertion: FormInfluxAbandonment hasOrdinal 8
Assertion: FormInfluxAbandonment equivalentCompletion RupaRagaDestruction
Assertion: AllInfluxAbandonment hasOrdinal 9
Assertion: AllInfluxAbandonment equivalentCompletion AllFetterExhaustion

Rule: NonIdenticalCounteragent(?a, ?b)
    -> RequiresDistinctParijnaCompletion(?a, ?b)

Rule: SeeingParijna(?x)
      AND KnowledgeRetinueRelation(Ksanti, Jnana)
      AND SharesOneFruit(Ksanti, Jnana)
    -> hasResultDesignation(?x, KsantiPhala)

Rule: CultivationParijna(?x)
    -> hasResultDesignation(?x, JnanaPhala)

Constraint: hasResultDesignation(?x, KsantiPhala)
    doesNotEntail Identity(Ksanti, Jnana)

View: CompleteNineParijnaSystem
    Preserves: Ordinal, AfflictiveRange, DomainRange, AbandonmentMode,
               CounteragentDifference, ResultDesignation,
               DesignationGround, SourceProvenance
```

The seed completes the ninefold system while preserving the text's governing
principle: completed abandonments are counted and named through their
relations, especially their counteragents and result-grounds.
