# VAK_6.26 — Dharma and Anvaya in the Four Truths

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामदुःखे ततोऽत्रैव धर्मज्ञानं तथा पुनः ।
शेषे दुःखेऽन्वयक्षान्तिज्ञाने सत्यत्रये तथा ॥ ६.२६ ॥
```

## 2. Sanskrit (IAST)

```text
kāmaduḥkhe tato 'traiva dharmajñānaṃ tathā punaḥ |
śeṣe duḥkhe 'nvayakṣāntijñāne satyatraye tathā || 6.26 ||
```

The verse follows `vakobhau.txt`, lines 1056–1057. Read its
first word with the question at the end of [6.25](VAK_6.25_bhasya.md).
The commentary asks what the first uncontaminated Acceptance takes
as Support. The answer is already the beginning of this verse.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| *kāma-duḥkhe* | neuter locative singular | with respect to suffering in the Desire Realm |
| *tataḥ* | ablatival adverb | then, immediately after that Acceptance |
| *atra eva* | locative adverb with restrictive particle | precisely here, with respect to that very suffering |
| *dharma-jñānam* | neuter nominative singular | Dharma-Knowing arises |
| *tathā punaḥ* | adverbs | likewise in turn |
| *śeṣe duḥkhe* | agreeing neuter locatives singular | with respect to the remaining suffering |
| *anvaya-kṣānti-jñāne* | neuter nominative dual | Anvaya-Acceptance and Anvaya-Knowing |
| *satya-traye* | neuter locative singular of a collective | with respect to the group of three Truths |
| *tathā* | adverb of manner | in the same fourfold order |

```text
# tokens: kāma-duḥkhe tataḥ atra eva dharma-jñānam tathā punaḥ śeṣe duḥkhe anvaya-kṣānti-jñāne satya-traye tathā
```

## 4. Grammar

**One locative across the verse boundary.** *Kāmaduḥkhe* answers
*kasminn ālambane?* Its reference is carried into *tato ’traiva*
(*tataḥ + atra + eva*). The prose supplies *utpadyate*, “arises,”
and expands the adverb into a second locative, *atraiva kāmāvacare
duḥkhe*. The chart binds both acts to one Support. The first act
is supplied by the preceding verse.

**The three endings in -e.** In *śeṣe duḥkhe ’nvayakṣāntijñāne*
the first two words agree in the locative singular. The third
begins with elided *a* and ends in the nominative dual. The prose
unpacks it into two successive singular subjects with their own
verbs. It also expands *kṣānti* to *anvayajñānakṣānti*.

**Two scopes of tathā.** The first carries the pair over to the
remaining suffering. The second carries all four moments over to
each of the other Truths. In the dependency grammar the repeated
word is disambiguated by position and projectivity. The feature
grammar gives the two occurrences different complements.

```nltk-fcfg
% start S
# tokens: kāma-duḥkhe tataḥ atra eva dharma-jñānam tathā punaḥ śeṣe duḥkhe anvaya-kṣānti-jñāne satya-traye tathā
S[SEM=<(?first & ?second & ?rest)>] -> FIRST[SEM=?first] SECOND[SEM=?second] REST[SEM=?rest]
FIRST[SEM=<(?then(sa,?k) & ?here(?s,?k))>] -> INITIAL[CASE=loc,NUM=sg,SEM=?s] THEN[SEM=?then] HERE[SEM=?here] ONLY KNOW[CASE=nom,NUM=sg,SEM=?k]
SECOND[SEM=<?pair(?s)>] -> LIKE[SCOPE=pair] AGAIN LEFT[CASE=loc,NUM=?n,GEN=?g] PAIN[CASE=loc,NUM=?n,GEN=?g,SEM=?s] PAIR[CASE=nom,NUM=du,SEM=?pair]
REST[SEM=<?repeat(?group)>] -> THREE[CASE=loc,NUM=sg,SEM=?group] LIKE[SCOPE=four,SEM=?repeat]
INITIAL[CASE=loc,NUM=sg,SEM=<desirepain>] -> 'kāma-duḥkhe'
THEN[SEM=<\x y.Next(x,y)>] -> 'tataḥ'
HERE[SEM=<\x y.(Support(sa,x) & Support(y,x))>] -> 'atra'
ONLY -> 'eva'
KNOW[CASE=nom,NUM=sg,SEM=<sk>] -> 'dharma-jñānam'
LIKE[SCOPE=pair] -> 'tathā'
AGAIN -> 'punaḥ'
LEFT[CASE=loc,NUM=sg,GEN=n] -> 'śeṣe'
PAIN[CASE=loc,NUM=sg,GEN=n,SEM=<upperpain>] -> 'duḥkhe'
PAIR[CASE=nom,NUM=du,SEM=<\x.(Next(sk,su) & Next(su,sv) & Support(su,x) & Support(sv,x))>] -> 'anvaya-kṣānti-jñāne'
THREE[CASE=loc,NUM=sg,SEM=<others>] -> 'satya-traye'
LIKE[SCOPE=four,SEM=<\x.RepeatsFour(x)>] -> 'tathā'
```

```nltk-dep
'dharma-jñānam' -> 'kāma-duḥkhe' | 'tataḥ' | 'atra' | 'anvaya-kṣānti-jñāne' | 'satya-traye'
'atra' -> 'eva'
'anvaya-kṣānti-jñāne' -> 'tathā' | 'duḥkhe'
'tathā' -> 'punaḥ'
'duḥkhe' -> 'śeṣe'
'satya-traye' -> 'tathā'
```

## 5. Translation

### Literal Translation

> With respect to suffering in the Desire Realm.
> Then, with respect to that very same [suffering], Dharma-Knowing.
> Likewise in turn, with respect to the remaining suffering,
> Anvaya-Acceptance and Knowing. Likewise for the three Truths.

### Bhāṣya-informed study translation

> The first Acceptance concerns suffering in the Desire Realm.
> Immediately afterward Dharma-Knowing arises concerning that very suffering.
> Then, with the suffering of the Form and Formless Realms taken together
> as Support, Acceptance of Anvaya-Knowing arises, followed by Anvaya-Knowing.
> The same four moments arise in turn for Origin, Cessation and Path.

## 6. Philosophical Translation

What changes when Acceptance becomes Knowing? *Atraiva* lets us
hold the object steady while asking that question. What changes
when Dharma-Knowing gives way to the next Acceptance? Suffering
remains the Truth under consideration, yet its range has changed.
The text thus lets us distinguish the Truth, the particular Support
and the act directed toward it.

## 7. Technical Vocabulary

- **Dharmajñāna** — Dharma-Knowing, named for first knowing the reality of Dharma.
- **Anvayajñāna** — Anvaya-Knowing, so called because it follows in accordance with the first Knowing.
- **Samastālambana** — having a combined Support. Here the two higher Realms are taken together with respect to one Truth.
- **Samanantarotpattikrama** — the order in which each moment arises immediately after its predecessor.

## 8. Logical Determination

The initial letters *s, o, c, p* index suffering, Origin, Cessation
and Path. The suffixes *a, k* designate the Dharma pair and *u, v*
the Anvaya pair, in each case Acceptance followed by Knowing.
The chart summarizes the final *tathā*. The finite model checks its
expansion across the three transitions between Truths as well as
within each Truth. *Upper* names one combined Support per Truth.

```nltk-sem
same : (Next(sa,sk) & Support(sa,desirepain) & Support(sk,desirepain))
remaining : (Next(sk,su) & Next(su,sv) & Support(su,upperpain) & Support(sv,upperpain))
extension : RepeatsFour(others)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Next(sa,sk) & Support(sa,desirepain) & Support(sk,desirepain) & Next(sk,su) & Next(su,sv) & Support(su,upperpain) & Support(sv,upperpain) & RepeatsFour(others))
# THEORY order
# EXPECT order T
(Next(sv,oa) & Next(oa,ok) & Next(ok,ou) & Next(ou,ov) & Next(ov,ca) & Next(ca,ck) & Next(ck,cu) & Next(cu,cv) & Next(cv,pa) & Next(pa,pk) & Next(pk,pu) & Next(pu,pv))
# THEORY pairs
# EXPECT pairs T
all x y.((Acceptance(x) & Next(x,y)) -> (Knowing(y) & exists z.(Support(x,z) & Support(y,z))))
# THEORY single
# EXPECT single T
all x y z.((Support(x,y) & Support(x,z)) -> (y = z))
# THEORY combined
# EXPECT combined T
all x.(Upper(x) -> (Includes(x,formrealm) & Includes(x,formless)))
# THEORY purity
# EXPECT purity T
all x.((Acceptance(x) | Knowing(x)) -> InfluxFree(x))
# THEORY switch
# EXPECT switch F
exists x.(Support(sk,x) & Support(su,x))
```

```nltk-valuation
sa => sa
sk => sk
su => su
sv => sv
oa => oa
ok => ok
ou => ou
ov => ov
ca => ca
ck => ck
cu => cu
cv => cv
pa => pa
pk => pk
pu => pu
pv => pv
desirepain => desirepain
upperpain => upperpain
desireorigin => desireorigin
upperorigin => upperorigin
desirecessation => desirecessation
uppercessation => uppercessation
counterpath => counterpath
upperpath => upperpath
others => others
formrealm => formrealm
formless => formless
Next => {(sa,sk),(sk,su),(su,sv),(sv,oa),(oa,ok),(ok,ou),(ou,ov),(ov,ca),(ca,ck),(ck,cu),(cu,cv),(cv,pa),(pa,pk),(pk,pu),(pu,pv)}
Support => {(sa,desirepain),(sk,desirepain),(su,upperpain),(sv,upperpain),(oa,desireorigin),(ok,desireorigin),(ou,upperorigin),(ov,upperorigin),(ca,desirecessation),(ck,desirecessation),(cu,uppercessation),(cv,uppercessation),(pa,counterpath),(pk,counterpath),(pu,upperpath),(pv,upperpath)}
RepeatsFour => {others}
Acceptance => {sa,su,oa,ou,ca,cu,pa,pu}
Knowing => {sk,sv,ok,ov,ck,cv,pk,pv}
Upper => {upperpain,upperorigin,uppercessation,upperpath}
Includes => {(upperpain,formrealm),(upperpain,formless),(upperorigin,formrealm),(upperorigin,formless),(uppercessation,formrealm),(uppercessation,formless),(upperpath,formrealm),(upperpath,formless)}
InfluxFree => {sa,sk,su,sv,oa,ok,ou,ov,ca,ck,cu,cv,pa,pk,pu,pv}
```

## 9. Interpretive Note

The Path clause makes the object relation especially precise.
The Dharma pair takes as Support the Path that counteracts
Desire Realm suffering. Calling this simply “a Path in the
Desire Realm” would obscure the relation expressed by
*pratipakṣa*. The [Bhāṣya](VAK_6.26_bhasya.md) preserves it.

## 10. OWL++ Seed

```text
Class: TruthRealizationMoment
Class: UncontaminatedMoment
Class: DharmaKnowingAcceptance
Class: DharmaKnowing
Class: AnvayaKnowingAcceptance
Class: AnvayaKnowing
Class: DesireRealmTruthSupport
Class: CollectiveHigherDomainTruthSupport
Class: SufferingTruth
Class: OriginTruth
Class: CessationTruth
Class: PathTruth
Class: SixteenMomentSequence

ObjectProperty: hasSupport
ObjectProperty: realizesTruth
ObjectProperty: immediatelyPrecedes
ObjectProperty: followsInAccordanceWith
ObjectProperty: memberOf
ObjectProperty: hasPurityStatus
ObjectProperty: includesFourMomentPatternFor

DharmaKnowingAcceptance Facts:
  hasSupport DesireRealmTruthSupport
  immediatelyPrecedes DharmaKnowing
  hasPurityStatus UncontaminatedMoment

DharmaKnowing Facts:
  hasSupport DesireRealmTruthSupport
  immediatelyPrecedes AnvayaKnowingAcceptance
  hasPurityStatus UncontaminatedMoment

AnvayaKnowingAcceptance Facts:
  hasSupport CollectiveHigherDomainTruthSupport
  followsInAccordanceWith DharmaKnowing
  immediatelyPrecedes AnvayaKnowing
  hasPurityStatus UncontaminatedMoment

AnvayaKnowing Facts:
  hasSupport CollectiveHigherDomainTruthSupport
  hasPurityStatus UncontaminatedMoment

SixteenMomentSequence includesFourMomentPatternFor:
  SufferingTruth
  OriginTruth
  CessationTruth
  PathTruth

Constraint: Each Truth is realized through the ordered Dharma-Knowing-Acceptance, Dharma-Knowing, Anvaya-Knowing-Acceptance, and Anvaya-Knowing sequence.
Constraint: The form and formless domains jointly constitute the Support of each Anvaya pair.
Constraint: All moments in the realization sequence are uncontaminated.
Constraint: Later functional classifications of Acceptance and Knowing are not asserted at 6.26.
```
