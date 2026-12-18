# VAK_4.41 — Ending Non-restraint and Intermediate Avijñapti

## 1. Sanskrit (Devanāgarī)

```sanskrit
असंवरः संवराप्तिमृत्युद्विव्यञ्जनोदयैः ।
वेगादानक्रियार्थायुर्मूलच्छेदैस्तु मध्यमा ॥ ४.४१ ॥
```

## 2. Sanskrit (IAST)

```iast
asaṃvaraḥ saṃvarāptimṛtyudvivyañjanodayaiḥ /
vegādānakriyārthāyurmūlacchedais tu madhyamā // 4.41 //
```



The second compound names six causes of loss. The Bhāṣya explains `artha`
by listing concrete `vastu` such as a shrine or net. Reading the purposive
determination realized in such a work as an Idea belongs to the Organon layer.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `asaṃvaraḥ` | nominative masculine singular | non-restraint |
| `saṃvarāpti` | compound member | acquisition of restraint |
| `mṛtyu` | compound member | death |
| `dvivyañjanodaya` | compound member | arising of both sexual characteristics |
| `-aiḥ` | instrumental plural ending | through these causes |
| `vega` | compound member | force, momentum, projected impulse |
| `ādāna` | compound member | taking up or undertaking |
| `kriyā` | compound member | activity, performance |
| `artha` | compound member | the relevant work or object (`vastu`) in the Bhāṣya; realized Idea in the Organon reading |
| `āyus` | compound member | lifespan |
| `mūla` | compound member | root; here wholesome root |
| `cchedaiḥ` | instrumental plural from `cheda` under sandhi | through severances |
| `tu` | contrastive particle | but; however |
| `madhyamā` | nominative feminine singular | the intermediate [avijñapti] |


**Word division (verse order).** `asaṃvaraḥ saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ / vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ tu madhyamā //`

**`saṃvarāpti`**

Non-restraint is cut off when the person undertakes prātimokṣa restraint or
acquires meditation-born restraint through samādhi. The Bhāṣya gives the
ground as:

```text
pratidvandva-balīyastva
    the opposing determination is stronger
```

**`mṛtyu` and `dvivyañjanodaya`**

Death removes the living support (`āśrayatyāga`). The arising of both sexual
characteristics disrupts the qualifying support (`āśrayavikopana`). These are
the same two support-relations distinguished in VAK 4.38.

**`madhyamā`**

The feminine adjective refers to avijñapti free from both comprehensive
restraint and comprehensive non-restraint:

```text
saṃvarāsaṃvaravinirmuktā avijñapti
```

“Intermediate” names a third class, not a weak mixture of the two standing
forms.

**The six severances**

The Bhāṣya expands the compact compound as:

```text
vega-ccheda
ādāna-tyāga
kriyā-viccheda
artha-viccheda
āyuś-ccheda
kuśalamūla-ccheda
```

The expressions are not six interchangeable synonyms. Each terminates a
different sustaining relation.

```text
# tokens: asaṃvaraḥ saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ tu madhyamā
```

## 4. Grammar

**Loss of non-restraint**

```text
asaṃvaraḥ
saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ
[tyajyate]
```

> Non-restraint is relinquished through acquisition of restraint, death, or
> the arising of both sexual characteristics.

The verb “is relinquished” is carried forward from the abandonment discussion.
The instrumental plural compound contains three causes.

**Loss of intermediate avijñapti**

```text
madhyamā [avijñaptiḥ] tu
vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ
[tyajyate]
```

> Intermediate avijñapti, however, is relinquished through severance of its
> force, undertaking, activity, sustaining work, lifespan, or root.

`Cheda` distributes across the compound, although `ādāna` is expressed in the
prose as relinquishment of the undertaking. The understood feminine
`avijñaptiḥ` explains `madhyamā`.

The two instrumental plurals distribute causes of relinquishment to two subjects. The feminine *madhyamā* resumes the remaining avijñapti of 4.37. Read severance across all six terms.

```nltk-fcfg
% start S
# tokens: asaṃvaraḥ saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ tu madhyamā
S[SEM=<(?nonrestraint & ?middle)>] -> NONRESTRAINT[SEM=?nonrestraint] MIDDLE[SEM=?middle]
NONRESTRAINT[SEM=<(LostBy(?nonrestraint,?restraint) & LostBy(?nonrestraint,?death) & LostBy(?nonrestraint,?dual_marks))>] -> STATUS[CASE=nom, NUM=sg, SEM=?nonrestraint] THREE[CASE=ins, NUM=pl, SEM=?restraint, SECOND=?death, THIRD=?dual_marks]
STATUS[CASE=nom, NUM=sg, SEM=<nonrestraint>] -> 'asaṃvaraḥ'
THREE[CASE=ins, NUM=pl, SEM=<restraint>, SECOND=<death>, THIRD=<dual_marks>] -> 'saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ'
MIDDLE[SEM=<(EndsWith(?middle,impulse) & EndsWith(?middle,pledge) & EndsWith(?middle,activity) & EndsWith(?middle,supporting_work) & EndsWith(?middle,life) & EndsWith(?middle,roots))>] -> SIX[CASE=ins, NUM=pl] TURN[FORM=particle] REMAINING[CASE=nom, NUM=sg, SEM=?middle]
SIX[CASE=ins, NUM=pl] -> 'vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ'
TURN[FORM=particle] -> 'tu'
REMAINING[CASE=nom, NUM=sg, SEM=<middle>] -> 'madhyamā'
```

```nltk-dep
'asaṃvaraḥ' -> 'saṃvara-āpti-mṛtyu-dvi-vyañjana-udayaiḥ' | 'madhyamā'
'madhyamā' -> 'vega-ādāna-kriyā-artha-āyus-mūla-cchedaiḥ' | 'tu'
```

## 5. Translation

### Literal Translation
> Non-restraint is relinquished through acquisition of restraint, death, or
> the arising of both sexual characteristics. The intermediate [avijñapti],
> however, is relinquished through severance of force, undertaking, activity,
> sustaining work, lifespan, or root.

### Bhāṣya-informed study translation

> Non-restraint is relinquished through acquisition of restraint, death, or
> the arising of both sexual characteristics. Intermediate avijñapti ceases
> when its force is cut off, its undertaking laid down, its activity stops,
> its sustaining work is lost, its bearer dies, or wholesome roots are severed.

## 6. Philosophical Translation

> Non-restraint is relinquished through acquisition of restraint, death, or the arising of both sexual characteristics. The intermediate [avijñapti], however, is relinquished through severance of force, undertaking, activity, sustaining work, lifespan, or root.

## 7. Technical Vocabulary

**The stronger contrary**

```text
non-restraint possessed
    + genuine restraint acquired
    → non-restraint cut off
```

The Bhāṣya describes the contrary as stronger. This is not the coexistence of
restraint with a particular grave offense discussed in VAK 4.39. Complete
non-restraint is a standing practical form, and acquisition of comprehensive
restraint displaces it.

**Mere inactivity is insufficient**

Even abandonment of weapons and nets with an intention not to act does not,
in the absence of restraint, cut off non-restraint.

The medical analogy is exact:

```text
avoid the cause of an established disease
    ≠ cure the established disease

stop the external occupation
    ≠ acquire the contrary form
```

Behavioral cessation and termination of an acquired standing determination
must remain distinct.

**Temporary upavāsa problem**

Suppose a bearer of non-restraint undertakes one-day upavāsa. When the
temporary restraint ends, the Bhāṣya asks whether non-restraint returns or
the person remains neither restrained nor non-restrained:

```text
one answer
    non-restraint returns because renunciation was not final

glowing-iron analogy
    seems also to favor return without a new act

vijñapti condition
    raises an obstacle to automatic reacquisition
```

The speaker assignment of the analogy and final condition is compressed. The
short exchange does not securely establish a settled second position.

**Projected force: `vega`**

Intermediate avijñapti may be projected by a force of serene confidence or
affliction:

```text
prasāda-vega
kleśa-vega
```

When the force is exhausted, the avijñapti ceases.

**Potter’s-wheel analogy**

```text
initial impulse
    → wheel continues moving

projected force exhausted
    → movement ceases
```

Persistence after the initiating moment does not require an independently
self-subsisting entity. It can be a conditioned continuation generated by the
initial force.

**Relinquishing undertaking**

The bearer may explicitly decide:

```text
alam samādānena
    “Enough of this undertaking.”
```

The project-specific avijñapti then ceases because the practical relation that
instituted it has been abandoned.

**Cessation of activity**

Where continuing performance sustains the avijñapti, failure to perform what
was undertaken cuts that continuity. This cause is distinct from verbal
relinquishment: the project may cease in practice without a formal statement.

**Severance of `artha`**

The Bhāṣya answers “which `artha`?” by naming concrete `vastu`:

```text
caitya
park or monastery
dwelling
bed or seat
mechanism
net
```

A meritorious construction or harmful device may continue to function as the
objective realization of an earlier practical Idea. Destruction of that
`vastu` removes the realized basis of the associated avijñapti.

The source identifies the work or object whose loss ends this avijñapti. The
Organon reads its purposive determination as an Idea embodied in that `vastu`.

**Life and wholesome root**

Death removes the bearer of intermediate avijñapti. Severance of wholesome
roots terminates wholesome intermediate avijñapti by destroying its causal
basis.

## 8. Logical Determination

**Two cessation logics**

```text
comprehensive non-restraint
    → terminated by stronger comprehensive contrary
    or loss/disruption of support

intermediate avijñapti
    → terminated by severance
    of its project-specific dependency
```

The distinction follows the different modes of persistence established in
VAK 4.37.

**Action stopped versus form removed**

```text
no current harmful action
    does not entail
no standing non-restraint
```

This prevents visible inactivity from being mistaken for ethical conversion.

**Six dependencies**

| Dependency | Loss condition |
|---|---|
| Projected force | exhaustion of momentum |
| Undertaking | explicit relinquishment |
| Activity | discontinuation of performance |
| Realized Idea | destruction of its enduring `vastu` |
| Life | death of bearer |
| Wholesome root | severance of causal support |

**The Idea's objective continuation**

The `artha` cases add a distinctive structure:

```text
initiating act ceases
    but its Idea continues objectively in the constructed `vastu`
    → associated avijñapti continues

realizing `vastu` destroyed
    → associated continuation ceases
```

Persistence may therefore be mediated through an Idea that has achieved an
enduring practical actuality, not only through an internal intention or
repeated bodily motion.

**The reacquisition question remains open**

The final `vijñapti` sentence presses a condition on reacquisition:

```text
temporary contrary ends
    does not by itself regenerate prior non-restraint

vijñapti
    is named as a condition of acquisition
```

The heated-iron analogy appears to press the other way. The witness leaves
their speaker alignment uncertain.

The Bhāṣya distinguishes laying down a pledge, stopping the practice, and loss of a sustaining thing such as a park. Each second argument of EndsWith names what ceases.

```nltk-sem
nonrestraint : LostBy(nonrestraint,restraint) & LostBy(nonrestraint,death) & LostBy(nonrestraint,dual_marks)
middle : EndsWith(middle,impulse) & EndsWith(middle,pledge) & EndsWith(middle,activity) & EndsWith(middle,supporting_work) & EndsWith(middle,life) & EndsWith(middle,roots)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(LostBy(nonrestraint,restraint) & LostBy(nonrestraint,death) & LostBy(nonrestraint,dual_marks)) & (EndsWith(middle,impulse) & EndsWith(middle,pledge) & EndsWith(middle,activity) & EndsWith(middle,supporting_work) & EndsWith(middle,life) & EndsWith(middle,roots))

# THEORY sustaining_thing
# EXPECT sustaining_thing T
Example(supporting_work,park) & Example(supporting_work,net)

# THEORY loss_of_work_is_renunciation
# EXPECT loss_of_work_is_renunciation F
EndsWith(middle,pledge) & (pledge = supporting_work)
```

```nltk-valuation
nonrestraint => nonrestraint_d
restraint => restraint_d
death => death_d
dual_marks => dual_marks_d
middle => middle_d
impulse => impulse_d
pledge => pledge_d
activity => activity_d
supporting_work => supporting_work_d
life => life_d
roots => roots_d
park => park_d
net => net_d
LostBy => {(nonrestraint_d,restraint_d), (nonrestraint_d,death_d), (nonrestraint_d,dual_marks_d)}
EndsWith => {(middle_d,impulse_d), (middle_d,pledge_d), (middle_d,activity_d), (middle_d,supporting_work_d), (middle_d,life_d), (middle_d,roots_d)}
Example => {(supporting_work_d,park_d), (supporting_work_d,net_d)}
```

## 9. Interpretive Note

**Translation note.** The superior strength of the contrary restraint and the sixfold prose
distribution are supplied by the Bhāṣya. It glosses `artha` through concrete
`vastu`; the practical Idea is an Organon determination of that relation.

**Stopping is not conversion**

VAK 4.41 gives a severe but lucid practical teaching. A harmful occupation is
not overcome merely by temporary inactivity:

```text
tools laid down
    action presently absent

restraint acquired
    practical orientation transformed
```

The first removes an occasion. The second generates the stronger contrary
determination capable of cutting the standing non-restraint.

**Persistence without a hidden substance**

The potter’s wheel gives a positive account of avijñapti persistence:

```text
initiating force
    → projected continuation
    → conditioned persistence
    → exhaustion
```

The continuation need not be visible at every moment, but neither is it a
transcendent entity placed behind events. Its duration is intelligible through
the force that projected it and the conditions that continue to sustain it.

**The Idea becomes objective**

The monastery and net examples show two ethical valences of the same logical
form:

```text
wholesome construction
    continues serving its field

harmful device
    continues performing its harmful function
```

An Idea can persist objectively in what action has made. Its realized `vastu`
becomes a continuing causal participant until destroyed.

**The middle is a genuine third determination**

Intermediate avijñapti is not halfway between virtue and vice. It is middle
with respect to systematic scope:

```text
not comprehensive restraint
not comprehensive non-restraint
but a real persistent form of a determinate practical Idea
```

This prevents the dyadic plane from being mistaken for an exhaustive list of
all karmic persistence.

This is the Organon contact. Strong contrary determination, the medical and
potter’s-wheel analogies, the anonymous upavāsa dispute, and the six
dependency severances belong to the Bhāṣya.

**Former Philosophical Translation.**
> A comprehensive harmful form and a project-specific persistent form do not
> cease by the same logic. Established non-restraint requires a stronger
> contrary determination; mere inactivity removes neither its acquired form
> nor its practical history. Intermediate avijñapti persists only while its
> particular causal complex remains operative—momentum, undertaking,
> performance, realized Idea, living bearer, and wholesome root. Its loss is
> therefore dependency-severance rather than conversion by a comprehensive
> opposite.

This distinction does not make non-restraint indestructible. Death and
transformation of its support remain independent causes of loss.

## 10. OWL++ Seed

```text
Class: Person
Class: NonRestraint
Class: Restraint
Class: PratimoksaRestraint
Class: DhyanaRestraint
Class: UpavasaRestraint
Class: IntermediateAvijnapti
Class: ProjectedForce
Class: Undertaking
Class: ContinuingActivity
Class: RealizedPracticalIdea
Class: RealizingVastu
Class: Lifespan
Class: WholesomeRoot
Class: Death
Class: SupportDisruption
Class: ContraryAcquisition

ObjectProperty: acquiredThrough
ObjectProperty: cutOffBy
ObjectProperty: strongerThan
ObjectProperty: dependsOn
ObjectProperty: relinquishes
ObjectProperty: sustains
ObjectProperty: destroyedBy

PratimoksaRestraint SubClassOf Restraint
DhyanaRestraint SubClassOf Restraint

Rule: StrongerContraryCutsNonRestraint
    NonRestraint(?n)
    and Restraint(?r)
    and strongerThan(?r, ?n)
    -> cutOffBy(?n, ?r)

Rule: ForceSustainsIntermediateAvijnapti
    IntermediateAvijnapti(?a)
    and ProjectedForce(?f)
    and dependsOn(?a, ?f)
    -> sustains(?f, ?a)

Rule: RealizedIdeaSustainsAvijnapti
    IntermediateAvijnapti(?a)
    and RealizedPracticalIdea(?i)
    and dependsOn(?a, ?i)
    -> sustains(?i, ?a)

Rule: DependencyDestructionEndsAvijnapti
    IntermediateAvijnapti(?a)
    and RealizedPracticalIdea(?i)
    and RealizingVastu(?v)
    and dependsOn(?i, ?v)
    and destroyedBy(?v, ?e)
    -> cutOffBy(?a, ?e)

Constraint: InactivityIsNotRestraint
    cessation of current harmful activity
    does not entail acquisition of Restraint
    or loss of NonRestraint

Constraint: OrganonArthaReading
    Bhāṣya glosses artha with concrete vastu
    Organon reads the purpose embodied in that vastu
    as RealizedPracticalIdea

Constraint: IntermediateIsThirdClass
    IntermediateAvijnapti
    is neither Restraint nor NonRestraint

Constraint: AutomaticReturnRemainsDisputed
    return of NonRestraint after UpavasaRestraint
    remains uncertain in the compressed anonymous exchange
```

The seed distinguishes conversion by a stronger contrary from cessation by
severance of a project-specific dependency.
