# VAK_6.21 — Basis, Acquisition and Relinquishment

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामाश्रयाण्यग्रधर्मान् द्व्याश्रयान् लभतेऽङ्गना ।
भूमित्यागात्त्यजत्यार्यस्तान्यनार्यस्तु मृत्युना ॥ ६.२१ ॥
```

## 2. Sanskrit (IAST)

```text
kāmāśrayāṇy agradharmān dvyāśrayān labhate 'ṅganā |
bhūmityāgāt tyajaty āryas tāny anāryas tu mṛtyunā || 6.21 ||
```

The [preceding verse](VAK_6.20.md) asked on which grounds
the four roots occur. Here the commentary carries all four
across the boundary of the stanza and asks what living Basis
sustains them. The distinction returns when the practitioner
relinquishes a root.

The study reads *dvyāśrayān* with [Gokhale, p. 93, VI.22](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
Compare [Pradhan, pp. 346–347, VI.21](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=183).
The separate local verse (`vakobhau.txt`, lines 1046–1047)
has *dvayāśrayān*. The [running text](VAK_6.21_bhasya.md#2-continuous-sanskrit)
has *dvacyāśrayān* twice. The short reading gives eight
syllables in the second quarter, *dvyā-śra-yān la-bha-te
’ṅga-nā*. The separate local reading gives nine.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *kāma-āśrayāṇi* | neuter nominative plural, possessive compound | having a Basis in the Desire Realm |
| *agra-dharmān* | masculine accusative plural | the Highest Mundane Dharmas |
| *dvi-āśrayān* | masculine accusative plural, possessive compound | having the two bodily Bases |
| *labhate* | third singular present middle of √*labh* | acquires |
| *aṅganā* | feminine nominative singular | a woman |
| *bhūmi-tyāgāt* | masculine ablative singular | through relinquishing the ground |
| *tyajati* | third singular present active of √*tyaj* | relinquishes |
| *āryaḥ* | masculine nominative singular | a Noble practitioner |
| *tāni* | neuter accusative plural of *tad* | those [four wholesome roots] |
| *anāryaḥ* | masculine nominative singular | a non-Noble practitioner, glossed as *pṛthagjana* |
| *tu* | contrastive particle | introduces the second rule |
| *mṛtyunā* | masculine instrumental singular of *mṛtyu* | through death |

```text
# tokens: kāma-āśrayāṇi agra-dharmān dvi-āśrayān labhate aṅganā bhūmi-tyāgāt tyajati āryaḥ tāni anāryaḥ tu mṛtyunā
```

## 4. Grammar

**Four, then one, then four again.** The opening phrase in
the prose is *sarvāṇy api tv etāni catvāri*, “all these four.”
Its neuter plural completes *kāmāśrayāṇi*. Before the following
vowel the final *i* becomes *y*. That sandhi brings two clauses
together on the page. The masculine accusative *agradharmān*
already belongs to the next clause. In the second line the
neuter *tāni* resumes all four roots.

**Who acquires what?** In *dvi + āśrayān*, *i* becomes *y*
before *ā*. The accusative *dvyāśrayān* agrees with
*agradharmān*. It describes the forms of the Highest Dharmas
acquired. The nominative *aṅganā*, with initial *a* elided
after *labhate*, names the person acquiring them. The
commentary makes the scope of “two” explicit by contrasting
*ubhayāśrayāṇi* with *puruṣāśrayān eva*.

**What is relinquished?** In *bhūmityāgāt tyajati* the
action noun *tyāga* and the finite verb share √*tyaj*.
Their objects differ. The ablative explains what happens to
the ground. The accusative *tāni* identifies the roots that
the practitioner thereby relinquishes. The prose identifies
the relevant ground as the one on which the roots were acquired.

**One verb, two constructions.** Resolve *tyajaty āryas tāny
anāryas tu* as *tyajati āryaḥ tāni anāryaḥ tu*. The second
subject inherits both *tyajati* and *tāni*. The instrumental
*mṛtyunā* supplies a new circumstance of relinquishment.

The grammar unifies the referent of *tāni* with the roots
of the opening clause. The two applications of the same
verb below model the ellipsis. The ablative and instrumental
remain distinct in the syntax.

```nltk-fcfg
% start S
# tokens: kāma-āśrayāṇi agra-dharmān dvi-āśrayān labhate aṅganā bhūmi-tyāgāt tyajati āryaḥ tāni anāryaḥ tu mṛtyunā
S[SEM=<(?basis(?r) & ?gain & ?loss)>] -> BASIS[CASE=nom,NUM=?n,GEN=?g,REF=?r,SEM=?basis] GAIN[SEM=?gain] LOSS[NUM=?n,GEN=?g,REF=?r,SEM=?loss]
GAIN[SEM=<?get(?who,?what,?kind)>] -> HIGHEST[CASE=acc,NUM=?n,GEN=?g,SEM=?what] BOTH[CASE=acc,NUM=?n,GEN=?g,SEM=?kind] GET[NUM=?v,VOICE=middle,SEM=?get] WOMAN[CASE=nom,NUM=?v,SEM=?who]
LOSS[NUM=?n,GEN=?g,REF=?r,SEM=<(?lose(?a,?r,?cause) & ?lose(?b,?r,?death))>] -> LEAVING[CASE=abl,SEM=?cause] LOSE[NUM=?v,VOICE=active,SEM=?lose] NOBLE[CASE=nom,NUM=?v,SEM=?a] THOSE[CASE=acc,NUM=?n,GEN=?g,REF=?r] ORDINARY[CASE=nom,NUM=?v,SEM=?b] TURN DEATH[CASE=ins,SEM=?death]
BASIS[CASE=nom,NUM=pl,GEN=n,REF=<roots>,SEM=<\x.LivingBasis(x,desire)>] -> 'kāma-āśrayāṇi'
HIGHEST[CASE=acc,NUM=pl,GEN=m,SEM=<highest>] -> 'agra-dharmān'
BOTH[CASE=acc,NUM=pl,GEN=m,SEM=<both>] -> 'dvi-āśrayān'
GET[NUM=sg,VOICE=middle,SEM=<\x y z.Acquires(x,y,z)>] -> 'labhate'
WOMAN[CASE=nom,NUM=sg,GEN=f,SEM=<woman>] -> 'aṅganā'
LEAVING[CASE=abl,SEM=<groundloss>] -> 'bhūmi-tyāgāt'
LOSE[NUM=sg,VOICE=active,SEM=<\x y z.Relinquishes(x,y,z)>] -> 'tyajati'
NOBLE[CASE=nom,NUM=sg,SEM=<noble>] -> 'āryaḥ'
THOSE[CASE=acc,NUM=pl,GEN=n,REF=<roots>] -> 'tāni'
ORDINARY[CASE=nom,NUM=sg,SEM=<ordinary>] -> 'anāryaḥ'
TURN -> 'tu'
DEATH[CASE=ins,SEM=<death>] -> 'mṛtyunā'
```

```nltk-dep
'tyajati' -> 'kāma-āśrayāṇi' | 'labhate' | 'bhūmi-tyāgāt' | 'āryaḥ' | 'tāni' | 'anāryaḥ'
'labhate' -> 'agra-dharmān' | 'aṅganā'
'agra-dharmān' -> 'dvi-āśrayān'
'anāryaḥ' -> 'tu' | 'mṛtyunā'
```

## 5. Translation

### Literal Translation

> [All four] have their Basis in the Desire Realm. A woman
> acquires the Highest Dharmas of both Bases. A Noble practitioner
> relinquishes those [roots] through relinquishing the ground,
> an ordinary practitioner through death.

### Bhāṣya-informed study translation

> All four wholesome roots have a living Basis in the Desire
> Realm. A woman acquires the Highest Mundane Dharmas associated
> with both the female and the male Basis. A Noble practitioner
> relinquishes the roots on leaving the ground on which they
> were acquired. An ordinary practitioner relinquishes them at
> death, whether or not the ground changes.

## 6. Philosophical Translation

> I can ask where a capacity was first cultivated, where it
> becomes manifest and what sustains its possession. The place
> of its first arising does not by itself tell me where it can
> appear again. To understand its loss I must also know what
> has changed for the person who acquired it.

This Organon reading takes up the question of the future
raised in [6.19](VAK_6.19.md). The commentary supplies a
specific test for the first three roots. A later manifestation
can depend on an earlier production under different conditions.

## 7. Technical Vocabulary

**Āśraya, bhūmi and ālambana.** The living Basis belongs to
the Desire Realm. The ground is the level on which the root
is acquired, as in [6.20](VAK_6.20.md). The Support is what
the practice takes up, such as the suffering of the Desire
Realm in 6.19. Each construction gives the Desire Realm a
different possible role.

**Utpatti and saṃmukhībhāva — arising and becoming manifest.**
The compound *utpāditapūrvāṇām* adds a history to the second
term. The first three can become manifest among gods when
previously produced. The fourth can first arise there.

**Lābha and tyāga — acquisition and relinquishment.** The
verse uses *labhate* and *tyajati*. The Bhāṣya relates each
root to the ground on which it was acquired. Compare the
distinction between obtaining and possession in
[2.36](../02-indriya/VAK_2.36.md).

**Nikāyasabhāga — common class-character.** The commentary
explains death by the relinquishment of the common
class-character of this life. Compare the treatment of
the life-Faculty in [2.45](../02-indriya/VAK_2.45_bhasya.md)
and the projection of a birth in [4.95](../04-karma/VAK_4.95.md).

## 8. Logical Determination

**First arising and later manifestation.** In the model
*First* and *CanManifest* record possibilities. For the first
three roots the human case is restricted to the three continents
of the commentary. The comparison among gods varies the history
while holding the setting fixed.

| Roots | First arising among humans | First arising among gods | Among gods after prior production |
|---|---|---|---|
| Heat, Summits, Acceptance | On three continents | Excluded | Can become manifest |
| Highest Mundane Dharmas | Admitted | Admitted | No separate later case asserted here |

**Acquisition according to the Bhāṣya.** The first column of
*Obtains* identifies the practitioner. The last identifies the
bodily Basis of the dharmas acquired. Each cell lists the Bases
admitted in the text's account.

| Practitioner | Heat, Summits, Acceptance | Highest Mundane Dharmas |
|---|---|---|
| Woman | Female and male | Female and male |
| Man | Female and male | Male only |

**Relinquishment.** The commentary gives a relative rule for
the Noble practitioner. For a particular root, the ground left
must be the ground of its acquisition. The model takes two
acquisitions on distinct grounds and tests what follows when
one ground is left. The examples are schematic. For the ordinary
practitioner the cases compare death with and without a change
of ground. The model restricts this test to the death clause.
[6.22](VAK_6.22.md) adds regression for the first two roots.

```nltk-sem
basis : LivingBasis(roots,desire)
acquisition : Acquires(woman,highest,both)
noble : Relinquishes(noble,roots,groundloss)
ordinary : Relinquishes(ordinary,roots,death)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(LivingBasis(roots,desire) & Acquires(woman,highest,both) & Relinquishes(noble,roots,groundloss) & Relinquishes(ordinary,roots,death))
# THEORY living_basis
# EXPECT living_basis T
all x.(Root(x) -> LivingBasis(x,desire))
# THEORY arising
# EXPECT arising T
(Continents(human,three) & all x.(Root(x) -> (First(x,human) & (First(x,gods) <-> (x = highest)))))
# THEORY manifestation
# EXPECT manifestation T
all x.((Root(x) & -(x = highest)) -> (CanManifest(x,gods,prior) & -CanManifest(x,gods,fresh)))
# THEORY manifestation_implies_first
# EXPECT manifestation_implies_first F
all x.(CanManifest(x,gods,prior) -> First(x,gods))
# THEORY bodily_bases
# EXPECT bodily_bases T
all x.(Root(x) -> (Obtains(woman,x,female) & Obtains(woman,x,male) & Obtains(man,x,male) & (Obtains(man,x,female) <-> -(x = highest))))
# THEORY cessation
# EXPECT cessation T
(AcquiredCessation(man,femalestatus) & NonDiscriminativeCessation(femalestatus))
# THEORY acquired_ground
# EXPECT acquired_ground T
all x.(Held(x) -> (NobleLoss(x) <-> exists y.(AcquiredOn(x,y) & Leaves(y))))
# THEORY leaving_one_loses_all
# EXPECT leaving_one_loses_all F
all x.(Held(x) -> NobleLoss(x))
# THEORY death
# EXPECT death T
(ChangesGround(changed) & -ChangesGround(unchanged) & EndsClass(changed) & EndsClass(unchanged) & OrdinaryLoss(changed) & OrdinaryLoss(unchanged))
# THEORY change_required
# EXPECT change_required F
all x.(OrdinaryLoss(x) -> ChangesGround(x))
```

```nltk-valuation
roots => roots
desire => desire
woman => woman
man => man
highest => highest
both => both
noble => noble
ordinary => ordinary
groundloss => groundloss
death => death
human => human
gods => gods
three => three
prior => prior
fresh => fresh
female => female
male => male
femalestatus => femalestatus
changed => changed
unchanged => unchanged
Root => {heat,summits,acceptance,highest}
LivingBasis => {(roots,desire),(heat,desire),(summits,desire),(acceptance,desire),(highest,desire)}
Acquires => {(woman,highest,both)}
Relinquishes => {(noble,roots,groundloss),(ordinary,roots,death)}
Continents => {(human,three)}
First => {(heat,human),(summits,human),(acceptance,human),(highest,human),(highest,gods)}
CanManifest => {(heat,gods,prior),(summits,gods,prior),(acceptance,gods,prior)}
Obtains => {(woman,heat,female),(woman,heat,male),(woman,summits,female),(woman,summits,male),(woman,acceptance,female),(woman,acceptance,male),(woman,highest,female),(woman,highest,male),(man,heat,female),(man,heat,male),(man,summits,female),(man,summits,male),(man,acceptance,female),(man,acceptance,male),(man,highest,male)}
AcquiredCessation => {(man,femalestatus)}
NonDiscriminativeCessation => {femalestatus}
Held => {acquisitiona,acquisitionb}
AcquiredOn => {(acquisitiona,grounda),(acquisitionb,groundb)}
Leaves => {grounda}
NobleLoss => {acquisitiona}
ChangesGround => {changed}
EndsClass => {changed,unchanged}
OrdinaryLoss => {changed,unchanged}
```

The acquisition and cessation entries represent the particular
explanation offered in this passage. *Man* in the cessation
example denotes the practitioner at the threshold of the
Highest Mundane Dharmas. The example supplies no general rule
about all men or all stages.

## 9. Interpretive Note

Consider someone among the gods for whom Heat becomes manifest.
The present setting alone would give the wrong answer to the
question “Where did this first arise?” The commentary requires
an earlier production. In the case of the fourth root the same
setting admits an initial arising. This gives our study of the
Wheel a precise distinction between the return of an acquired
capacity and a beginning.

## 10. OWL++ Seed

```text
Class: FactorConduciveToPenetration
Class: HighestMundaneDharma
  SubClassOf: FactorConduciveToPenetration
Class: WomanAcquiringHighestMundaneDharma
Class: ManAcquiringHighestMundaneDharma
Class: DesireRealmLivingBasis
Class: FemaleBodilyBasis
Class: MaleBodilyBasis
Class: MeditativeGround
Class: NoblePractitioner
Class: NonNoblePractitioner
Class: GroundAbandonment
Class: Death
Class: InitialProduction
Class: LaterManifestation

ObjectProperty: hasLivingBasis
ObjectProperty: obtainedWithBasis
ObjectProperty: acquiredOnGround
ObjectProperty: firstProducedUnder
ObjectProperty: laterManifestUnder
ObjectProperty: relinquishedThrough

FactorConduciveToPenetration Facts:
  hasLivingBasis DesireRealmLivingBasis

WomanAcquiringHighestMundaneDharma Facts:
  obtainedWithBasis FemaleBodilyBasis
  obtainedWithBasis MaleBodilyBasis

ManAcquiringHighestMundaneDharma Facts:
  obtainedWithBasis MaleBodilyBasis

NoblePractitioner Facts:
  relinquishedThrough GroundAbandonment

NonNoblePractitioner Facts:
  relinquishedThrough Death

Constraint: Living Basis and meditative ground are distinct dimensions.
Constraint: Later manifestation does not entail repetition of the conditions of first production.
BhāṣyaRule: A Noble practitioner relinquishes a preparatory root only by leaving its acquired ground.
BhāṣyaRule: A non-Noble practitioner relinquishes preparatory roots with the ending of the present life-continuum.
```
