# VAK_5.61 — Counteragents and the Criterion of Abandonment

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रहाणाधारभूतत्त्वदूषणाख्यश् चतुर्विधः ।
प्रतिपक्षः प्रहातव्यः क्लेश आलम्बनान् मतः ॥ ५.६१ ॥
```

## 2. Sanskrit (IAST)

```text
prahāṇādhārabhūtatva-dūṣaṇākhyaś caturvidhaḥ |
pratipakṣaḥ prahātavyaḥ kleśa ālambanān mataḥ || 5.61 ||
```

VAK 5.61 differentiates the counteragent introduced in 5.60 and then asks in
what respect an affliction is abandoned.

**Textual caution.** The received compound is compressed and corrupt or
uncertain. The working Bhāṣya e-text has the still less transparent
`prahāṇādhārabhūtatvadūṣaṇāruyaḥ`, but its prose explicitly enumerates
`prahāṇa`, `ādhāra`, `dūrībhāva`, and `vidūṣaṇā`. The kārikā witness above is
preserved verbatim; the four-member interpretation is Bhāṣya-controlled.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `[prahāṇa-ādhāra-dūrībhāva-vidūṣaṇā]-ākhyaḥ` | reconstructed interpretive division, nominative singular masculine | called abandonment, maintenance, distancing, and discrediting |
| `caturvidhaḥ` | nominative singular masculine | fourfold |
| `pratipakṣaḥ` | nominative singular masculine | counteragent or opposing Path-operation |
| `prahātavyaḥ` | nominative singular masculine gerundive of `pra-√hā` | to be abandoned |
| `kleśaḥ` | nominative singular masculine | affliction |
| `ālambanān` | transmitted ablative form; the running verse has `ālambanāt` | from or with respect to the Support |
| `mataḥ` | nominative singular masculine past passive participle of `√man` | held, considered |

The lexical division in brackets is not claimed as a silent critical
emendation. It records the four names supplied by the explanatory prose.

[Gokhale, p. 92, V.62](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12) gives *dūratva*, “distance,” in the first compound. The parsing exercise uses this shorter printed form. The bracketed expansion gives the commentator’s four terms.

```text
# tokens: prahāṇa-ādhāra-dūratva-dūṣaṇā-ākhyaḥ caturvidhaḥ pratipakṣaḥ prahātavyaḥ kleśaḥ ālambanāt mataḥ
```

## 4. Grammar

**Two predicates in succession.** Read the printed parallel
*prahāṇādhāradūratvadūṣaṇākhyaḥ* as four names followed by *ākhyaḥ*. Both
this word and *caturvidhaḥ* agree with *pratipakṣaḥ* across the line break.
The prose expands *dūratva* as *dūrībhāva*.

Now supply a new subject, *kleśaḥ*. The gerundive *prahātavyaḥ* says what is
to be done with it. *Mataḥ* introduces what is held. Before *m*, the final
*t* of *ālambanāt* can assimilate to *n*. Compare the separate form in the
running verse.

```nltk-fcfg
% start S
# tokens: prahāṇa-ādhāra-dūratva-dūṣaṇā-ākhyaḥ caturvidhaḥ pratipakṣaḥ prahātavyaḥ kleśaḥ ālambanāt mataḥ
S[SEM=<(?s0 & ?s1)>] -> FOUR[SEM=?s0] CRITERION[SEM=?s1]
FOUR[SEM=<(Function(?counteragent,abandonment) & Function(?counteragent,maintenance) & Function(?counteragent,distance) & Function(?counteragent,discrediting))>] -> NAMES[CASE=nom,NUM=sg,GEN=m] FOURFOLD[CASE=nom,NUM=sg,GEN=m] COUNTERAGENT[CASE=nom,NUM=sg,GEN=m,SEM=?counteragent]
CRITERION[SEM=<SaidAbandonedFrom(?affliction,?support)>] -> ABANDONABLE[CASE=nom,NUM=sg,GEN=m] AFFLICTION[CASE=nom,NUM=sg,GEN=m,SEM=?affliction] SUPPORT[CASE=abl,NUM=sg,SEM=?support] HELD[CASE=nom,NUM=sg,GEN=m]
NAMES[CASE=nom,NUM=sg,GEN=m] -> 'prahāṇa-ādhāra-dūratva-dūṣaṇā-ākhyaḥ'
FOURFOLD[CASE=nom,NUM=sg,GEN=m] -> 'caturvidhaḥ'
COUNTERAGENT[CASE=nom,NUM=sg,GEN=m,SEM=<counteragent>] -> 'pratipakṣaḥ'
ABANDONABLE[CASE=nom,NUM=sg,GEN=m] -> 'prahātavyaḥ'
AFFLICTION[CASE=nom,NUM=sg,GEN=m,SEM=<affliction>] -> 'kleśaḥ'
SUPPORT[CASE=abl,NUM=sg,SEM=<support>] -> 'ālambanāt'
HELD[CASE=nom,NUM=sg,GEN=m] -> 'mataḥ'
```

```nltk-dep
'pratipakṣaḥ' -> 'mataḥ' | 'prahāṇa-ādhāra-dūratva-dūṣaṇā-ākhyaḥ' | 'caturvidhaḥ'
'mataḥ' -> 'prahātavyaḥ' | 'kleśaḥ' | 'ālambanāt'
```

## 5. Translation

### Literal Translation

> The counteragent is fourfold, called abandonment, maintenance, distance
> and discrediting. An affliction is held to be abandoned from its Support.

### Bhāṣya-informed study translation

> Counteragents serve four purposes. They bring about abandonment, maintain
> it, distance the severed acquisition or discredit a Realm by exposing its
> defects. An affliction is said to be abandoned with respect to its
> Support.

## 6. Philosophical Translation

> Opposition is not one homogeneous negative force. Before severance, a field
> loses its compelling appearance; severance then occurs, its result is
> maintained, and the abolished acquisition is placed progressively farther
> away. These functions converge upon abandonment without becoming synonyms.
> Nor is an affliction exhausted merely by detaching it from associated mental
> factors or by knowing a Support: abandonment must be determined through the
> precise Support-, association-, and acquisition-relations of the continuum.

The Path is thus an articulated transformation whose preparatory, decisive,
stabilizing, and distancing operations must be kept distinct.

## 7. Technical Vocabulary

**`Prahāṇa-pratipakṣa` — counteragent of abandonment**

The `ānantarya-mārga`, uninterrupted path, insofar as it performs the actual
severance of the affliction.

**`Ādhāra-pratipakṣa` — counteragent of maintenance**

The noble path immediately following the uninterrupted path—identified in
the operational ordering as `vimukti-mārga`—which maintains the abandonment
already obtained. Its maintaining function is distinct from the
`ālambana` Support relation in the second half of this unit.

**`Dūrībhāva-pratipakṣa` — counteragent of distancing**

The path subsequent to liberation, operationally the `viśeṣa-mārga`, which
places the already severed acquisition farther away. Other teachers also
include the liberation path because it already performs distancing.

**`Vidūṣaṇā-pratipakṣa` — counteragent of discrediting**

The Path-operation that regards a realm as defective and undermines its
attractive standing. Vasubandhu places this first operationally as the
`prayoga-mārga` when suffering and origin are its Supports.

**Received order and operational order**

```text
received taxonomy:  prahāṇa → ādhāra → dūrībhāva → vidūṣaṇā
Path operation:      vidūṣaṇā → prahāṇa → ādhāra → dūrībhāva
                     prayoga    ānantarya  vimukti   viśeṣa
```

The first answers which kinds there are; the second answers how their
functions are ordered in transformation.

**`Saṃprayoga` — association**

An affliction cannot simply be detached from the mental factors conjoined
with it as though it persisted separately. Hence abandonment is not explained
as separation from its associated factors.

**`Ālambana` — Support**

The initial standpoint from which abandonment is described: the affliction no
longer arises taking that Support. This explanation is intelligible for
future affliction but does not settle the past case universally.

**`Prāpti-cheda` — severance of acquisition**

The decisive criterion for saying that an affliction belonging to one's own
continuum has been abandoned. For afflictions in another continuum and for
material or undefiled dharmas, the relevant abandonment concerns one's own
afflictions that take them as Supports.

## 8. Logical Determination

**Test “from its Support” on a past affliction.** For a future occurrence we
can say that it will no longer arise with that Support. What would a change
in its future occurrence tell us about an affliction already past? And 5.60
has already ruled out full comprehension of the Support as a universal test.

The reply asks whose continuum is at issue. For my own affliction, sever its
acquisition. For someone else’s affliction, abandon what in my continuum
takes it as Support. The latter criterion also applies to Form and
unafflicted dharmas. Another person’s affliction need not disappear for my
bond to it to cease.

```nltk-sem
four : (Function(counteragent,abandonment) & Function(counteragent,maintenance) & Function(counteragent,distance) & Function(counteragent,discrediting))
criterion : SaidAbandonedFrom(affliction,support)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Function(counteragent,abandonment) & Function(counteragent,maintenance) & Function(counteragent,distance) & Function(counteragent,discrediting)) & SaidAbandonedFrom(affliction,support))

# THEORY distinction
# EXPECT distinction T
Criterion(own,sever_acquisition) & Criterion(other,remove_own_taker)

# THEORY exchange
# EXPECT exchange F
Criterion(other,sever_acquisition) | Criterion(own,remove_own_taker)
```

```nltk-valuation
abandonment => abandonment
affliction => affliction
counteragent => counteragent
discrediting => discrediting
distance => distance
maintenance => maintenance
other => other
own => own
remove_own_taker => remove_own_taker
sever_acquisition => sever_acquisition
support => support
Function => {(counteragent,abandonment), (counteragent,maintenance), (counteragent,distance), (counteragent,discrediting)}
SaidAbandonedFrom => {(affliction,support)}
Criterion => {(own,sever_acquisition), (other,remove_own_taker), (form,remove_own_taker), (unafflicted,remove_own_taker)}
```

## 9. Interpretive Note

**Bhāṣya-controlled recovery.** The fourfoldness is certain from
`caturvidhaḥ`; the names and their senses are secure from the prose, not from
an unsupported division of the corrupt transmitted compound.

**Four operations, one telos.** Discrediting, severing, maintaining, and
distancing all oppose affliction, but each occupies a different position in
the Path's work. Their unity as counteragents does not erase their functional
difference.

**Attributed disagreement.** Vasubandhu locates distancing after liberation;
`apare` allow the liberation path itself to count because distancing has
already begun. The edition preserves the disagreement rather than selecting a
synthetic formulation.

**The Support answer is provisional.** The statement that affliction is
abandoned from its Support generates a temporal difficulty for past
affliction. Vasubandhu also rejects complete knowledge of the Support as an
exceptionless replacement and turns to severance of acquisition in one's own
continuum.

**Transition.** The distancing counteragent and the problem of relational
separation prepare VAK 5.62's fourfold analysis of distance.

**Organon interpretation.** A source-preserving model needs role-typed
counteraction and attributed ordering:

```text
CounteragentOperation
    hasPathRole
    occursInOperationalOrder
    belongsToReceivedTaxonomy
    actsOnAfflictiveRelation
    assertedBy SourceVoice
    supportedBy SourceSpan
```

This is a modeling consequence of the distinctions in the text, not an
Organon vocabulary attributed to Vasubandhu.

## 10. OWL++ Seed

```text
Class: Counteragent
Class: CounteragentFunction
Class: Path
Class: Affliction
Class: Abandonment
Class: Acquisition
Class: Continuum
Class: Support
Class: SourceVoice

Individual: DiscreditingCounteragent
    Types: CounteragentFunction
Individual: AbandonmentCounteragent
    Types: CounteragentFunction
Individual: MaintenanceCounteragent
    Types: CounteragentFunction
Individual: DistancingCounteragent
    Types: CounteragentFunction

ObjectProperty: hasCounteragentFunction
    Domain: Path
    Range: CounteragentFunction

ObjectProperty: maintainsAbandonment
    Domain: Path
    Range: Abandonment

ObjectProperty: distancesAcquisition
    Domain: Path
    Range: Acquisition

ObjectProperty: takesAsSupport
    Domain: Affliction
    Range: Support

ObjectProperty: hasAcquisition
    Domain: Continuum
    Range: Acquisition

ObjectProperty: assertedBy
    Domain: DoctrinalAssertion
    Range: SourceVoice

Assertion: PrayogaPath hasCounteragentFunction DiscreditingCounteragent
Assertion: AnantaryaPath hasCounteragentFunction AbandonmentCounteragent
Assertion: VimuktiPath hasCounteragentFunction MaintenanceCounteragent
Assertion: VisesaPath hasCounteragentFunction DistancingCounteragent

AlternativeAssertion: VimuktiPath hasCounteragentFunction DistancingCounteragent
    assertedBy: OtherTeachers

Rule: OwnContinuumAffliction(?k)
      AND AcquisitionOf(?p, ?k)
      AND Severed(?p)
    -> Abandoned(?k)

Constraint: TaxonomicPrecedence(?x, ?y)
    doesNotEntail OperationalPrecedence(?x, ?y)

Constraint: CompletelyKnown(?o) AND takesAsSupport(?k, ?o)
    doesNotEntail Abandoned(?k)

View: FourfoldCounteragentPathMap
    Preserves: CounteragentFunction, PathStage, TaxonomicOrder,
               OperationalOrder, SupportRelation, AcquisitionRelation,
               SourceVoice, SourceProvenance
```

The seed preserves the central determination: counteraction is one genus
whose four forms are distinguished by their roles in a Path transformation.
