# VAK_5.50 — Six Stains, Four Stated Sources

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रदाश उपनाहश्च विहिंसा चेति रागजौ ।
मायामदौ प्रतिघजे उपनाहविहिंसने ॥ ५.५० ॥
```

## 2. Sanskrit (IAST)

```text
pradāśa upanāhaś ca vihiṃsā ceti rāgajau |
māyā-madau pratighaje upanāha-vihiṃsane || 5.50 ||
```

VAK 5.50 completes the six stains of affliction begun in VAK 5.49 and assigns
four of them to two afflictive sources. The remaining sources of `pradāśa` and
`śāṭhya` are stated in VAK 5.51.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `pradāśaḥ` | nominative singular masculine | obstinate fault-clinging or resistance to correction |
| `upanāhaḥ` | nominative singular masculine | sustained resentment or rancor |
| `vihiṃsā` | nominative singular feminine | harmfulness or injuriousness |
| `ca iti` | conjunction with quotative closure | and thus, completing the list |
| `rāga-jau` | nominative dual masculine | the two born from attachment |
| `māyā-madau` | nominative dual masculine | deceit and intoxication |
| `pratigha-je` | nominative dual feminine | the two born from hostility |
| `upanāha-vihiṃsane` | nominative dual feminine | sustained resentment and harmfulness |

Each source adjective agrees with its dual pair.

```text
# tokens: pradāśaḥ upanāhaḥ ca vihiṃsā ca iti rāga-jau māyā-madau pratigha-je upanāha-vihiṃsane
```

## 4. Grammar

**Find the full stop hidden in *ceti*.** Resolve it into *ca iti*. The first
three nouns complete the list begun at 5.49. The following *rāgajau* opens a
question about sources.

Read across the line break. The masculine dual *rāga-jau* goes with
*māyā-madau*. Then the feminine dual *pratigha-je* goes with
*upanāha-vihiṃsane*. In each pair the final member of the compound
determines its gender.

```nltk-fcfg
% start S
# tokens: pradāśaḥ upanāhaḥ ca vihiṃsā ca iti rāga-jau māyā-madau pratigha-je upanāha-vihiṃsane
S[SEM=<(?s0 & ?s1 & ?s2)>] -> FINISH[SEM=?s0] ATTACHMENT[SEM=?s1] HOSTILITY[SEM=?s2]
FINISH[SEM=<(Stain(?obstinacy) & Stain(?resentment) & Stain(?harmfulness))>] -> OBSTINACY[CASE=nom,NUM=sg,GEN=m,SEM=?obstinacy] RESENTMENT[CASE=nom,NUM=sg,GEN=m,SEM=?resentment] AND HARMFULNESS[CASE=nom,NUM=sg,GEN=f,SEM=?harmfulness] AND END
ATTACHMENT[SEM=<(Source(deceit,?attachment) & Source(intoxication,?attachment))>] -> FROMATTACHMENT[CASE=nom,NUM=du,GEN=m,SEM=?attachment] FIRSTPAIR[CASE=nom,NUM=du,GEN=m]
HOSTILITY[SEM=<(Source(resentment,?hostility) & Source(harmfulness,?hostility))>] -> FROMHOSTILITY[CASE=nom,NUM=du,GEN=f,SEM=?hostility] SECONDPAIR[CASE=nom,NUM=du,GEN=f]
OBSTINACY[CASE=nom,NUM=sg,GEN=m,SEM=<obstinacy>] -> 'pradāśaḥ'
RESENTMENT[CASE=nom,NUM=sg,GEN=m,SEM=<resentment>] -> 'upanāhaḥ'
AND -> 'ca'
HARMFULNESS[CASE=nom,NUM=sg,GEN=f,SEM=<harmfulness>] -> 'vihiṃsā'
END -> 'iti'
FROMATTACHMENT[CASE=nom,NUM=du,GEN=m,SEM=<attachment>] -> 'rāga-jau'
FIRSTPAIR[CASE=nom,NUM=du,GEN=m] -> 'māyā-madau'
FROMHOSTILITY[CASE=nom,NUM=du,GEN=f,SEM=<hostility>] -> 'pratigha-je'
SECONDPAIR[CASE=nom,NUM=du,GEN=f] -> 'upanāha-vihiṃsane'
```

```nltk-dep
'pradāśaḥ' -> 'rāga-jau' | 'pratigha-je' | 'upanāhaḥ' | 'ca' | 'vihiṃsā' | 'iti'
'rāga-jau' -> 'māyā-madau'
'pratigha-je' -> 'upanāha-vihiṃsane'
```

## 5. Translation

### Literal Translation

> Obstinate fault-clinging, sustained resentment, and harmfulness—thus [the
> six stains are completed]. Deceit and intoxication are the two born from
> attachment; sustained resentment and harmfulness are the two born from
> hostility.

### Bhāṣya-informed study translation

> Obstinate fault-clinging, sustained resentment and harmfulness complete
> the six stains. Attachment gives rise to deceit and intoxication.
> Hostility gives rise to sustained resentment and harmfulness.

## 6. Philosophical Translation

> One class can contain members with different origins and different
> operations. Deceit and intoxication share attachment as their stated source;
> sustained resentment and harmfulness share hostility. Yet class-membership
> does not reduce either pair to one act: deception alters another's
> apprehension, intoxication is a distinct self-affective condition, resentment
> reiterates an injury-basis, and harmfulness performs injury. The text therefore
> determines each stain along separate axes—what it is called, what it does,
> and from which affliction it arises—while leaving two genetic relations open
> for the next step.

The verse states genealogies but does not itself provide speculative mechanisms
explaining why each source necessarily produces its assigned pair.

## 7. Technical Vocabulary

**`Kleśa-mala` — stain of affliction**

The stable six-member class introduced in VAK 5.49 and completed here. Its
members do not share a single source, so class-membership and genealogy must
remain distinct.

**`Pradāśa` — obstinate fault-clinging**

Defined as firm grasping of a blameworthy matter
(`sāvadyavastu-dṛḍhagrāhitā`) through which one refuses proper or reasoned
admonition (`nyāya-saṃjñapti`). The Bhāṣya does not define it primarily as
exposing or attacking another's fault.

**`Upanāha` — sustained resentment or rancor**

Defined as repeated enlargement of a basis of resentment or injury
(`āghātavastu-vahulīkāra`). Reiteration and intensification distinguish it
from a merely initial hostile event.

**`Vihiṃsā` — harmfulness**

Defined as injuring others (`viheṭhana`) through striking, harshness, and the
like.

**`Māyā` — deceit**

Defined here as deceiving another (`paravañcanā`). The term does not denote a
cosmic principle of appearance in this Abhidharma context.

**`Śāṭhya` — crookedness or duplicity**

Crookedness of Consciousness by which a matter is not disclosed as it is,
but is deflected or answered unclearly. The latter alternatives depend on
the provisional segmentation `vikṣipaty aparisphuṭaṃ` of the working witness's
`vikṣipatya parisphuṭaṃ`; its genetic affiliation is deferred to VAK 5.51.

**`Mada` — intoxication or infatuation**

Previously defined in the Kośa and here classified as born from attachment.
The Bhāṣya does not repeat its definition in this passage.

**`Rāgaja` — born from attachment**

The genetic predicate of deceit and intoxication. It states origin, not their
complete function.

**`Pratighaja` — born from hostility**

The genetic predicate of sustained resentment and harmfulness.

## 8. Logical Determination

**Does the order of naming give the order of derivation?** Number the six
stains from deceit to harmfulness. Attachment accounts for the first and
third. Hostility accounts for the fifth and sixth. This leaves the second,
crookedness, and the fourth, obstinate fault-clinging.

Try assigning the first two names to attachment just because they stand
together. That would put crookedness in the place the dual reserves for
intoxication. The next verse accounts for the two outstanding names.

```nltk-sem
finish : (Stain(obstinacy) & Stain(resentment) & Stain(harmfulness))
attachment : (Source(deceit,attachment) & Source(intoxication,attachment))
hostility : (Source(resentment,hostility) & Source(harmfulness,hostility))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Stain(obstinacy) & Stain(resentment) & Stain(harmfulness)) & (Source(deceit,attachment) & Source(intoxication,attachment)) & (Source(resentment,hostility) & Source(harmfulness,hostility)))

# THEORY outstanding
# EXPECT outstanding T
exists x.(Stain(x) & -exists y.Source(x,y))

# THEORY first_two
# EXPECT first_two F
Source(deceit,attachment) & Source(crookedness,attachment)
```

```nltk-valuation
attachment => attachment
crookedness => crookedness
deceit => deceit
harmfulness => harmfulness
hostility => hostility
intoxication => intoxication
obstinacy => obstinacy
resentment => resentment
Stain => {obstinacy, resentment, harmfulness, deceit, crookedness, intoxication}
Source => {(deceit,attachment), (intoxication,attachment), (resentment,hostility), (harmfulness,hostility)}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya presents the definitions before assigning
roots. The sequence itself distinguishes three questions:

```text
What factor is being discussed?
What does it do?
From which kleśa is it born?
```

VAK 5.50 answers the third question for four of the six.

**Two sources, four stains.** Deceit and intoxication belong to attachment;
sustained resentment and harmfulness belong to hostility. The text does not
say that all stains arise from one universal “staining” cause, nor that every
factor born from the same root has an interchangeable function.

**Correction of `pradāśa`.** Its direct Bhāṣya definition concerns the agent's
firm adherence to a blameworthy matter and refusal of proper correction. A
rendering centered on malicious exposure of someone else's fault reverses the
relation and should not control the official study.

**Path contact.** The passage gives a basis for differentiated diagnosis but
not yet a catalogue of remedies. One must distinguish a stain's concrete
operation from its source-affiliation before relating either to abandonment.
That soteriological axis becomes explicit in the next verses.

**Organon interpretation.** A proposed Dataset would represent class, source, and
operation independently:

```text
StainAssertion
    hasFactor
    memberOf KleśaMala
    bornFrom RootAffliction
    performs Operation
    supportedBy SourceSpan
```

This allows incomplete-but-controlled knowledge: four sources can be asserted
without inventing the remaining two, while the local definitions and the
back-reference for intoxication remain available.

## 10. OWL++ Seed

```text
Class: AfflictiveFactor
Class: RootAffliction
Class: KlesaMala
    SubClassOf: AfflictiveFactor
Class: FunctionalOperation
Class: SourceAssertion

Class: Deceit
    SubClassOf: KlesaMala
Class: Crookedness
    SubClassOf: KlesaMala
Class: Intoxication
    SubClassOf: KlesaMala
Class: Obstinacy
    SubClassOf: KlesaMala
Class: Resentment
    SubClassOf: KlesaMala
Class: Harmfulness
    SubClassOf: KlesaMala

ObjectProperty: bornFrom
    Domain: KlesaMala
    Range: RootAffliction

ObjectProperty: performsOperation
    Domain: KlesaMala
    Range: FunctionalOperation

ObjectProperty: supportedBySource
    Domain: SourceAssertion

Rule: Deceit(?x)
    OR Intoxication(?x)
    -> bornFrom(?x, Attachment)

Rule: Resentment(?x)
    OR Harmfulness(?x)
    -> bornFrom(?x, Hostility)

Rule: Deceit(?x)
    -> performsOperation(?x, DeceivingAnother)

Rule: Obstinacy(?x)
    -> performsOperation(?x, RejectingProperAdmonition)

Rule: Resentment(?x)
    -> performsOperation(?x, IntensifyingBasisOfInjury)

Rule: Harmfulness(?x)
    -> performsOperation(?x, InjuringAnother)

Constraint: SameClass(?x, ?y, KlesaMala)
    doesNotEntail SameRoot(?x, ?y)

Constraint: SameRoot(?x, ?y)
    doesNotEntail SameOperation(?x, ?y)

View: SixAfflictiveStains
    Preserves: FactorIdentity, OperationalDefinition, RootAffiliation,
               UnresolvedAffiliation, SourceProvenance
```

The seed permits the six-member class to remain complete while its genealogy
is completed incrementally and without conflating common origin with common
operation.
