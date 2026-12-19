# VAK_5.26 — Four Accounts of Temporal Difference

## 1. Sanskrit (Devanāgarī)

```sanskrit
ते भावलक्षणावस्थान्यथान्यथिकसंज्ञिताः ।
तृतीयः शोभनोऽध्वानः कारित्रेण व्यवस्थिताः ॥ ५.२६ ॥
```

## 2. Sanskrit (IAST)

```text
te bhāva-lakṣaṇāvasthānyathānyathika-saṃjñitāḥ |
tṛtīyaḥ śobhano 'dhvānaḥ kāritreṇa vyavasthitāḥ || 5.26 ||
```

The verse names the four Sarvāstivāda explanations announced in VAK 5.25 and
provisionally prefers the third, which determines temporal courses through
operative activity.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `te` | nominative plural masculine | those [four Sarvāstivāda positions] |
| `bhāva-anyathika` | compound designation | explaining temporal difference through alteration of mode of being |
| `lakṣaṇa-anyathika` | compound designation | explaining it through alteration of characteristic |
| `avasthā-anyathika` | compound designation | explaining it through alteration of state |
| `anyathā-anyathika` | compound designation | explaining it through relative otherness |
| `saṃjñitāḥ` | nominative plural masculine past participle | named, designated |
| `tṛtīyaḥ` | nominative singular masculine ordinal | the third |
| `śobhanaḥ` | nominative singular masculine | good, satisfactory, preferable |
| `adhvānaḥ` | nominative plural masculine | temporal courses: past, present, and future |
| `kāritreṇa` | instrumental singular neuter | by operative activity or function |
| `vyavasthitāḥ` | nominative plural masculine past participle | distinguished, established in order |

The four compressed designations are unpacked by the Bhāṣya and attributed to
Dharmatrāta, Ghoṣaka, Vasumitra, and Buddhadeva respectively.

```text
# tokens: te bhāva lakṣaṇa avasthā anyathā-anyathika saṃjñitāḥ tṛtīyaḥ śobhanaḥ adhvānaḥ kāritreṇa vyavasthitāḥ
```

## 4. Grammar

The number changes twice. *Te* takes up the four men of 5.25. Read the long
compound with *saṃjñitāḥ*, “they are called.” The Bhāṣya supplies a name for
each way of accounting for difference.

*Tṛtīyaḥ śobhanaḥ* singles out one of them. Count to the third from
Dharmatrāta and we arrive at Vasumitra. The next plural, *adhvānaḥ*,
introduces a new subject, the three times. *Kāritreṇa* is instrumental. It
tells us by what criterion the three are distinguished.

```nltk-fcfg
% start S
# tokens: te bhāva lakṣaṇa avasthā anyathā-anyathika saṃjñitāḥ tṛtīyaḥ śobhanaḥ adhvānaḥ kāritreṇa vyavasthitāḥ
S[SEM=<(?a & ?b & ?c)>] -> LIST[SEM=?a] CHOICE[SEM=?b] RULE[SEM=?c]
LIST[SEM=<(Account(first,?m) & Account(second,?l) & Account(third,?s) & Account(fourth,?r))>] -> THEY[CASE=nom,NUM=?n] MODE[SEM=?m] MARK[SEM=?l] STATE[SEM=?s] RELATIVE[SEM=?r] NAMED[CASE=nom,NUM=?n]
CHOICE[SEM=<Preferred(?p)>] -> THIRD[CASE=nom,NUM=?n,SEM=?p] GOOD[CASE=nom,NUM=?n]
RULE[SEM=<DistinguishedBy(?t,?a)>] -> TIMES[CASE=nom,NUM=?n,SEM=?t] BY[CASE=ins,SEM=?a] SET[CASE=nom,NUM=?n]
THEY[CASE=nom,NUM=pl] -> 'te'
MODE[SEM=<mode>] -> 'bhāva'
MARK[SEM=<mark>] -> 'lakṣaṇa'
STATE[SEM=<state>] -> 'avasthā'
RELATIVE[SEM=<relation>] -> 'anyathā-anyathika'
NAMED[CASE=nom,NUM=pl] -> 'saṃjñitāḥ'
THIRD[CASE=nom,NUM=sg,SEM=<third>] -> 'tṛtīyaḥ'
GOOD[CASE=nom,NUM=sg] -> 'śobhanaḥ'
TIMES[CASE=nom,NUM=pl,SEM=<times>] -> 'adhvānaḥ'
BY[CASE=ins,NUM=sg,SEM=<activity>] -> 'kāritreṇa'
SET[CASE=nom,NUM=pl] -> 'vyavasthitāḥ'
```

```nltk-dep
'saṃjñitāḥ' -> 'te' | 'anyathā-anyathika' | 'śobhanaḥ'
'anyathā-anyathika' -> 'bhāva' | 'lakṣaṇa' | 'avasthā'
'śobhanaḥ' -> 'tṛtīyaḥ' | 'vyavasthitāḥ'
'vyavasthitāḥ' -> 'adhvānaḥ' | 'kāritreṇa'
```

## 5. Translation

### Literal Translation

> They are named for difference in mode of being, characteristic, state and
> relative position. The third is preferable. The times are distinguished by
> activity.

### Bhāṣya-informed study translation

> Dharmatrāta, Ghoṣaka, Vasumitra and Buddhadeva explain the difference by
> mode of being, characteristic, state and relative position respectively. Of
> the four, the third is preferable. On his account activity distinguishes the
> three times.

## 6. Philosophical Translation

> If one dharma is to remain real across three times, temporal difference needs
> a mediating principle. Four candidates locate the difference in mode,
> characteristic, state, or relation. Functional state is initially superior:
> it distinguishes what has not yet operated, what is operating, and what has
> completed operation. This is a comparative preference among four accounts;
> whether activity itself explains the temporal difference remains the question
> taken up in the next verse.

The dialectical sequence is:

```text
common requirement
    preserve reality and temporal difference

four candidate mediations
    mode / mark / state / relation

provisional selection
    state determined through function

next inquiry in 5.27
    does activity explain temporal difference?
```

Preference within a doctrinal set is not yet final truth.

## 7. Technical Vocabulary

**`Bhāvānyathatva` — alteration of mode of being**

Dharmatrāta holds that a dharma changes its mode across time without changing
its substance. The Bhāṣya compares a reshaped golden vessel and milk becoming
curd, then associates this transformation account with the Sāṃkhya position.

**`Lakṣaṇānyathatva` — alteration of characteristic**

Ghoṣaka holds that a dharma bears the characteristic of its current time while
not being separated from the other two temporal characteristics. Vasubandhu
objects that this collapses the temporal courses into one another.

**`Avasthānyathatva` — alteration of state**

Vasumitra holds that the dharma is differently designated upon reaching a
different state, not by becoming a different substance. A single counter has
different values according to its numerical position.

**`Anyathānyathatva` — relative otherness**

Buddhadeva determines temporal designation through relation to what precedes
and follows, as one woman may be called mother or daughter. His prose also
says this is a difference of state, not substance; the earlier-and-later
relation specifies how his state difference is construed. The objection is
that all three times could then be generated within any one temporal course.

**`Kāritra` — operative activity or function**

The principle of Vasumitra's preferred account:

```text
not yet functioning   → future
presently functioning → present
function completed    → past
```

The 5.27 Bhāṣya will ask whether past causes that still give results possess
activity, and whether activity is different from or identical with the dharma.

**`Tṛtīyaḥ śobhanaḥ` — the third is preferable**

An internal comparative judgment, not Vasubandhu's unqualified final
endorsement. The sustained criticism immediately following the verse is
essential to its force.

**`Adhvasaṃkara` — confusion of temporal courses**

The failure in which past, present, and future characteristics cease to remain
distinct. It is explicitly charged against the second theory and arises in a
different form against the fourth.

## 8. Logical Determination

Take a sequence of three moments, all past. The middle moment comes after
one and before the other. If these relations suffice to make it present, we
have found a present moment inside the past. This is the objection to
Buddhadeva.

Vasumitra asks instead what the dharma has done. Has it yet to exercise its
activity? Is it exercising it? Has it done so and ceased? In the example the
middle moment has already ceased. That explains the preference for the third
account. [5.27](VAK_5.27.md#8-logical-determination) asks how to determine
the time of the activity itself.

```nltk-sem
list : (Account(first,mode) & Account(second,mark) & Account(third,state) & Account(fourth,relation))
choice : Preferred(third)
rule : DistinguishedBy(times,activity)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Account(first,mode) & Account(second,mark) & Account(third,state) & Account(fourth,relation) & Preferred(third) & DistinguishedBy(times,activity))

# THEORY choice
# EXPECT choice T
all x.(Preferred(x) <-> Account(x,state))

# THEORY author
# EXPECT author T
Author(vasumitra,third) & Preferred(third)

# THEORY between
# EXPECT between T
exists x.(Earlier(x,middle) & Past(x)) & exists y.(Earlier(middle,y) & Past(y))

# THEORY relative
# EXPECT relative F
all x.all y.all z.((Earlier(x,y) & Earlier(y,z)) -> Present(y))

# THEORY activity
# EXPECT activity T
all x.(Present(x) <-> Acting(x))

# THEORY completed
# EXPECT completed T
all x.(CeasedAfterActing(x) -> Past(x))

# THEORY inactive
# EXPECT inactive F
all x.((Moment(x) & -Acting(x)) -> Future(x))
```

```nltk-valuation
activity => activity
first => first
fourth => fourth
mark => mark
middle => middle
mode => mode
relation => relation
second => second
state => state
third => third
times => times
vasumitra => vasumitra
Account => {(first,mode), (second,mark), (third,state), (fourth,relation)}
Author => {(dharmatrata,first), (ghosaka,second), (vasumitra,third), (buddhadeva,fourth)}
Preferred => {third}
DistinguishedBy => {(times,activity)}
Earlier => {(early,middle), (middle,late), (early,late)}
Moment => {early, middle, late, current, later}
Past => {early, middle, late}
Present => {current}
Future => {later}
Acting => {current}
CeasedAfterActing => {early, middle, late}
```

## 9. Interpretive Note

The Bhāṣya's explicit Sāṃkhya comparison concerns Dharmatrāta's
transformation theory (`pariṇāmavāda`). The following Puruṣa–buddhi
reading is an Organon–Yoga comparison. In that register, the four
temporal accounts can be presented for discriminative testing, like
something brought before Puruṣa for a “thumbs up or down.” The third
receives a provisional preference; 5.27 resumes the examination of
its activity criterion.

Puruṣa should not be converted into a psychological executive choosing among
theories. In the Yoga reconstruction, its standpoint is the non-appropriative
condition under which buddhi's presentation can be discriminated without being
taken as the Seer itself:

```text
buddhi presents determinate form
    → discriminative testing exposes its relations
        → adequacy or inadequacy becomes manifest
```

The “thumb” is therefore the result of the determination's own intelligibility.
Vasumitra receives a provisional affirmation here. The renewed questions
in 5.27 test whether that success is adequate.

This is also Hegel's demand upon the middle term. A mediator cannot merely stand
between identity and difference or attach labels to them. It must generate
their unity through its own movement. Otherwise mediation is either a second
unexplained thing or only another name for the original terms.

The fourfold architecture can be mapped here as an Organon extension.
`Āśraya`, `ālambana`, `hetu`, and `phala` are not terms used in this
5.26 unit; the diagram assigns project functions, not Sanskrit glosses:

```text
āśraya
    the analytic Basis of a proposed temporal account

ālambana
    the temporal determination taken as Support for inquiry

hetu
    kāritra proposed as the differentiating reason

phala
    the resulting temporal designation
```

In this mapping, 5.26 states the activity criterion that connects the
proposed `hetu` to the temporal `phala`. Whether that criterion explains
the temporal difference is taken up in 5.27.

The Aṣṭāṅga–Bhūmi distinction now receives a criterion of adequacy:

```text
Path in itself
    must contain a genuinely genetic mediation

Path in appearance
    must exhibit the difference produced by that mediation
```

An apparent bhūmi is not validated by a new name or state-label. It must be the
actual result of the Path's inner operation. Conversely, the Path in itself is
not adequate if it cannot produce the transformed appearance it claims to
mediate.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is the four
Sarvāstivāda theories, the explicit comparison of Dharmatrāta with
Sāṃkhya transformation, and the provisional preference for state
difference through activity. The further critique belongs to 5.27.

## 10. OWL++ Seed

```ttl
vak:VAK_5_26 a vak:Karika ;
    rdfs:label "VAK 5.26" ;
    vak:continues vak:VAK_5_25 ;
    vak:hasTopic vak:TemporalDifferenceTheories,
                 vak:ActivityCriterion .

vak:FourTemporalTheories
    vak:includes vak:ModeDifferenceTheory,
                 vak:CharacteristicDifferenceTheory,
                 vak:StateDifferenceTheory,
                 vak:RelativeDifferenceTheory .

vak:StateDifferenceTheory
    vak:attributedTo vak:Vasumitra ;
    vak:provisionallyPreferred true ;
    vak:usesMediator vak:OperativeFunction ;
    vak:testedFurtherIn vak:VAK_5_27 .

vak:TemporalFunctionRule
    vak:notYetOperativeState vak:Future ;
    vak:currentlyOperativeState vak:Present ;
    vak:completedOperationState vak:Past .

vak:TemporalPresentationCircuit
    vak:layer vak:OrganonReconstruction ;
    vak:hasAsrayaFunction vak:TemporalAccountBasis ;
    vak:hasAlambanaFunction vak:TemporalDetermination ;
    vak:hasHetuFunction vak:OperativeMediator ;
    vak:hasPhalaFunction vak:DeterminateTemporalState .
```

The seed records the third theory's local preference and activity rule,
while pointing to the further test in 5.27. Its fourfold circuit is a
project reconstruction.
