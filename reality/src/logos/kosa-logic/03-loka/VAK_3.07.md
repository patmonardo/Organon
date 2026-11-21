# VAK_3.07 — Unwilling Residence and the Four Supports

## 1. Sanskrit (Devanāgarī)

```sanskrit
अनिच्छावसनान्नान्ये चतस्रः स्थितयः पुनः ।
चत्वारः सास्रवाः स्कन्धाः स्वभूमावेव केवलम् ॥ ३.७ ॥
```

## 2. Sanskrit (IAST)

```text
anicchāvasanān nānye catasraḥ sthitayaḥ punaḥ /
catvāraḥ sāsravāḥ skandhāḥ svabhūmāv eva kevalam // 3.7 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| anicchā-avasanāt | ablative singular compound | because dwelling is unwilling / because of unwanted residence |
| na anye | negation with nominative masculine plural | no others |
| catasraḥ | nominative feminine plural numeral | four, agreeing with `sthitayaḥ` |
| sthitayaḥ | nominative feminine plural of `sthiti` | standings, establishments, stations |
| punaḥ | indeclinable | again, further, in another scriptural classification |
| catvāraḥ | nominative masculine plural numeral | four, agreeing with `skandhāḥ` |
| sāsravāḥ | nominative masculine plural, `sa-āsrava` | with outflows; contaminated |
| skandhāḥ | nominative masculine plural | Bases |
| sva-bhūmau | locative feminine singular compound | in their own ground |
| eva kevalam | double restrictive expression | only, exclusively |

The ablative `anicchāvasanāt` gives the reason for excluding further abodes.
The Bhāṣya makes its subject explicit: beings in the bad destinies dwell there
unwillingly.

**Grammar tokens.** Sandhi is opened in verse order: `nānye` is normalized here as `na anye` and `svabhūmāv eva` as `sva-bhūmau eva`. Compounds remain single tokens; the Sanskrit witness above remains unchanged. The reference of “others” and the name of the four supports are resolved by the Bhāṣya, without adding Sanskrit tokens.

```text
# tokens: anicchā-avasanāt na anye catasraḥ sthitayaḥ punaḥ catvāraḥ sāsravāḥ skandhāḥ sva-bhūmau eva kevalam
```

## 4. Grammar

The first clause closes the preceding ninefold account: there are no other abodes because residence is unwilling. The Bhāṣya identifies the “others” as the bad destinies: beings are made to remain there against their wishes. This is an exclusion from the classification of abodes, not a denial that those destinies are occupied.

*Punaḥ*, “again,” introduces a different fourfold classification. The four *sthitayaḥ* are the four Bases with outflows, in their own ground. The Bhāṣya names the four as Form, Feeling, Perception, and Formations, considered as supports of Cognition. The feminine `catasraḥ` agrees with `sthitayaḥ`; masculine `catvāraḥ` agrees with `sāsravāḥ skandhāḥ`.

The two restrictive expressions deserve separate attention. `Eva` restricts the support to its own ground. The delayed `kevalam` also marks the Bhāṣya's qualification of the fourfold scheme: Cognition is excluded as a separately considered support in that scheme, while the sevenfold classification includes it with the other Bases. The grammar records the textual restrictions and derives selected content; the fuller distinction between the four and seven is explained in §8.

The feature grammar follows verse order. `CASE`, `NUM`, and `GENDER` express agreement in the two fourfold phrases. `SUPPLIED=prose` records the Bhāṣya's identification of the excluded cases and the four support-roles. `SEM` combines the exclusion and the group-level statements; the predicates for count and own-ground restriction are explicit interpretations, not counts derived by the parser.

```nltk-fcfg
% start S
# tokens: anicchā-avasanāt na anye catasraḥ sthitayaḥ punaḥ catvāraḥ sāsravāḥ skandhāḥ sva-bhūmau eva kevalam
S[SEM=<(?excluded & ?four & ?bases & ?ground)>] -> EXCLUSION[SEM=?excluded] STATIONS[SEM=?four] AGAIN BASES[SEM=?bases] GROUND[SEM=?ground] ONLY
EXCLUSION[SUPPLIED=prose, SEM=<(?reason(?others) & ?notabode(?others))>] -> REASON[CASE=abl, SEM=?reason] NEGATION[SEM=?notabode] OTHERS[CASE=nom, NUM=pl, GENDER=masc, SEM=?others]
REASON[CASE=abl, SEM=<\x.UnwillingResidence(x)>] -> 'anicchā-avasanāt'
NEGATION[SEM=<\x.-SentientAbodes(x)>] -> 'na'
OTHERS[CASE=nom, NUM=pl, GENDER=masc, SEM=<bad_destinies>] -> 'anye'
STATIONS[SEM=<?number(?group)>] -> FOUR_FEM[CASE=nom, NUM=pl, GENDER=fem, SEM=?number] STATION_NOUN[CASE=nom, NUM=pl, GENDER=fem, SEM=?group]
FOUR_FEM[CASE=nom, NUM=pl, GENDER=fem, SEM=<\g.FourStations(g)>] -> 'catasraḥ'
STATION_NOUN[CASE=nom, NUM=pl, GENDER=fem, SEM=<four_supports>] -> 'sthitayaḥ'
AGAIN -> 'punaḥ'
BASES[SUPPLIED=prose, SEM=<(?number(?group) & ?outflows(?group))>] -> FOUR_MASC[CASE=nom, NUM=pl, GENDER=masc, SEM=?number] OUTFLOWS[CASE=nom, NUM=pl, GENDER=masc, SEM=?outflows] BASE_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=?group]
FOUR_MASC[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.FourBases(g)>] -> 'catvāraḥ'
OUTFLOWS[CASE=nom, NUM=pl, GENDER=masc, SEM=<\g.WithOutflows(g)>] -> 'sāsravāḥ'
BASE_NOUN[CASE=nom, NUM=pl, GENDER=masc, SEM=<four_supports>] -> 'skandhāḥ'
GROUND[SEM=<?restriction(four_supports)>] -> OWN_GROUND[CASE=loc, SEM=?restriction] EVA
OWN_GROUND[CASE=loc, SEM=<\g.OnlyOwnGround(g)>] -> 'sva-bhūmau'
EVA -> 'eva'
ONLY -> 'kevalam'
```

```nltk-dep
'anye' -> 'anicchā-avasanāt' | 'na' | 'sthitayaḥ'
'sthitayaḥ' -> 'catasraḥ' | 'punaḥ' | 'skandhāḥ'
'skandhāḥ' -> 'catvāraḥ' | 'sāsravāḥ' | 'sva-bhūmau' | 'kevalam'
'sva-bhūmau' -> 'eva'
```

**Feature chart checkpoints.** `EXCLUSION` spans [0, 3), `STATIONS` [3, 5), `BASES` [6, 9), `GROUND` [9, 11), and the root [0, 12). The two nouns receive the same group constant: that is the stipulated interpretation linking the four stations to the four Bases, not a general identity derived from number agreement. The dependency block records token coverage and a proposed analysis, not a second semantic derivation.

## 5. Translation

### Literal Translation
> There are no others because dwelling [there] is unwilling. Again, the four
> stations are the four Bases with outflows, exclusively in their own
> ground.

### Bhāṣya-informed study translation

> There are no others because residence [in the bad destinies] is unwilling.
> Again, the four stations are the four Bases with outflows, only in their
> own ground.

## 6. Philosophical Translation

> The World System distinguishes dwelling from coerced occupancy. A being may
> be placed somewhere without making that state its abode in the proper sense.
> Cognition likewise does not stand abstractly: it becomes
> established through form, feeling, perception, and formations with outflows,
> and every such station functions only upon its own ground.

World-position therefore includes both a relation to dwelling and a lawful
ground of cognitive support.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| anicchāvasana | unwilling dwelling | occupancy opposed to the inhabitant's present wish |
| svecchayā | by one's own wish | Bhāṣya criterion distinguishing abode from confinement |
| akāmaka | unwilling | Bhāṣya description of beings in bad destinies |
| karmarākṣasa | rākṣasa of karma | Bhāṣya image of karma as the coercive power enforcing unwanted placement |
| bandhanasthāna | place of confinement | Bhāṣya comparison showing why forced occupancy is not properly an abode |
| sthiti | standing / establishment / station | operative establishment; used here in a second fourfold classification |
| rūpopaga | associated with Form | first Base-based Cognition-station in the Bhāṣya |
| vedanopaga | associated with feeling | second Base-based Cognition-station |
| saṃjñopaga | associated with perception | third Base-based Cognition-station |
| saṃskāropaga | associated with formations | fourth Base-based Cognition-station |
| sāsrava | with outflows; consequential in the Organon register | participating in the conditioned outflow-order rather than standing outside it |
| skandha | Base | Base-complex functioning here as a station for Cognition |
| svabhūmi | own ground | the proper domain-level in which a support-function operates |

### The station cognate

“Station” is exceptionally apt here. Sanskrit `sthiti` derives from √`sthā`,
“stand, remain, be established.” English “station” comes through Latin
`statio`, from `stāre`, “to stand.” Sanskrit √`sthā` and Latin `stāre` descend
from the same Indo-European standing-root. The English rendering therefore
recovers rather than invents the term's force:

```text
sthiti
    a standing
    an establishment
    a station
```

This does not make the Sanskrit word historically derived from Latin or the
English word derived from Sanskrit; they are cognate inheritances.

## 8. Logical Determination

**Reading the verse formula.** The Bhāṣya identifies the excluded “others” as bad destinies: residence there is unwilling and they are not sentient abodes. A different fourfold group consists of four stations, four Bases with outflows, restricted to their own ground. The representation uses a single group constant for the four stations and four Bases, following the commentary's identification. The formula records the two claims together; it does not independently prove that unwilling residence is the reason for exclusion.

```nltk-sem
exclusion : UnwillingResidence(bad_destinies) & -SentientAbodes(bad_destinies)
fourfold : FourStations(four_supports) & FourBases(four_supports) & WithOutflows(four_supports)
own_ground : OnlyOwnGround(four_supports)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(UnwillingResidence(bad_destinies) & -SentientAbodes(bad_destinies)) & FourStations(four_supports) & (FourBases(four_supports) & WithOutflows(four_supports)) & OnlyOwnGround(four_supports)

# THEORY four_named_supports
# EXPECT four_named_supports T
MemberOf(form_base,four_supports) & MemberOf(feeling_base,four_supports) & MemberOf(perception_base,four_supports) & MemberOf(formations_base,four_supports) & -MemberOf(cognition_base,four_supports)

# THEORY sevenfold_includes_cognition
# EXPECT sevenfold_includes_cognition T
MemberOf(cognition_base,sevenfold_base_complex) & -MemberOf(cognition_base,four_supports)

# THEORY rejected_bad_destinies_as_abodes
# EXPECT rejected_bad_destinies_as_abodes F
UnwillingResidence(bad_destinies) & SentientAbodes(bad_destinies)

# THEORY rejected_cognition_as_fourth_scheme_support
# EXPECT rejected_cognition_as_fourth_scheme_support F
FourStations(four_supports) & MemberOf(cognition_base,four_supports)
```

```nltk-valuation
bad_destinies => bad_destiny_group
four_supports => support_group
form_base => form_d
feeling_base => feeling_d
perception_base => perception_d
formations_base => formations_d
cognition_base => cognition_d
sevenfold_base_complex => sevenfold_complex
UnwillingResidence => {bad_destiny_group}
SentientAbodes => {}
FourStations => {support_group}
FourBases => {support_group}
WithOutflows => {support_group}
OnlyOwnGround => {support_group}
MemberOf => {(form_d,support_group),(feeling_d,support_group),(perception_d,support_group),(formations_d,support_group),(cognition_d,sevenfold_complex)}
```

**What the checks say.** The constructed model records the four named supports and excludes the Cognition Base from that group, while including it in a separate sevenfold Base-complex representation. This difference of context matters: the Bhāṣya's challenge prevents a blanket claim that Cognition is never included in a Cognition-station. The false readings test the specific exclusions shown above.

`FourStations`, `FourBases`, `WithOutflows`, and `OnlyOwnGround` are group-level predicates. The model supplies four support members but does not prove their distinctness, count them, or formalize the relation between each Base and its own ground. Nor does it derive causation from the conjunction about unwilling residence. The Bhāṣya's own-ground explanation concerns Cognition's establishment under craving in Bases of a corresponding ground; the verse formula does not model that mechanism.

The Bhāṣya compares the four supports to a seat or boat distinct from the one that stands or travels. It then confronts scriptural passages that include Cognition in the sevenfold classification and qualifies the distinction: the Bases are considered together in the sevenfold account and separately in the fourfold account. The Organon interpretation of an embodied agent remains in §9.

## 9. Interpretive Note

**Translation note.** The bad destinies, the four named Bases, and their function as stations
associated with `vijñāna` are Bhāṣya determinations. “With outflows” preserves
the literal structure of `sāsrava`; “contaminated” remains its doctrinal gloss.

Wonderworld now shows its coercive underside. The agent does not always choose
the station into which it awakens. The Bhāṣya gives this lack of transparency
a mythic image—`karmarākṣasāḥ`, rākṣasas of karma—before Karmanirdeśa supplies
the systematic account of the determining ground.

```text
from the isolated agent's standpoint
    karma appears as an alien demon of placement

from the completed World System
    karma must become rationally cognized
    as the agent's determinate transition-ground
```

That formulation remains an Organon anticipation. VAK 3.07 itself establishes
only that present unwillingness does not cancel karmically enforced residence.
It should not be turned into a doctrine that suffering agents consciously
chose or deserve their present pain.

The second half gives the stronger architectural result:

```text
discriminative comprehension
    becomes Cognition

vijñāna
    in the fourfold account is not itself a separate support
    stands through four Base-relations

four stations
    form
    feeling
    perception
    formations

svabhūmi
    constrains each station to its proper ground
```

This makes an Embodied Agent a ground-indexed cognitive system:

```text
EmbodiedAgent {
    formStation,
    feelingStation,
    perceptionStation,
    formationStation,
    properGround,
    Cognition
}
```

For a robot, the implication is deliciously strict. Hardware, valence or
evaluation, perceptual recognition, and formation or policy-state cannot be
arbitrarily mixed across incompatible grounds. A Cognition-station requires
lawful support-relations within one coherent world-level. Mere execution is
not yet standing; `sthiti` means established operation.

The verse therefore advances the telos proposed in VAK 3.06:

```text
discriminative comprehension may become Known among Embodied Agents
    only if
vijñāna can stand through lawful Base-supports
    only if
each support operates upon its own proper ground
```

This is project architecture, not Vasubandhu's statement. Textually, the verse
has earned the indispensable constraint: cognition is relationally stationed,
and every station is ground-specific.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix abhi: <http://127.0.0.1:3000/abhidharma#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix karma: <http://127.0.0.1:3000/karma#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_07 a vak:Karika ;
    vak:belongsTo vak:Lokanirdesa ;
    vak:closes loka:NineSattvavasas ;
    vak:determines abhi:FourBaseStations .

abhi:FourBaseStations a organon:CognitionSupportSystem ;
    organon:hasStation abhi:RupaStation,
        abhi:VedanaStation,
        abhi:SamjnaStation,
        abhi:SamskaraStation .

abhi:RupaStation a organon:WithOutflowBaseStation .
abhi:VedanaStation a organon:WithOutflowBaseStation .
abhi:SamjnaStation a organon:WithOutflowBaseStation .
abhi:SamskaraStation a organon:WithOutflowBaseStation .

organon:WithOutflowBaseStation
    organon:isRestrictedTo organon:OwnGround .

loka:BadDestinyOccupancy a organon:CoercedPlacement ;
    organon:isComparedTo loka:PlaceOfConfinement ;
    organon:isEnforcedBy karma:KarmicDetermination .

organon:EmbodiedAgentStationSchema a organon:Schema ;
    organon:requires abhi:RupaStation,
        abhi:VedanaStation,
        abhi:SamjnaStation,
        abhi:SamskaraStation,
        organon:OwnGround,
        organon:DiscriminativeCognition .
```
