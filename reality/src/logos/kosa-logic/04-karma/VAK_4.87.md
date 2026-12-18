# VAK_4.87 — Action Classified by the Five Results

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रहाणमार्गे समले सफलं कर्म पञ्चभिः ।
चतुर्भिरमलेऽन्यच्च सास्रवं यच्छुभाशुभम् ॥ ४.८७ ॥
```

## 2. Sanskrit (IAST)

```iast
prahāṇa-mārge samale sa-phalaṃ karma pañcabhiḥ /
caturbhir amale 'nyac ca sāsravaṃ yac chubhāśubham // 4.87 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `prahāṇa-mārge` | locative masculine singular compound | in the path that directly abandons affliction |
| `samale` | locative masculine singular | in the Path of Abandonment with stain |
| `sa-phalam` | nominative neuter singular compound agreeing with `karma` | possessing or connected with results |
| `karma` | nominative neuter singular | action associated with the specified Path |
| `pañcabhiḥ` | instrumental plural numeral, with `phalaiḥ` understood | with five results |
| `caturbhiḥ` | instrumental plural numeral, with `phalaiḥ` understood | with four results |
| `amale` | locative masculine singular | in the Path of Abandonment without stain |
| `anyat` | nominative neuter singular | other; outside the Path of Abandonment |
| `ca` | coordinating particle | and, also |
| `sāsravam` | nominative neuter singular | with Influx |
| `yat` | relative nominative neuter singular | whichever, whatever |
| `śubha-aśubham` | nominative neuter singular coordinative compound | wholesome or unwholesome |

**The five presupposed results**

```text
vipāka-phala       maturation result
niṣyanda-phala     corresponding result
visaṃyoga-phala    disconnection-result
puruṣakāra-phala   activity-produced result
adhipati-phala     dominant result
```

The verse classifies action by membership in this complete result-system. The
Bhāṣya determines which result is absent from each four-member profile.

```text
# tokens: prahāṇa-mārge samale sa-phalam karma pañcabhiḥ caturbhiḥ amale anyat ca sāsravam yat śubha-aśubham
```

## 4. Grammar

**Path of Abandonment with stain**

```text
samale prahāṇa-mārge
    action
    pañcabhiḥ [phalaiḥ]
    sa-phalam [asti]
```

> In the Path of Abandonment with stain, action possesses all five results.

The Bhāṣya identifies `prahāṇa-mārga` precisely as `ānantarya-mārga`, the
uninterrupted Path that directly performs the abandonment of affliction.

**Path of Abandonment without stain**

```text
amale [prahāṇa-mārge]
    [action]
    caturbhiḥ [phalaiḥ]
    [sa-phalam asti]
```

> In the Path of Abandonment without stain, action possesses four results.

The head noun and predicate are carried forward by ellipsis. According to the
Bhāṣya, the missing member is maturation-result.

**Other action with Influx**

```text
anyat ca
    yat sāsravaṃ
    śubham aśubham [vā]
    [tat caturbhiḥ phalaiḥ sa-phalam]
```

> Other action with Influx, whether wholesome or unwholesome, also possesses
> four results.

Here the missing member is not maturation but disconnection-result. Equal
instrumental numerals therefore do not imply identical result-sets.

The locatives distinguish the two Paths of Abandonment. Supply the instrumental
*caturbhiḥ* a second time with *anyat*. Reuse the number and ask separately which
result is missing.

```nltk-fcfg
% start S
# tokens: prahāṇa-mārge samale sa-phalam karma pañcabhiḥ caturbhiḥ amale anyat ca sāsravam yat śubha-aśubham
S[SEM=<(?stained & ?pure & ?other)>] -> STAINED[SEM=?stained] PURE[SEM=?pure, FOUR=?ref_four] OTHER[SEM=?other, FOUR=?ref_four]
STAINED[SEM=<(Count(?stained_path,all_results,?five))>] -> PATH[CASE=loc, NUM=sg] STAIN[CASE=loc, NUM=sg, SEM=?stained_path] POSSESSING[CASE=nom, NUM=sg] ACT[CASE=nom, NUM=sg] NUMBER[CASE=ins, NUM=pl, SEM=?five]
PATH[CASE=loc, NUM=sg] -> 'prahāṇa-mārge'
STAIN[CASE=loc, NUM=sg, SEM=<stained_path>] -> 'samale'
POSSESSING[CASE=nom, NUM=sg] -> 'sa-phalam'
ACT[CASE=nom, NUM=sg] -> 'karma'
NUMBER[CASE=ins, NUM=pl, SEM=<five>] -> 'pañcabhiḥ'
PURE[SEM=<(Count(?pure_path,all_results,?four))>, FOUR=?four] -> FOUR[CASE=ins, NUM=pl, SEM=?four] PUREPATH[CASE=loc, NUM=sg, SEM=?pure_path]
FOUR[CASE=ins, NUM=pl, SEM=<four>] -> 'caturbhiḥ'
PUREPATH[CASE=loc, NUM=sg, SEM=<pure_path>] -> 'amale'
OTHER[SEM=<(Count(?other_influx,all_results,?four))>, FOUR=?four] -> REMAINDER[CASE=nom, NUM=sg] AND[FORM=particle] INFLUX[CASE=nom, NUM=sg, SEM=?other_influx] REL[CASE=nom, NUM=sg] QUALITY[CASE=nom, NUM=sg]
REMAINDER[CASE=nom, NUM=sg] -> 'anyat'
AND[FORM=particle] -> 'ca'
INFLUX[CASE=nom, NUM=sg, SEM=<other_influx>] -> 'sāsravam'
REL[CASE=nom, NUM=sg] -> 'yat'
QUALITY[CASE=nom, NUM=sg] -> 'śubha-aśubham'
```

```nltk-dep
'sa-phalam' -> 'prahāṇa-mārge' | 'samale' | 'karma' | 'pañcabhiḥ' | 'caturbhiḥ' | 'sāsravam'
'caturbhiḥ' -> 'amale'
'sāsravam' -> 'anyat' | 'ca' | 'yat' | 'śubha-aśubham'
```

## 5. Translation

### Literal Translation
> In the Path of Abandonment with stain, action possesses five results. In
> the Path of Abandonment without stain it possesses four; so too does other
> action with Influx, whether wholesome or unwholesome.

### Bhāṣya-informed study translation

> In the stained Path of Abandonment, action possesses five results. In the
> unstained Path of Abandonment, it possesses four; other action with Influx,
> wholesome or unwholesome, also possesses four.

## 6. Philosophical Translation

> In the Path of Abandonment with stain, action possesses five results. In the Path of Abandonment without stain it possesses four; so too does other action with Influx, whether wholesome or unwholesome.

## 7. Technical Vocabulary

**`Prahāṇa-mārga` — Path of Abandonment**

The path for abandoning or that by which afflictions are abandoned. The
Bhāṣya identifies it with the `ānantarya-mārga`, not with every broadly
liberative or contemplative state.

**`Ānantarya-mārga` — uninterrupted Path**

The operative Path that directly abandons a determinate affliction. Its
function explains why action located there can possess disconnection-result.

**`Samala` — with stain**

`Samala` describes the Path of Abandonment in the first clause as bearing
stain. It is not a synonym for ethical unwholesomeness or for Influx.

**`Sāsrava` — with Influx**

`Sāsrava` classifies action as with Influx. The Bhāṣya says that action
within the Path with stain is with Influx, and the verse also explicitly
includes wholesome action with Influx.

**`Amala` — without stain**

`Amala` describes the Path of Abandonment in the second clause as without
stain. It is not itself the word `anāsrava`.

**`Anāsrava` — without Influx**

The Bhāṣya identifies the action in the Path without stain as without
Influx. This action can produce operative and liberative consequences, but
not maturation-result.

**`Vipāka-phala` — maturation result**

The fruition of action in a mode of conditioned existence. It belongs to
action in the Path with stain and to other wholesome or unwholesome action
with Influx, but not to action in the Path without Influx.

**`Niṣyanda-phala` — corresponding result**

For action in the Path with stain, the Bhāṣya gives similar, superior
dharmas subsequently born from samādhi. This result belongs to all three
profiles in the verse.

**`Visaṃyoga-phala` — disconnection-result**

The achieved separation from affliction: the abandoning itself. It belongs
to action in both Paths of Abandonment, with and without stain, but not to
other wholesome or unwholesome action with Influx.

**`Puruṣakāra-phala` — activity-produced result**

Dharmas actively drawn forth by the causal operation. The Bhāṣya includes the
subsequent `adhimukti-mārga`, its co-arising dharmas, future cultivation, and
the abandoning among the relevant results of activity in the uninterrupted
Path.

**`Adhipati-phala` — dominant result**

The wider efficacy by which the operation conditions other conditioned
dharmas, excluding itself and dharmas already arisen before it. This result
belongs to all three profiles.

**Wholesome does not entail without Influx**

`Śubha` specifies ethical quality; `anāsrava` specifies freedom from Influx.
The verse explicitly allows action to be wholesome and with Influx.

## 8. Logical Determination

**Exact result-sets**

Let:

```text
V = vipāka
N = niṣyanda
D = visaṃyoga
P = puruṣakāra
A = adhipati
```

Then:

```text
ActionInStainedAbandoningPath
    = {V, N, D, P, A}

ActionInWithoutStainAbandoningPath
    = {N, D, P, A}

OtherWithInfluxAction
    = {V, N, P, A}
```

**Membership table**

| Action class | `vipāka` | `niṣyanda` | `visaṃyoga` | `puruṣakāra` | `adhipati` |
|---|---:|---:|---:|---:|---:|
| action in the Path with stain | yes | yes | yes | yes | yes |
| action in the Path without stain (without Influx) | no | yes | yes | yes | yes |
| other wholesome or unwholesome action with Influx | yes | yes | no | yes | yes |

The table displays four distinct coordinates:

```text
path-function          uninterrupted Path of Abandonment / other activity
stain                   with stain / without stain
Influx                  with Influx / without Influx
ethical quality         wholesome / unwholesome
```

No one axis can substitute for the others.

**Cardinality is secondary**

```text
|ActionInWithoutStainAbandoningPathResults| = 4
|OtherWithInfluxActionResults|       = 4

but

ActionInWithoutStainAbandoningPathResults
    ≠ OtherWithInfluxActionResults
```

The essential difference is:

```text
Path of Abandonment without stain (action without Influx):
    disconnection without maturation

other action with Influx:
    maturation without disconnection
```

**Functional necessity of the fivefold profile**

```text
can reproduce conditioned existence?  → vipāka
can generate corresponding dharmas?    → niṣyanda
can directly sever affliction?         → visaṃyoga
can actively draw forth path-dharmas?  → puruṣakāra
can condition the wider field?         → adhipati
```

Result-membership follows operative capacity rather than arbitrary doctrinal
assignment.

Read Count as source, range of results, number of relations. Here the range is
unrestricted. The pure path loses maturation. Other wholesome or unwholesome
action with Influx loses disconnection.

```nltk-sem
stained : Count(stained_path,all_results,five)
pure : Count(pure_path,all_results,four)
other : Count(other_influx,all_results,four)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(stained_path,all_results,five)) & (Count(pure_path,all_results,four)) & (Count(other_influx,all_results,four))

# THEORY different_omissions
# EXPECT different_omissions T
Disconnection(pure_path,all_results) & -Maturation(pure_path,all_results) & Maturation(other_influx,all_results) & -Disconnection(other_influx,all_results)

# THEORY same_four
# EXPECT same_four F
all x.(Count(x,all_results,four) -> Maturation(x,all_results))
```

```nltk-valuation
stained_path => stained_path_d
all_results => all_results_d
five => five_d
pure_path => pure_path_d
four => four_d
other_influx => other_influx_d
Count => {(stained_path_d,all_results_d,five_d), (pure_path_d,all_results_d,four_d), (other_influx_d,all_results_d,four_d)}
Maturation => {(stained_path_d,all_results_d), (other_influx_d,all_results_d)}
Corresponding => {(stained_path_d,all_results_d), (pure_path_d,all_results_d), (other_influx_d,all_results_d)}
Disconnection => {(stained_path_d,all_results_d), (pure_path_d,all_results_d)}
Activity => {(stained_path_d,all_results_d), (pure_path_d,all_results_d), (other_influx_d,all_results_d)}
Dominant => {(stained_path_d,all_results_d), (pure_path_d,all_results_d), (other_influx_d,all_results_d)}
```

## 9. Interpretive Note

**Translation note.** The identification of the uninterrupted Path, the five memberships, and the two
different exclusions are supplied by the Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: In the Path of Abandonment with stain, action stands in all five result-relations: maturation result, corresponding result, disconnection-result, activity-produced result, and dominant result. Action in the Path of Abandonment without Influx has four results, because it lacks maturation-result. Other action with Influx, whether wholesome or unwholesome, likewise has four, but lacks disconnection-result.

VAK 4.87 turns the five results into a logic of causal powers. Each
result-type answers a different question about what an operation can
accomplish. The taxonomy is therefore not an enumeration added after the
fact; it is an analysis of the internal efficacy of action under different
determinations.

The Path of Abandonment with stain is the most dialectically concentrated
case. The Bhāṣya classifies action within it as with Influx, so it can produce
maturation. Yet its specific function is the abandonment of affliction. It
possesses both `vipāka` and `visaṃyoga`: conditioned causality has become
capable of acting against the conjunction it ordinarily reproduces.

The Path of Abandonment without stain advances the determination. The
Bhāṣya identifies its action as without Influx. It retains the positive
efficacy of correspondence, active production, dominant conditioning, and
actual disconnection, but no longer produces maturation. Negation is no
longer merely an operation occurring within reproduction; it has freed
itself from reproducing another conditioned existence.

Other wholesome action with Influx shows why goodness alone is not liberation.
It can mature favorably and condition further results, but it does not thereby
perform `visaṃyoga`. The distinction between wholesome and without-Influx is
thus the distinction between improving the content of conditioned existence
and transforming the causal form that perpetuates it.

Hegelian Transcendental Philosophy makes the difference between the two
four-member profiles fully intelligible. An abstract understanding sees the
same number and treats the classes as equivalent. Dialectical Reason asks
which determination has been negated and which has been preserved. One profile
has overcome maturation while preserving disconnection; the other preserves
maturation because it lacks the power of disconnection. Their equality is
quantitative, but their truth is structurally opposed.

**Former Philosophical Translation.**
> The result-profile of an operation is determined by what the operation is
> capable of doing within its concrete field. Action in the Path of
> Abandonment with stain can still reproduce conditioned existence and yet,
> as the uninterrupted operation of abandoning, also effect disconnection.
> Action in the Path of Abandonment without stain achieves disconnection
> without generating another maturation. Other action with Influx continues
> the causal reproduction of existence but does not, merely by being
> wholesome or unwholesome, break the bond to affliction.

The dialectical structure is:

```text
Path of Abandonment with stain
    preserves the power of maturation
    and negates afflictive conjunction

Path of Abandonment without stain
    negates afflictive conjunction
    without reproducing maturation

other action with Influx
    reproduces maturation
    without achieving disconnection
```

The same numerical total—four—can therefore express opposite logical
determinations. What matters is not quantity alone but the Concept of the
operation expressed through the exact structure of its results.
## 10. OWL++ Seed

```text
Class: Action
Class: ActionWithInflux
Class: ActionWithoutInflux
Class: ActionResult
Class: MaturationResult
  SubClassOf: ActionResult
Class: CorrespondingResult
  SubClassOf: ActionResult
Class: DisconnectionResult
  SubClassOf: ActionResult
Class: ActivityProducedResult
  SubClassOf: ActionResult
Class: DominantResult
  SubClassOf: ActionResult

Class: AbandoningPathAction
Class: StainedAbandoningPathAction
  SubClassOf: AbandoningPathAction
  SubClassOf: ActionWithInflux
Class: WithoutStainAbandoningPathAction
  SubClassOf: AbandoningPathAction
  SubClassOf: ActionWithoutInflux
Class: OtherWithInfluxAction
  SubClassOf: ActionWithInflux

ObjectProperty: hasResultType
  Domain: Action
  Range: ActionResult

ObjectProperty: directlyAbandons
  Domain: AbandoningPathAction
  Range: Affliction

Rule: StainedAbandoningPathProfile
  if x instanceOf StainedAbandoningPathAction
  then x hasResultType MaturationResult
       and x hasResultType CorrespondingResult
       and x hasResultType DisconnectionResult
       and x hasResultType ActivityProducedResult
       and x hasResultType DominantResult

Rule: WithoutStainAbandoningPathProfile
  if x instanceOf WithoutStainAbandoningPathAction
  then not hasResultType(x, MaturationResult)
       and x hasResultType CorrespondingResult
       and x hasResultType DisconnectionResult
       and x hasResultType ActivityProducedResult
       and x hasResultType DominantResult

Rule: OtherWithInfluxProfile
  if x instanceOf OtherWithInfluxAction
  then x hasResultType MaturationResult
       and x hasResultType CorrespondingResult
       and not hasResultType(x, DisconnectionResult)
       and x hasResultType ActivityProducedResult
       and x hasResultType DominantResult

Constraint: SameResultCountDoesNotEntailSameResultSet
Constraint: WholesomeDoesNotEntailWithoutInflux
Constraint: DisconnectionRequiresAbandoningFunction
```
