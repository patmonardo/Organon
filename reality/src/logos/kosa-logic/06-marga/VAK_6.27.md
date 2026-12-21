# VAK_6.27 — Sixteen Moments and Three Senses of Realization

## 1. Sanskrit (Devanāgarī)

```sanskrit
इति षोडशचित्तोऽयं सत्याभिसमयस्त्रिधा ।
दर्शनालम्बकार्याख्यः सोऽग्रधर्मैकभूमिकः ॥ ६.२७ ॥
```

## 2. Sanskrit (IAST)

```text
iti ṣoḍaśacitto 'yaṃ satyābhisamayas tridhā |
darśanālambakāryākhyaḥ so 'gradharmaikabhūmikaḥ || 6.27 ||
```

*Iti*, “thus,” gathers up the four moments for each of the four
Truths in [6.26](VAK_6.26.md). The question now is how anyone
could speak of a single realization. The answer turns on what is
being counted.

The verse agrees with `Vasubandhu/Sources/vakobhau.txt`, lines
1058–1059, with external sandhi in *satyābhisamayas tridhā*
where the separate text prints *satyābhisamayaḥ tridhā*.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *iti* | indeclinable | thus, in the order just explained |
| *ṣoḍaśa-cittaḥ* | masculine nominative singular possessive compound | comprising sixteen moments of consciousness |
| *ayam* | masculine nominative singular demonstrative | this, pointing back to the sequence |
| *satya-abhisamayaḥ* | masculine nominative singular | direct realization of the Truths |
| *tridhā* | adverb in *-dhā* | in three ways |
| *darśana-ālamba-kārya-ākhyaḥ* | masculine nominative singular adjective | named according to Seeing, Support and Work |
| *saḥ* | masculine nominative singular demonstrative | that same realization |
| *agra-dharma-eka-bhūmikaḥ* | masculine nominative singular adjective | sharing one ground with the Highest Mundane Dharmas |

```text
# tokens: iti ṣoḍaśa-cittaḥ ayam satya-abhisamayaḥ tridhā darśana-ālamba-kārya-ākhyaḥ saḥ agra-dharma-eka-bhūmikaḥ
```

## 4. Grammar

**What is sixteen?** The prose resolves *iti* as *anena krameṇa*,
“in this order,” and supplies *bhavati*. The singular *ayam*
agrees with *abhisamayaḥ*. The sixteen are internal to the
possessive compound. Compare the prose's *ṣoḍaśacittakaḥ*
and then its explicit plural *etāni ṣoḍaśa cittāni*. In
*ṣoḍaśacitto ’yam*, final *-aḥ* becomes *-o* and initial *a*
is elided. The final *-s* before *tridhā* represents *-ḥ*.

**What is threefold?** The commentary glosses *satya-* with
the genitive plural *satyānām*. It then distributes the three
names across this one realization. Internally *darśana + ālamba*
and *kārya + ākhya* each contract to long *ā*. The verse's
*ālamba* is expanded to *ālambana* in the prose. The two
occurrences of *api*, “also,” extend participation first to
associated and then even to dissociated factors.

**What is one?** In *so ’gradharmaikabhūmikaḥ* resolve *saḥ +
agra-* and *dharma + eka*. The pronoun resumes *ayam* after
the intervening argument. The prose's *yadbhūmikaḥ ... tadbhūmikāni*
means “on whatever ground ... on that ground.” The relative
clause concerns the preceding Highest Mundane Dharma. Its
correlative applies to every one of the sixteen moments.

The chart shares the referent across the three predicates. It
retains each compound as one token. The dependency analysis
takes *abhisamayaḥ* as the head of the nominal sentence.

```nltk-fcfg
% start S
# tokens: iti ṣoḍaśa-cittaḥ ayam satya-abhisamayaḥ tridhā darśana-ālamba-kārya-ākhyaḥ saḥ agra-dharma-eka-bhūmikaḥ
S[SEM=<(?order(?r) & ?count(?r) & ?modes(?r) & ?ground(?r))>] -> THUS[SEM=?order] COUNT[CASE=nom,NUM=?n,GEN=?g,SEM=?count] THIS[CASE=nom,NUM=?n,GEN=?g,REF=?r] HEAD[CASE=nom,NUM=?n,GEN=?g,SEM=?r] MODES[NUM=?n,GEN=?g,SEM=?modes] LAST[NUM=?n,GEN=?g,REF=?r,SEM=?ground]
MODES[NUM=?n,GEN=?g,SEM=<?three(?names)>] -> THREE[SIZE=?k,SEM=?three] NAMES[CASE=nom,NUM=?n,GEN=?g,SIZE=?k,SEM=?names]
LAST[NUM=?n,GEN=?g,REF=?r,SEM=?ground] -> THAT[CASE=nom,NUM=?n,GEN=?g,REF=?r] GROUND[CASE=nom,NUM=?n,GEN=?g,SEM=?ground]
THUS[SEM=<\x.InOrder(x)>] -> 'iti'
COUNT[CASE=nom,NUM=sg,GEN=m,SEM=<\x.MomentCount(x,sixteen)>] -> 'ṣoḍaśa-cittaḥ'
THIS[CASE=nom,NUM=sg,GEN=m,REF=<realization>] -> 'ayam'
HEAD[CASE=nom,NUM=sg,GEN=m,SEM=<realization>] -> 'satya-abhisamayaḥ'
THREE[SIZE=three,SEM=<\P x.(Threefold(x) & P(x))>] -> 'tridhā'
NAMES[CASE=nom,NUM=sg,GEN=m,SIZE=three,SEM=<\x.(Mode(x,seeing) & Mode(x,support) & Mode(x,work))>] -> 'darśana-ālamba-kārya-ākhyaḥ'
THAT[CASE=nom,NUM=sg,GEN=m,REF=<realization>] -> 'saḥ'
GROUND[CASE=nom,NUM=sg,GEN=m,SEM=<\x.SameGround(x,highest)>] -> 'agra-dharma-eka-bhūmikaḥ'
```

```nltk-dep
'satya-abhisamayaḥ' -> 'iti' | 'ṣoḍaśa-cittaḥ' | 'ayam' | 'darśana-ālamba-kārya-ākhyaḥ' | 'agra-dharma-eka-bhūmikaḥ'
'darśana-ālamba-kārya-ākhyaḥ' -> 'tridhā'
'agra-dharma-eka-bhūmikaḥ' -> 'saḥ'
```

## 5. Translation

### Literal Translation

> Thus this direct realization of the Truths comprises sixteen moments of
> consciousness. It is threefold, named after Seeing, Support and Work.
> It has one ground in common with the Highest Dharmas.

### Bhāṣya-informed study translation

> In this order the Truths are directly realized in sixteen moments of consciousness.
> Direct realization has three senses, through Seeing, through Support and through Work.
> All sixteen moments occur on the same ground as the preceding Highest Mundane Dharmas.

## 6. Philosophical Translation

While I see suffering as suffering, what am I doing about its
Origin? In the case Vasubandhu accepts, I am abandoning it.
I directly actualize Cessation and cultivate the Path. The four
Truths can thus be distinguished by the work appropriate to
each even while suffering alone is being seen.

The distinction also runs through a single act of cognition.
Feeling shares the Support of Prajñā. Does feeling therefore
discriminate the Truth? The commentary reserves that office for
uncontaminated Prajñā.

## 7. Technical Vocabulary

- **Satyābhisamaya** — direct realization of the Truths, here counted in moments of *citta*.
- **Darśanābhisamaya** — realization through Seeing, by uncontaminated Prajñā.
- **Ālambanābhisamaya** — realization through Support, including associated factors directed to the same Truth.
- **Kāryābhisamaya** — realization through Work, extending even to factors dissociated from mind that contribute to the same work.
- **Ākārabheda** — difference of aspects. Seeing suffering as suffering and Origin as Origin entails different determinations.
- **Ekābhisamaya** — a single direct realization. The force of “single” depends on which claim is under discussion.
- **Ekabhūmika** — grounded on the same meditative level.

## 8. Logical Determination

The chart states the verse. The valuation below examines the
commentary's case *duḥkhe dṛśyamāne*, “while suffering is being
seen.” *Participates* relates factors to senses of realization.
*Realized* relates Truths to those senses at this point alone.
*Task* gives the operation proper to each Truth. The three
claims about unity are indexed separately. The question of
intervening emergence stays open.

The moment identifiers follow [6.26 §8](VAK_6.26.md#8-logical-determination).
*Ground* uses one example from the six alternatives in
[6.20](VAK_6.20.md). The regression tests vary that choice.

```nltk-sem
sequence : (InOrder(realization) & MomentCount(realization,sixteen))
senses : (Threefold(realization) & Mode(realization,seeing) & Mode(realization,support) & Mode(realization,work))
ground : SameGround(realization,highest)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(InOrder(realization) & MomentCount(realization,sixteen) & Threefold(realization) & Mode(realization,seeing) & Mode(realization,support) & Mode(realization,work) & SameGround(realization,highest))
# THEORY scope
# EXPECT scope T
all x.((Participates(x,seeing) <-> (x = prajna)) & (Participates(x,support) <-> ((x = prajna) | (x = feeling))) & (Participates(x,work) <-> ((x = prajna) | (x = feeling) | (x = discipline) | (x = arising))))
# THEORY seeing_now
# EXPECT seeing_now T
all x.((Realized(x,seeing) <-> (x = suffering)) & (Realized(x,support) <-> (x = suffering)))
# THEORY work_now
# EXPECT work_now T
(Realized(suffering,work) & Realized(origin,work) & Realized(cessation,work) & Realized(path,work) & Task(suffering,comprehend) & Task(origin,abandon) & Task(cessation,actualize) & Task(path,cultivate))
# THEORY unity
# EXPECT unity T
(-Admitted(singlevision) & Admitted(mastery) & Admitted(cooperation) & Open(emergence))
# THEORY ground
# EXPECT ground T
(exists y.Ground(highest,y) & all x y.((Ground(highest,x) & Ground(highest,y)) -> (x = y)) & all x.(Moment(x) -> all y.(Ground(x,y) <-> Ground(highest,y))))
```

```nltk-valuation
realization => realization
sixteen => sixteen
seeing => seeing
support => support
work => work
highest => highest
prajna => prajna
feeling => feeling
discipline => discipline
arising => arising
suffering => suffering
origin => origin
cessation => cessation
path => path
comprehend => comprehend
abandon => abandon
actualize => actualize
cultivate => cultivate
singlevision => singlevision
mastery => mastery
cooperation => cooperation
emergence => emergence
InOrder => {realization}
MomentCount => {(realization,sixteen)}
Threefold => {realization}
Mode => {(realization,seeing),(realization,support),(realization,work)}
SameGround => {(realization,highest)}
Participates => {(prajna,seeing),(prajna,support),(prajna,work),(feeling,support),(feeling,work),(discipline,work),(arising,work)}
Realized => {(suffering,seeing),(suffering,support),(suffering,work),(origin,work),(cessation,work),(path,work)}
Task => {(suffering,comprehend),(origin,abandon),(cessation,actualize),(path,cultivate)}
Admitted => {mastery,cooperation}
Open => {emergence}
Moment => {sa,sk,su,sv,oa,ok,ou,ov,ca,ck,cu,cv,pa,pk,pu,pv}
Ground => {(highest,first),(sa,first),(sk,first),(su,first),(sv,first),(oa,first),(ok,first),(ou,first),(ov,first),(ca,first),(ck,first),(cu,first),(cv,first),(pa,first),(pk,first),(pu,first),(pv,first)}
```

## 9. Interpretive Note

In [6.26](VAK_6.26.md) two acts share one Support. Here one
act of Seeing can accomplish work concerning several Truths.
For the Organon study this gives a practical rule. Ask separately
what is seen, what shares its Support, and what is accomplished.
The [Bhāṣya](VAK_6.27_bhasya.md) shows how a claim about unity
changes its force as we pass from one question to the next.

## 10. OWL++ Seed

```text
Class: DirectRealizationOfTruths
  SanskritLabel: satyābhisamaya
Class: SixteenMomentSequence
Class: SeeingRealization
  SanskritLabel: darśanābhisamaya
Class: SupportRealization
  SanskritLabel: ālambanābhisamaya
Class: FunctionalRealization
  SanskritLabel: kāryābhisamaya
Class: UncontaminatedPrajna
Class: AssociatedMentalFactor
Class: DissociatedPathFactor
Class: HighestMundaneDharma
Class: MeditativeGround
Class: TruthSpecificMode

ObjectProperty: consistsOf
ObjectProperty: seesThrough
ObjectProperty: sharesSupportWith
ObjectProperty: accomplishesWorkThrough
ObjectProperty: occursOnSameGroundAs
ObjectProperty: determinesCultivationOf

DirectRealizationOfTruths Facts:
  consistsOf SixteenMomentSequence
  seesThrough UncontaminatedPrajna
  occursOnSameGroundAs HighestMundaneDharma

SeeingRealization seesThrough UncontaminatedPrajna
SupportRealization sharesSupportWith AssociatedMentalFactor
FunctionalRealization accomplishesWorkThrough DissociatedPathFactor
SeeingRealization determinesCultivationOf PathOfCultivation

Constraint: The sixteen successive moments constitute one integrated direct realization.
Constraint: Functional unity does not entail simultaneous seeing of all Four Truths.
Constraint: Truth-specific modes remain distinct within realization.
BhāṣyaRule: Cultivation proceeds according to the determinate form disclosed by Seeing.
```
```
