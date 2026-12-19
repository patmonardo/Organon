# VAK_5.34 — Conditions for an Affliction to Arise

## 1. Sanskrit (Devanāgarī)

```sanskrit
अप्रहीणादनुशयाद्विषयात् प्रत्युपस्थितात् ।
अयोनिशो मनस्कारात् क्लेशः संपूर्णकारणः ॥ ५.३४ ॥
```

## 2. Sanskrit (IAST)

```text
aprahīṇād anuśayād viṣayāt pratyupasthitāt |
ayoniśo manaskārāt kleśaḥ saṃpūrṇakāraṇaḥ || 5.34 ||
```

VAK 5.32–5.33 described the ordered genesis of the ten kleśas. VAK 5.34 now
asks how a kleśa arises when its causal complex is complete.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `aprahīṇāt` | ablative singular past passive participle with negative prefix | from what has not been abandoned |
| `anuśayāt` | ablative singular masculine | from an anuśaya, here the unabandoned afflictive cause |
| `viṣayāt` | ablative singular masculine | from a Condition |
| `pratyupasthitāt` | ablative singular past passive participle | from what has become present |
| `ayoniśaḥ` | adverbial form | unwisely, without proceeding according to the proper ground or source |
| `manaskārāt` | ablative singular masculine | from attention or mental application |
| `kleśaḥ` | nominative singular masculine | affliction arising in this causal account |
| `saṃpūrṇa-kāraṇaḥ` | nominative singular masculine compound | having its causal complex complete |

The three ablative constructions name the conditions from which the nominative
`kleśaḥ` arises. The Bhāṣya explicitly correlates them, in order, with three
powers: cause, Condition, and application.

```text
# tokens: aprahīṇāt anuśayāt viṣayāt pratyupasthitāt ayoniśaḥ manaskārāt kleśaḥ saṃpūrṇa-kāraṇaḥ
```

## 4. Grammar

Which words belong together? *Aprahīṇāt* agrees with *anuśayāt*. It is the
anuśaya that remains unabandoned. *Pratyupasthitāt* agrees with *viṣayāt*.
It is the Condition that has come before one. In the third phrase *ayoniśas*
is an adverb. Its form before *manaskārāt* is *ayoniśo*. It tells us how one
attends.

All three phrases are ablatives. Supply *utpadyate*, “arises,” from the
prose. The last two words stand together in the nominative.
*Saṃpūrṇakāraṇaḥ* describes an affliction **whose causes are complete**. The
Bhāṣya holds this qualification back until after the example.

```nltk-fcfg
% start S
# tokens: aprahīṇāt anuśayāt viṣayāt pratyupasthitāt ayoniśaḥ manaskārāt kleśaḥ saṃpūrṇa-kāraṇaḥ
S[SEM=<(?a & ?b & ?c)>] -> CAUSE[SEM=?a] CONDITION[SEM=?b] APPLICATION[SEM=?c] AFFLICTION[CASE=nom,NUM=?n,GEN=?g] COMPLETE[CASE=nom,NUM=?n,GEN=?g]
CAUSE[SEM=<Power(?x,?p)>] -> LEFT[CASE=abl,NUM=?n,SEM=?x] LATENT[CASE=abl,NUM=?n,SEM=?p]
CONDITION[SEM=<Power(?x,?p)>] -> OBJECT[CASE=abl,NUM=?n,SEM=?p] HERE[CASE=abl,NUM=?n,SEM=?x]
APPLICATION[SEM=<Power(?x,?p)>] -> UNWISE[SEM=?x] ATTENTION[CASE=abl,SEM=?p]
LEFT[CASE=abl,NUM=sg,SEM=<unabandoned>] -> 'aprahīṇāt'
LATENT[CASE=abl,NUM=sg,SEM=<cause>] -> 'anuśayāt'
OBJECT[CASE=abl,NUM=sg,SEM=<condition>] -> 'viṣayāt'
HERE[CASE=abl,NUM=sg,SEM=<present>] -> 'pratyupasthitāt'
UNWISE[SEM=<unwise>] -> 'ayoniśaḥ'
ATTENTION[CASE=abl,NUM=sg,SEM=<application>] -> 'manaskārāt'
AFFLICTION[CASE=nom,NUM=sg,GEN=m] -> 'kleśaḥ'
COMPLETE[CASE=nom,NUM=sg,GEN=m] -> 'saṃpūrṇa-kāraṇaḥ'
```

```nltk-dep
'anuśayāt' -> 'aprahīṇāt'
'kleśaḥ' -> 'anuśayāt' | 'viṣayāt' | 'manaskārāt' | 'saṃpūrṇa-kāraṇaḥ'
'viṣayāt' -> 'pratyupasthitāt'
'manaskārāt' -> 'ayoniśaḥ'
```

## 5. Translation

### Literal Translation

> From an unabandoned anuśaya, from a Condition now present, from unwise
> attention, [arises] an affliction whose causes are complete.

### Bhāṣya-informed study translation

> An affliction with its causes complete arises from an unabandoned anuśaya, a
> Condition now present and unwise attention to it.

## 6. Philosophical Translation

> Affliction arises through several coordinated factors. An unabandoned
> anuśaya, a presently given Condition, and unwise attention form a concrete
> causal configuration. The anuśaya contributes the causal power;
> the Condition supplies determinate presentation; attention actively configures
> their encounter; and the manifest kleśa is the Product of this completed
> relation. In the ordinary case, the operation joins these moments into a
> complete causal configuration.

The same Condition need not produce the same result. If the relevant anuśaya has
been abandoned or attention meets the Condition wisely, the ordinary causal
complex is not complete.

## 7. Technical Vocabulary

**`Aprahīṇa-anuśaya` — unabandoned anuśaya**

The unabandoned afflictive cause in this account. The Bhāṣya's example
adds `aparijñāta`, not fully comprehended, to characterize its unresolved
status.

**`Pratyupasthita-viṣaya` — presently appearing Condition**

The Condition that has become present and is capable of
occasioning the relevant affliction. Presence supplies an occasion, not by
itself the ordinary complete cause.

**`Ayoniśo manaskāra` — unwise attention**

The defective way attention engages the presented Condition. It is not
passive reception: the Bhāṣya classifies it as `prayoga-bala`, the power of
application.

**`Saṃpūrṇa-kāraṇa` — complete causal complex**

The coordinated completeness under which a kleśa ordinarily manifests. It is
a structured plurality of powers, not one undifferentiated efficient cause.

**`Hetu-bala` — power of cause**

The causal power of the unabandoned anuśaya.

**`Viṣaya-bala` — power of the Condition**

The occasioning power of the Condition that has become present.

**`Prayoga-bala` — power of application**

The operative power of cognitive engagement, instantiated here by unwise
attention.

**`Anuśaya` and `kleśa`**

The verse relates an unabandoned anuśaya to the arising of an affliction:

```text
anuśaya named as cause → kleśa named as arising
```

It does not here define their full ontological relation.

## 8. Logical Determination

How did I come to hold this view?
[5.33](VAK_5.33.md#8-logical-determination) gave an order of arising. What
brings an affliction into operation on this occasion? The Bhāṣya chooses
sensual attachment and asks three questions.

What remains unabandoned? The anuśaya of attachment. What has come before
me? Something that can provoke sensual attachment. What am I doing with it?
Attending to it unwisely. These are the powers of cause, Condition and
application, in that order.

Hold the first two fixed and vary attention. The second case in the model no
longer has the complete set of causes. Does every occurrence require the
complete set? The Bhāṣya reports the case of an arhat liable to fall away.
There it credits the power of the Condition alone. That exception prevents
turning the ordinary account into a universal converse.

```nltk-sem
cause : Power(unabandoned,cause)
condition : Power(present,condition)
application : Power(unwise,application)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Power(unabandoned,cause) & Power(present,condition) & Power(unwise,application))

# THEORY complete
# EXPECT complete T
all x.(Complete(x) <-> (Remains(x) & Presented(x) & Unwise(x)))

# THEORY example
# EXPECT example T
Complete(sensual) & Arises(sensual)

# THEORY attention
# EXPECT attention T
Remains(changed) & Presented(changed) & -Complete(changed)

# THEORY occasion
# EXPECT occasion F
all x.(Presented(x) -> Complete(x))

# THEORY ordinary
# EXPECT ordinary T
all x.(Complete(x) -> Arises(x))

# THEORY converse
# EXPECT converse F
all x.(Arises(x) -> Complete(x))

# THEORY reported
# EXPECT reported T
Arises(fall) & Presented(fall) & -Remains(fall)
```

```nltk-valuation
application => application
cause => cause
changed => changed
condition => condition
fall => fall
present => present
sensual => sensual
unabandoned => unabandoned
unwise => unwise
Power => {(unabandoned,cause), (present,condition), (unwise,application)}
Remains => {sensual, changed}
Presented => {sensual, changed, fall}
Unwise => {sensual}
Complete => {sensual}
Arises => {sensual, fall}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya maps the verse's three conditions in exact
order onto `hetu-bala`, `viṣaya-bala`, and `prayoga-bala`. Its example is sensual
desire: an unabandoned desire-anuśaya, desire-conducive Dharmas entering
appearance, and unwise attention together produce manifest desire.

**From the matrix to the event.** VAK 5.29–5.31 established which Consciousness may
take which Dharma as Support (`ālambana`). VAK 5.32 distinguished the relational grounds
of `sānuśaya`; VAK 5.32–5.33 then displayed the genetic order of afflictions.
VAK 5.34 now integrates those determinations as an event-producing field:

```text
anuśaya relation
    + a presently appearing Condition
    + mode of cognitive application
        → concrete afflictive event
```

**Organon reconstruction.** The verse and Bhāṣya explicitly provide
cause, Condition, application, and result. Within the project's architecture, the
full operation may be rendered:

```text
hetu      = unabandoned anuśaya / hetu-bala
āśraya    = the presently configured cognitive continuum
viṣaya    = the presented Condition / viṣaya-bala
ālambana  = a Support relation to be specified separately
operation = manaskāra as prayoga-bala
phala     = manifest kleśa
```

`Āśraya` is supplied here as an Organon determination, not as a word occurring
in the kārikā. It names the concrete Basis in which attention joins the
unabandoned anuśaya and presented Condition. The verse does not call its
`viṣaya` an `ālambana`; the two relations must be established separately.
The Product must not be skipped: the kleśa
is the newly manifested determination generated by their completed relation.

**Yoga Technē.** This structure suggests three distinguishable points of
intervention: abandon the anuśaya, govern exposure to the Condition, and
transform the mode of attention. A practice-level proposal is to replace
`ayoniśo manaskāra` with adequate attention, so that presentation does not
complete the ordinary afflictive causal complex.

**Sessional synthesis.** The reward for the preceding dharma theory is now
visible. Classification made the Support relations knowable; those relations
made the grounds of predication distinguishable; genetic ordering made the
transitions intelligible; and VAK 5.34 finally shows how the whole structure
produces an actual event.

## 10. OWL++ Seed

```text
Class: Anusaya
Class: PresentedCondition
Class: AttentionOperation
Class: CognitiveContinuum
Class: ManifestKlesa
Class: CausalComplex

ObjectProperty: hasAnusayaCause
    Domain: CausalComplex
    Range: Anusaya

ObjectProperty: hasCondition
    Domain: CausalComplex
    Range: PresentedCondition

ObjectProperty: hasAsraya
    Domain: CausalComplex
    Range: CognitiveContinuum

ObjectProperty: hasApplication
    Domain: CausalComplex
    Range: AttentionOperation

ObjectProperty: produces
    Domain: CausalComplex
    Range: ManifestKlesa

DataProperty: isAbandoned
    Domain: Anusaya
    Range: Boolean

DataProperty: isPresent
    Domain: PresentedCondition
    Range: Boolean

DataProperty: isWise
    Domain: AttentionOperation
    Range: Boolean

Rule: Anusaya(?a)
    AND isAbandoned(?a, false)
    AND PresentedCondition(?o)
    AND isPresent(?o, true)
    AND AttentionOperation(?m)
    AND isWise(?m, false)
    AND hasAnusayaCause(?x, ?a)
    AND hasCondition(?x, ?o)
    AND hasApplication(?x, ?m)
    AND hasAsraya(?x, ?s)
    -> produces(?x, ManifestKlesa)

DefaultConstraint:
    CompleteCausalComplex normallyProduces ManifestKlesa

ExceptionMarker:
    ConditionPowerAlone mayOccasion ManifestKlesa
```

The seed preserves the causal plurality, the supported operation, the produced
event, and the Bhāṣya's explicit exception to the ordinary rule.
