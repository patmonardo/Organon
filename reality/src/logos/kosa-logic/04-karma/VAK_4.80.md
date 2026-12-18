# VAK_4.80 — Reconnection of the Wholesome Roots

## 1. Sanskrit (Devanāgarī)

```sanskrit
छिनत्ति स्त्री पुमान् दृष्टिचरितः सोऽसमन्वयः ।
संधिः काङ्क्षास्तिदृष्टिभ्यां नेहानन्तर्यकारिणः ॥ ४.८० ॥
```

## 2. Sanskrit (IAST)

```iast
chinatti strī pumān dṛṣṭi-caritaḥ so 'samanvayaḥ /
saṃdhiḥ kāṅkṣāsti-dṛṣṭibhyāṃ nehānantarya-kāriṇaḥ // 4.80 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `chinatti` | third-person singular present of `√chid` | severs; cuts off |
| `strī` | nominative feminine singular | a woman |
| `pumān` | nominative masculine singular | a man |
| `dṛṣṭi-caritaḥ` | nominative masculine singular compound | one whose disposition is governed by view |
| `saḥ` | nominative masculine singular pronoun | that severance; the state just described |
| `a-samanvayaḥ` | nominative masculine singular | non-endowment; non-possession |
| `saṃdhiḥ` | nominative masculine singular | reconnection; restoration of continuity |
| `kāṅkṣā` | compound member | doubt |
| `asti-dṛṣṭi` | compound member | the view that karmic ground and result exist |
| `-bhyām` | instrumental dual ending | through either of the two |
| `na iha` | negation plus locative adverb | not here; not in this present life |
| `ānantarya-kāriṇaḥ` | genitive masculine singular compound | for one who has committed an immediate-retribution action |

**The referent of `saḥ`**

The Bhāṣya asks for the intrinsic character of root-severance and answers
`so 'samanvayaḥ`: that severance is non-endowment. The clause defines the
state of severance, rather than merely describing the person as absent from
the roots.

```text
# tokens: chinatti strī pumān dṛṣṭi-caritaḥ saḥ a-samanvayaḥ saṃdhiḥ kāṅkṣā-asti-dṛṣṭibhyām na iha ānantarya-kāriṇaḥ
```

## 4. Grammar

**Who severs the roots**

```text
strī [vā]
pumān [vā]
    dṛṣṭi-caritaḥ
    [kuśala-mūlāni] chinatti
```

> A woman or a man whose disposition is governed by view severs the wholesome
> roots.

The object `kuśala-mūlāni` carries forward from VAK 4.79. The Bhāṣya records
and rejects a transmitted restriction denying this capacity to women.

**Definition of severance**

```text
saḥ [mūla-cchedaḥ]
    a-samanvayaḥ [bhavati]
```

> That severance is non-endowment.

The technical prose expands this through cessation of renewed `prāpti` and
arising of `aprāpti`.

**Conditions of reconnection**

```text
kāṅkṣayā
asti-dṛṣṭyā vā
    saṃdhiḥ [bhavati]
```

> Reconnection occurs through doubt or through the view that karmic ground
> and result exist.

The instrumental dual coordinates two alternative conditions. The Bhāṣya
glosses `asti-dṛṣṭi` as `samyagdṛṣṭi`, right view concerning karmic ground and
result.

**The present-life exception**

```text
ānantarya-kāriṇaḥ
    iha [saṃdhiḥ]
    na [bhavati]
```

> For one who has committed an immediate-retribution action, reconnection does
> not occur here in the present life.

`Na iha` restricts time; it does not deny every future reconnection.

Take *dṛṣṭi-caritaḥ* with both persons. *Saḥ* resumes severance. The instrumental
dual gives two ways to reconnect. Keep *iha* inside the final negation.

```nltk-fcfg
% start S
# tokens: chinatti strī pumān dṛṣṭi-caritaḥ saḥ a-samanvayaḥ saṃdhiḥ kāṅkṣā-asti-dṛṣṭibhyām na iha ānantarya-kāriṇaḥ
S[SEM=<(?agent & ?loss & ?return & ?limit)>] -> AGENT[SEM=?agent] LOSS[SEM=?loss] RETURN[SEM=?return] LIMIT[SEM=?limit]
AGENT[SEM=<(CanSever(?woman,?view_led) & CanSever(?man,?view_led))>] -> CUTS[FORM=finite] WOMAN[CASE=nom, NUM=sg, SEM=?woman] MAN[CASE=nom, NUM=sg, SEM=?man] DISPOSITION[CASE=nom, NUM=sg, SEM=?view_led]
CUTS[FORM=finite] -> 'chinatti'
WOMAN[CASE=nom, NUM=sg, SEM=<woman>] -> 'strī'
MAN[CASE=nom, NUM=sg, SEM=<man>] -> 'pumān'
DISPOSITION[CASE=nom, NUM=sg, SEM=<view_led>] -> 'dṛṣṭi-caritaḥ'
LOSS[SEM=<(DefinedAs(?severance,?nonendowment))>] -> RESUME[CASE=nom, NUM=sg, SEM=?severance] STATUS[CASE=nom, NUM=sg, SEM=?nonendowment]
RESUME[CASE=nom, NUM=sg, SEM=<severance>] -> 'saḥ'
STATUS[CASE=nom, NUM=sg, SEM=<nonendowment>] -> 'a-samanvayaḥ'
RETURN[SEM=<(Means(?reconnection,?doubt) & Means(?reconnection,?affirmation))>] -> RECONNECTION[CASE=nom, NUM=sg, SEM=?reconnection] MEANS[CASE=ins, NUM=dual, SEM=?doubt, SECOND=?affirmation]
RECONNECTION[CASE=nom, NUM=sg, SEM=<reconnection>] -> 'saṃdhiḥ'
MEANS[CASE=ins, NUM=dual, SEM=<doubt>, SECOND=<affirmation>] -> 'kāṅkṣā-asti-dṛṣṭibhyām'
LIMIT[SEM=<(-Reconnects(?immediate_agent,?this_life))>] -> NEG[FORM=particle] HERE[FORM=adverb, SEM=?this_life] PERSON[CASE=gen, NUM=sg, SEM=?immediate_agent]
NEG[FORM=particle] -> 'na'
HERE[FORM=adverb, SEM=<this_life>] -> 'iha'
PERSON[CASE=gen, NUM=sg, SEM=<immediate_agent>] -> 'ānantarya-kāriṇaḥ'
```

```nltk-dep
'chinatti' -> 'strī' | 'pumān' | 'dṛṣṭi-caritaḥ' | 'a-samanvayaḥ' | 'saṃdhiḥ' | 'iha'
'a-samanvayaḥ' -> 'saḥ'
'saṃdhiḥ' -> 'kāṅkṣā-asti-dṛṣṭibhyām'
'iha' -> 'na' | 'ānantarya-kāriṇaḥ'
```

## 5. Translation

### Literal Translation
> A woman or a man governed by view severs [those roots]; that [severance]
> is non-endowment. Reconnection is through doubt or the view that there is
> [karmic ground and result], but not here for one who has committed an
> immediate-retribution action.

### Bhāṣya-informed study translation

> A woman or a man whose disposition is governed by view severs them; that
> severance is non-endowment. Reconnection occurs through doubt or the view
> that karmic ground and result exist, but not here for one who has committed
> an immediate-retribution action.

## 6. Philosophical Translation

> A woman or a man whose disposition is governed by view severs them; that severance is non-endowment. Reconnection occurs through doubt or the view that karmic ground and result exist, but not here for one who has committed an immediate-retribution action.

## 7. Technical Vocabulary

**`Dṛṣṭi-carita` — opinionist (view-governed)**

“Opinionist” names a person whose disposition is governed by a settled view;
it does not mean a rationalist or a person guided by reason. The
Bhāṣya attributes its capacity for severance to a firm and deeply established
unwholesome orientation (`dṛḍha-gūḍha-pāpāśaya`).

**`Tṛṣṇā-carita` — governed by craving**

The contrasted type. Craving may be intense but its orientation is unstable
(`calāśaya`), so it does not complete the severance described here.

**The gender dispute**

The Kārikā explicitly states `strī pumān`, woman and man. The Bhāṣya records
an alternative denying severance to women on an alleged weakness of desire,
energy, and discriminative capacity, then answers that this would contradict
an established doctrinal statement concerning the Female Faculty. The
study preserves the verse's inclusive statement and attributes the
rejected restriction historically.

**`Asamanvaya` / `asamanvāgama` — non-endowment**

The intrinsic state of root-severance. The continuum no longer stands in the
operative possession-relation to the wholesome roots.

**`Prāpti` — acquisition or endowment relation**

In the Vaibhāṣika account, wholesome-root `prāpti` no longer arises when the
roots are severed. Its renewed arising defines reconnection.

**`Aprāpti` — non-acquisition relation**

Arises when the wholesome roots have been severed. Together with the failure
of `prāpti` to recur, it constitutes non-endowment.

**`Saṃdhi` / `pratisaṃdhi` — reconnection**

Restoration of the endowment relation through renewed `prāpti`. It is not
creation of new eternal entities.

**`Kāṅkṣā` / `vicikitsā` — doubt**

Doubt concerning karmic ground and result. Although doubt is not right
knowledge, here it has a positive transitional role relative to fixed
nihilistic certainty.

**`Asti-dṛṣṭi` — affirmative or right view**

The view that karmic ground and result exist. The Bhāṣya expressly gives
`samyagdṛṣṭi`, right view, as its meaning.

**`Saṃmukhībhāva` — manifestation**

Actual coming into presence or operation. All grades reconnect together, but
their manifestation occurs successively, like the gradual return of strength
after illness.

**`Ānantarya-kārin` — immediate-retribution actor**

One who has completed an action whose result follows without an intervening
birth. Present-life reconnection is blocked; the Bhāṣya places restoration at
death or arising into the next existence according to the relevant causal
pattern.

## 8. Logical Determination

**Who can sever**

```text
human continuum
    + fixed view-governed disposition
    + fully intensified false view
        → capable of root-severance

craving-governed unstable disposition
        → does not complete root-severance
```

The decisive variable is governing practical disposition, not sex.

**Severance as change of relation**

```text
prāpti of wholesome roots ceases to recur
    + aprāpti arises
        → asamanvaya
        → roots called severed
```

Thus:

```text
root-severance
    ≠ substance annihilation

root-severance
    = transition from endowment to non-endowment
```

**The first mediation of recovery**

Let `P` be “karmic ground and result exist.”

```text
fixed false view
    settles not-P

doubt
    unsettles not-P
    and reopens P as possible

right view
    affirms P
```

Doubt is not thereby wholesome wisdom in general; its local genetic function
is to break the closure of completed denial.

**Reconnection and manifestation are asymmetric**

```text
SEVERANCE
    nine grades removed successively

RECONNECTION
    all nine grades reconnect simultaneously

MANIFESTATION
    wholesome activity returns successively
```

Possession of capacity and active exercise of capacity must remain distinct.

**Present recovery and fixed consequence**

```text
ordinary root-severer
    may reconnect in the present life

ānantarya-kārin
    cannot reconnect in the present life
    but reconnects at death or subsequent arising
```

Corrected orientation does not automatically reverse all consequences already
determined by completed action.

Doubt can already reopen the question of karma. Separately, an exclusion in this
life leaves room for the later reconnection described by the Bhāṣya.

```nltk-sem
agent : CanSever(woman,view_led) & CanSever(man,view_led)
loss : DefinedAs(severance,nonendowment)
return : Means(reconnection,doubt) & Means(reconnection,affirmation)
limit : -Reconnects(immediate_agent,this_life)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(CanSever(woman,view_led) & CanSever(man,view_led)) & (DefinedAs(severance,nonendowment)) & (Means(reconnection,doubt) & Means(reconnection,affirmation)) & (-Reconnects(immediate_agent,this_life))

# THEORY later_return
# EXPECT later_return T
-Reconnects(immediate_agent,this_life) & Reconnects(immediate_agent,later)

# THEORY permanent_loss
# EXPECT permanent_loss F
-exists x.Reconnects(immediate_agent,x)
```

```nltk-valuation
woman => woman_d
view_led => view_led_d
man => man_d
severance => severance_d
nonendowment => nonendowment_d
reconnection => reconnection_d
doubt => doubt_d
affirmation => affirmation_d
immediate_agent => immediate_agent_d
later => later_d
this_life => this_life_d
CanSever => {(woman_d,view_led_d), (man_d,view_led_d)}
DefinedAs => {(severance_d,nonendowment_d)}
Means => {(reconnection_d,doubt_d), (reconnection_d,affirmation_d)}
Reconnects => {(immediate_agent_d,later_d)}
```

## 9. Interpretive Note

**Translation note.** The craving/view contrast, technical acquisition
account, simultaneous reconnection, gradual manifestation, and temporal scope
of the exception are supplied by the Bhāṣya. The Bhāṣya specifies that the
view-governed disposition must be firmly established; a person governed by
unstable craving does not complete this severance. Non-endowment arises when
acquisition of the wholesome roots no longer recurs and non-acquisition
arises. Doubt about karmic ground and result breaks the certainty of denial;
the view that karmic ground and result exist is glossed as right view. All
nine grades reconnect together, although their manifestation returns
successively. An immediate-retribution actor cannot reconnect in the present
life, but reconnection is not excluded thereafter.

**Fixed view and unstable craving**

The Bhāṣya's contrast is not praise of view as such. It identifies the greater
structural stability of a fixed view-governed orientation. Fluctuating craving
can repeatedly produce harm; fixed false view can reorganize the continuum so
deeply that wholesome endowment is severed.

**Recovery begins before full knowledge**

The practical importance of doubt is relative and transitional:

```text
“There is no ground or result.”
    → “Perhaps there is.”
    → “There is.”
```

The first opening is not yet accomplished wisdom, but it destroys the
dogmatic closure that prevented reconnection.

**Capacity and manifestation**

The illness analogy gives a precise recovery model. The relevant endowment can
be restored as a whole before its strength becomes manifest across actual
conduct. A restored ground is real even while its developed consequences
remain incomplete.

This is the Organon contact. The agent-type dispute, `prāpti`/`aprāpti`
account, conditions of reconnection, nine-grade asymmetry, and `ānantarya`
exception belong to the Bhāṣya; the distinction between restored capacity and
progressive exercise is the project synthesis.

**Former Philosophical Translation.**
> Radical ethical collapse is a loss of operative endowment, not the
> annihilation of a permanent entity. Recovery begins when the governing
> certainty of denial is destabilized: doubt can reopen the practical field
> before full right view has been established. Once the relation of endowment
> is restored, capacity and manifestation remain distinct—the whole capacity
> reconnects together, while its effective exercise returns progressively.
> Restoration of orientation also does not erase consequences already fixed by
> completed action.

The local cycle is:

```text
fixed false view
    → severance
    → non-endowment
    → doubt or right view
    → restored endowment
    → gradual manifestation
```

## 10. OWL++ Seed

```text
Class: HumanContinuum
Class: ViewGovernedDisposition
Class: CravingGovernedDisposition
Class: WholesomeRootEndowment
Class: NonEndowment
Class: AcquisitionRelation
Class: NonAcquisitionRelation
Class: Reconnection
Class: DoubtAboutKarmicOrder
Class: RightViewOfKarmicOrder
Class: ManifestationOfWholesomeRoots
Class: ImmediateRetributionActor

ObjectProperty: governedBy
ObjectProperty: endowedWith
ObjectProperty: losesEndowmentThrough
ObjectProperty: reconnectsThrough
ObjectProperty: manifestsSuccessively
ObjectProperty: blockedUntil

Rule: ViewGovernedContinuumCanSeverRoots
    HumanContinuum(?c)
    and governedBy(?c, ViewGovernedDisposition)
    and FullyIntensifiedFalseView(?v)
    -> losesEndowmentThrough(?c, ?v)

Rule: SeveranceConstitutesNonEndowment
    CeasesToArise(AcquisitionRelation)
    and Arises(NonAcquisitionRelation)
    -> NonEndowment(?state)

Rule: DoubtConditionsReconnection
    NonEndowment(?state)
    and DoubtAboutKarmicOrder(?doubt)
    -> reconnectsThrough(?state, ?doubt)

Rule: RightViewConditionsReconnection
    NonEndowment(?state)
    and RightViewOfKarmicOrder(?view)
    -> reconnectsThrough(?state, ?view)

Rule: ReconnectionPrecedesFullManifestation
    Reconnection(?r)
    -> RestoresAllNineGradesTogether(?r)
       and manifestsSuccessively(?r, ManifestationOfWholesomeRoots)

Rule: ImmediateRetributionBlocksPresentLifeReconnection
    ImmediateRetributionActor(?agent)
    -> blockedUntil(?agent, DeathOrSubsequentArising)

Constraint: RestoredEndowmentDoesNotEraseFixedConsequences
    renewed wholesome-root endowment
    does not imply
    reversal of every completed karmic result

Constraint: CapacityAndManifestationRemainDistinct
    simultaneous reconnection of all grades
    is not identical with
    their successive manifestation
```
