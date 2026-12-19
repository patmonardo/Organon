# VAK_5.27 — Testing Existence Across the Three Times

## 1. Sanskrit (Devanāgarī)

```sanskrit
किं विघ्नं तत्कथं नान्यदध्वायोगस्तथा सतः ।
अजातनष्टता केन गम्भीरा खलु धर्मता ॥ ५.२७ ॥
```

## 2. Sanskrit (IAST)

```text
kiṃ vighnaṃ tat kathaṃ nānyad adhvāyogas tathā sataḥ |
ajāta-naṣṭatā kena gambhīrā khalu dharmatā || 5.27 ||
```

The verse concentrates the objections to the preferred Sarvāstivāda theory of
VAK 5.26. The Bhāṣya then develops a positive alternative based on genuine
arising, cessation, and transformation of the continuum.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kim` | interrogative pronoun | what? |
| `vighnam` | nominative or accusative singular neuter | obstacle, impediment |
| `tat` | nominative or accusative singular neuter | that [activity] |
| `katham` | interrogative adverb | how? |
| `na anyat` | negative plus nominative singular neuter | not another; not distinct from the dharma |
| `adhva-ayogaḥ` | nominative singular masculine | failure to establish the distinction of times |
| `tathā sataḥ` | genitive singular construction | of that which exists in that manner |
| `ajāta-naṣṭatā` | nominative singular feminine compound | the status of being as yet unarisen or already perished |
| `kena` | instrumental singular interrogative | by what? through what ground? |
| `gambhīrā` | nominative singular feminine | profound, difficult to penetrate |
| `khalu` | emphatic particle | indeed |
| `dharmatā` | nominative singular feminine | nature or law of dharmas |

Both the Kārikā witness (`vakobhau.txt`, 5.27) and the running Bhāṣya read
*adhvāyogaḥ*. The long *ā* matters. The prose spells out the objection in
*adhvanāṃ vyavasthā na sidhyati*, “the distinction of times is not
established.”

```text
# tokens: kim vighnam tat katham na anyat adhva-ayogaḥ tathā sataḥ ajāta-naṣṭatā kena gambhīrā khalu dharmatā
```

## 4. Grammar

The verse opens with two questions. *Kiṃ vighnam* asks what
prevents constant activity. With *tat katham* the critic turns the test upon
activity itself. How do we know when **it** is past, present or future? The
neuter *tat* takes up *kāritram*.

The Bhāṣya gives *nānyat* to the defender. Supply *dharmāt*, “from the
dharma.” The critic takes the reply at its word. *Adhvāyogaḥ* resolves as
*adhva* and *ayogaḥ*. The distinction of times fails again.

Read *tathā sataḥ* on into the next line. The genitive belongs with
*ajāta-naṣṭatā*. Of a dharma existing in just that way, what warrants the
description “not yet arisen” or “already perished”? *Kena* asks for the
ground. In the closing reply *gambhīrā* agrees with *dharmatā*.

```nltk-fcfg
% start S
# tokens: kim vighnam tat katham na anyat adhva-ayogaḥ tathā sataḥ ajāta-naṣṭatā kena gambhīrā khalu dharmatā
S[SEM=<(?a & ?b & ?c & ?d & ?e)>] -> QUESTIONS[SEM=?a] ANSWER[SEM=?b] RETURN[SEM=?c] GROUND[SEM=?d] REPLY[SEM=?e]
QUESTIONS[SEM=<(Asks(critic,?o) & AsksWhen(critic,?a))>] -> WHAT[GEN=?g] OBSTACLE[GEN=?g,SEM=?o] THIS[GEN=n,NUM=sg,SEM=?a] HOW
ANSWER[SEM=<DeniesDistinct(defender,activity,dharma)>] -> NEG OTHER[GEN=n,NUM=sg]
RETURN[SEM=<DisputesCriterion(critic,?t)>] -> FAILURE[CASE=nom,SEM=?t]
GROUND[SEM=<AsksGround(critic,?s,?u)>] -> THUS EXISTING[CASE=gen,SEM=?u] STATUS[CASE=nom,SEM=?s] WHY[CASE=ins]
REPLY[SEM=<CallsProfound(defender,?d)>] -> DEEP[GEN=?g,NUM=?n,CASE=nom] INDEED NATURE[GEN=?g,NUM=?n,CASE=nom,SEM=?d]
WHAT[GEN=n] -> 'kim'
OBSTACLE[GEN=n,NUM=sg,SEM=<obstacle>] -> 'vighnam'
THIS[GEN=n,NUM=sg,SEM=<activity>] -> 'tat'
HOW -> 'katham'
NEG -> 'na'
OTHER[GEN=n,NUM=sg] -> 'anyat'
FAILURE[CASE=nom,NUM=sg,SEM=<times>] -> 'adhva-ayogaḥ'
THUS -> 'tathā'
EXISTING[CASE=gen,NUM=sg,SEM=<unchanged>] -> 'sataḥ'
STATUS[CASE=nom,GEN=f,NUM=sg,SEM=<arising_and_ceasing>] -> 'ajāta-naṣṭatā'
WHY[CASE=ins,NUM=sg] -> 'kena'
DEEP[CASE=nom,GEN=f,NUM=sg] -> 'gambhīrā'
INDEED -> 'khalu'
NATURE[CASE=nom,GEN=f,NUM=sg,SEM=<dharmata>] -> 'dharmatā'
```

```nltk-dep
'vighnam' -> 'kim' | 'katham'
'katham' -> 'tat' | 'anyat'
'anyat' -> 'na' | 'adhva-ayogaḥ'
'sataḥ' -> 'tathā'
'ajāta-naṣṭatā' -> 'sataḥ' | 'kena' | 'dharmatā'
'adhva-ayogaḥ' -> 'ajāta-naṣṭatā'
'dharmatā' -> 'gambhīrā'
'gambhīrā' -> 'khalu'
```

## 5. Translation

### Literal Translation

> What is the obstacle? How [is the time of] that [activity determined]? “It
> is not distinct.” [Then] the distinction of times fails. For what exists
> thus, whence the state of being as yet unarisen or already perished?
> Profound indeed is the nature of dharmas.

### Bhāṣya-informed study translation

> What keeps a dharma from acting all the time? How is activity itself
> assigned to a time? “It is no different from the dharma.” Then the
> distinction of times fails again. If the dharma exists in just the same way
> throughout, what warrants calling it “not yet arisen” or “already perished”?
> “The nature of dharmas is profound indeed,” the Vaibhāṣikas reply.

## 6. Philosophical Translation

> Temporal efficacy does not require the numerically identical past event to
> remain present under another label. The event genuinely arises and ceases,
> but in occurring it transforms the continuum; that achieved transformation
> becomes the basis from which a later result can arise. Memory presents what
> was, anticipation presents what may become when its cause is present, and
> neither presentation requires its object to subsist like a present thing.
> What persists is genetic determination, not an eternal inventory of events.

The positive replacement is:

```text
substantially persistent past cause
    rejected

prior event
    → determinate transformation of continuum
        → later result
```

Identity is preserved as generated continuity, not as an unchanged substrate
carrying external temporal labels.

## 7. Technical Vocabulary

**`Vighna` — obstacle to operation**

If the dharma and all its conditions exist eternally, incompleteness of
conditions cannot explain why it functions only sometimes. The question tests
whether the state theory has a genuine principle of restricted actuality.

**`Kāritra`: different or non-different from dharma**

If distinct, function requires a further account of its own function and
temporality. If non-distinct, it cannot explain why the same dharma is sometimes
future, present, or past. This is the central failure of the proposed mediator.

**`Adhvāyoga` — failure to distinguish the times**

If activity is the very dharma whose time we are trying to determine, the
problem returns. How does that same dharma, existing in just the same way,
count as past on one occasion and future on another?

**`Ajāta` and `naṣṭa` — unborn and destroyed**

These predicates require genuine arising and cessation. Vasubandhu argues that
one must admit, in the appropriate sense, that what was not becomes and what
has become again ceases to be.

**`Dravyataḥ` — substantially**

What the critic denies of past and future in this exchange. The denial
concerns present-like substantial existence; it leaves their causal,
cognitive, and linguistic determination open to explanation.

**`Bhūtapūrva` — what formerly was**

The constructive definition of the past. Its reality is the truth that it
occurred and transformed the continuum, not its continued substantial presence.

**`Sati hetau bhaviṣyati` — it will occur when its cause is present**

The constructive definition of the future. Futurity is a causally determined
mode, not an already subsisting future entity.

**Being and non-being as `ālambana`**

The critic concludes that Cognition can take both `bhāva` and `abhāva` as
Support. Recollection apprehends “it was”; anticipation apprehends “it
will be.” Taking a Support does not entail its present substantial
existence. The sound-absence exchange tests this claim in detail; the
working Sanskrit `anāgatāvasya` is clarified by an
[independent Sanskrit citation](https://icabs.repo.nii.ac.jp/record/363/files/sbp-ms-18.pdf)
reading `anāgatāvastha`, “in a future state.”

**`Saṃtāna-viśeṣa` — special determination of the continuum**

The Sautrāntika alternative adopted in the argument. Prior karma produces a
specific transformation of the continuum, and the later fruit arises from
that transformed continuity rather than directly from a still-existing past
event.

**`Gambhīrā khalu dharmatā` — the dharma-nature is profound**

The Vaibhāṣika invokes profundity at the end of the dispute. The working
Sanskrit permits reading the next sentence as a critic's challenge, but a
published Sanskrit parallel and Xuanzang's translation continue the
Vaibhāṣika reply: dharma-nature need not be established by reasoning. The
speaker boundary remains open in this witness; see the Bhāṣya source note.

## 8. Logical Determination

Consider a present eye that does no seeing. If seeing is the activity that
makes an eye present, where does this eye belong? Try giving fruit as the
test instead. A past cause can give fruit. One test misses a present case
and the other admits a past one. Compare
[2.59](../02-indriya/VAK_2.59.md#8-logical-determination).

The defender identifies activity with the dharma. The critic asks what was
absent before the dharma arose and what is absent once it has ceased. If it
exists in precisely the same way throughout, calling its activity present
leaves the first question unanswered.

Now recall a Feeling. The recollection occurs now. What it says of the
Feeling is “it was.” For the critic, the Feeling can be the Support of this
Cognition. A future event can likewise be anticipated, even though it cannot
produce that anticipation now. The question about a deed is different again.
What produces the later fruit? The Sautrāntika answer is the special
determination of the continuum occasioned by the deed.

The first five judgments record who says what. The remaining tests follow
the critic through these examples.

```nltk-sem
questions : (Asks(critic,obstacle) & AsksWhen(critic,activity))
answer : DeniesDistinct(defender,activity,dharma)
return : DisputesCriterion(critic,times)
ground : AsksGround(critic,arising_and_ceasing,unchanged)
reply : CallsProfound(defender,dharmata)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Asks(critic,obstacle) & AsksWhen(critic,activity) & DeniesDistinct(defender,activity,dharma) & DisputesCriterion(critic,times) & AsksGround(critic,arising_and_ceasing,unchanged) & CallsProfound(defender,dharmata))

# THEORY eye
# EXPECT eye F
all x.((Eye(x) & Present(x)) -> Sees(x))

# THEORY fruit
# EXPECT fruit F
all x.(GivesFruit(x) -> Present(x))

# THEORY remembered
# EXPECT remembered T
Present(memory) & Support(memory,feeling) & Past(feeling)

# THEORY present_support
# EXPECT present_support F
all x.all y.((Present(x) & Support(x,y)) -> Present(y))

# THEORY anticipated
# EXPECT anticipated T
Support(anticipation,event) & Future(event) & -Produces(event,anticipation)

# THEORY producer
# EXPECT producer F
all x.all y.(Support(x,y) -> Produces(y,x))

# THEORY continuum
# EXPECT continuum T
exists x.(Determines(deed,x) & Produces(x,result))

# THEORY direct
# EXPECT direct F
all x.all y.((Determines(deed,x) & Produces(x,y)) -> Produces(deed,y))
```

```nltk-valuation
activity => activity
anticipation => anticipation
arising_and_ceasing => arising_and_ceasing
critic => critic
deed => deed
defender => defender
dharma => dharma
dharmata => dharmata
event => event
feeling => feeling
memory => memory
obstacle => obstacle
result => result
times => times
unchanged => unchanged
Asks => {(critic,obstacle)}
AsksWhen => {(critic,activity)}
DeniesDistinct => {(defender,activity,dharma)}
DisputesCriterion => {(critic,times)}
AsksGround => {(critic,arising_and_ceasing,unchanged)}
CallsProfound => {(defender,dharmata)}
Eye => {active_eye, inactive_eye}
Sees => {active_eye}
Present => {active_eye, inactive_eye, memory, anticipation, mind}
Past => {feeling, past_cause, deed}
Future => {event}
GivesFruit => {past_cause}
Support => {(memory,feeling), (anticipation,event)}
Produces => {(mind,memory), (mind,anticipation), (determination,result)}
Determines => {(deed,determination)}
```

## 9. Interpretive Note

VAK 5.27 gives the fourfold architecture its decisive genetic form:

```text
hetu
    the prior event that actually occurred and transformed the continuum

phala
    the later result arising when the relevant conditions obtain

āśraya
    saṃtāna-viśeṣa, the continuum as determinately transformed

ālambana
    what cognition presents under the modes “was,” “is,” or “will be”
```

This extends the schema in VAK 5.25. There, the reported Vaibhāṣika
argument demanded substantial past and future relata. Here the
Sautrāntika side proposes causal continuity without a substantially
persistent past event. In the Organon mapping, `hetu` persists in its
produced determination of the `āśraya`; from that transformed Basis
the `phala` becomes possible. Meanwhile `ālambana` is taken as Support
under its proper temporal mode rather than presented as presently
existent. The Vaibhāṣikas maintain their contrary view at the close.

This is the Product that Absolute Logic required us not to skip. More exactly,
the transition alternates between the inwardly generative pair and the
objectively presented pair:

```text
(hetu–āśraya)ₙ
    → (phala–ālambana)ₙ
        → (hetu–āśraya)ₙ₊₁
```

The prior `hetu` transforms its concrete `āśraya`; the later result arises
from that transformed continuity. As achieved and presented, that result is
`phala–ālambana`: the Product stands
forth objectively for cognition. As taken up into the continuum, the same
achieved determination becomes `hetu–āśraya` for the next operation. Thus the
movement is not the transfer of a static thing between boxes. It is the change
of logical office performed by one determinate Product.

```text
outward determination
    result becomes objectively explicit

inward return
    objective result becomes transformed ground

renewed outward determination
    transformed ground produces the next result
```

This is the rigorous content of the apparent “ping-pong.” The movement passes
between manifestation and ground, but each return preserves and transforms
what the preceding operation produced.

As a comparative Yoga model, buddhi can present temporal modes; this
is an inquiry prompted by the Kośa's Cognition–Support discussion,
not a textual identification of buddhi with `vijñāna`:

```text
memory
    “it was”

present cognition
    “it is occurring”

anticipation
    “it will be if its cause obtains”
```

Puruṣa does not vote these into existence. Its standpoint permits the
presentation to be seen without appropriating the presented mode as the Seer.
Discriminative cognition gives the practical “thumbs up or down” by preserving
the temporal difference—or exposing a presentation that falsely treats memory
or anticipation as present substance.

The Aṣṭāṅga Path in itself supplies this genetic discrimination; the bhūmis are
its appearance as an actually transformed continuum. A true Path-bhūmi is
therefore neither a retained image of an earlier state nor a projected future
identity. It is the present `saṃtāna-viśeṣa` generated by prior Path-operation
and capable of producing a further liberative result.

The Hegelian comparison asks whether a proposed mediator generates the
difference it claims to explain. The Sautrāntika continuum account offers
one positive answer; the Vaibhāṣika rejoinder remains part of the source
dialogue. On this Organon reading, a cause persists in the transformed
actuality it has produced, not as an unchanged past entity.

This is Organon–Yoga–Hegel reconstruction. Its textual ground is Vasubandhu's
critique of `kāritra`, his modal account of past and future objects, and the
Sautrāntika `saṃtāna-viśeṣa` explanation of delayed fruition.

## 10. OWL++ Seed

```ttl
vak:VAK_5_27 a vak:Karika ;
    rdfs:label "VAK 5.27" ;
    vak:continues vak:VAK_5_26 ;
    vak:hasTopic vak:CritiqueOfTemporalSubstantialism,
                 vak:ContinuumTransformation .

vak:FailedKaritraMediation
    vak:distinctnessProduces vak:TemporalRegress ;
    vak:identityProduces vak:NoExplanatoryDifference .

vak:ContinuumTransformationRule a vak:GeneticRule ;
    vak:beginsWithPair vak:HetuAsrayaPair ;
    vak:transforms vak:Continuum ;
    vak:producesPair vak:PhalaAlambanaPair .

vak:PhalaAlambanaPair
    vak:hasPhalaFunction vak:AchievedResult ;
    vak:hasAlambanaFunction vak:ObjectivelyPresentedResult ;
    vak:internalizedAs vak:NextHetuAsrayaPair .

vak:NextHetuAsrayaPair
    vak:hasHetuFunction vak:NewGenerativeCondition ;
    vak:hasAsrayaFunction vak:TransformedContinuum ;
    vak:producesPair vak:NextPhalaAlambanaPair .

vak:TemporalPresentation
    vak:hasAlambanaFunction vak:PastPresentOrFutureObject ;
    vak:permitsMode vak:FormerlyWas,
                    vak:PresentlyIs,
                    vak:WillBeGivenCause ;
    vak:doesNotEntail vak:PresentSubstantialExistence .

vak:PastCausalEfficacy
    owl:distinctFrom vak:PersistentPastEntity .
```

The seed replaces persistence of the numerically identical past cause with an
alternation of logical office: `hetu–āśraya` produces `phala–ālambana`, which
returns as the next `hetu–āśraya`. This four-term circulation is Organon
reconstruction, not a lexical equation asserted by the kārikā.
