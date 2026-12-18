# VAK_4.25 — Manifestation and Non-Manifestation Come Apart

## 1. Sanskrit (Devanāgarī)

```sanskrit
विज्ञप्त्यैवान्वितः कुर्वन् मध्यस्थो मृदुचेतनः ।
त्यक्तानुत्पन्नविज्ञप्तिरविज्ञप्त्यार्यपुद्गलः ॥ ४.२५ ॥
```

## 2. Sanskrit (IAST)

```iast
vijñaptyaivānvitaḥ kurvan madhyastho mṛducetanaḥ /
tyaktānutpannavijñaptir avijñapty āryapudgalaḥ // 4.25 //
```



The verse gives the two crossed cases announced by the Bhāṣya’s
`catuṣkoṭika`: vijñapti without avijñapti, then avijñapti without vijñapti.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vijñaptyā` | instrumental feminine singular | with disclosure |
| `eva` | restrictive particle | only; precisely |
| `anvitaḥ` | nominative masculine singular | endowed with; possessed of |
| `kurvan` | nominative masculine singular present participle | acting; while performing |
| `madhyasthaḥ` | nominative masculine singular | one established in neither restraint nor non-restraint |
| `mṛducetanaḥ` | nominative masculine singular compound | one whose intention is weak |
| `tyakta` | compound member, past passive participle | abandoned; relinquished |
| `anutpanna` | compound member, past passive participle with privative prefix | not arisen; not yet produced |
| `vijñaptiḥ` | compound-final feminine noun | whose vijñapti is abandoned or unarisen |
| `avijñaptyā` | instrumental feminine singular | with non-disclosing continuity |
| `āryapudgalaḥ` | nominative masculine singular | noble person |


**Word division (verse order).** `vijñaptyā eva anvitaḥ kurvan madhyasthaḥ mṛdu-cetanaḥ / tyakta-anutpanna-vijñaptiḥ avijñaptyā ārya-pudgalaḥ //`

**`mṛducetanā`**

```text
mṛdu
    weak
    mild
    lacking force

cetanā
    volition
    action-directing determination
```

The weakness belongs to the volitional determination. The act can become
manifest without acquiring sufficient force to establish avijñapti.

**Restrictive `eva`**

`Eva` is essential:

```text
vijñaptyā eva
    with vijñapti only
    not with avijñapti
```

The verse is not merely emphasizing disclosure; it excludes the other mode
of possession in this case.

**`tyaktānutpannavijñapti`**

The compound joins two alternatives:

```text
tyakta-vijñapti
    vijñapti has been abandoned

anutpanna-vijñapti
    vijñapti has not yet arisen
```

The Bhāṣya locates the latter case after transition into another birth.

```text
# tokens: vijñaptyā eva anvitaḥ kurvan madhyasthaḥ mṛdu-cetanaḥ tyakta-anutpanna-vijñaptiḥ avijñaptyā ārya-pudgalaḥ
```

## 4. Grammar

**First crossed case**

```text
madhyasthaḥ mṛdu-cetanaḥ
kurvan
vijñaptyā eva anvitaḥ
```

> A weakly intending middle-position person, while acting, is endowed with
> vijñapti alone.

The Bhāṣya supplies the excluded predicate: not endowed with avijñapti. The
action may be wholesome or unwholesome.

**Second crossed case**

```text
tyakta-anutpanna-vijñaptiḥ
ārya-pudgalaḥ
avijñaptyā [eva anvitaḥ]
```

> A noble person whose vijñapti has been abandoned or has not arisen is
> endowed with avijñapti [alone].

The possession-predicate is carried forward elliptically. The Bhāṣya makes the
exclusion explicit: avijñapti but not vijñapti.

**Scope of the noble-person alternatives**

The Bhāṣya specifies:

```text
after transition into another birth
    the relevant vijñapti has not yet arisen

or

the relevant vijñapti
    has subsequently been abandoned
```

In either circumstance the noble person remains endowed with avijñapti.

The instrumental and *eva* delimit the first possession. The second instrumental supplies its converse. The prose opens a four-cornered question and explicitly describes the two asymmetric cases.

```nltk-fcfg
% start S
# tokens: vijñaptyā eva anvitaḥ kurvan madhyasthaḥ mṛdu-cetanaḥ tyakta-anutpanna-vijñaptiḥ avijñaptyā ārya-pudgalaḥ
S[SEM=<(?disclosure & ?continuity)>] -> DISCLOSURE[SEM=?disclosure] CONTINUITY[SEM=?continuity]
DISCLOSURE[SEM=<(Has(?weak_case,?disclosure) & -Has(?weak_case,continuity))>] -> MANIFEST[CASE=ins, NUM=sg, SEM=?disclosure] ONLY[FORM=particle] HOLDS[CASE=nom, NUM=sg] ACTING[CASE=nom, NUM=sg] NEITHER[CASE=nom, NUM=sg] WEAK[CASE=nom, NUM=sg, SEM=?weak_case]
MANIFEST[CASE=ins, NUM=sg, SEM=<disclosure>] -> 'vijñaptyā'
ONLY[FORM=particle] -> 'eva'
HOLDS[CASE=nom, NUM=sg] -> 'anvitaḥ'
ACTING[CASE=nom, NUM=sg] -> 'kurvan'
NEITHER[CASE=nom, NUM=sg] -> 'madhyasthaḥ'
WEAK[CASE=nom, NUM=sg, SEM=<weak_case>] -> 'mṛdu-cetanaḥ'
CONTINUITY[SEM=<(Has(?noble_case,?continuity) & -Has(?noble_case,disclosure))>] -> ABSENT[CASE=nom, NUM=sg] UNMANIFEST[CASE=ins, NUM=sg, SEM=?continuity] NOBLE[CASE=nom, NUM=sg, SEM=?noble_case]
ABSENT[CASE=nom, NUM=sg] -> 'tyakta-anutpanna-vijñaptiḥ'
UNMANIFEST[CASE=ins, NUM=sg, SEM=<continuity>] -> 'avijñaptyā'
NOBLE[CASE=nom, NUM=sg, SEM=<noble_case>] -> 'ārya-pudgalaḥ'
```

```nltk-dep
'anvitaḥ' -> 'vijñaptyā' | 'eva' | 'kurvan' | 'madhyasthaḥ' | 'mṛdu-cetanaḥ' | 'ārya-pudgalaḥ'
'ārya-pudgalaḥ' -> 'tyakta-anutpanna-vijñaptiḥ' | 'avijñaptyā'
```

## 5. Translation

### Literal Translation
> A person established in neither restraint nor non-restraint, acting with
> weak intention, is endowed only with disclosure. A noble person whose
> disclosure has been abandoned or has not arisen is endowed with
> non-disclosing continuity.

### Bhāṣya-informed study translation

> A person established in neither restraint nor non-restraint, acting with
> weak intention, is endowed with disclosure alone. A noble person whose
> disclosure is relinquished or has not arisen is endowed with non-disclosing
> continuity alone.

## 6. Philosophical Translation

> A person established in neither restraint nor non-restraint, acting with weak intention, is endowed only with disclosure. A noble person whose disclosure has been abandoned or has not arisen is endowed with non-disclosing continuity.

## 7. Technical Vocabulary

**The middle-position agent**

The `madhyastha` possesses neither the comprehensive restraint system nor the
comprehensive non-restraint system. A particular act can therefore remain an
episode rather than establishing either standing form.

**Weak intention and disclosure**

```text
weak cetanā
    → action is bodily or verbally manifest
    → vijñapti is possessed
    → avijñapti need not arise
```

The sensible occurrence of action does not by itself prove the acquisition of
a persistent practical determination.

**Indeterminate action and the exception**

The Bhāṣya says the absence of avijñapti is still more evident for
indeterminate action, with an exception expressed as
`anyatraupadhikapuṇyakriyāvastukarmapathebhyaḥ`. The Sanskrit runs the
terms together. The 4.04 Bhāṣya treats material bases of meritorious
action and action-courses as separate cases in its argument for
avijñapti, which supports reading two exception classes here. Their
precise scope in this sentence remains open.

**Noble avijñapti without vijñapti**

The noble person’s avijñapti is the uncontaminated restraint associated with
the Path. Its possession is not conditional upon a simultaneous bodily or
verbal expression.

**`janmāntaraparivṛtti`**

```text
janmāntara
    another birth

parivṛtti
    transition; turning into
```

The continuum can enter another birth already possessing noble avijñapti,
before a new corresponding vijñapti has arisen there.

**Closure of the possession analysis**

After these cases, Vasubandhu declares the arrangement of possession of
vijñapti and avijñapti for restraint bearers, non-restraint bearers, and the
middle position complete. The next topic is how the restraints are acquired.

## 8. Logical Determination

**First independence relation**

```text
vijñapti
    does not entail
avijñapti
```

The weakly intending middle-position person is the witness.

**Reverse independence relation**

```text
avijñapti
    does not entail
presently possessed vijñapti
```

The noble person with abandoned or unarisen vijñapti is the witness.

**The catuṣkoṭika frame**

The four formal possibilities are:

```text
1. vijñapti without avijñapti
2. avijñapti without vijñapti
3. both vijñapti and avijñapti
4. neither vijñapti nor avijñapti
```

VAK 4.25 states the first two crossed cases because the preceding analysis has
already supplied the wider possession arrangement. This formal completion is
a reconstruction of the announced four-cornered question, not four clauses
contained in the kārikā.

**Cetanā mediates without replacing the dyad**

```text
cetanā
    determines the force and direction of action

vijñapti
    determines actual disclosure

avijñapti
    determines continuing non-manifest possession
```

Weak cetanā explains one separation-case. It does not make vijñapti and
avijñapti mere names for volitional strength.

The first example excludes material bases of merit and action-courses. In the second, disclosure was relinquished or has yet to arise. Neither converse follows. The two remaining corners are outside this sample.

```nltk-sem
disclosure : Has(weak_case,disclosure) & -Has(weak_case,continuity)
continuity : Has(noble_case,continuity) & -Has(noble_case,disclosure)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Has(weak_case,disclosure) & -Has(weak_case,continuity)) & (Has(noble_case,continuity) & -Has(noble_case,disclosure))

# THEORY qualifications
# EXPECT qualifications T
Middle(weak_case) & Weak(weak_case) & Noble(noble_case) & Relinquished(noble_case)

# THEORY disclosure_suffices
# EXPECT disclosure_suffices F
all x.(Has(x,disclosure) -> Has(x,continuity))

# THEORY disclosure_required
# EXPECT disclosure_required F
all x.(Has(x,continuity) -> Has(x,disclosure))
```

```nltk-valuation
weak_case => weak_case_d
disclosure => disclosure_d
noble_case => noble_case_d
continuity => continuity_d
Has => {(weak_case_d,disclosure_d), (noble_case_d,continuity_d)}
Middle => {weak_case_d}
Weak => {weak_case_d}
Noble => {noble_case_d}
Relinquished => {noble_case_d}
```

## 9. Interpretive Note

**Translation note.** The ethical range of the first action, the new-birth setting, and both explicit
exclusions are supplied by the Bhāṣya.

**Reciprocation is stronger than inseparability**

This verse gives the dialectical Wheel an exact test. If vijñapti and
avijñapti were merely two inseparable properties of every bodily and verbal
act, neither crossed case could occur. Yet the Kośa explicitly establishes:

```text
vijñapti without avijñapti
avijñapti without vijñapti
```

Their reciprocity is therefore semantic and functional, not the requirement
that both be instantiated at every moment. Each term can be understood through
the other while remaining capable of independent possession.

**The Wheel permits passage in both directions**

```text
vijñapti → avijñapti
    when disclosure institutes persistent determination

vijñapti ↛ avijñapti
    when weak intention leaves the act at disclosure

avijñapti → vijñapti
    when persistent determination becomes expressed again

avijñapti without current vijñapti
    when the determination persists without expression
```

The Wheel is not a machine forcing every transition. It is the semantic plane
on which the possible relations between the two Aspects are articulated.

**Cetanā is the determining mediation**

Karma first divided into volition and action produced from volition. The
present verse returns that original determination to the vijñapti-avijñapti
dyad. The strength of cetanā helps determine whether a manifest episode
institutes a continuing practical form.

```text
Karma as Concept
    → cetanā, determining activity
    → vijñapti, manifest actuality
    → avijñapti, persistent efficacy
```

But the sequence must remain reciprocal. Persistent form can return into new
disclosure, and current disclosure can either generate or fail to
generate persistent form. Karma is the Concept holding these differentiated
relations together.

**A practical act is not exhausted by appearance**

The weak-intention case proves that appearance alone does not establish
persistence. The noble-person case proves that absence of present appearance
does not establish absence of practical form. Together they defeat both
reductions:

```text
what appears is not necessarily all that persists

what persists is not necessarily presently apparent
```

This is the positive value of the dyadic analysis. It does not install a
transcendent hidden object behind appearance; it distinguishes the conditions
of manifest occurrence from those of continuing karmic attribution.

This is an Organon reconstruction. Vasubandhu explicitly establishes the two
crossed possession-cases and closes the local arrangement of vijñapti and
avijñapti.

**Former Philosophical Translation.**
> Manifestation and non-manifest karmic determination can be separated in
> either direction. Weak volition may produce an actual bodily or verbal
> disclosure without instituting a continuing avijñapti. Conversely, the
> noble Path’s non-manifest restraint can remain possessed when no
> corresponding disclosure is presently possessed—whether because it has
> not yet arisen in the new birth or because it has been relinquished.

The verse establishes distinct possession-relations. It does not reduce
avijñapti to volition or claim that all strong volition necessarily produces
the same kind of avijñapti.

## 10. OWL++ Seed

```text
Class: Karma
Class: Cetana
Class: WeakCetana
Class: Vijnapti
Class: Avijnapti
Class: ManifestAction
Class: NonManifestAction
Class: MiddlePositionPerson
Class: NoblePerson
Class: WholesomeAction
Class: UnwholesomeAction
Class: IndeterminateAction
Class: NewBirthTransition
Class: AbandonedVijnapti
Class: UnarisenVijnapti
Class: PossessionRelation

ObjectProperty: endowedWith
ObjectProperty: actsWith
ObjectProperty: produces
ObjectProperty: persistsWithout
ObjectProperty: transitionedThrough
ObjectProperty: hasManifestStatus
ObjectProperty: hasNonManifestStatus

WeakCetana SubClassOf Cetana
Vijnapti SubClassOf ManifestAction
Avijnapti SubClassOf NonManifestAction

Rule: VijnaptiWithoutAvijnapti
    MiddlePositionPerson(?p)
    and WeakCetana(?c)
    and actsWith(?p, ?c)
    and produces(?p, Vijnapti)
    -> endowedWith(?p, Vijnapti)
    and not endowedWith(?p, Avijnapti)

Rule: AvijnaptiWithoutVijnapti
    NoblePerson(?p)
    and endowedWith(?p, Avijnapti)
    and hasManifestStatus(?p, AbandonedVijnapti)
    -> not endowedWith(?p, Vijnapti)

Rule: AvijnaptiBeforeNewBirthVijnapti
    NoblePerson(?p)
    and transitionedThrough(?p, NewBirthTransition)
    and hasManifestStatus(?p, UnarisenVijnapti)
    -> endowedWith(?p, Avijnapti)
    and not endowedWith(?p, Vijnapti)

Constraint: NoMutualEntailment
    Vijnapti does not universally entail Avijnapti
    Avijnapti does not universally entail present Vijnapti

Constraint: ReciprocationDoesNotMeanCoInstantiation
    semantic reciprocation of Vijnapti and Avijnapti
    does not require both to be possessed in every case

Constraint: WeakCetanaIsASeparationCondition
    WeakCetana explains the first crossed case
    but does not reduce Avijnapti to Cetana
```

The formal seed represents the two explicit crossed cases and preserves the
difference between reciprocal intelligibility and necessary simultaneous
possession.
