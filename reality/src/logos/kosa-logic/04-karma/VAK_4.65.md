# VAK_4.65 — Mental Bad Conduct Beyond Karma

## 1. Sanskrit (Devanāgarī)

```sanskrit
अशुभं कायकर्मादि मतं दुश्चरितत्रयम् ।
अकर्मापि त्वभिध्यादि मनोदुश्चरितं त्रिधा ॥ ४.६५ ॥
```

## 2. Sanskrit (IAST)

```iast
aśubhaṃ kāyakarmādi mataṃ duścaritatrayam /
akarmāpi tv abhidhyādi manoduścaritaṃ tridhā // 4.65 //
```

The second half explicitly includes three mental bad conducts that are not
karma in their own nature.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `aśubham` | nominative neuter singular | unwholesome |
| `kāya-karma-ādi` | nominative neuter singular compound | bodily karma and the remaining verbal and mental karmas |
| `matam` | nominative neuter singular past participle | held; considered |
| `duścarita-trayam` | nominative neuter singular compound | the threefold bad conduct |
| `akarma` | nominative neuter singular | not karma in the strict sense |
| `api tu` | concessive and contrastive particles | even though; but nevertheless |
| `abhidhyā-ādi` | compound | covetousness and the other two mental courses |
| `manaḥ-duścaritam` | nominative neuter singular compound | mental bad conduct |
| `tridhā` | adverb | threefold |

**The three mental bad conducts**

```text
abhidhyā
    covetousness

vyāpāda
    ill will or hostility

mithyādṛṣṭi
    false view
```

**`akarma`**

The term must remain strong. These three are not merely “not outward actions”;
the Bhāṣya says their own nature is not karma and that they are distinct from
`cetanā`.

**`duścarita`**

Bad conduct is a wider practical classification than karma. It includes both
strict unwholesome karma and certain kleśic mental determinations.

```text
# tokens: aśubham kāya-karma-ādi matam duścarita-trayam akarma api tu abhidhyā-ādi manaḥ-duścaritam tridhā
```

## 4. Grammar

**Threefold unwholesome conduct**

```text
aśubham kāya-karma
aśubham vāk-karma
aśubham manaḥ-karma

yathā-kramam
duścarita-trayam matam
```

> Unwholesome bodily, verbal, and mental karma are held to be the threefold bad
> conduct.

`Ādi` extends bodily karma through the verbal and mental members.

**Three non-karmic mental bad conducts**

```text
abhidhyā-ādi
akarma api tu
manaḥ-duścaritam
tridhā [bhavati]
```

> Covetousness and the other two, although not karma, nevertheless constitute
> threefold mental bad conduct.

The concessive `api` and contrastive `tu` emphasize that classification as bad
conduct does not entail classification as karma.

The opening *ādi* extends bodily karma to speech and mind. The second *ādi* begins
a different triad. *Akarma api* concedes membership in bad conduct even where the
definition of karma is unsatisfied.

```nltk-fcfg
% start S
# tokens: aśubham kāya-karma-ādi matam duścarita-trayam akarma api tu abhidhyā-ādi manaḥ-duścaritam tridhā
S[SEM=<(?conduct & ?addition)>] -> CONDUCT[SEM=?conduct] ADDITION[SEM=?addition]
CONDUCT[SEM=<(BadConduct(?body) & BadConduct(?speech) & BadConduct(?mental))>] -> QUALITY[CASE=nom, NUM=sg] ACTS[CASE=nom, NUM=sg, SEM=?body, SECOND=?speech, THIRD=?mental] HELD[CASE=nom, NUM=sg] BAD[CASE=nom, NUM=sg]
QUALITY[CASE=nom, NUM=sg] -> 'aśubham'
ACTS[CASE=nom, NUM=sg, SEM=<body>, SECOND=<speech>, THIRD=<mental>] -> 'kāya-karma-ādi'
HELD[CASE=nom, NUM=sg] -> 'matam'
BAD[CASE=nom, NUM=sg] -> 'duścarita-trayam'
ADDITION[SEM=<(Count(?mental_bad,?three) & BadConduct(?coveting) & BadConduct(?hostility) & BadConduct(?false_view) & -Action(?coveting) & -Action(?hostility) & -Action(?false_view))>] -> EXCLUSION[CASE=nom, NUM=sg] EVEN[FORM=particle] TURN[FORM=particle] MEMBERS[CASE=nom, NUM=sg, SEM=?coveting, SECOND=?hostility, THIRD=?false_view] MENTAL[CASE=nom, NUM=sg, SEM=?mental_bad] COUNT[FORM=adverb, SEM=?three]
EXCLUSION[CASE=nom, NUM=sg] -> 'akarma'
EVEN[FORM=particle] -> 'api'
TURN[FORM=particle] -> 'tu'
MEMBERS[CASE=nom, NUM=sg, SEM=<coveting>, SECOND=<hostility>, THIRD=<false_view>] -> 'abhidhyā-ādi'
MENTAL[CASE=nom, NUM=sg, SEM=<mental_bad>] -> 'manaḥ-duścaritam'
COUNT[FORM=adverb, SEM=<three>] -> 'tridhā'
```

```nltk-dep
'matam' -> 'aśubham' | 'kāya-karma-ādi' | 'duścarita-trayam' | 'manaḥ-duścaritam'
'manaḥ-duścaritam' -> 'akarma' | 'api' | 'tu' | 'abhidhyā-ādi' | 'tridhā'
```

## 5. Translation

### Literal Translation
> Unwholesome bodily karma and the rest are held to be the threefold bad
> conduct. But covetousness and the others, although not karma, constitute
> threefold mental bad conduct.

### Bhāṣya-informed study translation

> Unwholesome bodily action and the rest are held to be the three kinds of bad
> conduct. Yet mental bad conduct beginning with covetousness is threefold,
> even though it is not itself karma.

## 6. Philosophical Translation

> Unwholesome bodily karma and the rest are held to be the threefold bad conduct. But covetousness and the others, although not karma, constitute threefold mental bad conduct.

## 7. Technical Vocabulary

**Threefold bad conduct as karma**

```text
unwholesome bodily karma
    → bodily bad conduct

unwholesome verbal karma
    → verbal bad conduct

unwholesome mental karma
    → mental bad conduct
```

**Mental bad conduct beyond karma**

```text
abhidhyā
vyāpāda
mithyādṛṣṭi
    → mental bad conduct
    → kleśic determinations
    → not strict karma
```

**`cetanārthāntarabhūta`**

The Bhāṣya says the three are a distinct determination or Meaning from
`cetanā`:

```text
kleśic orientation
    ≠ volition
```

Here `artha` marks the determinate doctrinal content distinguishing the terms;
it should not be flattened into an external Object.

**Dārṣṭāntika position**

The Dārṣṭāntikas identify covetousness, ill will, and false view themselves as
mental karma, citing the `Saṃcetanīya-sūtra`.

**Category-collapse objection**

The reply is:

```text
if these kleśas themselves are karma
    → karma and kleśa become identical
```

The Vaibhāṣika account rejects that identity.

**Vaibhāṣika resolution**

```text
kleśa
    supplies the avenue or orientation

cetanā
    proceeds through that avenue

mental karma
    arises as volitional activity
```

The sūtra indicates volition by naming the kleśas through which it proceeds.

**Definition of bad conduct**

The Bhāṣya calls bodily, verbal, and mental conduct blameworthy because it has
an undesirable result. `Duścarita` is determined through its resultant
direction, not merely its outward form.

## 8. Logical Determination

**Overlapping but non-identical extensions**

```text
some BAD_CONDUCT is KARMA
some BAD_CONDUCT is KLEŚA

but

KARMA ≠ KLEŚA
```

Therefore:

```text
MENTAL_KARMA
    is properly contained within
MENTAL_BAD_CONDUCT
```

**Genetic mediation**

```text
KLEŚA(K)
    → provides avenue A

CETANĀ(C)
    → proceeds through A

KARMA
    → volitional activity generated through that mediation
```

Difference is preserved through relation.

**Two false reductions**

```text
wrong reduction 1
    kleśa = karma

wrong reduction 2
    kleśa and karma are externally unrelated

textual determination
    kleśa mediates the course of cetanā without becoming cetanā
```

**Conduct begins before completed action**

```text
mental orientation
    can already be duścarita
    before or apart from completed strict karma
```

The practical field is broader than the field of executed karmic acts.

The verse model follows the distinction from volition. The Bhāṣya also preserves a
dispute. A Dārṣṭāntika can call coveting mental karma where a Vaibhāṣika
understands the associated volition.

```nltk-sem
conduct : BadConduct(body) & BadConduct(speech) & BadConduct(mental)
addition : Count(mental_bad,three) & BadConduct(coveting) & BadConduct(hostility) & BadConduct(false_view) & -Action(coveting) & -Action(hostility) & -Action(false_view)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(BadConduct(body) & BadConduct(speech) & BadConduct(mental)) & (Count(mental_bad,three) & BadConduct(coveting) & BadConduct(hostility) & BadConduct(false_view) & -Action(coveting) & -Action(hostility) & -Action(false_view))

# THEORY voices
# EXPECT voices T
AttributesAction(darstantika,coveting) & AttributesAction(vaibhasika,volition)

# THEORY conduct_implies_action
# EXPECT conduct_implies_action F
all x.(BadConduct(x) -> Action(x))
```

```nltk-valuation
body => body_d
speech => speech_d
mental => mental_d
mental_bad => mental_bad_d
three => three_d
coveting => coveting_d
hostility => hostility_d
false_view => false_view_d
darstantika => darstantika_d
vaibhasika => vaibhasika_d
volition => volition_d
BadConduct => {body_d, speech_d, mental_d, coveting_d, hostility_d, false_view_d}
Count => {(mental_bad_d,three_d)}
Action => {body_d, speech_d, mental_d}
AttributesAction => {(darstantika_d,coveting_d), (vaibhasika_d,volition_d)}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya identifies the first three as unwholesome bodily, verbal, and
mental karma, each classified as the corresponding bad conduct. It adds that
covetousness, ill will, and false view are distinct in meaning from volition
and are not karma in their own nature. The Vaibhāṣika explanation is that
volition proceeds through these afflictive avenues; the sūtra indicates
volition through them without identifying affliction with karma.

The Dārṣṭāntika position, Vaibhāṣika resolution, and distinction from `cetanā`
are supplied by the Bhāṣya.

**Kleśa as a volitional avenue, not karma**

The Bhāṣya supports a mediated relation, not an identity:

```text
kleśa
    configures the afflictive avenue

volition (cetanā)
    actualizes activity through that avenue

karma
    is the resulting strict volitional determination
```

The Kośa keeps the affliction distinct from volition and karma.

**Status of Rational Karma**

“Rational Karma” remains useful as our higher architectural designation for
the rational Ground governing practical genesis. In Vasubandhu's strict local
taxonomy, however:

```text
mithyādṛṣṭi
    = kleśa and mental bad conduct
    ≠ karma in its own nature
```

The project term must therefore not be inserted into the primary textual layer.

**Emergent Meaning in the DharmaChakra**

Our `[[Dhātu:Indriya] [Loka:Karma]]` reading makes the distinction in this
verse methodologically consequential. The prior determinations of Dharma's
kinds and operative faculties, together with the world's field of action,
give “karma” its place in the system. Here the Bhāṣya tests that Meaning:
an afflictive mental orientation can be bad conduct without being the
volition that counts as karma in the Vaibhāṣika account. This is an
Organon determination, not an additional claim of the 4.65 Kārikā.

**Testing the false-view hypothesis**

The verse supports the project-level claim that false view becomes practically
effective by configuring volition, but it also demands a mediation:

```text
false view
    → avenue of cetanā
    → mental karma
```

This is more precise than calling false view itself karma.

**Preparation for karmapatha**

Because conduct is broader than karma, a karmapatha cannot be defined simply
as one more subtype of karmic substance. It is a course through which practical
determination proceeds. VAK 4.66 selects ten such paths.

This is the Organon contact. The school dispute, categorical objection,
scriptural resolution, and undesirable-result definition belong to the Bhāṣya;
Rational Karma is project synthesis.

**Former Philosophical Translation.**
> Bad conduct has a broader extension than strict karma. Covetousness, hostility,
> and false view already constitute bad mental conduct because they configure
> the avenue through which volition proceeds, yet they are not themselves
> volition or karma. The affliction is neither identical with the act nor
> externally unrelated to it: it shapes the practical direction through which
> volition becomes karmic activity. Affliction, volition, and action remain
> distinct within this mediated relation.

False view is consequently practical deformation without being redescribed as
strict karma in Vasubandhu's taxonomy.

## 10. OWL++ Seed

```text
Class: Conduct
Class: BadConduct
Class: BodilyBadConduct
Class: VerbalBadConduct
Class: MentalBadConduct
Class: Karma
Class: BodilyKarma
Class: VerbalKarma
Class: MentalKarma
Class: Volition
Class: Affliction
Class: Covetousness
Class: IllWill
Class: FalseView
Class: UndesirableResult
Class: DarshtantikaPosition
Class: VaibhasikaPosition
Class: AfflictiveAvenue

ObjectProperty: classifiedAsConduct
ObjectProperty: distinctFrom
ObjectProperty: proceedsThrough
ObjectProperty: providesAvenue
ObjectProperty: hasResult
ObjectProperty: attributedTo

BadConduct SubClassOf Conduct
BodilyBadConduct SubClassOf BadConduct
VerbalBadConduct SubClassOf BadConduct
MentalBadConduct SubClassOf BadConduct
BodilyKarma SubClassOf Karma
VerbalKarma SubClassOf Karma
MentalKarma SubClassOf Karma
Covetousness SubClassOf Affliction
IllWill SubClassOf Affliction
FalseView SubClassOf Affliction
Covetousness SubClassOf MentalBadConduct
IllWill SubClassOf MentalBadConduct
FalseView SubClassOf MentalBadConduct

Rule: AfflictionProvidesAvenueForVolition
    Affliction(?a)
    and providesAvenue(?a, ?p)
    and AfflictiveAvenue(?p)
    and Volition(?c)
    and proceedsThrough(?c, ?p)
    -> MentalKarma(?c)

Rule: UndesirableResultGroundsBadConductDesignation
    Conduct(?c)
    and hasResult(?c, UndesirableResult)
    -> BadConduct(?c)

Constraint: KarmaAndAfflictionRemainDistinct
    Karma
    is not identical with Affliction

Constraint: MentalBadConductIsBroaderThanMentalKarma
    Covetousness IllWill and FalseView
    are MentalBadConduct
    but not Karma in their own nature

Constraint: ScripturalIndicationDoesNotEntailIdentity
    sūtra naming Affliction as mental action
    may indicate Volition proceeding through that Affliction
```

The seed represents kleśa as the mediating avenue of volition while preserving
the categorical distinction between affliction, karma, and bad conduct.
