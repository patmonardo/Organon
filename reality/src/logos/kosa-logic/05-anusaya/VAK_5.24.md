# VAK_5.24 — Future Afflictions and the Range of Bondage

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वत्रानागतैरेभिर्मानसैः स्वाध्विके परैः ।
अजैः सर्वत्र शेषैस्तु सर्वैः सर्वत्र संयुतः ॥ ५.२४ ॥
```

## 2. Sanskrit (IAST)

```text
sarvatrānāgatairebhir mānasaiḥ svādhvike paraiḥ |
ajaiḥ sarvatra śeṣais tu sarvaiḥ sarvatra saṃyutaḥ || 5.24 ||
```

The verse completes the contrast between particular-character and general-
character afflictions by determining their binding range across cognitive
locus, temporal object, and future mode of actualization.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarvatra` | indeclinable adverb | everywhere; with respect to every Thing |
| `anāgataiḥ` | instrumental plural | by future afflictions |
| `ebhiḥ` | instrumental plural pronoun | by these [attachment, hostility, and conceit] |
| `mānasaiḥ` | instrumental plural adjective | mental; belonging to Mind-Cognition |
| `sva-ādhvike` | locative singular adjective used substantivally | in what belongs to their own temporal period |
| `paraiḥ` | instrumental plural | by the others |
| `ajaiḥ` | instrumental plural | by the non-arising ones; those not destined to arise |
| `śeṣaiḥ` | instrumental plural | by the remaining afflictions |
| `tu` | adversative particle | but |
| `sarvaiḥ` | instrumental plural | by all, in every temporal mode |
| `saṃyutaḥ` | nominative singular masculine | connected, bound |

The Bhāṣya resolves the compact expressions: `paraiḥ` denotes future sensory
attachment and hostility; `ajaiḥ` is glossed as `anutpattidharma`, having the
nature not to arise; `śeṣaiḥ` denotes view, doubt, and ignorance.

```text
# tokens: sarvatra anāgataiḥ ebhiḥ mānasaiḥ sva-ādhvike paraiḥ ajaiḥ sarvatra śeṣaiḥ tu sarvaiḥ sarvatra saṃyutaḥ
```

## 4. Grammar

Supply *saṃyutaḥ* from the last words in each preceding clause. *Ebhiḥ*,
“through these,” reaches back to attachment, hostility and conceit in 5.23.
*Anāgataiḥ* makes them future. *Mānasaiḥ* places them on the mental level.

The two words for “others” do different work. *Paraiḥ* turns to attachment
and hostility in the five groups of sensory Cognition. Read *svādhvike* with
the understood *vastuni*. The Thing belongs to their own time. *Ajaiḥ* keeps
that sensory pair but changes whether they will arise. Only at *śeṣais tu*
do we turn to view, doubt and ignorance.

```nltk-fcfg
% start S
# tokens: sarvatra anāgataiḥ ebhiḥ mānasaiḥ sva-ādhvike paraiḥ ajaiḥ sarvatra śeṣaiḥ tu sarvaiḥ sarvatra saṃyutaḥ
S[SEM=<(?a & ?b & ?c)>] -> MIND[SEM=?a] SENSE[SEM=?b] REST_RULE[SEM=?c] BOUND[CASE=nom,NUM=sg]
MIND[SEM=<(Group(?m,?g) & Range(?m,?t,?r))>] -> RANGE[SEM=?r] FUTURE[CASE=ins,NUM=?n,SEM=?t] THESE[CASE=ins,NUM=?n,SEM=?g] MENTAL[CASE=ins,NUM=?n,SEM=?m]
SENSE[SEM=<(Range(?s,arising,?o) & Range(?s,?a,?r))>] -> OWN[CASE=loc,SEM=?o] OTHERS[CASE=ins,NUM=?n,SEM=?s] UNBORN[CASE=ins,NUM=?n,SEM=?a] RANGE[SEM=?r]
REST_RULE[SEM=<Range(?g,?t,?r)>] -> REST[CASE=ins,NUM=?n,SEM=?g] BUT ALL[CASE=ins,NUM=?n,SEM=?t] RANGE[SEM=?r]
RANGE[SEM=<three_times>] -> 'sarvatra'
FUTURE[CASE=ins,NUM=pl,SEM=<future>] -> 'anāgataiḥ'
THESE[CASE=ins,NUM=pl,SEM=<triad>] -> 'ebhiḥ'
MENTAL[CASE=ins,NUM=pl,SEM=<mental>] -> 'mānasaiḥ'
OWN[CASE=loc,NUM=sg,SEM=<own_time>] -> 'sva-ādhvike'
OTHERS[CASE=ins,NUM=pl,SEM=<sensory>] -> 'paraiḥ'
UNBORN[CASE=ins,NUM=pl,SEM=<never_arising>] -> 'ajaiḥ'
REST[CASE=ins,NUM=pl,SEM=<general>] -> 'śeṣaiḥ'
BUT -> 'tu'
ALL[CASE=ins,NUM=pl,SEM=<every_time>] -> 'sarvaiḥ'
BOUND[NUM=sg,CASE=nom] -> 'saṃyutaḥ'
```

```nltk-dep
'saṃyutaḥ' -> 'sarvatra' | 'ebhiḥ' | 'sva-ādhvike' | 'śeṣaiḥ'
'ebhiḥ' -> 'anāgataiḥ' | 'mānasaiḥ'
'sva-ādhvike' -> 'paraiḥ'
'sarvatra' -> 'ajaiḥ'
'śeṣaiḥ' -> 'tu' | 'sarvaiḥ'
```

## 5. Translation

### Literal Translation

> Through these future mental afflictions one is bound everywhere. Through the
> others, to what belongs to their own time. Through those that will never
> arise, everywhere. But through all the remaining afflictions one is bound
> everywhere.

### Bhāṣya-informed study translation

> Future mental attachment, hostility and conceit bind one to Things of all
> three times. Future sensory attachment and hostility bind one only to future
> Things if they will arise, and to Things of all three times if they will
> never arise. View, doubt and ignorance of any time bind one throughout the
> three times. In every case the bond lasts only while the affliction remains
> unabandoned.

## 6. Philosophical Translation

> The scope of bondage is not intrinsic to an affliction's name. It is
> determined through the cognitive system that carries it, the temporal field
> that system can apprehend, whether the future determination is destined to
> occur, and whether it has been abandoned. Mind extends across the three
> times, so its future afflictions inherit a three-time range; sensory cognition
> destined to arise remains tied to its contemporaneous future object. Even a
> future affliction that will not manifest can remain structurally included in
> bondage. Appearance and efficacy are therefore non-identical.

The scope propagates relationally:

```text
cognitive carrier
    → temporal object-range
        → binding range
```

But modal non-actualization does not by itself equal abandonment.

## 7. Technical Vocabulary

**`Mānasa / manobhūmika` — belonging to the mental plane**

The Bhāṣya applies this to future attachment, hostility, and conceit on the
mental plane. Their three-time Condition range explains why these afflictions
bind with respect to past, present, and future objects.

**`Tryadhva-viṣayatva` — having Conditions in all three times**

The explicit Bhāṣya rationale for the universal temporal scope of future
mental afflictions. Their Condition range (`viṣaya`) spans past, present,
and future, while the Bhāṣya calls the connected objects `vastu`. The
carrier's cognitive range determines the affliction's binding range.

**`Pañca-vijñāna-kāyika` — belonging to the five Cognition-groups**

This identifies `paraiḥ` as sensory attachment and hostility. When destined to
arise, they bind only to future objects because sensory cognition takes an
object contemporaneous with its own occurrence.

**`Utpattidharma` — having the nature of arising**

A future determination destined to become occurrent. This modal property is
distinct from merely being future.

**`Anutpattidharma` — having the nature not to arise**

The Bhāṣya's gloss of `ajaiḥ`. Such a future sensory affliction will not become
an actual occurrence, yet it can still count as binding with respect to every Thing.

**`Sāmānya-kleśa` — general-character affliction**

View, doubt, and ignorance across the three times. Their general character is
the reason the Bhāṣya gives for their universal binding range.

**The continued `aprahīṇa` condition**

Every rule remains limited to unabandoned afflictions. Neither wide cognitive
scope nor future ontological status overrides the Path's decisive operation of
abandonment.

## 8. Logical Determination

Can a future attachment bind someone to a past Thing? Ask first whether it
belongs to Mind or to sensory Cognition. The mental case reaches all three
times. For the sensory case the Bhāṣya asks a further question. Will it
arise? If so, its Thing is future. If it will never arise, the text still
assigns it all three times.

The model records the times a bond can reach while the affliction remains
unabandoned. Compare two instances of the same kind, one retained and one
abandoned. Only the first still binds.

The surprising case is *ajaiḥ*. To rule it out because no episode will occur
would assume the very point that [5.25](VAK_5.25.md#8-logical-determination)
takes up.

```nltk-sem
mind : (Group(mental,triad) & Range(mental,future,three_times))
sense : (Range(sensory,arising,own_time) & Range(sensory,never_arising,three_times))
rest_rule : Range(general,every_time,three_times)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Group(mental,triad) & Range(mental,future,three_times) & Range(sensory,arising,own_time) & Range(sensory,never_arising,three_times) & Range(general,every_time,three_times))

# THEORY mental
# EXPECT mental T
all t.(Time(t) <-> Reaches(mental,t))

# THEORY sensory
# EXPECT sensory T
all t.(Reaches(arising,t) <-> (t = future))

# THEORY never
# EXPECT never T
all t.(Time(t) <-> Reaches(never_arising,t))

# THEORY same_range
# EXPECT same_range F
all t.(Reaches(arising,t) <-> Reaches(never_arising,t))

# THEORY general
# EXPECT general T
all t.(Time(t) <-> Reaches(general,t))

# THEORY binding
# EXPECT binding T
all x.all k.all t.(Kind(x,k) -> (StillBinds(x,t) <-> (Unabandoned(x) & Reaches(k,t))))

# THEORY abandonment
# EXPECT abandonment F
all x.all k.all t.((Kind(x,k) & Reaches(k,t)) -> StillBinds(x,t))
```

```nltk-valuation
arising => arising
every_time => every_time
future => future
general => general
mental => mental
never_arising => never_arising
own_time => own_time
sensory => sensory
three_times => three_times
triad => triad
Group => {(mental,triad)}
Range => {(mental,future,three_times), (sensory,arising,own_time), (sensory,never_arising,three_times), (general,every_time,three_times)}
Time => {past, present, future}
Reaches => {(mental,past), (mental,present), (mental,future), (arising,future), (never_arising,past), (never_arising,present), (never_arising,future), (general,past), (general,present), (general,future)}
Kind => {(retained,general), (relinquished,general)}
Unabandoned => {retained}
StillBinds => {(retained,past), (retained,present), (retained,future)}
```

## 9. Interpretive Note

VAK 5.24 forces Path to operate more deeply than the management of appearances.
If a determination may fail ever to manifest and still belong to the structure
of bondage, then freedom cannot be inferred merely from the absence of an
observable affliction. Path must transform the modal field that makes the
affliction structurally available.

This clarifies the Aṣṭāṅga–Bhūmi relation:

```text
Aṣṭāṅga as Path in itself
    reorganizes the generative and modal structure of possible action

Bhūmi as Path in appearance
    displays that transformation as a changed field of actual and possible
    relations
```

The bhūmi is therefore more than a visible achievement. It is the appearance
of a new law of possibility. If the old determination remains available as an
unabandoned bond, the absence of its present manifestation does not yet prove
the corresponding Path-level.

All four functions are again necessary:

```text
hetu
    the carrier and modal conditions determining relational scope

phala
    the binding range generated across temporal objects

āśraya
    the operative cognitive Basis, mapped from the mental or sensory locus

ālambana
    a determinate Support within the relevant Condition range
```

In this Organon mapping, `āśraya` marks the cognitive Basis. The same broad
affliction receives a different range according to whether mental or sensory
cognition carries it. The field of Conditions (`viṣaya`) is accordingly
three-time or own-period; a determinate Support (`ālambana`) falls within
that field. The Bhāṣya itself gives the range argument using `viṣaya` and
`vastu`, without naming an `āśraya` here.

The general-character afflictions reveal a further danger. A view, doubt, or
ignorance can configure the entire temporal field even without attaching to
one present object. Path in itself must therefore correct the general rule of
disclosure; Path in appearance must exhibit that correction as the inability
of the old rule to bind across the field.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is the Bhāṣya's
scope propagation from cognitive locus, its distinction between future
determinations destined and not destined to arise, its general-affliction
rule, and its continued `aprahīṇa` condition.

## 10. OWL++ Seed

```ttl
vak:VAK_5_24 a vak:Karika ;
    rdfs:label "VAK 5.24" ;
    vak:continues vak:VAK_5_23 ;
    vak:hasTopic vak:TemporalBindingScope,
                 vak:ModalAfflictionStatus .

vak:FutureMentalAfflictionRule a vak:BindingScopeRule ;
    vak:requires vak:MindCognitionCarrier,
                 vak:UnabandonedStatus ;
    vak:produces vak:ThreeTimeBindingRange .

vak:FutureSensoryArisingRule a vak:BindingScopeRule ;
    vak:requires vak:SenseCognitionCarrier,
                 vak:DestinedToArise,
                 vak:UnabandonedStatus ;
    vak:produces vak:FutureObjectBindingRange .

vak:FutureSensoryNonArisingRule a vak:BindingScopeRule ;
    vak:requires vak:SenseCognitionCarrier,
                 vak:NotDestinedToArise,
                 vak:UnabandonedStatus ;
    vak:produces vak:ThreeTimeBindingRange .

vak:GeneralAfflictionRule a vak:BindingScopeRule ;
    vak:appliesTo vak:View,
                  vak:Doubt,
                  vak:Ignorance ;
    vak:produces vak:UniversalBindingRange .

vak:ModalPathTransformation
    vak:articulates vak:HetuFunction,
                    vak:PhalaFunction,
                    vak:AsrayaFunction,
                    vak:AlambanaFunction ;
    vak:appearsAs vak:ChangedFieldOfPossibleRelations .
```

The seed distinguishes future existence, destiny to arise, manifestation,
binding, and abandonment. It does not infer liberation from non-manifestation.
