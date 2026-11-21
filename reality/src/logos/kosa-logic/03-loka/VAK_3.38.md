# VAK_3.38 — Rebirth-Linking and the Persistence of the World

## 1. Sanskrit (Devanāgarī)

```sanskrit
उपपत्तिभवः क्लिष्टः सर्वक्लेशैः स्वभूमिकैः ।
त्रिधान्ये त्रय आरूप्ये आहारस्थितिकं जगत् ॥ ३.३८ ॥
```

## 2. Sanskrit (IAST)

```text
upapattibhavaḥ kliṣṭaḥ sarvakleśaiḥ svabhūmikaiḥ /
tridhā 'nye traya ārūpye āhārasthitikaṃ jagat // 3.38 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| upapattibhavaḥ | nominative masculine singular compound | rebirth-becoming; arising in a destination |
| kliṣṭaḥ | nominative masculine singular adjective | defiled; necessarily so according to the Bhāṣya |
| sarvakleśaiḥ | instrumental masculine plural | by all afflictions |
| svabhūmikaiḥ | instrumental masculine plural | belonging to its own level or ground |
| tridhā | indeclinable adverb | in three ways / threefold |
| anye | nominative masculine plural | the other [three modes of becoming] |
| trayaḥ | nominative masculine plural numeral | three |
| ārūpye | locative neuter singular | in the formless realm |
| āhārasthitikam | nominative neuter singular compound adjective | having persistence through nutriment |
| jagat | nominative neuter singular | the world; here the world of sentient beings |

The continuous-looking witness `tridhānye` must be segmented as `tridhā
'nye`. The Bhāṣya makes both terms explicit: the three modes other than
rebirth-becoming can each be wholesome, defiled, or indeterminate.

**Grammar tokens.** Sandhi is opened in verse order: `tridhānye` is
represented as `tridhā anye`. Editorial hyphens expose selected compounds;
the transmitted verse remains unchanged.

```text
# tokens: upapatti-bhavaḥ kliṣṭaḥ sarva-kleśaiḥ sva-bhūmikaiḥ tridhā anye trayaḥ ārūpye āhāra-sthitikaṃ jagat
```

## 4. Grammar

The first hemistich predicates an exceptionless condition of rebirth-becoming:

```text
upapatti-bhavaḥ kliṣṭaḥ
    = rebirth-becoming is defiled

sarva-kleśaiḥ sva-bhūmikaiḥ
    = by all afflictions belonging to its own level
```

The Bhāṣya supplies `ekāntena`, “necessarily” or “without exception.” The
instrumental phrase specifies afflictions of the corresponding level. Its
“All” is not a claim that all afflictions occur simultaneously at one
linking. The following prose statement about which afflictions can establish
linking has a damaged and uncertain reading in the paired Bhāṣya.

The second hemistich contains three compact predications:

```text
anye [trayo bhavāḥ] tridhā
    = the other [three modes of becoming] are threefold

ārūpye trayaḥ [bhavāḥ]
    = in the formless realm there are three [modes of becoming]

jagat āhāra-sthitikam
    = the World persists through nutriment
```

The threefold ethical classification and the omission of intermediate
becoming in the formless realm are supplied by the Bhāṣya.

The feature chart connects the masculine singular rebirth and afflicted
predication, and the two instrumental plural expressions. It also keeps the
masculine plural “other” and “three” distinct from neuter singular `jagat`
and its nutriment-persistence predicate. `SUPPLIED=prose` marks the Bhāṣya's
referents and glosses. The group-level semantics registers the qualified
claim about same-level Afflictions; it does not claim their simultaneous
occurrence or resolve the damaged sentence in the prose.

```nltk-fcfg
% start S
# tokens: upapatti-bhavaḥ kliṣṭaḥ sarva-kleśaiḥ sva-bhūmikaiḥ tridhā anye trayaḥ ārūpye āhāra-sthitikaṃ jagat
S[SEM=<(?rebirth & ?others & ?formless & ?world)>] -> REBIRTH[SEM=?rebirth] OTHERS[SEM=?others] FORMLESS[SEM=?formless] WORLD[SEM=?world]
REBIRTH[SUPPLIED=prose, SEM=<(?afflicted(?subject) & ?level(?subject))>] -> REBIRTH_WORD[CASE=nom, NUM=?n, GENDER=?g, SEM=?subject] AFFLICTED[CASE=nom, NUM=?n, GENDER=?g, SEM=?afflicted] ALL_AFFLICTIONS[CASE=ins, NUM=?m, GENDER=?h, SEM=?level] OWN_LEVEL[CASE=ins, NUM=?m, GENDER=?h]
REBIRTH_WORD[CASE=nom, NUM=sg, GENDER=masc, SEM=<rebirth_becoming>] -> 'upapatti-bhavaḥ'
AFFLICTED[CASE=nom, NUM=sg, GENDER=masc, SEM=<\x.Afflicted(x)>] -> 'kliṣṭaḥ'
ALL_AFFLICTIONS[CASE=ins, NUM=pl, GENDER=masc, SEM=<\x.SameLevelAfflictionScope(x)>] -> 'sarva-kleśaiḥ'
OWN_LEVEL[CASE=ins, NUM=pl, GENDER=masc] -> 'sva-bhūmikaiḥ'
OTHERS[SUPPLIED=prose, SEM=<ThreeKinds(other_becomings)>] -> THREE_WAYS OTHER[CASE=nom, NUM=pl, GENDER=masc]
THREE_WAYS -> 'tridhā'
OTHER[CASE=nom, NUM=pl, GENDER=masc] -> 'anye'
FORMLESS[SUPPLIED=prose, SEM=<?count(?realm)>] -> THREE[CASE=nom, NUM=pl, GENDER=masc, SEM=?count] FORMLESS_REALM[CASE=loc, NUM=sg, GENDER=neut, SEM=?realm]
THREE[CASE=nom, NUM=pl, GENDER=masc, SEM=<\r.ThreeBecomingsIn(r)>] -> 'trayaḥ'
FORMLESS_REALM[CASE=loc, NUM=sg, GENDER=neut, SEM=<formless_realm>] -> 'ārūpye'
WORLD[SUPPLIED=prose, SEM=<?nourishment(?subject)>] -> NOURISHED[CASE=nom, NUM=?n, GENDER=?g, SEM=?nourishment] WORLD_WORD[CASE=nom, NUM=?n, GENDER=?g, SEM=?subject]
NOURISHED[CASE=nom, NUM=sg, GENDER=neut, SEM=<\x.PersistsThroughNutriment(x)>] -> 'āhāra-sthitikaṃ'
WORLD_WORD[CASE=nom, NUM=sg, GENDER=neut, SEM=<sentient_world>] -> 'jagat'
```

```nltk-dep
'upapatti-bhavaḥ' -> 'kliṣṭaḥ' | 'sarva-kleśaiḥ' | 'anye' | 'trayaḥ' | 'jagat'
'sarva-kleśaiḥ' -> 'sva-bhūmikaiḥ'
'anye' -> 'tridhā'
'trayaḥ' -> 'ārūpye'
'jagat' -> 'āhāra-sthitikaṃ'
```

The chart root spans ten normalized tokens. The dependency block is a
structural proposal, not a second derivation of the Bhāṣya's claims.

## 5. Translation

### Literal Translation
> Rebirth-becoming is defiled by all the afflictions belonging to its own
> level. The others are threefold. In the formless realm there are three. The
> World persists through nutriment.

### Bhāṣya-informed study translation

> Rebirth-becoming is defiled by all the afflictions of its own level; the
> other three [modes] are of three kinds. In the Formless realm there are
> three. The World persists through nutriment.

## 6. Philosophical Translation

> Entry into a new existence is never a neutral insertion. It is bound by the
> afflictive history proper to the level in which it arises. Once
> arisen, however, the other phases of existence admit wholesome, defiled, and
> indeterminate operation. Nor does every transition require passage between
> spatially separate worlds: formless becoming has no intermediate mode. The
> World System is therefore governed by two distinct laws—dependent co-arising
> accounts for production, while nutriment accounts for continued station.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| upapattibhava | rebirth-becoming | arising or establishment in a destination; necessarily defiled |
| antarābhava | intermediate becoming | transitional mode absent from the formless realm |
| pūrvakālabhava | life-course becoming | phase between rebirth-arising and death |
| maraṇabhava | death becoming | terminal phase of the embodied course |
| kliṣṭa | defiled | ethically-afflictively determined status |
| sarvakleśa | every affliction | any same-level affliction may bind rebirth-linking according to the Abhidharmikas |
| svabhūmika | belonging to its own level | matching the ground of the rebirth-becoming |
| pratisaṃdhibandha | binding of rebirth-linking | Bhāṣya's functional explanation of defiled rebirth-becoming |
| paryavasthāna | active afflictive outbreak | distinguished from the kleśas themselves in establishing rebirth-linking |
| abhīkṣṇacarita | frequently practiced | habituated affliction likely to become present at linking |
| pūrvāvedha | prior impulse / momentum | force of preceding habituation |
| tridhā | threefold | wholesome, defiled, or indeterminate |
| kuśala | wholesome | first possible status of the other three becomings |
| avyākṛta | indeterminate | neither wholesome nor unwholesome result-producing status |
| ārūpyadhātu | formless realm | non-spatially delimited realm in which intermediate becoming is absent |
| sthānāntaraparicchinna | delimited as another place | condition denied of the formless realm |
| āhāra | nutriment | condition through which an arisen sentient World persists |
| sthiti | station / persistence | continued maintenance after arising |
| āhārasthitika | persisting through nutriment | predicate of the sentient World |
| jagat | World | conditioned field of sentient existence considered in its persistence |

The two governing questions are distinct:

```text
kathaṃ sattvānām utpādaḥ?
    How do sentient beings arise?

kathaṃ sattvānāṃ sthitiḥ?
    How do sentient beings remain stationed?
```

## 8. Logical Determination

**Reading the verse formula.** Rebirth-becoming is afflicted in relation to
same-level Afflictions; the other three Becomings are threefold. The Formless
realm has three Becomings, and the sentient World persists through nutriment.
The Bhāṣya supplies the referents and the classifications represented below.

```nltk-sem
rebirth : Afflicted(rebirth_becoming) & SameLevelAfflictionScope(rebirth_becoming)
others : ThreeKinds(other_becomings)
formless : ThreeBecomingsIn(formless_realm)
world : PersistsThroughNutriment(sentient_world)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Afflicted(rebirth_becoming) & SameLevelAfflictionScope(rebirth_becoming)) & ThreeKinds(other_becomings) & ThreeBecomingsIn(formless_realm) & PersistsThroughNutriment(sentient_world)

# THEORY other_becomings_threefold
# EXPECT other_becomings_threefold T
all x.(OtherBecoming(x) -> (CanHaveStatus(x,wholesome) & CanHaveStatus(x,afflicted_status) & CanHaveStatus(x,indeterminate)))

# THEORY formless_members
# EXPECT formless_members T
OccursIn(rebirth_becoming,formless_realm) & OccursIn(life_course,formless_realm) & OccursIn(death_becoming,formless_realm) & -OccursIn(intermediate,formless_realm)

# THEORY linking_and_mode
# EXPECT linking_and_mode T
LinkInto(intermediate_link,intermediate) & Afflicted(intermediate_link) & CanHaveStatus(intermediate,wholesome) & CanHaveStatus(intermediate,indeterminate)

# THEORY defiled_link_implies_only_defiled_mode
# EXPECT defiled_link_implies_only_defiled_mode F
all x.all y.((LinkInto(x,y) & Afflicted(x)) -> -CanHaveStatus(y,wholesome))

# THEORY arising_and_persistence
# EXPECT arising_and_persistence T
AccountsFor(dependent_arising,arising) & AccountsFor(nutriment,persistence) & -AccountsFor(dependent_arising,persistence)
```

```nltk-valuation
rebirth_becoming => rebirth_d
other_becomings => other_group_d
formless_realm => formless_d
sentient_world => world_d
intermediate => intermediate_d
life_course => life_d
death_becoming => death_d
intermediate_link => link_d
wholesome => wholesome_d
afflicted_status => afflicted_d
indeterminate => indeterminate_d
dependent_arising => arising_account_d
nutriment => nutriment_d
arising => arising_d
persistence => persistence_d
Afflicted => {rebirth_d,link_d}
SameLevelAfflictionScope => {rebirth_d}
ThreeKinds => {other_group_d}
ThreeBecomingsIn => {formless_d}
PersistsThroughNutriment => {world_d}
OtherBecoming => {intermediate_d,life_d,death_d}
CanHaveStatus => {(intermediate_d,wholesome_d),(intermediate_d,afflicted_d),(intermediate_d,indeterminate_d),(life_d,wholesome_d),(life_d,afflicted_d),(life_d,indeterminate_d),(death_d,wholesome_d),(death_d,afflicted_d),(death_d,indeterminate_d)}
OccursIn => {(rebirth_d,formless_d),(life_d,formless_d),(death_d,formless_d)}
LinkInto => {(link_d,intermediate_d)}
AccountsFor => {(arising_account_d,arising_d),(nutriment_d,persistence_d)}
```

**What the checks say.** `CanHaveStatus` represents alternatives: each of
the other three Becomings may be wholesome, afflicted, or indeterminate. It
does not say that all three statuses occur at once. The illustrative link
into intermediate Becoming is afflicted, while the mode itself admits other
statuses. This preserves the Bhāṣya's distinction between the linking moment
and the broader intermediate phase.

The Formless valuation includes rebirth, life-course, and death Becoming,
excluding intermediate Becoming. Its reason in the Bhāṣya is that the
Formless realm is not delimited as another place for which an intermediate
transition would be produced. The three-count predicate is stipulated; the
model lists the three without an independent cardinality proof.

The final clause changes the governing question from arising to persistence.
The model records those as distinct explanatory relations; the negative
example is a deliberately limited illustration, not a proof that dependent
co-arising has no bearing on persistence. The Bhāṣya announces four
nutriments; their detailed classification is left to the next unit.

The universal scope of the Abhidharmikas' prose statement about same-level
Afflictions remains uncertain in the running witness. The predicate
`SameLevelAfflictionScope` records the verse's qualification without
resolving that textual issue or identifying the history of lives with a
single Vastu.

## 9. Interpretive Note

**Translation note.** Rebirth-becoming is necessarily defiled, and may involve any
affliction belonging to its own level; intermediate, life-course, and death becoming
may each be wholesome, defiled, or indeterminate. Only rebirth, life-course, and
death occur in the Formless realm: intermediate becoming is absent because that
realm is not spatially delimited as another place needing an intervening
transition-body. The verse turns from dependent arising to the World’s persistence
through nutriment. The necessity of defilement, the three ethical classes, the
excluded mode in the formless realm, and the arising-versus-persistence transition
are Bhāṣya determinations.

At the project level, this verse distinguishes production from persistence:
dependent co-arising explains arising, while nutriment explains continued
station. The Bhāṣya's fourfold nutriment analysis follows in the next Studies;
it should not be imported into the Kārikā's brief statement.

## 10. OWL++ Seed

```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_38
    a vak:Karika ;
    vak:continues vak:VAK_3_37 ;
    vak:classifies vak:FourModesOfBecoming ;
    vak:establishes vak:WorldPersistsThroughNutriment .

vak:RebirthBecoming
    vak:hasNecessaryStatus vak:Defiled ;
    vak:conditionedBy vak:SameLevelAffliction ;
    vak:hasFunction vak:RebirthLinking .

vak:IntermediateBecoming,
vak:LifeCourseBecoming,
vak:DeathBecoming
    vak:mayHaveStatus vak:Wholesome, vak:Defiled,
        vak:Indeterminate .

vak:FormlessRealm
    vak:hasModeOfBecoming vak:RebirthBecoming,
        vak:LifeCourseBecoming, vak:DeathBecoming ;
    vak:lacksModeOfBecoming vak:IntermediateBecoming ;
    vak:lacksCondition vak:SpatiallyDelimitedDestinationDifference .

vak:WorldGenesis
    vak:hasGround vak:DependentCoArising .

vak:WorldPersistence
    vak:hasGround vak:Nutriment .

organon:StationMaintenance
    a organon:ProjectInterpretation ;
    organon:distinguishes organon:GenerationFromMaintenance ;
    organon:requires organon:MaterialSupport,
        organon:ContactSupport, organon:PurposiveSupport,
        organon:DifferentiatedCognitionSupport .
```
