# VAK_5.25 — The Vaibhāṣika Case for Existence in Three Times

## 1. Sanskrit (Devanāgarī)

```sanskrit
सर्वकालास्तिता उक्तत्वाद् द्वयात् सद्विषयात् फलात् ।
तदस्तिवादात् सर्वास्तिवादा इष्टाश्चतुर्विधाः ॥ ५.२५ ॥
```

## 2. Sanskrit (IAST)

```text
sarvakālāstitā uktatvād dvayāt sad-viṣayāt phalāt |
tad-asti-vādāt sarvāstivādā iṣṭāś caturvidhāḥ || 5.25 ||
```

The verse presents the Vaibhāṣika temporal ontology invoked after VAK
5.23–5.24: on that account, past and future dharmas must exist to enter
relations of Support, bondage, and fruition. Later verses test the argument.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sarva-kāla-astitā` | nominative singular feminine compound | existence in all times |
| `ukta-tvāt` | ablative singular abstract noun | because it has been stated |
| `dvayāt` | ablative singular numeral | because of the pair [Faculty and its corresponding Support] |
| `sat-viṣayāt` | ablative singular compound | because Cognition has an existent Condition |
| `phalāt` | ablative singular | because of fruit or result |
| `tat-asti-vādāt` | ablative singular compound | because of affirming that existence |
| `sarva-asti-vādāḥ` | nominative plural masculine | proponents of the doctrine that all exists |
| `iṣṭāḥ` | nominative plural masculine past participle | accepted, admitted, recognized |
| `catur-vidhāḥ` | nominative plural masculine | fourfold, of four kinds |

The Bhāṣya resolves the compressed `dvaya` as the perceptual-cognitive pair:
eye and forms through mind and dharmas. Cognition arises dependent upon these
two sides.

```text
# tokens: sarva-kāla-astitā ukta-tvāt dvayāt sat-viṣayāt phalāt tad-asti-vādāt sarva-asti-vādāḥ iṣṭāḥ catur-vidhāḥ
```

## 4. Grammar

Where does the series of reasons end? Four ablatives answer the question the
Bhāṣya puts after *sarvakālāstitā*, “Why?” *Uktatvāt* appeals to what was
said, *dvayāt* to the pair, *sadviṣayāt* to the existent Condition of
Cognition, and *phalāt* to fruit.

A fifth ablative, *tadastivādāt*, answers a different question. What
entitles someone to the name Sarvāstivādin? Here *tat* takes up the
existence of past and future just argued for. The plural *iṣṭāḥ* agrees with
*sarvāstivādāḥ*. So does *caturvidhāḥ*. Count the proponents by the accounts
they give in [5.26](VAK_5.26.md#4-grammar).

```nltk-fcfg
% start S
# tokens: sarva-kāla-astitā ukta-tvāt dvayāt sat-viṣayāt phalāt tad-asti-vādāt sarva-asti-vādāḥ iṣṭāḥ catur-vidhāḥ
S[SEM=<(?a & ?b)>] -> GROUNDS[SEM=?a] NAME[SEM=?b]
GROUNDS[SEM=<(Ground(?a,?t) & Ground(?b,?t) & Ground(?c,?t) & Ground(?d,?t))>] -> THESIS[CASE=nom,NUM=sg,SEM=?t] WORD[CASE=abl,SEM=?a] PAIR[CASE=abl,SEM=?b] CONDITION[CASE=abl,SEM=?c] FRUIT[CASE=abl,SEM=?d]
NAME[SEM=<(NamedFor(?s,?a) & Count(?s,?c))>] -> CLAIM[CASE=abl,SEM=?a] SCHOOL[CASE=nom,NUM=?n,SEM=?s] ACCEPTED[CASE=nom,NUM=?n] KINDS[CASE=nom,NUM=?n,SEM=?c]
THESIS[CASE=nom,NUM=sg,SEM=<all_times>] -> 'sarva-kāla-astitā'
WORD[CASE=abl,SEM=<statement>] -> 'ukta-tvāt'
PAIR[CASE=abl,SEM=<pair>] -> 'dvayāt'
CONDITION[CASE=abl,SEM=<existent_condition>] -> 'sat-viṣayāt'
FRUIT[CASE=abl,SEM=<fruit>] -> 'phalāt'
CLAIM[CASE=abl,SEM=<affirmation>] -> 'tad-asti-vādāt'
SCHOOL[CASE=nom,NUM=pl,SEM=<sarvastivada>] -> 'sarva-asti-vādāḥ'
ACCEPTED[CASE=nom,NUM=pl] -> 'iṣṭāḥ'
KINDS[CASE=nom,NUM=pl,SEM=<four>] -> 'catur-vidhāḥ'
```

```nltk-dep
'sarva-kāla-astitā' -> 'ukta-tvāt' | 'dvayāt' | 'sat-viṣayāt' | 'phalāt' | 'iṣṭāḥ'
'iṣṭāḥ' -> 'tad-asti-vādāt' | 'sarva-asti-vādāḥ' | 'catur-vidhāḥ'
```

## 5. Translation

### Literal Translation

> Existence in all times [is maintained] because it has been stated, because
> of the pair, because of an existent Condition, and because of fruit. Those
> who assert that existence are recognized as Sarvāstivādins. They are of four
> kinds.

### Bhāṣya-informed study translation

> The Vaibhāṣikas affirm existence in all three times on four grounds. The
> teaching says so, Cognition depends on a pair, Cognition requires an
> existent Condition, and a deed bears fruit. Those who affirm that past,
> present and future all exist are called Sarvāstivādins. They are of four
> kinds.

## 6. Philosophical Translation

> Past and future cannot be sheer nonbeing if they can enter real relations of
> knowledge, bondage, and fruition. Yet their existence cannot be identical
> with unchanging persistence, or conditioned dharmas would become eternal.
> Temporal being must therefore be sufficient for objective reference and
> causal efficacy while remaining internally differentiated as past, present,
> and future. The common thesis establishes the problem; four doctrines will
> attempt to determine the difference of its temporal modes.

This articulates the Vaibhāṣika demand as an Organon problem; later verses
test whether its premises require the stated ontology. The dilemma is:

```text
past and future are nothing
    → cognition, binding, and fruition lose their relata

past, present, and future exist identically
    → conditioned formations appear permanent

required middle
    → sufficient being with real temporal differentiation
```

The word `asti` does not solve the contradiction; it makes determination of
temporal difference necessary.

## 7. Technical Vocabulary

**`Sarvakālāstitā` — existence in all times**

The Vaibhāṣika claim that past, present, and future dharmas possess sufficient
existence for the relations attributed to them. It is explicitly distinguished
from the permanence of conditioned formations.

**`Saṃskṛta-lakṣaṇa` — marks of the conditioned**

The Bhāṣya invokes these marks to deny that three-time existence entails
eternity. The precise account of how temporal difference is constituted remains
the problem for the four positions.

**`Uktatvāt` — because it has been stated**

The first scriptural ground. The cited teaching connects the noble disciple's
non-attachment toward past Form and non-delight in future Form with the
existence of those temporal referents. Its double negative says that, without
future Form, this non-delight would not occur; a
[Saṃyukta Āgama parallel](https://abuddhistview.com/agamas/SA/SA79)
supports that construal.

**`Dvaya` — the pair of Faculty and Support**

The second scriptural ground. Cognition arises dependent upon eye and forms,
and so on through mind and dharmas. Cognition supported by past and future
dharmas would lose the Support side of this pair if those dharmas were absent.

**`Sadviṣaya` — having an existent Condition**

The first rational ground. The Bhāṣya states that Cognition operates when its
Condition (`viṣaya`) exists. It then argues that without past and future
dharmas such Cognition would lack a Support (`ālambana`). This is the
Vaibhāṣika argument's premise, not a settled result of the later debate.

**`Phala` — fruit or result**

The second rational ground. When future karmic maturation arises, its past
`vipākahetu` is no longer present. If the past were sheer nonbeing, the causal
continuity from wholesome or unwholesome action to fruit would become
unintelligible.

**`Sarvāstivādin`**

Defined locally as one who asserts the existence of past, present, and future.
The name should not automatically import every doctrine historically associated
with the school.

**`Vibhajyavādin`**

The Bhāṣya contrasts a position affirming the present and past karma whose
fruit has not yet occurred, while denying exhausted past karma and the future.
This discriminating temporal thesis is not one of the four Sarvāstivāda
positions announced for the next verse.

## 8. Logical Determination

If I can be bound to a past Thing, what must still exist? The Vaibhāṣikas
answer by appealing twice to scripture and twice to reasoning. The teaching
about past and future Form and the teaching that Cognition depends on a pair
supply the first two grounds. The need for an existent Condition and the
later fruit of an earlier deed supply the other two.

Try the last argument on a Vibhajyavādin. This speaker already allows a past
deed that has yet to bear fruit. What happens once it has borne fruit? Here
the two speakers part company. Agreement about the first deed alone cannot
settle who affirms existence in all three times.

```nltk-sem
grounds : (Ground(statement,all_times) & Ground(pair,all_times) & Ground(existent_condition,all_times) & Ground(fruit,all_times))
name : (NamedFor(sarvastivada,affirmation) & Count(sarvastivada,four))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Ground(statement,all_times) & Ground(pair,all_times) & Ground(existent_condition,all_times) & Ground(fruit,all_times) & NamedFor(sarvastivada,affirmation) & Count(sarvastivada,four))

# THEORY grounds
# EXPECT grounds T
all x.(Ground(x,all_times) <-> (Scripture(x) | Reason(x)))

# THEORY division
# EXPECT division T
all x.(Scripture(x) -> -Reason(x))

# THEORY name
# EXPECT name F
Ground(affirmation,all_times) & NamedFor(sarvastivada,affirmation)

# THEORY shared
# EXPECT shared T
Admits(sarvastivada,pending) & Admits(vibhajya,pending)

# THEORY fruit_alone
# EXPECT fruit_alone F
all x.(Admits(x,pending) -> Admits(x,spent))

# THEORY future
# EXPECT future F
all x.(Admits(x,present) -> Admits(x,future))
```

```nltk-valuation
affirmation => affirmation
all_times => all_times
existent_condition => existent_condition
four => four
fruit => fruit
future => future
pair => pair
pending => pending
present => present
sarvastivada => sarvastivada
spent => spent
statement => statement
vibhajya => vibhajya
Ground => {(statement,all_times), (pair,all_times), (existent_condition,all_times), (fruit,all_times)}
NamedFor => {(sarvastivada,affirmation)}
Count => {(sarvastivada,four)}
Scripture => {statement, pair}
Reason => {existent_condition, fruit}
Admits => {(sarvastivada,present), (sarvastivada,pending), (sarvastivada,spent), (sarvastivada,future), (vibhajya,present), (vibhajya,pending)}
```

## 9. Interpretive Note

VAK 5.25 gives the fourfold architecture a concrete test case. The Bhāṣya
reports a Vaibhāṣika argument for all-time existence from two systems of
relation:

```text
Faculty + Support
    → Cognition

past karmic cause + future fruit
    → temporal efficacy
```

Functionally, these are the two pairs we have been tracking:

```text
āśraya
    the Faculty or Mind mapped as the Basis of Cognition

ālambana
    the Support that Cognition takes

hetu
    past karma remaining efficacious as maturation-cause

phala
    the future result in which that efficacy becomes actual
```

The term `āśraya` is not enumerated in this kārikā; its Organon function is
identified in the faculty-side of the Bhāṣya's `dvaya`. The other three are
textually explicit or immediately operative. Their unity generates the demand
for temporal being:

```text
āśraya–ālambana
    are mapped to the cognitive pair in this Organon reconstruction

hetu–phala
    require sufficient being for causal continuity

their unity
    requires a temporal ontology neither nihilistic nor eternalist
```

This realizes the earlier distinction between paramārthika and vyāvahārika
without separating two worlds. `Hetu–phala` expresses Reason as the inner
necessity by which a determination produces its result. `Āśraya–ālambana`
expresses that same Reason in transactional manifestation as supported
Cognition across a field of Conditions. Within the Vaibhāṣika proof, temporal
existence is the Product required for both relations to be real.

Hegel's contribution, properly understood, is the refusal to choose between
empty disappearance and immutable persistence. The past is no longer present,
yet it is preserved in its determinate efficacy; the future is not presently
actual, yet it can already be objectively and causally determined. This is not
enough to identify the Kośa with Hegel's doctrine of time. It is enough to
recognize the shared logical demand: identity must contain temporal difference
rather than abolish it.

The Path in itself must transform this whole fourfold structure. Aṣṭāṅga
determines the right organization of Support, Condition, cause, and result. The
bhūmis show that organization in appearance as progressively achieved temporal
existence. Liberation is therefore not deletion of the past or fantasy about
the future; it is the actual reorganization of what remains cognitively,
causally, and normatively efficacious.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is the Bhāṣya's
Faculty–Support `dvaya`, existent-Condition argument, past-cause/future-fruit
argument, and explicit rejection of permanence as the meaning of three-time
existence.

## 10. OWL++ Seed

```ttl
vak:VAK_5_25 a vak:Karika ;
    rdfs:label "VAK 5.25" ;
    vak:continues vak:VAK_5_24 ;
    vak:hasTopic vak:ThreeTimeExistence,
                 vak:TemporalRelationalGround .

vak:ThreeTimeExistenceDoctrine
    vak:supportedBy vak:ScripturalStatement,
                    vak:FacultySupportPair,
                    vak:ExistentConditionRequirement,
                    vak:FutureFruitionRequirement ;
    vak:doesNotEntail vak:PermanentConditionedSubstance ;
    vak:hasInterpretationCount 4 .

vak:CognitiveManifestation
    vak:hasAsrayaFunction vak:FacultyOrMindBasis ;
    vak:hasAlambanaFunction vak:ExistentSupport ;
    vak:produces vak:Cognition .

vak:TemporalCausalEfficacy
    vak:hasHetuFunction vak:PastMaturationCause ;
    vak:hasPhalaFunction vak:FutureKarmicResult .

vak:Sarvastivadin
    vak:assertsExistenceOf vak:PastDharma,
                           vak:PresentDharma,
                           vak:FutureDharma .

vak:TemporalDifferenceProblem
    vak:requires vak:SufficientRelationalBeing,
                 vak:ConditionedImpermanence ;
    vak:developedIn vak:VAK_5_26 .
```

The seed represents three-time existence as a requirement generated by
cognitive and causal relations. It does not equate temporal persistence with
unchanging substance.
