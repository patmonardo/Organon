# VAK_6.38 — Upward Routes and Present-Life Completion

## 1. Sanskrit (Devanāgarī)

```sanskrit
स प्लुतोऽर्धप्लुतः सर्वच्युतश्चान्यो भवाग्रगः ।
आरूप्यगश्चतुर्धान्य इह निर्वापकोऽपरः ॥ ६.३८ ॥
```

## 2. Sanskrit (IAST)

```text
sa pluto 'rdha-plutaḥ sarva-cyutaś cānyo bhavāgragaḥ |
ārūpyagaś caturdhānya iha nirvāpako 'paraḥ || 6.38 ||
```

Three routes to one limit, a second limit, and then two changes of subject. Each
new *anyaḥ* needs its own antecedent.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1080–1081.
Compare [Pradhan, pp. 359–360](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=189) and [Gokhale, p. 94, VI.39](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).
The study joins *ca anyaḥ* as *cānyaḥ*. The final *anyaḥ* before *iha* gives
*anya iha*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **saḥ** | masculine nominative singular pronoun | that Akaniṣṭha-bound upward-streamer |
| **plutaḥ** | masculine nominative singular | leaper; one who skips the intermediate stations |
| **ardha-plutaḥ** | masculine nominative singular | half-leaper; one who skips part of the sequence |
| **sarva-cyutaḥ** | masculine nominative singular technical designation | one who passes through all the relevant stations |
| **ca** | indeclinable | and |
| **anyaḥ** | masculine nominative singular | another |
| **bhava-agra-gaḥ** | masculine nominative singular compound | one who goes to the summit of existence |
| **ārūpya-gaḥ** | masculine nominative singular compound | one who goes to the formless realm |
| **caturdhā** | indeclinable | fourfold, in four ways |
| **iha** | indeclinable | here, in this present existence |
| **nirvāpakaḥ** | masculine nominative singular | one who attains extinction or final nirvāṇa |
| **aparaḥ** | masculine nominative singular | another, a further type |

```text
# tokens: saḥ plutaḥ ardha-plutaḥ sarva-cyutaḥ ca anyaḥ bhavāgra-gaḥ ārūpya-gaḥ caturdhā anyaḥ iha nirvāpakaḥ aparaḥ
```

## 4. Grammar

*Saḥ* resumes the Akaniṣṭha case. Restore *ca + anyaḥ* and *caturdhā + anyaḥ*.
The first *anyaḥ* still varies the upward-streamer. The second changes the class
under discussion. *Caturdhā* distributes the direct formless case. *Aparaḥ*
picks up a final alternative with deictic *iha*.

```nltk-fcfg
% start S
# tokens: saḥ plutaḥ ardha-plutaḥ sarva-cyutaḥ ca anyaḥ bhavāgra-gaḥ ārūpya-gaḥ caturdhā anyaḥ iha nirvāpakaḥ aparaḥ
S[SEM=<(?routes & ?alternate & ?direct & ?present)>] -> ROUTES[SEM=?routes] ALTERNATE[SEM=?alternate] DIRECT[SEM=?direct] PRESENT[SEM=?present]
ROUTES[SEM=<(?leap(?he)&?half(?he)&?allway(?he))>] -> HE[CASE=nom,NUM=?n,SEM=?he] LEAP[CASE=nom,NUM=?n,SEM=?leap] HALF[CASE=nom,NUM=?n,SEM=?half] ALLWAY[CASE=nom,NUM=?n,SEM=?allway] AND
ALTERNATE[SEM=<?summit(unmixed)>] -> OTHER[CASE=nom,NUM=?n] SUMMIT[CASE=nom,NUM=?n,SEM=?summit]
DIRECT[SEM=<?four(?formless)>] -> FORMLESS[CASE=nom,NUM=?n,SEM=?formless] FOUR[SEM=?four] OTHER[CASE=nom,NUM=?n]
PRESENT[SEM=<?end(?here)>] -> HERE[SEM=?here] END[CASE=nom,NUM=?n,SEM=?end] LAST[CASE=nom,NUM=?n]
HE[CASE=nom,NUM=sg,SEM=<ascent>] -> 'saḥ'
LEAP[CASE=nom,NUM=sg,SEM=<\x.Route(x,leap)>] -> 'plutaḥ'
HALF[CASE=nom,NUM=sg,SEM=<\x.Route(x,partial)>] -> 'ardha-plutaḥ'
ALLWAY[CASE=nom,NUM=sg,SEM=<\x.Route(x,each)>] -> 'sarva-cyutaḥ'
AND -> 'ca'
OTHER[CASE=nom,NUM=sg] -> 'anyaḥ'
SUMMIT[CASE=nom,NUM=sg,SEM=<\x.Limit(x,summit)>] -> 'bhavāgra-gaḥ'
FORMLESS[CASE=nom,NUM=sg,SEM=<direct>] -> 'ārūpya-gaḥ'
FOUR[SEM=<\x.Fourfold(x)>] -> 'caturdhā'
HERE[SEM=<here>] -> 'iha'
END[CASE=nom,NUM=sg,SEM=<\x.Completes(present,x)>] -> 'nirvāpakaḥ'
LAST[CASE=nom,NUM=sg] -> 'aparaḥ'
```

```nltk-dep
'plutaḥ' -> 'saḥ' | 'ardha-plutaḥ' | 'sarva-cyutaḥ' | 'bhavāgra-gaḥ' | 'ārūpya-gaḥ' | 'nirvāpakaḥ'
'sarva-cyutaḥ' -> 'ca'
'bhavāgra-gaḥ' -> 'anyaḥ'
'ārūpya-gaḥ' -> 'caturdhā' | 'anyaḥ'
'nirvāpakaḥ' -> 'iha' | 'aparaḥ'
```

## 5. Translation

### Literal Translation

> That one leaps, half leaps or departs from every station. Another goes to the
> summit of existence. Another, going to the formless, is fourfold. A further
> one brings about extinction here.

### Bhāṣya-informed study translation

> The Akaniṣṭha-bound upward-streamer may leap over the intervening stations,
> skip some, or pass through them all. Another upward-streamer has the summit of
> existence as the limit. A non-returner going directly to the Formless Realm is
> of four kinds. A further one reaches final Nirvāṇa here in this life.

## 6. Philosophical Translation

A limit says how far the course can go. The Bhāṣya expressly allows completion
partway through the ascent. Its comparison with seven births in 6.34 gives the
same modal force to a place and a number.

## 7. Technical Vocabulary

**`Pluta / ardhapluta / sarvacyuta` — three Akaniṣṭha routes**

The Akaniṣṭha-bound upward-streamer is threefold:

```text
pluta
    skips the intermediate stations

ardhapluta
    enters the higher sequence but skips at least one station

sarvacyuta
    passes successively through all relevant stations
```

These are route-differences within one fruit and one maximal destination. They
do not name distinct Noble fruits.

**`Pluta` — leaper**

The leaper is first reborn in a lower Form Realm station and then, through the
force of prior cultivation, reaches Akaniṣṭha without sinking into the
intermediate stations. Its ascent is discontinuous with respect to the available
loci.

**`Ardhapluta` — half-leaper**

The half-leaper enters the Pure-Abode sequence but bypasses one or more stations
before Akaniṣṭha. The path traverses part of the articulated field rather than
either skipping or occupying all of it.

**`Sarvacyuta` — traverser of every station**

Here **sarvacyuta** must not be rendered from bare etymology as simply “fallen
from everything.” The Bhāṣya explicitly explains the practitioner as passing
through all relevant intermediate stations before entering Akaniṣṭha.

The route remains strictly directional: the non-returner does not take
a second birth in the same station and does not return to a lower one.
This is **viśeṣagāmitva**, movement toward a superior condition.

**`Bhavāgraga` — summit-bound upward-streamer**

Another upward-streamer has *bhavāgra*, the summit of existence, as the
maximal destination. The Bhāṣya associates this route with unmixed
dhyāna. The practitioner delights successively in the intervening
attainments and is reborn at intervening stations, **without entering
the Pure Abodes**. The subsequent formless rebirths lead to the summit,
where final nirvāṇa is attained.

Akaniṣṭha and *bhavāgra* are maximal possible termini, not mandatory
destinations in every case. Like “seven-at-most,” the designation fixes an upper
bound; completion may occur earlier.

**`Śamatha-carita / vipaśyanā-carita` — calm and insight dispositions**

The Bhāṣya relates trajectory to cultivated contemplative disposition:

```text
vipaśyanā-carita
    → intermingled dhyāna
    → Akaniṣṭha-bound course

śamatha-carita
    → unmixed dhyāna
    → bhavāgra-bound course
```

This is a local Abhidharma causal classification. It should not be expanded here
into a claim that insight and calm universally entail these destinations.

**`Ārūpyaga` — Formless Realm goer**

The Formless Realm non-returner is already detached from form and is
reborn among the formless attainments. The Bhāṣya says this type is
fourfold, “beginning with after-arising.” Reading the other three as
effortful, effortless, and upward-streaming carries forward the preceding
taxonomy; the local prose does not enumerate them or explain the absence
of intermediate-state completion.

In this verse **ārūpya** names the literal formless existential realm and its
attainments. It must remain distinct from the project's broader use of
“formless” for transcendental non-fixation upon achieved forms.

**`Iha nirvāpaka` — one who completes here**

The final type is the **dṛṣṭadharma-parinirvāyin**, one who attains final
nirvāṇa here in the presently experienced existence. This case tests the
necessity of passage through a higher Realm. Which conditions for completion can
already be fulfilled here?

## 8. Logical Determination

`Route` lists alternative itineraries under one heading. `unmixed` still ascends
through Form. `direct` begins with a departure from here into the Formless
Realm.

```nltk-sem
routes : (Route(ascent,leap) & Route(ascent,partial) & Route(ascent,each))
alternate : Limit(unmixed,summit)
direct : Fourfold(direct)
present : Completes(present,here)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Route(ascent,leap) & Route(ascent,partial) & Route(ascent,each)) & Limit(unmixed,summit) & Fourfold(direct) & Completes(present,here))
# THEORY maximum
# EXPECT maximum F
(Limit(unmixed,summit) & Required(unmixed,summit))
# THEORY bypass
# EXPECT bypass T
(Fourfold(direct) & Skips(unmixed,abodes))
```

```nltk-valuation
ascent => ascent
leap => leap
partial => partial
each => each
unmixed => unmixed
summit => summit
direct => direct
present => present
here => here
abodes => abodes
Route => {(ascent,leap),(ascent,partial),(ascent,each)}
Limit => {(unmixed,summit)}
Fourfold => {direct}
Completes => {(present,here)}
Required => {}
Skips => {(unmixed,abodes)}
```

## 9. Interpretive Note

*Śamathacarita* describes the practitioner whose upper limit is the summit.
*Vipaśyanācarita* refers back to the Akaniṣṭha course. The five Form-going
types, the direct formless case and completion here make seven at this level.

## 10. OWL++ Seed

```text
Class: UpwardStreamer
  SanskritLabel: ūrdhvasrotas
Class: Leaper
  SanskritLabel: pluta
Class: HalfLeaper
  SanskritLabel: ardhapluta
Class: CompleteTraverser
  SanskritLabel: sarvacyuta
Class: Akanistha
Class: SummitOfExistence
  SanskritLabel: bhavāgra
Class: FormlessRealmGoer
  SanskritLabel: ārūpyaga
Class: PresentLifeCompletion
  SanskritLabel: dṛṣṭadharmaparinirvāyin
Class: CalmDisposition
  SanskritLabel: śamathacarita
Class: InsightDisposition
  SanskritLabel: vipaśyanācarita
Class: MixedDhyana
Class: UnmixedDhyana

ObjectProperty: hasRoute
ObjectProperty: skipsStation
ObjectProperty: traversesStation
ObjectProperty: hasMaximalDestination
ObjectProperty: hasDisposition
ObjectProperty: hasMeditativeCondition
ObjectProperty: proceedsThrough
ObjectProperty: attainsParinirvanaIn

UpwardStreamer hasRoute Leaper
UpwardStreamer hasRoute HalfLeaper
UpwardStreamer hasRoute CompleteTraverser
Leaper hasMaximalDestination Akanistha
HalfLeaper hasMaximalDestination Akanistha
CompleteTraverser hasMaximalDestination Akanistha
SummitBoundUpwardStreamer hasDisposition CalmDisposition
SummitBoundUpwardStreamer hasMeditativeCondition UnmixedDhyana
SummitBoundUpwardStreamer hasMaximalDestination SummitOfExistence
PresentLifeCompletion attainsParinirvanaIn PresentExistence

KārikāRule: Akaniṣṭha-bound upward-streamer has three route-types.
KārikāRule: Formless Realm non-returner is fourfold.
KārikāRule: Another non-returner reaches final nirvāṇa here.
BhāṣyaRule: Contemplative disposition and meditative configuration condition the upward trajectory.
```
