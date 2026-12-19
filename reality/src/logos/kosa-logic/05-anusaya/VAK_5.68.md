# VAK_5.68 — When Abandonment Counts as Parijñā

## 1. Sanskrit (Devanāgarī)

```sanskrit
अनास्रववियोगाप्तेर्भवाग्रविकलीकृतेः ।
हेतुद्वयसमुद्घातात् परिज्ञा धात्वतिक्रमात् ॥ ५.६८ ॥
```

## 2. Sanskrit (IAST)

```text
anāsrava-viyogāpter bhavāgra-vikalīkṛteḥ |
hetu-dvaya-samudghātāt parijñā dhātv-atikramāt || 5.68 ||
```

VAK 5.68 asks why every individual abandonment is not independently called a
`parijñā`. The designation marks an abandonment that has reached the required
configuration of completion, not the mere cessation of one afflictive factor.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anāsrava-viyogāpteḥ` | ablative singular feminine compound | because of uncontaminated acquisition of disconnection |
| `bhavāgra-vikalīkṛteḥ` | ablative singular feminine compound | because the summit of existence has been rendered ineffective |
| `hetu-dvaya-samudghātāt` | ablative singular masculine compound | because of eradication of the two causes |
| `parijñā` | nominative singular feminine | completed abandonment bearing the technical designation parijñā |
| `dhātv-atikramāt` | ablative singular masculine compound | because of complete transcendence of a realm |

The four ablatives supply grounds for the designation. The Bhāṣya distributes
them by type and stage rather than requiring every individual parijñā to
satisfy one undifferentiated four-condition formula.

```text
# tokens: anāsrava-viyoga-āpteḥ bhavāgra-vikalīkṛteḥ hetu-dvaya-samudghātāt parijñā dhātu-atikramāt
```

## 4. Grammar

**Stop at the nominative.** *Āpteḥ* and *vikalīkṛteḥ* have the same ablative
force as *samudghātāt*. The three expressions lead to *parijñā*. Supply “an
abandonment receives the name.” The prose pauses here to test these three
grounds for a fruit of Acceptance.

The final *dhātv-atikramāt* comes after the noun. Resolve *dhātu +
atikrama*. The commentary adds this fourth ground to the previous three when
the abandonment is a fruit of Knowing.

```nltk-fcfg
% start S
# tokens: anāsrava-viyoga-āpteḥ bhavāgra-vikalīkṛteḥ hetu-dvaya-samudghātāt parijñā dhātu-atikramāt
S[SEM=<(?s0 & ?s1)>] -> THREE[SEM=?s0] FOURTH[SEM=?s1]
THREE[SEM=<(Common(?acquisition) & Common(?summit) & Common(?causes))>] -> ACQUISITION[CASE=abl,NUM=sg,SEM=?acquisition] SUMMIT[CASE=abl,NUM=sg,SEM=?summit] CAUSES[CASE=abl,NUM=sg,SEM=?causes] COMPLETION[CASE=nom,NUM=sg,GEN=f]
FOURTH[SEM=<Additional(knowing,?passage)>] -> PASSAGE[CASE=abl,NUM=sg,SEM=?passage]
ACQUISITION[CASE=abl,NUM=sg,SEM=<acquisition>] -> 'anāsrava-viyoga-āpteḥ'
SUMMIT[CASE=abl,NUM=sg,SEM=<summit>] -> 'bhavāgra-vikalīkṛteḥ'
CAUSES[CASE=abl,NUM=sg,SEM=<causes>] -> 'hetu-dvaya-samudghātāt'
COMPLETION[CASE=nom,NUM=sg,GEN=f] -> 'parijñā'
PASSAGE[CASE=abl,NUM=sg,SEM=<passage>] -> 'dhātu-atikramāt'
```

```nltk-dep
'parijñā' -> 'dhātu-atikramāt' | 'anāsrava-viyoga-āpteḥ' | 'bhavāgra-vikalīkṛteḥ' | 'hetu-dvaya-samudghātāt'
```

## 5. Translation

### Literal Translation

> Full comprehension is so called on account of uncontaminated acquisition
> of disconnection, impairment of the summit of existence, uprooting of the
> two causes and passage beyond a Realm.

### Bhāṣya-informed study translation

> An abandonment counts as *parijñā* when there is uncontaminated
> acquisition of disconnection, the summit of existence has been impaired
> and the two causes have been eradicated. A fruit of Knowing also requires
> passage beyond a Realm.

## 6. Philosophical Translation

> Local removal does not yet constitute completed discrimination. The Path
> must acquire an uncontaminated disconnection, extend its efficacy through
> the summit of conditioned existence, and eradicate the causal structure
> capable of sustaining recurrence. In Knowing-fruit completion, passage
> beyond an entire realm supplies a further determination. `Parijñā` names
> abandonment only when its relational consequences form the requisite whole;
> it is a threshold-status, not a synonym for every act of removal.

This completion is tested against actual Path-stages rather than inferred from
the abstract meaning of the word.

## 7. Technical Vocabulary

**`Anāsrava-visaṃyoga-prāpti` — uncontaminated acquisition of disconnection**

The first condition. It distinguishes Path-grounded acquisition of separation
from mere worldly absence or suppression of an affliction.

**`Bhavāgra-vikalīkaraṇa` — rendering the summit of existence ineffective**

The second condition. `Bhavāgra` is the highest conditioned level; rendering
it ineffective marks counteractive reach to that summit, not simple ascent to
or residence in it.

**`Hetu-dvaya-samudghāta` — eradication of the two causes**

The third condition. The prose makes clear that the universal cause belonging
to the origin-seeing-abandonable class is one still-operative causal dimension
after seeing suffering alone. It does not locally enumerate both causes by
separate names, so their complete lexical identity remains open.

**`Sarvatraga-hetu` — universal cause**

The unremoved origin-class universal cause explains why suffering-
`anvayajñāna` has not yet reached the third condition. Its later abandonment
explains the grouping of suffering and origin in the first parijñā.

**`Dhātv-atikrama` / `dhātu-samatikrama` — transcendence of a realm**

The fourth condition for the relevant Knowing-fruit completion: completely
passing beyond a realm, not spatially relocating within it.

**`Pṛthagjana` — ordinary person**

An ordinary person's worldly abandonment lacks uncontaminated acquisition of
disconnection and the rendering-ineffective of bhavāgra; it therefore does
not receive the parijñā designation.

**`Ubhaya-saṃyoga-viyoga` — disconnection from both conjunctions**

A fifth cause proposed by other teachers (`apare`): through complete
dispassion toward an entire realm, one is also disconnected from another
affliction taking the abandoned type as its Support.

Vasubandhu accepts no independent fifth member because this feature is already
included under eradication of the two causes and transcendence of the realm.

## 8. Logical Determination

**What is still missing?** At Anvaya-Acceptance concerning suffering the
practitioner has an uncontaminated acquisition of disconnection. At
Anvaya-Knowing concerning suffering the summit too has been impaired. Yet a
universally ranging cause abandoned through Seeing origination still
operates. This is why 5.64 counted the first two classes together.

Others propose a fifth ground. The reply counts what it adds under uprooting
the two causes and passing beyond a Realm. The final count turns on whether
a proposed condition does independent work.

```nltk-sem
three : (Common(acquisition) & Common(summit) & Common(causes))
fourth : Additional(knowing,passage)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Common(acquisition) & Common(summit) & Common(causes)) & Additional(knowing,passage))

# THEORY complete
# EXPECT complete T
all x.(Common(x) -> Met(knowing_origin,x))

# THEORY premature
# EXPECT premature F
all x.(Common(x) -> Met(knowing_suffering,x))
```

```nltk-valuation
acquisition => acquisition
causes => causes
knowing => knowing
knowing_origin => knowing_origin
knowing_suffering => knowing_suffering
passage => passage
summit => summit
Common => {acquisition, summit, causes}
Additional => {(knowing,passage)}
Met => {(acceptance_suffering,acquisition), (knowing_suffering,acquisition), (knowing_suffering,summit), (knowing_origin,acquisition), (knowing_origin,summit), (knowing_origin,causes)}
```

## 9. Interpretive Note

**The verse answers a counting problem.** If parijñā is abandonment, why are
there nine rather than one for every abandoned factor? The answer is a
completion threshold: designation attaches only where the requisite
conditions coincide.

**The first parijñā's grouping is now explained.** VAK 5.64 stated that
suffering- and origin-seeing-abandonments form one parijñā but did not give
the reason. VAK 5.68 shows that after seeing suffering the origin-class
universal cause remains; only after its abandonment is the causal threshold
complete.

**The two causes remain lexically open.** The local prose establishes the
twofold structure and explicitly discusses one remaining universal cause, but
does not independently list two names. The edition preserves this evidential
limit.

**Distributed conditions, not four universal synonyms.** Acceptance-fruit
abandonments require the first three; Knowing-fruit completions also receive
the realm-transcendence ground where relevant. The four clauses answer
different aspects of completion.

**Attributed fifth condition.** Other teachers distinguish disconnection from
both conjunctions. Vasubandhu treats it as already covered, demonstrating
that acknowledging a phenomenon does not require adding a new taxonomic unit.

**Organon interpretation.** A later Dataset should distinguish abandonment
events from designation-licensing conditions:

```text
ParijñāQualification
    concernsAbandonment
    satisfiesCompletionCondition
    evaluatedAt PathStage
    hasDesignationStatus
    assertedBy SourceVoice
    supportedBy SourceSpan
```

This is a source-preserving validation model, not terminology attributed to
the kārikā or Bhāṣya.

## 10. OWL++ Seed

```text
Class: Abandonment
Class: ParijnaQualification
Class: CompletionCondition
Class: UncontaminatedDisconnectionAcquisition
    SubClassOf: CompletionCondition
Class: BhavagraRenderedIneffective
    SubClassOf: CompletionCondition
Class: TwoCauseEradication
    SubClassOf: CompletionCondition
Class: RealmTranscendence
    SubClassOf: CompletionCondition
Class: PathStage
Class: SourceVoice

ObjectProperty: concernsAbandonment
    Domain: ParijnaQualification
    Range: Abandonment

ObjectProperty: satisfiesCondition
    Domain: ParijnaQualification
    Range: CompletionCondition

ObjectProperty: evaluatedAt
    Domain: ParijnaQualification
    Range: PathStage

ObjectProperty: assertedBy
    Domain: DoctrinalAssertion
    Range: SourceVoice

Rule: KsantiFruitAbandonment(?x)
      AND HasUncontaminatedDisconnection(?x)
      AND BhavagraIsRenderedIneffective(?x)
      AND RelevantTwoCausesEradicated(?x)
    -> BearsDesignation(?x, Parijna)

Rule: JnanaFruitAbandonment(?x)
      AND FirstThreeConditionsSatisfied(?x)
      AND RealmCompletelyTranscended(?x)
    -> BearsDesignation(?x, Parijna)

AlternativeAssertion: BothConjunctionsDisconnected isIndependentCondition true
    assertedBy: OtherTeachers

Assertion: BothConjunctionsDisconnected isIndependentCondition false
    assertedBy: Vasubandhu
    groundedBy: {TwoCauseEradication, RealmTranscendence}

Constraint: Abandonment(?x)
    doesNotEntail BearsDesignation(?x, Parijna)

Constraint: TwoCauseEradication
    hasKnownCauseCount 2
    AND hasFullyResolvedCauseNames false

View: ParijnaCompletionThreshold
    Preserves: AbandonmentIdentity, CompletionCondition, PathStage,
               DesignationStatus, UnresolvedCauseIdentity,
               AttributedAlternative, SourceProvenance
```

The seed captures the exact result: `parijñā` is licensed by a completed
configuration of abandonment, not by abandonment in isolation.
