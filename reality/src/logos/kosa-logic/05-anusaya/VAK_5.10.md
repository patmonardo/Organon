# VAK_5.10 — Seven Conceits and Their Manifestation

## 1. Sanskrit (Devanāgarī)

```sanskrit
सप्त मानाः नवविधास्त्रिभ्यो दृग्भावनाक्षयाः ।
वधादिपर्यवस्थानं हेयं भावनया तथा ॥ ५.१० ॥
```

## 2. Sanskrit (IAST)

```text
sapta mānāḥ navavidhās tribhyo dṛg-bhāvanā-kṣayāḥ |
vadhādi-paryavasthānaṃ heyaṃ bhāvanayā tathā || 5.10 ||
```

The chapter moves from malformed view and inversion to afflicted
self-measurement. The final `tathā`, “likewise,” also carries the
cultivation-abandonment rule forward into VAK 5.11.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `sapta` | numeral | seven |
| `mānāḥ` | nominative plural masculine | conceits, afflicted self-estimations |
| `nava-vidhāḥ` | nominative plural masculine compound | of nine kinds |
| `tribhyaḥ` | ablative plural numeral | from three |
| `dṛk-bhāvanā-kṣayāḥ` | nominative plural masculine compound | exhausted through seeing and cultivation |
| `vadha-ādi-paryavasthānam` | nominative singular neuter compound | manifest affliction beginning with killing |
| `heyam` | nominative singular neuter gerundive | to be abandoned |
| `bhāvanayā` | instrumental singular feminine | through cultivation |
| `tathā` | adverb | likewise; in the same manner |

Padaccheda: `sapta | mānāḥ | nava-vidhāḥ | tribhyaḥ |
dṛk-bhāvanā-kṣayāḥ | vadha-ādi-paryavasthānam | heyam |
bhāvanayā | tathā`. In the Bhāṣya's compact
`mānātimānonamānebhyaḥ`, the three sources of the nine modes are
`māna`, `atimāna`, and `ūnamāna`.

`Māna` is related to √mā, “measure,” but the Bhāṣya gives the operative
definition `cittasya unnati`, elevation of Consciousness. Its sevenfold
difference arises through `pravṛttibheda`, difference in operation.

```text
# tokens: sapta mānāḥ nava-vidhāḥ tribhyaḥ dṛk-bhāvanā-kṣayāḥ vadha-ādi-paryavasthānam heyam bhāvanayā tathā
```

## 4. Grammar

*Sapta* counts the conceits. *Nava-vidhāḥ* agrees with the same plural
*mānāḥ*, but *tribhyaḥ* limits the source of the nine modes to three. At
*dṛg-bhāvanā-kṣayāḥ* the Bhāṣya explicitly resumes all seven.

Listen to the change of subject. *Śreyān asmi* says “I am superior.” In
*asti me śreyān* the superior is now the subject, “there is someone superior
to me.” *Nāsti me śreyān* negates that relation.

At *paryavasthānam* the subject changes to neuter singular. *Heyam* agrees
with it and *bhāvanayā* gives the means. Carry *tathā*, “likewise,” forward
into [5.11](VAK_5.11.md).

```nltk-fcfg
% start S
# tokens: sapta mānāḥ nava-vidhāḥ tribhyaḥ dṛk-bhāvanā-kṣayāḥ vadha-ādi-paryavasthānam heyam bhāvanayā tathā
S[SEM=<(?a & ?b)>] -> CONCEIT[SEM=?a] EXAMPLE[SEM=?b] LIKEWISE
CONCEIT[SEM=<(Count(?x,?s) & ModesFrom(?m,?t) & ?e)>] -> SEVEN[SEM=?s] CONCEITS[CASE=nom,NUM=?n,GEN=?g,SEM=?x] MODES[NUM=?n,GEN=?g,SEM=?m] SOURCE[CASE=abl,SEM=?t] ENDS[NUM=?n,GEN=?g,SEM=?e]
EXAMPLE[SEM=<AbandonBy(?a,?m)>] -> MANIFEST[CASE=nom,NUM=?n,GEN=?g,SEM=?a] GERUNDIVE[CASE=nom,NUM=?n,GEN=?g] MEANS[CASE=ins,SEM=?m]
SEVEN[SEM=<seven>] -> 'sapta'
CONCEITS[CASE=nom,NUM=pl,GEN=m,SEM=<conceit>] -> 'mānāḥ'
MODES[NUM=pl,GEN=m,SEM=<nine>] -> 'nava-vidhāḥ'
SOURCE[CASE=abl,NUM=pl,SEM=<three>] -> 'tribhyaḥ'
ENDS[NUM=pl,GEN=m,SEM=<(EndsBy(conceit,seeing) & EndsBy(conceit,cultivation))>] -> 'dṛk-bhāvanā-kṣayāḥ'
MANIFEST[CASE=nom,NUM=sg,GEN=n,SEM=<killing_series>] -> 'vadha-ādi-paryavasthānam'
GERUNDIVE[CASE=nom,NUM=sg,GEN=n] -> 'heyam'
MEANS[CASE=ins,NUM=sg,SEM=<cultivation>] -> 'bhāvanayā'
LIKEWISE -> 'tathā'
```

```nltk-dep
'mānāḥ' -> 'sapta' | 'nava-vidhāḥ' | 'dṛk-bhāvanā-kṣayāḥ' | 'heyam'
'nava-vidhāḥ' -> 'tribhyaḥ'
'heyam' -> 'vadha-ādi-paryavasthānam' | 'bhāvanayā' | 'tathā'
```

## 5. Translation

### Literal Translation

> Seven are the conceits, ninefold from three, exhausted through Seeing and
> Cultivation. The manifest affliction beginning with killing is to be
> abandoned through Cultivation. Likewise—

### Bhāṣya-informed study translation

> The seven conceits are exhausted through Seeing and Cultivation. Three of
> them give rise to nine modes. The manifest affliction through which one
> deliberately kills and commits similar acts is to be abandoned through
> Cultivation. Likewise—

## 6. Philosophical Translation

> Once a field has been misconstrued, the agent measures itself within that
> field. Conceit is this elevation of Consciousness differentiated through
> comparative operation: superiority, equality, inferiority, attainment, and
> self-appropriation become forms in which the continuum assigns itself a
> position. Some forms lose their ground through seeing; others persist as
> dispositions requiring cultivation. Moreover, an affliction can remain
> structurally un-abandoned without being presently manifest. The Path must
> therefore distinguish classification, capacity for occurrence, actual
> manifestation, and completed removal.

The movement from VAK 5.09 is:

```text
view-inversion
    configures the field

māna
    measures the self within that configured field

paryavasthāna
    occupies Consciousness strongly enough to issue in deliberate action
```

## 7. Technical Vocabulary

**`Māna` — elevation of Consciousness**

The Bhāṣya's generic definition is `cittasya unnati`. It is not restricted to
boastfulness. Even judgments of equality or inferiority can preserve the
afflicted elevation by making self-comparison the governing relation.

**The seven conceits**

| Term | Bhāṣya determination |
|---|---|
| `māna` | superior to an inferior, or equal to an equal |
| `atimāna` | superior to an equal |
| `mānātimāna` | superior even to one who is superior |
| `asmimāna` | the five appropriated Bases taken as self or mine |
| `abhimāna` | an unattained distinction taken as attained |
| `ūnamāna` | oneself as only slightly inferior to one greatly superior |
| `mithyāmāna` | oneself as possessing excellence when excellence is absent |

The local prose writes `abhimāna` where the sequence calls for the
definition of `atimāna`. An independent Sanskrit collation and its Chinese
parallels support `atimāna`; the sevenfold list above follows that reading
while preserving the local source caution in the paired Bhāṣya study.

**`Navavidhā mānāḥ` — nine conventional modes**

The nine judgments concern being superior, equal, or inferior, together with
having or not having someone superior, equal, or inferior. The Bhāṣya derives
them from `māna`, `atimāna`, and `ūnamāna`. See the [nine judgments](#8-logical-determination) below.

The later Prakaraṇa reading makes “I am superior” express different
conceits according to whether the comparison concerns an inferior,
an equal, or a superior.

**`Pravṛttibheda` — difference in operation**

The seven are not seven substances. One generic elevation of Consciousness is
differentiated according to the way it operates.

**`Paryavasthāna` — manifest affliction**

An active, enveloping manifestation of affliction. Here it conditions
deliberate misconduct from killing through false speech.

**`Samudācāra` — active manifestation**

The Bhāṣya distinguishes an anuśaya's remaining un-abandoned from its current
manifestation. Structural availability does not entail present occurrence.

## 8. Logical Determination

“I am superior.” Superior to whom? In the *Jñānaprasthāna* arrangement these
words occupy the first of nine places. In the *Prakaraṇa* reading the answer
depends on whom I compare myself with. Against an inferior, an equal or a
superior, the same words can express *māna*, *atimāna* or *mānātimāna*.

Read down the first column of comparisons. “I am superior” places me above
another. “I have a superior” places someone above me. “I have no superior”
denies that anyone stands above me.

| Judgment | Superior | Equal | Inferior |
| --- | --- | --- | --- |
| I am … | atimāna | māna | ūnamāna |
| I have … | ūnamāna | māna | atimāna |
| I have no … | māna | atimāna | ūnamāna |

The closing question concerns occurrence. If a noble practitioner has yet to
abandon an affliction through Cultivation, must it manifest? *Saṃcintya*
qualifies what the person would do deliberately. *Heyam* applies to the
affliction that could move them to act.

```nltk-sem
conceit : (Count(conceit,seven) & ModesFrom(nine,three) & EndsBy(conceit,seeing) & EndsBy(conceit,cultivation))
example : AbandonBy(killing_series,cultivation)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Count(conceit,seven) & ModesFrom(nine,three) & EndsBy(conceit,seeing) & EndsBy(conceit,cultivation) & AbandonBy(killing_series,cultivation))

# THEORY three_sources
# EXPECT three_sources T
all x.all y.all z.(Mode(x,y,z) -> ((z = mana) | (z = atimana) | (z = unamana)))

# THEORY change_subject
# EXPECT change_subject T
Mode(am,superior,atimana) & Mode(have,superior,unamana) & Mode(none,superior,mana)

# THEORY same_position
# EXPECT same_position F
all x.all y.(Mode(am,x,y) -> Mode(have,x,y))

# THEORY comparison
# EXPECT comparison T
SuperiorTo(inferior,mana) & SuperiorTo(equal,atimana) & SuperiorTo(superior,manatimana)

# THEORY utterance_alone
# EXPECT utterance_alone F
all x.all y.(SuperiorTo(x,y) -> (y = atimana))

# THEORY necessity
# EXPECT necessity F
all x.((Unabandoned(x) & AbandonBy(x,cultivation)) -> Manifests(x))
```

```nltk-valuation
am => am
atimana => atimana
conceit => conceit
cultivation => cultivation
equal => equal
have => have
inferior => inferior
killing_series => killing_series
mana => mana
manatimana => manatimana
nine => nine
none => none
seeing => seeing
seven => seven
superior => superior
three => three
unamana => unamana
Count => {(conceit,seven)}
ModesFrom => {(nine,three)}
EndsBy => {(conceit,seeing), (conceit,cultivation)}
AbandonBy => {(killing_series,cultivation)}
Mode => {(am,superior,atimana), (am,equal,mana), (am,inferior,unamana), (have,superior,unamana), (have,equal,mana), (have,inferior,atimana), (none,superior,mana), (none,equal,atimana), (none,inferior,unamana)}
SuperiorTo => {(inferior,mana), (equal,atimana), (superior,manatimana)}
Unabandoned => {killing_series}
Manifests => {other_affliction}
```

## 9. Interpretive Note

VAK 5.10 introduces Measure into the subjective development. The Subject is
already inherent in Concrete Existence, but under anuśaya it elevates itself
by making its position relative to another the governing truth. The error is
not comparison as such; it is the afflicted standard and appropriative
self-relation through which the comparison is made.

```text
objective display
    presents determinate differences

afflicted measure
    converts difference into self-elevation

māna
    is the resulting malformed Subject-position
```

This is why formal correctness cannot guarantee truth. A comparison may be
computed consistently while its standpoint, standard, or claimed attainment
is false. The correction must reach the measure itself.

The distinction between un-abandoned and manifest is equally important for
implementation. A latent capacity, an active state, and a completed
transformation are different determinations:

```text
available disposition
    ≠ active occurrence
    ≠ enacted consequence
    ≠ abandoned disposition
```

This is where Anuśaya begins to yield an executable state model. The Product
must preserve not only what kind of determination exists, but whether it is
available, manifest, enacted, or removed. That is Organon reconstruction; the
textual basis is the Bhāṣya's explicit denial that every un-abandoned
cultivation-removable affliction must presently occur in an ārya.

## 10. OWL++ Seed

```ttl
vak:VAK_5_10 a vak:Karika ;
    rdfs:label "VAK 5.10" ;
    vak:continues vak:VAK_5_09 ;
    vak:defines vak:SevenManaTypes ;
    vak:hasTopic vak:NinefoldManaScheme,
                 vak:ManifestAfflictiveOccupation .

vak:Mana a vak:AnusayaType ;
    vak:definedAs vak:ElevationOfConsciousness ;
    vak:differentiatedBy vak:DifferenceInOperation .

vak:SevenManaTypes
    vak:hasMember vak:Mana,
                  vak:Atimana,
                  vak:Manatimana,
                  vak:Asmimana,
                  vak:Abhimana,
                  vak:Unamana,
                  vak:Mithyamana .

vak:NinefoldManaScheme
    vak:generatedFrom vak:Atimana,
                      vak:Unamana,
                      vak:Mana .

vak:ManifestAfflictiveOccupation
    vak:mayIssueIn vak:DeliberateMisconduct ;
    vak:hasAbandonmentMode vak:CultivationAbandonment .

vak:NotYetAbandoned
    vak:doesNotEntail vak:PresentlyManifest .
```

The seed keeps type, latent availability, active manifestation, conduct, and
abandonment distinct. It does not represent comparative self-measurement as a
mere scalar value detached from standpoint and standard.
