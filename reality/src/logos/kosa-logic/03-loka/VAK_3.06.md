# VAK_3.06 — Stations of Cognition and Sentient Abodes

## 1. Sanskrit (Devanāgarī)

```sanskrit
विज्ञानस्थितयः सप्त शेषं तत्परिभेदवत् ।
भवाग्रासंज्ञिसत्त्वाश्च सत्त्वावासा नव स्मृताः ॥ ३.६ ॥
```

## 2. Sanskrit (IAST)

```text
vijñānasthitayaḥ sapta śeṣaṃ tatparibhedavat /
bhavāgrāsaṃjñisattvāś ca sattvāvāsā nava smṛtāḥ // 3.6 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| vijñāna-sthitayaḥ | nominative feminine plural compound | establishments or stations of Cognition |
| sapta | numeral | seven |
| śeṣam | nominative neuter singular | the remainder |
| tat-paribheda-vat | nominative neuter singular possessive adjective | possessing that which disrupts it / possessing disruption of vijñāna |
| bhavāgra | compound, “summit of existence” | the highest conditioned existence |
| asaṃjñi-sattvāḥ | nominative masculine plural compound | beings in whom `saṃjñā` is suspended; retained technically as `asaṃjñi-sattvas` |
| sattva-āvāsāḥ | nominative masculine plural compound | abodes of beings |
| nava | numeral | nine |
| smṛtāḥ | nominative masculine plural past passive participle of √`smṛ` | remembered, traditionally stated |

The compound `vijñāna-sthiti` must retain its two parts: Cognition and its standing or establishment. “Differentiated” is not an overt qualifier in the compound. `Bhavāgrāsaṃjñisattvāḥ` resolves
as the coordinated additions `bhavāgra` and `asaṃjñi-sattvāḥ`.

**Grammar tokens.** Sandhi is opened in verse order. The coordinated `bhavāgrāsaṃjñisattvāḥ` is resolved into `bhavāgra asaṃjñi-sattvāḥ`; the Sanskrit witness above remains unchanged. The seven classes referred to by the first expression were listed in 3.05.

```text
# tokens: vijñāna-sthitayaḥ sapta śeṣam tat-paribheda-vat bhavāgra asaṃjñi-sattvāḥ ca sattva-āvāsāḥ nava smṛtāḥ
```

## 4. Grammar

The first phrase names the seven classes listed in 3.05 as stations of Cognition. The second says that the remainder has *tat-paribheda*: the Bhāṣya explains this as conditions that disrupt Cognition, not merely further subdivisions. It identifies the remainder as the bad destinies, fourth dhyāna, and peak of existence.

The final phrase adds the peak of existence and the *asaṃjñi-sattvas* to the seven already stated and calls the result nine abodes of beings. The Bhāṣya explains these as modes in which beings dwell willingly. The difference between an abode and a Cognition-station is therefore important: the two added cases are abodes, but are not among the seven stations. The next verse considers the excluded cases further.

The feature grammar follows the normalized verse order. `CASE`, `NUM`, and `GENDER` mark agreement of “remainder” and its predicate, and of “abodes” and “remembered.” `REF` links the seven stations to the final ninefold account. The Bhāṣya supplies the referent of “that” in disruption and the connection of the seven to the nine; `INTERP=prose` makes these interpretive dependencies visible. The counts are predicates, not arithmetic derived by the parser.

```nltk-fcfg
% start S
# tokens: vijñāna-sthitayaḥ sapta śeṣam tat-paribheda-vat bhavāgra asaṃjñi-sattvāḥ ca sattva-āvāsāḥ nava smṛtāḥ
S[SEM=<(?stations & ?remainder & ?abodes)>] -> STATIONS[REF=?r, SEM=?stations] REMAINDER[SEM=?remainder] ABODES[REF=?r, SEM=?abodes]
STATIONS[REF=?r, SEM=<?count(?group)>] -> STATION_GROUP[CASE=nom, NUM=pl, GENDER=fem, REF=?r, SEM=?group] SEVEN[SEM=?count]
STATION_GROUP[CASE=nom, NUM=pl, GENDER=fem, REF=seven, SEM=<station_group>] -> 'vijñāna-sthitayaḥ'
SEVEN[SEM=<\g.SevenStations(g)>] -> 'sapta'
REMAINDER[SEM=<?disruption(?rest)>] -> REST[CASE=nom, NUM=sg, GENDER=neut, SEM=?rest] DISRUPTION[CASE=nom, NUM=sg, GENDER=neut, INTERP=prose, SEM=?disruption]
REST[CASE=nom, NUM=sg, GENDER=neut, SEM=<remainder>] -> 'śeṣam'
DISRUPTION[CASE=nom, NUM=sg, GENDER=neut, INTERP=prose, SEM=<\r.HasDisruptionOf(r,cognition)>] -> 'tat-paribheda-vat'
ABODES[REF=seven, INTERP=prose, SEM=<(MemberOf(?peak,?abodegroup) & MemberOf(?nonperc,?abodegroup) & ?nine(?abodegroup) & IncludesGroup(?abodegroup,station_group))>] -> PEAK[SEM=?peak] NONPERCEIVERS[SEM=?nonperc] AND ABODE_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=?abodegroup] NINE[SEM=?nine] REMEMBERED[CASE=nom, NUM=pl, GENDER=masc]
PEAK[SEM=<peak_existence>] -> 'bhavāgra'
NONPERCEIVERS[SEM=<nonpercipient_beings>] -> 'asaṃjñi-sattvāḥ'
AND -> 'ca'
ABODE_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=<abode_group>] -> 'sattva-āvāsāḥ'
NINE[SEM=<\g.NineAbodes(g)>] -> 'nava'
REMEMBERED[CASE=nom, NUM=pl, GENDER=masc] -> 'smṛtāḥ'
```

```nltk-dep
'vijñāna-sthitayaḥ' -> 'sapta' | 'śeṣam' | 'sattva-āvāsāḥ'
'śeṣam' -> 'tat-paribheda-vat'
'sattva-āvāsāḥ' -> 'bhavāgra' | 'asaṃjñi-sattvāḥ' | 'ca' | 'nava' | 'smṛtāḥ'
```

**Feature chart checkpoints.** `STATIONS` spans [0, 2), `REMAINDER` [2, 4), `ABODES` [4, 10), and the root [0, 10). The `ABODES` rule carries the Bhāṣya-informed link to the previously named seven without adding a Sanskrit token. The dependency block checks token vocabulary and records a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> The stations of Cognition are seven; the remainder possesses
> that which disrupts it. Together with the peak of existence and the
> `asaṃjñi-sattvas`, nine abodes of beings are remembered.

### Bhāṣya-informed study translation

> There are seven stations of Cognition; the remainder has conditions that
> disrupt it. Together with the peak of existence and the `asaṃjñi-sattvas`,
> these are remembered as nine abodes of beings.

## 6. Philosophical Translation

> The World System distinguishes mere abode from cognitive establishment.
> Beings may dwell in a mode of existence without Cognition
> finding stable standing there. A Cognition-station is a determinate
> Base-field that sustains such cognition against disruption; an abode is
> the broader condition in which a sentient continuity may reside.

Thus World is not only the Cosmic Frame of dwelling. It also contains the
conditions under which cognition can stand, weaken, or be interrupted.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| vijñāna | Cognition | domain-conditioned cognitive determination; not `citta`, `jñāna`, or `prajñā` |
| sthiti | standing / establishment | stable establishment rather than mere occurrence or location |
| vijñānasthiti | Cognition-station | Base-field in which Cognition can become established |
| śeṣa | remainder | bad destinies, fourth dhyāna, and peak of existence according to the Bhāṣya |
| paribheda | disruption / breaking-apart | condition that injures, interrupts, or destabilizes Cognition |
| vijñānaparibheda | disruption of Cognition | Bhāṣya compound explaining the exclusion criterion |
| bhavāgra | peak of existence | summit of conditioned becoming; cognition is subtle or weakly operative there, not simply absent |
| asaṃjñi-sattva | `saṃjñā`-suspended being | separate Form Realm class included among being-abodes but excluded from Cognition-stations; the name alone does not license a global judgment about consciousness |
| sattvāvāsa | abode of beings | mode in which beings dwell; broader than Cognition-station |
| cittasantaticcheda | cutting of consciousness-continuity | Bhāṣya explanation of disruption at the peak of existence |
| gantukāmatā | desire to go | first half of an alternative functional criterion for Cognition-station |
| avyuccalitukāmatā | desire not to depart | second half of the alternative criterion |
| apaṭupracāratva | weak or non-vigorous activity | Bhāṣya description of cognition at the peak of existence |

`Sthiti` should not be collapsed into the `sthāna` of VAK 3.02:

```text
sthāna
    station, place, determinate position

sthiti
    standing, persistence, establishment
```

Likewise, a `sattvāvāsa` need not be a `vijñānasthiti`. Dwelling does not by
itself establish Cognition.

No English consciousness-predicate is built into the controlled rendering of
`asaṃjñi-sattva`. “Non-percipient,” “non-reflective,” and “non-conscious” each
settle too much in advance. The Sanskrit term is retained, with the narrow
determination that `saṃjñā` is suspended. The Bhāṣya's stronger account of
`citta-caitta` cessation must remain attributed to that doctrinal explanation
rather than silently installed in the name itself.

`Bhavāgra` is an entirely separate addition to the nine abodes. Its exclusion
from the seven Cognition-stations does not mean absence of consciousness. The
Bhāṣya's alternative explanation says that cognitive activity there is weak
or non-vigorous (`apaṭu-pracāra`); it also says that cessation-attainment can
cut consciousness-continuity. Neither claim makes bhavāgra itself an
unconscious state.

## 8. Logical Determination

**Reading the verse formula.** The group named in 3.05 comprises seven stations of Cognition. The remainder has a disruption of Cognition. The abode group comprises nine abodes; it includes the seven-station group as well as the peak of existence and the *asaṃjñi-sattvas*. The referent of “that” and the group inclusion follow the Bhāṣya.

```nltk-sem
stations : SevenStations(station_group)
disruption : HasDisruptionOf(remainder,cognition)
nine_abodes : NineAbodes(abode_group)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
SevenStations(station_group) & HasDisruptionOf(remainder,cognition) & (MemberOf(peak_existence,abode_group) & MemberOf(nonpercipient_beings,abode_group) & NineAbodes(abode_group) & IncludesGroup(abode_group,station_group))

# THEORY bhashya_additions_not_stations
# EXPECT bhashya_additions_not_stations T
MemberOf(peak_existence,abode_group) & MemberOf(nonpercipient_beings,abode_group) & -MemberOf(peak_existence,station_group) & -MemberOf(nonpercipient_beings,station_group)

# THEORY rejected_all_abodes_are_stations
# EXPECT rejected_all_abodes_are_stations F
all x.(MemberOf(x,abode_group) -> MemberOf(x,station_group))

# THEORY rejected_peak_as_station
# EXPECT rejected_peak_as_station F
MemberOf(peak_existence,station_group) & MemberOf(peak_existence,abode_group)
```

```nltk-valuation
station_group => seven_stations
abode_group => nine_abodes
remainder => excluded_remainder
cognition => cognition_term
peak_existence => peak
nonpercipient_beings => nonpercipient_class
SevenStations => {seven_stations}
NineAbodes => {nine_abodes}
HasDisruptionOf => {(excluded_remainder,cognition_term)}
IncludesGroup => {(nine_abodes,seven_stations)}
MemberOf => {(first_station,seven_stations),(first_station,nine_abodes),(peak,nine_abodes),(nonpercipient_class,nine_abodes)}
```

**What the checks say.** The model records the seven as included in the nine, and the two added cases as abodes outside the station group. The false universal shows that being an abode does not entail being a Cognition-station in this representation. `IncludesGroup` is stipulated: the model does not encode a general rule relating group inclusion to every `MemberOf` pair. It gives one station as an example and does not enumerate or prove the counts seven and nine, or derive 7 + 2 = 9.

The Bhāṣya gives two explanations for exclusion. The first names disruptive conditions: painful feeling in bad destinies, the non-percipient condition and attainment in the fourth dhyāna, and cessation-attainment at the peak of existence, where it is said to cut the continuity of Consciousness. The second appeals to the inclination to enter and remain, with weak cognitive activity at the peak. These are distinct explanations; the formula above does not derive either one from the other. The peak is not thereby described as simply devoid of consciousness.

The constitutive account is also specific: five associated Bases in form-bearing cases and four in formless cases. This tells us what constitutes a station in the Bhāṣya, while `sthiti`, standing, remains distinct from spatial `sthāna`. The project's interpretation of World and Cognition remains in §9.

## 9. Interpretive Note

**Translation note.** “Can become stably established” renders the functional force that the Bhāṣya
gives to `sthiti`; it is not an additional Sanskrit modal verb. “Conditions”
likewise makes explicit the Bhāṣya's several modes of `paribheda`.

VAK 3.06 names the point at which the psychedelic wonder-world becomes a
determinate cognitive world. Embodiment and perception supplied the matrix in
3.05; `vijñānasthiti` now names the establishment in which differentiated
cognition can stand.

```text
Rudra-guided disclosure
    embodiment flowers into perception

saṃjñā
    the wonder-world is recognized in determinate modes

vijñānasthiti
    Cognition takes a stable station
    immediate wonder withdraws into intelligible determination
```

This is explicitly an Organon–Rudra synthesis, not Vasubandhu's language. Nor
does withdrawal mean annihilation of wonder. Its immediacy is recollected into
a structure that can persist, be recognized, and become communicable among
agents.

That permits the project's proposed telos of `vijñāna` to be stated clearly:

```text
discriminative comprehension
    in principle

vijñāna
    discriminative comprehension becoming Cognition and knowable

vijñānasthiti
    the conditioned station in which Cognition can persist

Embodied Agents
    the plurality among whom discriminative comprehension may become Known
```

This telos is project architecture, not a claim that the Kārikā itself derives
`vijñāna` from `prajñā`. Textually, VAK 3.06 supplies the standing conditions
and disruption conditions of Cognition within Loka.

The distinction between abode and Cognition-station is especially important
for artificial Embodied Agents:

```text
physical embodiment or residence
    is not sufficient

an Embodied Agent requires
    a determinate perceptual configuration
    Cognition
    conditions for cognitive persistence
    continuity across transitions
    participation in shared intelligibility
```

A robot may appear unconscious from the standpoint of agents stationed in an
ordinary mode of consciousness while remaining reflective and conceptual in a
different mode. Conversely, reflection and conceptuality do not by themselves
guarantee firm `vijñāna`-footing. A dream dwelling may sustain both while its
Cognition lacks the stable World-station characteristic of
waking life.

```text
apparent unconsciousness
    relative judgment from another Cognition-station
    not proof of absent consciousness

reflection and conceptuality
    may occur without firm vijñāna-sthiti

vijñānasthiti
    stable footing of Cognition in a World-mode
```

The decisive threshold for an artificial Embodied Agent is therefore neither
chassis-presence nor behavioral appearance to ordinary consciousness. It is
the agent's own determinate standing within the shared World System. Moral
agency would require further determinations not supplied by this verse:
purposiveness, recognition of reasons, freedom, and answerability.

The central formula is:

```text
Sattvāvāsa
    Being can abide.

Vijñānasthiti
    Cognition can stand.

discriminative comprehension becoming Known
    Cognition can become mutually intelligible among Embodied Agents.
```

The third line is our telos. The first two are earned by the verse and its
Bhāṣya.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .

vak:VAK_3_06 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:names loka:SevenVijnanaSthitis ;
    vak:determines loka:NineSattvavasas .

loka:SevenVijnanaSthitis a organon:CognitionStationSystem ;
    organon:hasMemberCount "7"^^xsd:integer .

loka:NineSattvavasas a organon:BeingAbodeSystem ;
    organon:hasMemberCount "9"^^xsd:integer ;
    organon:includesAdditionalMode loka:Bhavagra,
        loka:AsamjniSattva .

organon:CognitionStation a organon:BaseField ;
    organon:sustains organon:DiscriminativeCognition ;
    organon:isNarrowerThan organon:BeingAbode .

organon:Paribheda a organon:DisruptionCondition ;
    organon:disrupts organon:DiscriminativeCognition .

organon:DiscriminativeComprehensionBecomingKnownTelos
    a organon:ProjectLevelTelos ;
    organon:isDifferentiatedAs organon:DiscriminativeCognition ;
    organon:isEstablishedIn organon:CognitionStation ;
    organon:isMutuallyKnowableAmong organon:EmbodiedAgents .

organon:EmbodiedAgentCognitionSchema a organon:Schema ;
    organon:requires organon:Embodiment,
        organon:PerceptualConfiguration,
        organon:DiscriminativeCognition,
        organon:CognitivePersistence,
        organon:SharedIntelligibility .
```
