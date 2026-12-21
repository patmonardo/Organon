# VAK_6.28 — Acceptance, Knowing and the Fifteen Moments of Seeing

## 1. Sanskrit (Devanāgarī)

```sanskrit
क्षान्तिज्ञानान्यनन्तर्यमुक्तिमार्गा यथाक्रमम् ।
अदृष्टदृष्टेर्दृङ्मार्गस्तत्र पञ्चदश क्षणाः ॥ ६.२८ ॥
```

## 2. Sanskrit (IAST)

```text
kṣāntijñānāny anantaryamuktimārgā yathākramam |
adṛṣṭadṛṣṭer dṛṅmārgas tatra pañcadaśa kṣaṇāḥ || 6.28 ||
```

[6.27](VAK_6.27.md) counted sixteen moments of direct realization.
Here Vasubandhu asks two questions. Why must each Acceptance
be followed by a Knowing? Where in that succession does the
Path of Seeing end?

The IAST follows [Gokhale, p. 94, VI.29](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
in reading *anantarya-* and *dṛṅmārga-*. Compare
[Pradhan, p. 352, VI.28 and notes 3–4](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=186).
The local `vakobhau.txt`, lines 1060–1061, has *-nyanantarya*
and *dṛṅgmārga-*. The short *a* matches the Devanāgarī above.
The familiar long-vowel term *ānantaryamārga* remains in the
technical vocabulary. See the [Bhāṣya notes](VAK_6.28_bhasya.md#5-translation-and-interpretation).

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *kṣānti-jñānāni* | coordinate compound, neuter nominative plural | Acceptances and Knowings |
| *anantarya-mukti-mārgāḥ* | masculine nominative plural, shared final member | uninterrupted Paths and Paths of Release |
| *yathā-kramam* | indeclinable | respectively, according to the stated order |
| *adṛṣṭa-dṛṣṭeḥ* | feminine ablative singular of *dṛṣṭi* | because of seeing what was unseen |
| *dṛṅ-mārgaḥ* | masculine nominative singular | Path of Seeing |
| *tatra* | locative adverb | among those sixteen moments |
| *pañcadaśa* | cardinal qualifying *kṣaṇāḥ* | fifteen |
| *kṣaṇāḥ* | masculine nominative plural | moments |

```text
# tokens: kṣānti jñānāni anantarya mukti mārgāḥ yathā-kramam adṛṣṭa-dṛṣṭeḥ dṛṅ-mārgaḥ tatra pañcadaśa kṣaṇāḥ
```

## 4. Grammar

**Which goes with which?** The first line places two ordered
expressions beside one another. In *kṣāntijñānāny anantarya-*
the final *i* of *jñānāni* becomes *y* before the vowel.
The first compound takes its neuter plural ending from *jñāna*.
The predicate ends in masculine plural *mārgāḥ*, with loss of
visarga before *y*. These are two nouns with their own genders.
The shared word *mārga* belongs with both *anantarya* and
*mukti*. The commentary spells the latter out as *vimuktimārga*.

The chart opens both compounds at their internal boundaries.
*kṣānti*, *anantarya* and *mukti* are stems here. The plural
endings occur on the final members. The two constituents carry
ordered features FIRST and SECOND. The semantics of *yathākramam*
pairs their respective values. This lets us check exactly which
Path function the sentence attributes to each kind of moment.

**What has never been seen?** The ending *-eḥ* could by itself
be genitive or ablative. The question *kiṃ kāraṇam?* and answer
*adṛṣṭasatyadarśanāt* establish an ablative of reason and supply
*satya*, Truth. Before *d* the ending appears as *-er*. The
compound *dṛṅmārga* gives the nasal form of *dṛk* before *m*.
Before *tatra*, *mārgaḥ* appears as *mārgas*.

**How can a singular Path be fifteen moments?** The plural
*kṣaṇāḥ* names the members and the singular *dṛṅmārgaḥ* the
whole they constitute. *Tatra* restricts the count to the
sixteen just discussed. The Bhāṣya gives the endpoints and
explains why seven intervening Knowings belong to this whole.

```nltk-fcfg
% start S
# tokens: kṣānti jñānāni anantarya mukti mārgāḥ yathā-kramam adṛṣṭa-dṛṣṭeḥ dṛṅ-mārgaḥ tatra pañcadaśa kṣaṇāḥ
S[SEM=<(?pair & ?limit)>] -> PAIR[SEM=?pair] LIMIT[SEM=?limit]
PAIR[SEM=<?zip(?a,?b,?c,?d)>] -> SUBJECT[NUM=?n,FIRST=?a,SECOND=?b] PATHS[NUM=?n,FIRST=?c,SECOND=?d] ORDER[SEM=?zip]
SUBJECT[NUM=?n,FIRST=?a,SECOND=?b] -> ACCEPT[FORM=stem,SEM=?a] KNOW[CASE=nom,GEN=n,NUM=?n,SEM=?b]
PATHS[NUM=?n,FIRST=?a,SECOND=?b] -> IMMEDIATE[FORM=stem,SEM=?a] RELEASE[FORM=stem,SEM=?b] HEAD[CASE=nom,GEN=m,NUM=?n]
LIMIT[SEM=<(?why(?p) & ?among(?p) & ?count(?p,?n))>] -> REASON[CASE=abl,NUM=sg,SEM=?why] SEE[CASE=nom,NUM=sg,SEM=?p] THERE[SEM=?among] NUMBER[NUM=?pl,SEM=?n] MOMENTS[CASE=nom,NUM=?pl,SEM=?count]
ACCEPT[FORM=stem,SEM=<acceptance>] -> 'kṣānti'
KNOW[CASE=nom,GEN=n,NUM=pl,SEM=<knowing>] -> 'jñānāni'
IMMEDIATE[FORM=stem,SEM=<immediacy>] -> 'anantarya'
RELEASE[FORM=stem,SEM=<release>] -> 'mukti'
HEAD[CASE=nom,GEN=m,NUM=pl] -> 'mārgāḥ'
ORDER[SEM=<\x y z w.(Function(x,z) & Function(y,w))>] -> 'yathā-kramam'
REASON[CASE=abl,NUM=sg,SEM=<\x.Criterion(x,unseentruth)>] -> 'adṛṣṭa-dṛṣṭeḥ'
SEE[CASE=nom,NUM=sg,SEM=<seeing>] -> 'dṛṅ-mārgaḥ'
THERE[SEM=<\x.Within(x,realization)>] -> 'tatra'
NUMBER[NUM=pl,SEM=<fifteen>] -> 'pañcadaśa'
MOMENTS[CASE=nom,NUM=pl,SEM=<\x y.MomentCount(x,y)>] -> 'kṣaṇāḥ'
```

```nltk-dep
'mārgāḥ' -> 'jñānāni' | 'anantarya' | 'mukti' | 'yathā-kramam' | 'dṛṅ-mārgaḥ'
'jñānāni' -> 'kṣānti'
'dṛṅ-mārgaḥ' -> 'adṛṣṭa-dṛṣṭeḥ' | 'tatra' | 'kṣaṇāḥ'
'kṣaṇāḥ' -> 'pañcadaśa'
```

## 5. Translation

### Literal Translation

> Acceptances and Knowings are, respectively, uninterrupted Paths and Paths of Release.
> Because of seeing what was unseen, the Path of Seeing comprises fifteen moments among them.

### Bhāṣya-informed study translation

> Each Acceptance is a Path of Immediacy and each Knowing a Path of Release.
> Of the sixteen moments, the first fifteen constitute the Path of Seeing,
> for it is here that the Truths previously unseen come to be seen.

## 6. Philosophical Translation

What can the sixteenth moment see for the first time? The
fifteenth moment itself. Vasubandhu allows the objection its
full force. A new event can become an object of Knowledge even
after the Truth to which it belongs has been seen.

The converse matters equally. The first seven Knowings each
return to the Support of the preceding Acceptance. They belong
to Seeing because the first Seeing of the Truths is still under
way. To place a Knowing on the Path we must ask what has been
completed in the course of which it is a moment.

## 7. Technical Vocabulary

- **Kṣānti** — Acceptance, here the act that severs afflictive acquisition.
- **Ānantaryamārga** — Path of Immediacy or uninterrupted Path. Nothing can intervene to obstruct that severance.
- **Vimuktimārga** — Path of Release. Knowing arises together with acquisition of disconnection.
- **Kleśaprāpti** — afflictive acquisition, the bond to be severed.
- **Visaṃyogaprāpti** — acquisition of disconnection, distinguished from the act of severance.
- **Darśanamārga** — Path of Seeing, ending with Acceptance of Anvaya-Knowing concerning the Path.
- **Bhāvanāmārga** — Path of Cultivation, beginning here with Anvaya-Knowing concerning the Path.

## 8. Logical Determination

*Function* records what each kind of moment does. *Seeing* and
*Cultivation* locate particular moments within this realization.
The identifiers follow [6.26](VAK_6.26.md). The suffixes *a, u*
mark Acceptances and *k, v* Knowings. *pu* and *pv* are the
last pair. *Paired* links each Acceptance to the Knowing on
that same Support.

The verse gives the criterion for the Path as a whole. The
model separately records that the last Knowing can take the
previously unseen Acceptance as its object. *UnseenTruthAt*
concerns a previously unseen Truth coming into view there.

```nltk-sem
distribution : (Function(acceptance,immediacy) & Function(knowing,release))
boundary : (Criterion(seeing,unseentruth) & Within(seeing,realization) & MomentCount(seeing,fifteen))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Function(acceptance,immediacy) & Function(knowing,release) & Criterion(seeing,unseentruth) & Within(seeing,realization) & MomentCount(seeing,fifteen))
# THEORY acts
# EXPECT acts T
(Severs(acceptance,afflictiveacquisition) & ArisesWith(knowing,disconnectionacquisition) & -ArisesWith(acceptance,disconnectionacquisition))
# THEORY pairs
# EXPECT pairs T
(all x.(Acceptance(x) <-> exists y.Paired(x,y)) & all y.(Knowing(y) <-> exists x.Paired(x,y)) & all x y.(Paired(x,y) -> (Acceptance(x) & Knowing(y))))
# THEORY boundary
# EXPECT boundary T
all x.((Seeing(x) <-> (Acceptance(x) | (Knowing(x) & IncompleteAt(x)))) & (Cultivation(x) <-> (x = pv)))
# THEORY last
# EXPECT last T
(Seeing(pu) & Knowing(pv) & -Seeing(pv) & SeesNewMoment(pv,pu) & -UnseenTruthAt(pv))
# THEORY overreach
# EXPECT overreach F
all x.(MaintainsAbandonment(x) -> Seeing(x))
# THEORY reasons
# EXPECT reasons T
(Fruit(pv) & Cultivates(pv,eightknowings) & Cultivates(pv,sixteenaspects) & Relinquishes(pv,priorpath) & Continues(pv))
```

```nltk-valuation
acceptance => acceptance
knowing => knowing
immediacy => immediacy
release => release
seeing => seeing
unseentruth => unseentruth
realization => realization
fifteen => fifteen
afflictiveacquisition => afflictiveacquisition
disconnectionacquisition => disconnectionacquisition
pu => pu
pv => pv
eightknowings => eightknowings
sixteenaspects => sixteenaspects
priorpath => priorpath
Function => {(acceptance,immediacy),(knowing,release)}
Criterion => {(seeing,unseentruth)}
Within => {(seeing,realization)}
MomentCount => {(seeing,fifteen)}
Severs => {(acceptance,afflictiveacquisition)}
ArisesWith => {(knowing,disconnectionacquisition)}
Acceptance => {sa,su,oa,ou,ca,cu,pa,pu}
Knowing => {sk,sv,ok,ov,ck,cv,pk,pv}
Paired => {(sa,sk),(su,sv),(oa,ok),(ou,ov),(ca,ck),(cu,cv),(pa,pk),(pu,pv)}
IncompleteAt => {sk,sv,ok,ov,ck,cv,pk}
Seeing => {sa,sk,su,sv,oa,ok,ou,ov,ca,ck,cu,cv,pa,pk,pu}
Cultivation => {pv}
SeesNewMoment => {(pv,pu)}
UnseenTruthAt => {}
MaintainsAbandonment => {pv}
Fruit => {pv}
Cultivates => {(pv,eightknowings),(pv,sixteenaspects)}
Relinquishes => {(pv,priorpath)}
Continues => {pv}
```

## 9. Interpretive Note

The grammar of *yathākramam* pairs two functions. A different
division emerges when we ask which Path the moments belong to.
The final pair shares a Support across the very boundary between
Seeing and Cultivation. Thus the distinction in [6.27](VAK_6.27.md)
between Support and Work acquires a particularly precise example
in the [commentary](VAK_6.28_bhasya.md).

## 10. OWL++ Seed

```text
Class: AcceptanceMoment
Class: KnowingMoment
Class: UninterruptedPath
  SanskritLabel: ānantaryamārga
Class: LiberationPath
  SanskritLabel: muktimārga
Class: PathOfSeeing
Class: PathOfCultivation
Class: PreviouslyUnseenTruth
Class: SeenTruth
Class: AfflictivePossession
  SanskritLabel: kleśaprāpti
Class: AcquisitionOfDisconnection
  SanskritLabel: visaṃyogaprāpti
Class: FifteenthMoment
Class: SixteenthMoment

ObjectProperty: hasPathFunction
ObjectProperty: severs
ObjectProperty: arisesWith
ObjectProperty: transforms
ObjectProperty: terminatesWhen
ObjectProperty: generatesSuccessor

AcceptanceMoment Facts:
  hasPathFunction UninterruptedPath
  severs AfflictivePossession

KnowingMoment Facts:
  hasPathFunction LiberationPath
  arisesWith AcquisitionOfDisconnection

PathOfSeeing Facts:
  transforms PreviouslyUnseenTruth
  terminatesWhen CompleteTruthFieldIsSeen
  generatesSuccessor PathOfCultivation

FifteenthMoment completes PathOfSeeing
SixteenthMoment initiates PathOfCultivation

Constraint: Acceptance and Knowing perform distinct but necessarily paired functions.
Constraint: The Path of Seeing contains fifteen, not sixteen, moments.
Constraint: Novelty of a moment does not entail that its Truth as Support remains unseen.
BhāṣyaRule: The first seven Knowing-moments remain within Seeing because the total first-seeing sequence is unfinished.
```
