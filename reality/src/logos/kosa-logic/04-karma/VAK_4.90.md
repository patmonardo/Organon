# VAK_4.90 — The Temporal Result Matrix

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वेऽतीतस्य चत्वारि मध्यमस्याप्यनागताः ।
मध्यमा द्वे अजातस्य फलानि त्रीण्यनागताः ॥ ४.९० ॥
```

## 2. Sanskrit (IAST)

```iast
sarve 'tītasya catvāri madhyamasyāpy anāgatāḥ /
madhyamā dve 'jātasya phalāni trīṇy anāgatāḥ // 4.90 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarve` | nominative plural | all result-dharmas with respect to the three times |
| `atītasya` | genitive singular | of past action |
| `catvāri` | nominative neuter plural | four results |
| `madhyamasya` | genitive singular | of present action, the middle temporal member |
| `api` | additive particle | also, likewise |
| `anāgatāḥ` | nominative plural | future result-dharmas |
| `madhyamāḥ` | nominative plural | present result-dharmas |
| `dve` | nominative neuter dual | two results |
| `ajātasya` | genitive singular | of not-yet-arisen, future action |
| `phalāni` | nominative neuter plural | results |
| `trīṇi` | nominative neuter plural | three results |
| `anāgatāḥ` | nominative plural | future result-dharmas |

**Bhāṣya-resolved segmentation**

The compact verse distributes four source-time/result-time pairings:

```text
past action    → past, present, and future dharmas: four results
present action → future dharmas:                  four results
present action → present dharmas:                 two results
future action  → future dharmas:                  three results
```

`Sarve` does not mean all five result-types. The Bhāṣya glosses it as
`traiyadhvikāḥ`, dharmas belonging to all three times.

```text
# tokens: sarve atītasya catvāri madhyamasya api anāgatāḥ madhyamāḥ dve ajātasya phalāni trīṇi anāgatāḥ
```

## 4. Grammar

**Past action and dharmas of all three times**

```text
atītasya [karmaṇaḥ]
    sarve [traiyadhvikā dharmāḥ]
    catvāri [phalāni]
```

> For past action, dharmas of all three times stand under four result-relations.

The syntactic proximity of `sarve` to `atītasya` permits an initially tempting
“all results of past action” reading. The Bhāṣya decisively assigns `sarve` to the
temporal range of result-dharmas and `catvāri` to the result-relations.

**Present action and future dharmas**

```text
madhyamasya [karmaṇaḥ] api
    anāgatāḥ [dharmāḥ]
    [catvāri phalāni]
```

> Future dharmas likewise stand under four result-relations of present action.

The four are carried forward from the preceding clause.

**Present action and present dharmas**

```text
madhyamāḥ [pratyutpannā dharmāḥ]
    dve [phalāni]
    [madhyamasya karmaṇaḥ]
```

> Present dharmas stand under two results of present action.

`Madhyamāḥ` denotes the present result-dharmas, not the middle two members of
the five-result list. The Bhāṣya identifies the two as activity-produced and
dominant result.

**Future action and future dharmas**

```text
ajātasya [anāgatasya karmaṇaḥ]
    anāgatāḥ [dharmāḥ]
    trīṇi phalāni
```

> For future action, future dharmas stand under three result-relations.

Here `ajāta`, not yet arisen, is explained as future action; `anāgata` marks
the temporal status of the candidate result-dharmas.

The genitive names the time of the action. Nominatives name the times of the
resulting dharmas. Read *api* as carrying four into the present-to-future case.

```nltk-fcfg
% start S
# tokens: sarve atītasya catvāri madhyamasya api anāgatāḥ madhyamāḥ dve ajātasya phalāni trīṇi anāgatāḥ
S[SEM=<(?past & ?forward & ?now & ?future)>] -> PAST[SEM=?past, PRESENT=?ref_present, FUTURE=?ref_future, FOUR=?ref_four] FORWARD[SEM=?forward, PRESENT=?ref_present, FUTURE=?ref_future, FOUR=?ref_four] NOW[SEM=?now, PRESENT=?ref_present] FUTURE[SEM=?future, FUTURE=?ref_future]
PAST[SEM=<(Count(?past,?past,?four) & Count(?past,?present,?four) & Count(?past,?future,?four))>, PRESENT=?present, FUTURE=?future, FOUR=?four] -> ALL[CASE=nom, NUM=pl, SEM=?present, SECOND=?future] SOURCE[CASE=gen, NUM=sg, SEM=?past] FOUR[CASE=nom, NUM=pl, SEM=?four]
ALL[CASE=nom, NUM=pl, SEM=<present>, SECOND=<future>] -> 'sarve'
SOURCE[CASE=gen, NUM=sg, SEM=<past>] -> 'atītasya'
FOUR[CASE=nom, NUM=pl, SEM=<four>] -> 'catvāri'
FORWARD[SEM=<(Count(?present,?future,?four))>, PRESENT=?present, FUTURE=?future, FOUR=?four] -> MIDDLE[CASE=gen, NUM=sg, SEM=?present] ALSO[FORM=particle] LATER[CASE=nom, NUM=pl, SEM=?future]
MIDDLE[CASE=gen, NUM=sg, SEM=<present>] -> 'madhyamasya'
ALSO[FORM=particle] -> 'api'
LATER[CASE=nom, NUM=pl, SEM=<future>] -> 'anāgatāḥ'
NOW[SEM=<(Count(?present,?present,?two))>, PRESENT=?present] -> SAME[CASE=nom, NUM=pl, SEM=?present] TWO[CASE=nom, NUM=dual, SEM=?two]
SAME[CASE=nom, NUM=pl, SEM=<present>] -> 'madhyamāḥ'
TWO[CASE=nom, NUM=dual, SEM=<two>] -> 'dve'
FUTURE[SEM=<(Count(?future,?future,?three))>, FUTURE=?future] -> UNBORN[CASE=gen, NUM=sg, SEM=?future] FRUITS[CASE=nom, NUM=pl] THREE[CASE=nom, NUM=pl, SEM=?three] TARGET[CASE=nom, NUM=pl, SEM=?future]
UNBORN[CASE=gen, NUM=sg, SEM=<future>] -> 'ajātasya'
FRUITS[CASE=nom, NUM=pl] -> 'phalāni'
THREE[CASE=nom, NUM=pl, SEM=<three>] -> 'trīṇi'
TARGET[CASE=nom, NUM=pl, SEM=<future>] -> 'anāgatāḥ'
```

```nltk-dep
'catvāri' -> 'sarve' | 'atītasya' | 'anāgatāḥ' | 'dve' | 'trīṇi'
'anāgatāḥ' -> 'madhyamasya' | 'api'
'dve' -> 'madhyamāḥ'
'trīṇi' -> 'ajātasya' | 'phalāni' | 'anāgatāḥ'
```

## 5. Translation

### Literal Translation
> All [dharmas] stand under four results of past [action]; future [dharmas]
> likewise under four of middle [action]. Middle [dharmas] stand under two;
> future [dharmas] stand under three results of unborn [action].

### Bhāṣya-informed study translation

> Past action has four result-relations with past, present, and future dharmas.
> Present action has those same four relations with future dharmas, and two with
> present dharmas. Future action has three result-relations with future dharmas.

## 6. Philosophical Translation

> For past action, dharmas of all three times stand under four result-relations. For present action, future dharmas stand under those same four, and present dharmas under two. For future action, future dharmas stand under three result-relations.

## 7. Technical Vocabulary

**`Atīta` — past**

The temporal determination of action whose present operation has passed.
Within the Sarvāstivāda analysis, past does not simply mean an absolute
nothing; past action can stand in determinate result-relations to dharmas of
all three times.

**`Pratyutpanna` or `madhyama` — present**

The Bhāṣya's `pratyutpanna` resolves the verse's “middle” member of the
past-present-future sequence. Both causal action and result-dharma can occupy
the present, but their simultaneous relation admits only two result-types here.

**`Anāgata` — future**

Not yet come. It qualifies result-dharmas in three clauses and, through the
Bhāṣya's explanation of `ajāta`, the future source-action in the last clause.

**`Ajāta` — not arisen**

The verse's designation of future action from the standpoint of non-arising.
It emphasizes that the causal operation has not yet become present.

**`Traiyadhvika` — belonging to the three times**

The Bhāṣya gloss of `sarve`. It ranges over past, present, and future
result-dharmas and prevents the false inference that past action has all five
result-types.

**Present-to-present `puruṣakāra-phala`**

An activity-produced result can be co-present with the causal operation. It
expresses the active bringing-forth of associated dharmas rather than later
maturation or a corresponding result.

**Present-to-present `adhipati-phala`**

Dominant or governing efficacy can operate among present dharmas. It is the
second relation compatible with simultaneity in this classification.

**Temporal restriction of `niṣyanda`**

Correspondence belongs to past action across all result-times and to present
action with future dharmas, but not to present-present or future-future pairs
in this verse. Causal continuity requires an appropriate temporal structure.

**Temporal restriction of `visaṃyoga`**

Disconnection is excluded throughout this temporal table. That does not deny
its reality in the Path of Abandonment; it shows that the present verse classifies
a range in which disconnection is not one of the admitted result-relations.

## 8. Logical Determination

**Exact temporal profiles**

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
ResultRelations(PastAction, PastDharma)    = {V, N, P, A}
ResultRelations(PastAction, PresentDharma) = {V, N, P, A}
ResultRelations(PastAction, FutureDharma)  = {V, N, P, A}

ResultRelations(PresentAction, PresentDharma) = {P, A}
ResultRelations(PresentAction, FutureDharma)  = {V, N, P, A}

ResultRelations(FutureAction, FutureDharma) = {V, P, A}
```

The verse does not state every logically imaginable source-time/result-time
pair. Unlisted pairs should not be assigned empty sets solely from this verse.

**Temporal matrix stated by the Bhāṣya**

| Source action | Result-dharma time | `vipāka` | `niṣyanda` | `visaṃyoga` | `puruṣakāra` | `adhipati` |
|---|---|---:|---:|---:|---:|---:|
| past | past, present, or future | yes | yes | no | yes | yes |
| present | future | yes | yes | no | yes | yes |
| present | present | no | no | no | yes | yes |
| future | future | yes | no | no | yes | yes |

**Same source, different temporal relation**

```text
PresentAction × PresentDharma = {P, A}

PresentAction × FutureDharma  = {V, N, P, A}
```

Therefore:

```text
source-time alone             ≠ complete causal profile
result-time alone             ≠ complete causal profile
same action                   ≠ one timeless relation-set
temporal difference           = determinant of causal form
```

**Why simultaneity is restricted**

```text
present operation
    → can actively bring forth present dharmas
    → can dominantly condition present dharmas

but present-present relation here
    → is not maturation
    → is not temporal correspondence
    → is not disconnection
```

The present is the station of operative production; maturation and
corresponding results require a differently mediated temporal relation.

Compare the present and future diagonal entries. The future pair adds maturation.
Correspondence is available from present to future and drops out for future to
future.

```nltk-sem
past : Count(past,past,four) & Count(past,present,four) & Count(past,future,four)
forward : Count(present,future,four)
now : Count(present,present,two)
future : Count(future,future,three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(past,past,four) & Count(past,present,four) & Count(past,future,four)) & (Count(present,future,four)) & (Count(present,present,two)) & (Count(future,future,three))

# THEORY diagonal
# EXPECT diagonal T
Activity(present,present) & Dominant(present,present) & -Maturation(present,present) & Maturation(future,future)

# THEORY future_target_alone
# EXPECT future_target_alone F
Corresponding(present,future) & Corresponding(future,future)
```

```nltk-valuation
past => past_d
four => four_d
present => present_d
future => future_d
two => two_d
three => three_d
Count => {(past_d,past_d,four_d), (past_d,present_d,four_d), (past_d,future_d,four_d), (present_d,future_d,four_d), (present_d,present_d,two_d), (future_d,future_d,three_d)}
Maturation => {(past_d,past_d), (past_d,present_d), (past_d,future_d), (present_d,future_d), (future_d,future_d)}
Corresponding => {(past_d,past_d), (past_d,present_d), (past_d,future_d), (present_d,future_d)}
Activity => {(past_d,past_d), (past_d,present_d), (past_d,future_d), (present_d,future_d), (present_d,present_d), (future_d,future_d)}
Dominant => {(past_d,past_d), (past_d,present_d), (past_d,future_d), (present_d,future_d), (present_d,present_d), (future_d,future_d)}
Disconnection => {}
```

## 9. Interpretive Note

**Translation note.** The temporal distribution and every exact result-membership are supplied by
the Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: Past action relates to past, present, and future dharmas through maturation, corresponding, activity-produced, and dominant results; disconnection is excluded. Present action relates to future dharmas through those same four results, but to present dharmas through only activity-produced and dominant results. Future action relates to future dharmas through maturation, activity-produced, and dominant results; corresponding and disconnection are excluded.

VAK 4.90 adds time to the result matrix completed in 4.88–4.89. The same
source action supports different result-sets according to the temporal
position of its candidate result. Causal identity is the unity of these
mediations, not a hidden power abstracted from them.

The grammatical compression stages this conceptual difficulty. `Sarve` looks
like it could quantify the five results; it actually quantifies the three times
of result-dharmas. `Madhyamā dve` looks like it could select two middle results;
it actually joins present dharmas to present action through two relations. The
Bhāṣya restores the missing relational coordinates and thereby restores the
meaning.

The present-present restriction is philosophically revealing. In the
operative now, action can actively produce and dominantly condition co-present
dharmas. But maturation and correspondence express more developed temporal
mediations. The result is not simply “later,” nor is the present an
infinitesimal point: each temporal relation supports determinate causal forms.

Hegelian Transcendental Philosophy lets us understand why the temporal terms
cannot be added as external metadata. An operation becomes what it is through
its passage into actuality, its persistence as a past determination, and its
orientation toward what has not yet arisen. Time is the self-differentiation
of the causal movement. The Kośa's matrix is consequently a logic of temporal
actualization, not merely a chronology of rewards.

This also sharpens the higher concept of Path. A Course of Action ordinarily
propagates its determination through temporal relations it does not comprehend.
Path is the course that takes this conditioned propagation into its own
practical organization: it orders present activity toward a future in which
the bond itself is no longer reproduced. The truth of action is thus not
timeless escape from causality, but disciplined transformation of its temporal
actualization.

**Former Philosophical Translation.**
> Causal efficacy has no complete determination apart from the temporal
> relation of its terms. The same present action has one result-profile
> with simultaneously present dharmas and another with future dharmas. Its
> causal meaning is therefore not an intrinsic signature carried unchanged
> through time; it is articulated by the temporal difference or simultaneity
> through which source and result are joined.

The minimal determination is now:

```text
source action
    × source-time
    × result-dharma
    × result-time
    × result-relation
```

Hegelian-transcendental comprehension makes time internal to the causal
relation. Past, present, and future are not empty containers in which a fixed
cause is placed. They determine which form of efficacy the cause can have:
immediate production, dominant conditioning, correspondence, or maturation.
## 10. OWL++ Seed

```text
Class: Action
Class: ResultDharma
Class: PastAction
  SubClassOf: Action
Class: PresentAction
  SubClassOf: Action
Class: FutureAction
  SubClassOf: Action
Class: PastDharma
  SubClassOf: ResultDharma
Class: PresentDharma
  SubClassOf: ResultDharma
Class: FutureDharma
  SubClassOf: ResultDharma

Class: ResultRelation
Class: ResultRelationType
Class: MaturationResult
  SubClassOf: ResultRelationType
Class: CorrespondingResult
  SubClassOf: ResultRelationType
Class: DisconnectionResult
  SubClassOf: ResultRelationType
Class: ActivityProducedResult
  SubClassOf: ResultRelationType
Class: DominantResult
  SubClassOf: ResultRelationType

Class: TemporalPosition
Individual: PastTime
  Type: TemporalPosition
Individual: PresentTime
  Type: TemporalPosition
Individual: FutureTime
  Type: TemporalPosition

ObjectProperty: hasSourceAction
  Domain: ResultRelation
  Range: Action

ObjectProperty: hasResultDharma
  Domain: ResultRelation
  Range: ResultDharma

ObjectProperty: hasSourceTime
  Domain: ResultRelation
  Range: TemporalPosition

ObjectProperty: hasResultTime
  Domain: ResultRelation
  Range: TemporalPosition

ObjectProperty: hasResultType
  Domain: ResultRelation
  Range: ResultRelationType

Rule: PastToThreeTimes
  if x instanceOf PastAction
     and y instanceOf (PastDharma or PresentDharma or FutureDharma)
  then permittedResultTypes(x, y)
       = {MaturationResult, CorrespondingResult,
          ActivityProducedResult, DominantResult}

Rule: PresentToFuture
  if x instanceOf PresentAction
     and y instanceOf FutureDharma
  then permittedResultTypes(x, y)
       = {MaturationResult, CorrespondingResult,
          ActivityProducedResult, DominantResult}

Rule: PresentToPresent
  if x instanceOf PresentAction
     and y instanceOf PresentDharma
  then permittedResultTypes(x, y)
       = {ActivityProducedResult, DominantResult}

Rule: FutureToFuture
  if x instanceOf FutureAction
     and y instanceOf FutureDharma
  then permittedResultTypes(x, y)
       = {MaturationResult, ActivityProducedResult, DominantResult}

Constraint: SarveRangesOverThreeTimesNotFiveResultTypes
Constraint: MadhyamaDenotesPresentDharmaNotMiddleResultTypes
Constraint: SourceTimeAloneDoesNotDetermineResultProfile
Constraint: UnlistedTemporalPairDoesNotEntailEmptyRelationSet
```
