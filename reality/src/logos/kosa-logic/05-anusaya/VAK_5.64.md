# VAK_5.64 — The First Six of Nine Parijñās

## 1. Sanskrit (Devanāgarī)

```sanskrit
परिज्ञा नव कामाद्यप्रकारद्वयसंक्षयः ।
एका द्वयोः क्षये द्वे ते तथोर्ध्वं तिस्र एव ताः ॥ ५.६४ ॥
```

## 2. Sanskrit (IAST)

```text
parijñā nava kāmādya-prakāra-dvaya-saṃkṣayaḥ |
ekā dvayoḥ kṣaye dve te tathordhvaṃ tisra eva tāḥ || 5.64 ||
```

VAK 5.63 stated that the same disconnection receives the designation
`parijñā` in different Path-states. VAK 5.64 now announces nine parijñās and
enumerates the first six, all belonging to abandonment through seeing.

**Textual caution.** The working Bhāṣya e-text prints `nisra` in the
running verse where the separate kārikā and context support
`tisra`, “three.” The research witness remains unchanged;
the secure contextual sense is recorded without silently
correcting that source file.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `parijñāḥ` (surface `parijñā`) | nominative plural feminine before `nava` | completed abandonments bearing the designation parijñā |
| `nava` | nominative plural feminine | nine |
| `kāma-ādya` | compound member | beginning in the Desire Realm |
| `prakāra-dvaya` | compound member | the first pair of truth-indexed classes: suffering and origin |
| `saṃkṣayaḥ` | nominative singular masculine | complete exhaustion |
| `ekā` | nominative singular feminine | one parijñā |
| `dvayoḥ` | genitive dual | of the remaining two classes, cessation and Path |
| `kṣaye` | locative singular masculine | upon the exhaustion or abandonment |
| `dve te` | nominative dual feminine | those two parijñās |
| `tathā` | indeclinable | likewise |
| `ūrdhvam` | adverb | above, in the higher realms |
| `tisraḥ eva tāḥ` | nominative plural feminine plus particles | precisely those three |

The Bhāṣya fixes the four `prakāras` by the Four Truths and identifies the
relevant operation as abandonment of seeing-abandonable afflictions.

```text
# tokens: parijñāḥ nava kāma-ādya-prakāra-dvaya-saṃkṣayaḥ ekā dvayoḥ kṣaye dve te tathā ūrdhvam tisraḥ eva tāḥ
```

## 4. Grammar

**Where is the first “one”?** Read *parijñā nava* as *parijñāḥ nava*. Then
carry masculine *saṃkṣayaḥ* over the line break to feminine *ekā*. Supply
*parijñā* after *ekā* to see why the gender changes.

*Dvayoḥ* specifies the two classes remaining. *Dve te* counts what their
exhaustion yields. Finally resolve *tathordhvam* as *tathā ūrdhvam*. The
plural *tisraḥ* repeats the result for the higher range.

```nltk-fcfg
% start S
# tokens: parijñāḥ nava kāma-ādya-prakāra-dvaya-saṃkṣayaḥ ekā dvayoḥ kṣaye dve te tathā ūrdhvam tisraḥ eva tāḥ
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> TOTAL[SEM=?s0] PAIR[SEM=?s1] REST[SEM=?s2] HIGHER[SEM=?s3]
TOTAL[SEM=<Count(total,?nine)>] -> COMPLETIONS[CASE=nom,NUM=pl,GEN=f] NINE[SEM=?nine]
PAIR[SEM=<Count(first_pair,?one)>] -> EXHAUSTION[CASE=nom,NUM=sg,GEN=m] ONE[CASE=nom,NUM=sg,GEN=f,SEM=?one]
REST[SEM=<Count(remaining,?two)>] -> OFTWO[CASE=gen,NUM=du] WHEN[CASE=loc,NUM=sg] TWO[CASE=nom,NUM=du,GEN=f,SEM=?two] THOSE[CASE=nom,NUM=du,GEN=f]
HIGHER[SEM=<Count(higher,?three)>] -> LIKEWISE ABOVE THREE[CASE=nom,NUM=pl,GEN=f,SEM=?three] JUST THESE[CASE=nom,NUM=pl,GEN=f]
COMPLETIONS[CASE=nom,NUM=pl,GEN=f] -> 'parijñāḥ'
NINE[SEM=<nine>] -> 'nava'
EXHAUSTION[CASE=nom,NUM=sg,GEN=m] -> 'kāma-ādya-prakāra-dvaya-saṃkṣayaḥ'
ONE[CASE=nom,NUM=sg,GEN=f,SEM=<one>] -> 'ekā'
OFTWO[CASE=gen,NUM=du] -> 'dvayoḥ'
WHEN[CASE=loc,NUM=sg] -> 'kṣaye'
TWO[CASE=nom,NUM=du,GEN=f,SEM=<two>] -> 'dve'
THOSE[CASE=nom,NUM=du,GEN=f] -> 'te'
LIKEWISE -> 'tathā'
ABOVE -> 'ūrdhvam'
THREE[CASE=nom,NUM=pl,GEN=f,SEM=<three>] -> 'tisraḥ'
JUST -> 'eva'
THESE[CASE=nom,NUM=pl,GEN=f] -> 'tāḥ'
```

```nltk-dep
'parijñāḥ' -> 'ekā' | 'dve' | 'tisraḥ' | 'nava'
'ekā' -> 'kāma-ādya-prakāra-dvaya-saṃkṣayaḥ'
'dve' -> 'dvayoḥ' | 'kṣaye' | 'te'
'tisraḥ' -> 'tathā' | 'ūrdhvam' | 'eva' | 'tāḥ'
```

## 5. Translation

### Literal Translation

> There are nine full comprehensions. Exhaustion of the first pair of
> classes in desire is one. At the exhaustion of the other two there are
> two. Likewise above, just those three.

### Bhāṣya-informed study translation

> Nine abandonments receive the name *parijñā*. In the Desire Realm
> abandonment through Seeing suffering and origination counts as one,
> abandonment through Seeing cessation as another, and abandonment through
> Seeing the Path as a third. The higher Realms together yield three more.

## 6. Philosophical Translation

> A completed discrimination is not counted for every isolated destruction.
> The Path designates a parijñā when abandonment has completed a doctrinally
> delimited class: suffering and origin together, cessation, or Path, first in
> the Desire Realm and then across the higher realms. Knowledge is the
> causal determination; abandonment is its accomplished result and receives
> the cause's name. Their connection licenses the designation without making
> cognitive cause and practical result identical.

The source gives a topology of completed abandonment. It does not here explain
the rationale for joining suffering and origin or separating cessation and
Path, so that rationale remains an open question.

## 7. Technical Vocabulary

**`Parijñā` — complete discrimination / designated completed abandonment**

The Bhāṣya distinguishes two senses:

```text
jñāna-parijñā     complete discrimination as knowledge
prahāṇa-parijñā   complete discrimination as abandonment
```

The ninefold enumeration concerns the second.

**`Jñāna-parijñā` — parijñā as knowledge**

The cognitive causal side. The source defines it with the transmitted phrase
`sāsravaṃ jñānam`; 5.63 records the Chinese witness's contrary
`無漏智`. Their doctrinal implications are not settled in this
verse and remain open for later clarification.

**`Prahāṇa-parijñā` — parijñā as abandonment**

The abandonment itself (`prahāṇam eva`), treated as a completed result rather
than as one more cognition.

**`Hetūpacāra` — application of the cause-name to the result**

The semantic relation explaining why the abandonment-result is called
`parijñā`: it is produced through complete discriminative knowing. This is a
name-transfer across a fixed causal relation, not an identity assertion.

**`Prakāra-dvaya` — pair of classes**

The Bhāṣya identifies the pair as afflictions abandoned through seeing
suffering and those abandoned through seeing origin.

**The three seeing-abandonment groups**

```text
{duḥkha-darśana-heya, samudaya-darśana-heya}
{nirodha-darśana-heya}
{mārga-darśana-heya}
```

The classification provides three parijñās per realm-range, not four.

**`Kāma` and `ūrdhva` — Desire Realm and higher-realm range**

The first three parijñās concern the Desire Realm. The next three repeat the
same truth-indexed grouping collectively for the form and formless realms.

## 8. Logical Determination

**Four Truths, three completions.** Make one mark for suffering and
origination together, one for cessation and one for the Path. Repeat this
grouping once for the Form and Formless Realms taken together.

One might obtain nine simply by giving each Realm three. That would assign
all nine to Seeing. The Bhāṣya obtains six here and leaves room for the
three connected with Cultivation in 5.65.

```nltk-sem
total : Count(total,nine)
pair : Count(first_pair,one)
rest : Count(remaining,two)
higher : Count(higher,three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(total,nine) & Count(first_pair,one) & Count(remaining,two) & Count(higher,three))

# THEORY grouped
# EXPECT grouped T
Group(suffering,first_pair) & Group(origin,first_pair) & Count(seeing,six)

# THEORY separate
# EXPECT separate F
Count(seeing,nine) & Count(total,nine)
```

```nltk-valuation
first_pair => first_pair
higher => higher
nine => nine
one => one
origin => origin
remaining => remaining
seeing => seeing
six => six
suffering => suffering
three => three
total => total
two => two
Count => {(total,nine), (first_pair,one), (remaining,two), (higher,three), (desire,three), (seeing,six)}
Group => {(suffering,first_pair), (origin,first_pair)}
```

## 9. Interpretive Note

**Nine abandonments, not nine cognitions.** The ordinary semantic pull of
`parijñā` toward knowing must be controlled by the explicit Bhāṣya distinction.
The present enumeration counts accomplished abandonments.

**Grouped completion.** One parijñā can cover many affliction-destructions.
Its unit is a completed truth- and realm-indexed class, not one lexical factor
or one moment of destruction.

**The asymmetry remains unexplained here.** Suffering and origin count
together; cessation and Path separately. The prose states this architecture
but supplies no explicit reason in this passage. Any claim that the pair forms
one “diagnostic complex” would be comparative reconstruction, not presently
confirmed Bhāṣya doctrine.

**Higher realms are collective.** Form and formless afflictions yield three
additional seeing-abandonment parijñās together. The reason for combining
those realms should likewise remain open pending further source control.

**Relation to 5.63.** A kleśa is destroyed once, the same disconnection can be
acquired repeatedly, and an appropriately completed state of that
disconnection receives a parijñā designation. These are three different
levels of determination.

**Organon interpretation.** A later Dataset should attach designation to a
completed abandonment partition:

```text
ParijñāDesignation
    designates AbandonmentCompletion
    covers TruthIndexedClass
    covers RealmRange
    hasAbandonmentMode Seeing
    licensedBy Hetūpacāra
    supportedBy SourceSpan
```

This formalization preserves source relations and explicitly leaves the
unexplained grouping rationale open.

## 10. OWL++ Seed

```text
Class: Parijna
Class: JnanaParijna
    SubClassOf: Parijna
Class: PrahanaParijna
    SubClassOf: Parijna
Class: AbandonmentCompletion
Class: TruthIndexedClass
Class: RealmRange
Class: AbandonmentMode
Class: SeeingAbandonment
    SubClassOf: AbandonmentMode
Class: DesignationTransfer

ObjectProperty: designatesCompletion
    Domain: PrahanaParijna
    Range: AbandonmentCompletion

ObjectProperty: coversTruthClass
    Domain: AbandonmentCompletion
    Range: TruthIndexedClass

ObjectProperty: coversRealmRange
    Domain: AbandonmentCompletion
    Range: RealmRange

ObjectProperty: hasAbandonmentMode
    Domain: AbandonmentCompletion
    Range: AbandonmentMode

ObjectProperty: transfersNameFrom
    Domain: DesignationTransfer
    Range: JnanaParijna

ObjectProperty: transfersNameTo
    Domain: DesignationTransfer
    Range: PrahanaParijna

Assertion: Parijna_1 coversTruthClass {DuhkhaSeeing, SamudayaSeeing}
Assertion: Parijna_1 coversRealmRange DesireRealm
Assertion: Parijna_2 coversTruthClass NirodhaSeeing
Assertion: Parijna_2 coversRealmRange DesireRealm
Assertion: Parijna_3 coversTruthClass MargaSeeing
Assertion: Parijna_3 coversRealmRange DesireRealm

Rule: HigherRealmThreefoldPartition(?completion)
    -> Generates(?completion, {Parijna_4, Parijna_5, Parijna_6})

Constraint: PrahanaParijna(?x)
    doesNotEntail CognitionEvent(?x)

Constraint: SharesParijnaGrouping(?classA, ?classB)
    doesNotEntail KnownGroupingRationale(?classA, ?classB)

View: FirstSixParijnaMap
    Preserves: CompletedAbandonment, TruthClass, RealmRange,
               AbandonmentMode, CauseResultDesignationTransfer,
               OpenRationale, SourceProvenance
```

The seed records the first six parijñās as completed abandonment partitions,
while preserving the difference between cognitive cause, abandonment-result,
and transferred designation.
