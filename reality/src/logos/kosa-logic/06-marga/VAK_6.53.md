# VAK_6.53 — Eight Knowings and the Two Mixed Fruits

## 1. Sanskrit (Devanāgarī)

```sanskrit
ज्ञानाष्टकस्य लाभोऽथ षोडशाकारभावना ।
लौकिकाप्तं तु मिश्रत्वानास्रवाप्तिः धृतेः फलम् ॥ ६.५३ ॥
```

## 2. Sanskrit (IAST)

```text
jñānāṣṭakasya lābho ’tha ṣoḍaśākārabhāvanā |
laukikāptaṃ tu miśratvānāsravāptiḥ dhṛteḥ phalam || 6.53 ||
```

The first line completes the five grounds in [6.52](VAK_6.52.md).
Between the two lines the Bhāṣya explains all five and raises a new
objection. If *śrāmaṇya* is the uncontaminated Path, how can what
one has attained by a mundane Path count as its fruit?

Follow [Pradhan, p. 370](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=195)
and `vakobhau.txt` lines 1110–1111, retaining the difficult reading
*miśratvānāsravāptiḥ dhṛteḥ*. The earlier study's *miśratvād
anāsravāptir dhṛteḥ* adds a syllable. The printed second line has
eight syllables in each pāda, *lau-ki-kāp-taṃ tu mi-śra-tvā |
nā-sra-vāp-tiḥ dhṛ-teḥ pha-lam*. Metre alone cannot settle its syntax.

[Gokhale, p. 95, VI.54](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
has a different second line, *laukikāptaṃ phalaṃ miśrā’nāsravaprāptidhāraṇāt*.
It places *phalam* earlier and makes sustaining explicit in *-dhāraṇāt*.
The [paired study](VAK_6.53_bhasya.md#2-continuous-sanskrit) records
the running witness and the grounds for translation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **jñāna-aṣṭakasya** | neuter genitive singular | of the set of eight Knowings |
| **lābhaḥ** | masculine nominative singular | acquisition of that set |
| **atha** | connective particle | then, introducing the fifth ground |
| **ṣoḍaśa-ākāra-bhāvanā** | feminine nominative singular | cultivation of the sixteen aspects |
| **laukika-āptam** | neuter singular past participle in a compound, read as nominative | what was attained by a mundane [Path] |
| **tu** | adversative particle | yet, in answer to the objection |
| **miśratva-** | neuter abstract stem | the state of being mixed |
| **anāsrava-āptiḥ** | feminine nominative singular as printed | uncontaminated acquisition |
| **dhṛteḥ** | feminine ablative or genitive singular of *dhṛti* | read causally, because of sustaining |
| **phalam** | neuter nominative singular | fruit [of śrāmaṇya] |

For the last line the tokens below give the explanatory construction
of §4. The ablative *miśratvāt* and the instrumental phrase are
editorial expansions. The transmitted forms are recorded above.

```text
# tokens: jñāna-aṣṭakasya lābhaḥ atha ṣoḍaśa-ākāra-bhāvanā laukika-āptam tu miśratvāt anāsravayā visaṃyoga-prāptyā dhṛteḥ phalam
```

## 4. Grammar

**Two different operations.** In *jñānāṣṭakasya lābhaḥ* the genitive
depends on the noun of acquisition. The singular *aṣṭaka* counts a set.
*Lābhaḥ + atha* gives *lābho ’tha*. The second nominative, *bhāvanā*,
has its own object inside the compound. It is the aspects that are
cultivated. Both nominatives answer the earlier *katamāni pañca*,
“which five?” The distributive *phale phale* of the prose governs both.

**What is predicated of what?** In *laukikāptam* the final *a* of
*laukika* meets the initial *ā* of *āptam*. The objection supplies
*laukikamārgaprāptaṃ phaladvayam*, the pair of fruits reached by a
mundane Path. The answer isolates the constituent at issue with
*tat prahāṇam*, that abandonment. Both possible supplements are
neuter singular. *Phalam* is the predicate of the nominal sentence.

**Two grounds for one judgment.** The printed *-āptiḥ* does not
give the instrumental required by the English “by an acquisition.”
Nor does *miśratvāt + anāsrava-* regularly yield *miśratvānāsrava-*.
The following expansion makes the two grounds separately testable.

> *laukikāptaṃ tu [prahāṇaṃ] miśratvāt [anāsravayā
> visaṃyogaprāptyā] dhṛteḥ [śrāmaṇya]phalam*

The first ground comes from *miśrīkriyate*, “is mixed in.”
The second uses the commentary's instrumental with *saṃdhāryate*,
“is sustained.” The grammar tests this explanatory reading. Its
successful parse leaves the transmitted junction unresolved.

```nltk-fcfg
% start S
# tokens: jñāna-aṣṭakasya lābhaḥ atha ṣoḍaśa-ākāra-bhāvanā laukika-āptam tu miśratvāt anāsravayā visaṃyoga-prāptyā dhṛteḥ phalam
S[SEM=<(?criteria & ?answer)>] -> CRITERIA[SEM=?criteria] ANSWER[SEM=?answer]
CRITERIA[SEM=<all x.(Principal(x) -> (?gain(?set)(x) & ?practice(x)))>] -> SET[CASE=gen,NUM=sg,SEM=?set] GAIN[CASE=nom,NUM=sg,SEM=?gain] THEN[FORCE=addition] PRACTICE[CASE=nom,NUM=sg,SEM=?practice]
ANSWER[SEM=<all x.(?case(x) -> (?mixed(x) & ?support(x) & ?fruit(x)))>] -> CASEWORD[CASE=nom,GEN=?g,NUM=?n,SEM=?case] BUT[FORCE=contrast] MIX[CASE=abl,SEM=?mixed] SUPPORT[SEM=?support] FRUIT[CASE=nom,GEN=?g,NUM=?n,SEM=?fruit]
SUPPORT[SEM=<?holding(?pure)(?acq)>] -> PURE[CASE=ins,GEN=?g,NUM=?n,SEM=?pure] ACQ[CASE=ins,GEN=?g,NUM=?n,SEM=?acq] HOLD[CASE=abl,NUM=sg,SEM=?holding]
SET[CASE=gen,GEN=n,NUM=sg,SEM=<eight>] -> 'jñāna-aṣṭakasya'
GAIN[CASE=nom,GEN=m,NUM=sg,SEM=<\y x.GainsTogether(x,y)>] -> 'lābhaḥ'
THEN[FORCE=addition] -> 'atha'
PRACTICE[CASE=nom,GEN=f,NUM=sg,SEM=<\x.Cultivates(x,sixteen)>] -> 'ṣoḍaśa-ākāra-bhāvanā'
CASEWORD[CASE=nom,GEN=n,NUM=sg,SEM=<\x.MundaneCase(x)>] -> 'laukika-āptam'
BUT[FORCE=contrast] -> 'tu'
MIX[CASE=abl,GEN=n,NUM=sg,SEM=<\x.Mixed(x)>] -> 'miśratvāt'
PURE[CASE=ins,GEN=f,NUM=sg,SEM=<\y.Pure(y)>] -> 'anāsravayā'
ACQ[CASE=ins,GEN=f,NUM=sg,SEM=<\y.SeparationAcquisition(y)>] -> 'visaṃyoga-prāptyā'
HOLD[CASE=abl,GEN=f,NUM=sg,SEM=<\P Q x.exists y.(P(y) & Q(y) & Sustains(y,x))>] -> 'dhṛteḥ'
FRUIT[CASE=nom,GEN=n,NUM=sg,SEM=<\x.CountsAsFruit(x)>] -> 'phalam'
```

```nltk-dep
'phalam' -> 'lābhaḥ' | 'laukika-āptam' | 'tu' | 'miśratvāt' | 'dhṛteḥ'
'lābhaḥ' -> 'jñāna-aṣṭakasya' | 'ṣoḍaśa-ākāra-bhāvanā'
'ṣoḍaśa-ākāra-bhāvanā' -> 'atha'
'dhṛteḥ' -> 'visaṃyoga-prāptyā'
'visaṃyoga-prāptyā' -> 'anāsravayā'
```

## 5. Translation

### Literal Translation

> Acquisition of the set of eight Knowings, then cultivation of
> the sixteen aspects. Yet what is mundanely attained [is] fruit
> because of mixture and because of sustaining [by an uncontaminated
> acquisition].

### Bhāṣya-informed study translation

> At each fruit the eight Knowings are acquired together and
> the sixteen aspects are cultivated. Yet even an abandonment
> attained by a mundane Path counts toward the fruit of Once-Return
> or Non-Return. It is joined with abandonment through Seeing and
> sustained by an uncontaminated acquisition of separation.

## 6. Philosophical Translation

The practitioner has already given up six grades of attachment by
a mundane Path. What can Seeing contribute to work already done?
It contributes its own abandonments. At Once-Return a single
acquisition of separation embraces both. To say how a practitioner
came to be free of one obstruction still leaves open what that
freedom belongs to now.

## 7. Technical Vocabulary

**Eight Knowings, sixteen aspects.** [6.26](VAK_6.26.md) distinguishes
Dharma-Knowing and Anvaya-Knowing for each Truth. [6.17](VAK_6.17.md)
gives four aspects of each Truth, beginning with impermanence.
These are two different enumerations. *Yugapat* qualifies the
acquisition of the eight. Reading it as eight simultaneous acts
of Consciousness would confuse acquisition with manifestation.
Compare the account of what is present at the sixteenth moment
in [7.22](../07-jnana/VAK_7.22_bhasya.md).

**Miśratva.** The sūtra quoted in the commentary identifies the
contribution of Seeing within the two fruits. For Once-Return it
distinguishes the abandonment of three fetters from the attenuation
of passion, aversion and delusion. For Non-Return it gives the
abandonment of the five lower fetters. The first three are included
in those five. The distinction between abandonment and attenuation
matters particularly in the first case.

**Visaṃyogaprāpti.** [6.46](VAK_6.46_bhasya.md) allows an Ārya
who gains dispassion by a mundane Path both mundane and supramundane
acquisitions of separation. Here the question is which acquisition
sustains the abandonment. The instrumental *anāsravayā* singles out
the uncontaminated one. [6.51](VAK_6.51.md) classifies abandonment
itself as unconditioned. “Attained by” therefore records a means of
attainment without asserting production of a cessation.

## 8. Logical Determination

The first half ranges over all four principal fruits. For the
second half *MundaneCase* selects examples of Once-Return and
Non-Return in which a mundane Path contributed to the result.
*CountsAsFruit* says that the mixed result qualifies as a fruit of
śrāmaṇya. *Sustains(y,x)* refers to the mundane contribution in
case *x*. Each case has its own acquisition of separation.

*Via* relates an abandonment to the Path by which it was attained.
The mixture test requires contributions from both Paths within
the **same** fruit. The scope of *exists y* in the gathering test
requires one acquisition covering every contribution to that fruit.
The weaker test *individually* permits a different acquisition for
each contribution. *Exclusively_seen* tests the mistaken inference
that everything included in a fruit of śrāmaṇya was attained through
Seeing. The last test concerns death while fallen. It makes no claim
about the impossibility of falling away.

```nltk-sem
criteria : all x.(Principal(x) -> (GainsTogether(x,eight) & Cultivates(x,sixteen)))
holding : \x.exists y.(Pure(y) & SeparationAcquisition(y) & Sustains(y,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(all x.(Principal(x) -> (GainsTogether(x,eight) & Cultivates(x,sixteen))) & all x.(MundaneCase(x) -> (Mixed(x) & exists y.(Pure(y) & SeparationAcquisition(y) & Sustains(y,x)) & CountsAsFruit(x))))
# THEORY scope
# EXPECT scope T
all x.(MundaneCase(x) <-> ((x = once) | (x = nonreturn)))
# THEORY mixture
# EXPECT mixture T
all x.(Mixed(x) <-> ((exists y.(Includes(x,y) & Via(y,mundane))) & (exists z.(Includes(x,z) & Via(z,seeing)))))
# THEORY individually
# EXPECT individually T
all x z.((MundaneCase(x) & Includes(x,z)) -> exists y.(Pure(y) & SeparationAcquisition(y) & Covers(y,z)))
# THEORY gathering
# EXPECT gathering T
all x.(MundaneCase(x) -> exists y.(Pure(y) & SeparationAcquisition(y) & Sustains(y,x) & all z.(Includes(x,z) -> Covers(y,z))))
# THEORY exclusively_seen
# EXPECT exclusively_seen F
all x y.((CountsAsFruit(x) & Includes(x,y)) -> Via(y,seeing))
# THEORY death
# EXPECT death T
all x.(MundaneCase(x) -> -DiesWhileFallen(x))
```

```nltk-valuation
eight => eight
sixteen => sixteen
once => once
nonreturn => nonreturn
mundane => mundane
seeing => seeing
Principal => {stream,once,nonreturn,arhat}
GainsTogether => {(stream,eight),(once,eight),(nonreturn,eight),(arhat,eight)}
Cultivates => {(stream,sixteen),(once,sixteen),(nonreturn,sixteen),(arhat,sixteen)}
MundaneCase => {once,nonreturn}
Mixed => {once,nonreturn}
CountsAsFruit => {once,nonreturn}
Includes => {(once,firstsix),(once,firstseen),(nonreturn,allnine),(nonreturn,secondseen)}
Via => {(firstsix,mundane),(firstseen,seeing),(allnine,mundane),(secondseen,seeing)}
SeparationAcquisition => {acqone,acqtwo}
Pure => {acqone,acqtwo}
Sustains => {(acqone,once),(acqtwo,nonreturn)}
Covers => {(acqone,firstsix),(acqone,firstseen),(acqtwo,allnine),(acqtwo,secondseen)}
DiesWhileFallen => {}
```

## 9. Interpretive Note

**When does “one” enter the judgment?** Compare two people who
approach the sixteenth moment in [6.30](VAK_6.30_bhasya.md) and
[6.31](VAK_6.31_bhasya.md). One has already abandoned six grades
of Desire Realm afflictions by a mundane Path, the other all nine.
They stand respectively in Once-Return and Non-Return. In each
case the abandonments through Seeing enter the reckoning of the
very fruit now attained.

The distinction turns on the small word *eva*. The objection would
succeed if what the mundane Path attained **alone** constituted the
fruit. The answer places *api*, “also,” beside the result of Seeing.
That gets both contributions into the account. What warrants calling
them one fruit? The sentence that follows supplies *eka*, one
acquisition of separation for the whole.

For our inquiry into Reflective Judgment, *api* lets us add another
item to a list. *Eka* requires us to say what holds for the items
together. We could assign each abandonment its own acquisition and
still leave the decisive claim unproved. The test in §8 makes that
difference visible. The text supplies a common acquisition as the
ground here. The larger question of how this bears on the Concept
of Samāpatti remains open.

## 10. OWL++ Seed

```text
Class: PrincipalSramanyaFruit
Class: EightKnowledges
  SanskritLabel: jñānāṣṭaka
Class: SixteenTruthAspects
  SanskritLabel: ṣoḍaśa-ākāra
Class: MundanelyAttainedAbandonment
Class: SeeingPathAbandonment
Class: MixedFruit
  SanskritLabel: miśra-phala
Class: OneSeparationAttainment
  SanskritLabel: eka-visaṃyoga-prāpti
Class: UncontaminatedAttainment
  SanskritLabel: anāsrava-prāpti

ObjectProperty: acquires
ObjectProperty: cultivates
ObjectProperty: attainedThrough
ObjectProperty: combinedWith
ObjectProperty: gatheredBy
ObjectProperty: maintainedBy
ObjectProperty: constituentOf

PrincipalSramanyaFruit acquires EightKnowledges
PrincipalSramanyaFruit cultivates SixteenTruthAspects
MundanelyAttainedAbandonment attainedThrough MundanePath
MundanelyAttainedAbandonment combinedWith SeeingPathAbandonment
MundanelyAttainedAbandonment constituentOf MixedFruit
MixedFruit gatheredBy OneSeparationAttainment
MundanelyAttainedAbandonment maintainedBy UncontaminatedAttainment
MixedFruit subClassOf PrincipalSramanyaFruit

KārikāRule: Acquisition of eight Knowings and cultivation of sixteen aspects complete the fivefold fruit-criterion.
BhāṣyaRule: Mundanely attained abandonments may be constituents of a fruit integrated with Seeing-path abandonments.
BhāṣyaRule: One acquisition of separation covers the whole. An uncontaminated acquisition sustains the mundane contribution.
ProjectRule: Distinguish the Path of attainment from the acquisition shared at the fruit.
```
