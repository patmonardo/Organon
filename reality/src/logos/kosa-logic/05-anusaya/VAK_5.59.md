# VAK_5.59 — Five Hindrances and Their Grounds

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामे निवारणान्येकविपक्षाहारकृत्यतः ।
द्वयकैताः पञ्चता स्कन्धविघातविचिकित्सनात् ॥ ५.५९ ॥
```

## 2. Sanskrit (IAST)

```text
kāme nivaraṇāny ekavipakṣāhārakṛtyataḥ |
dvayakaitāḥ pañcatā skandhavighātavicikitsanāt || 5.59 ||
```

VAK 5.59 leaves the completed feeling-conjunction matrix and reclassifies
selected afflictive factors by their practical function as hindrances.

**Textual caution.** The kārikā witness transmits `dvayakaitāḥ` and
`skandhavighāta`; the running Bhāṣya gives `dvyekatā` and `skandhavidhāta`, and
the prose explicitly explains `dvayor ekatā dvyekatā`, “the unity of two.”
The transmitted verse above is preserved verbatim. The translation follows
the prose-secured sense without silently replacing the witness.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kāme` | locative singular neuter | in the Desire Realm |
| `nivaraṇāni` | nominative plural neuter | hindrances; factors classified by Path-obstructing function |
| `eka-vipakṣa-āhāra-kṛtyataḥ` | compound with ablatival *-tas* | because of one counter-condition, nourishment, and function |
| `dvayakaitāḥ` | transmitted, grammatically problematic form | resolved by the Bhāṣya through `dvyekatā`, the unity of two |
| `pañcatā` | nominative singular feminine abstract noun | fivefoldness, the state of being five |
| `skandha-vighāta` | compound member | obstruction of the Path-Bases; Bhāṣya anchor reads `vidhāta` |
| `vicikitsanāt` | ablative singular action noun | because of doubting or uncertainty |

Here `skandha` is controlled by the prose as the organized Path-complex of
ethical discipline, concentration, and discriminative comprehension—not the
ordinary list of five appropriated Bases.

[Gokhale, p. 92, V.60](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12) prints *dvyekatā* in agreement with the Bhāṣya gloss. The grammatical reading follows them.

```text
# tokens: kāme nivaraṇāni eka-vipakṣa-āhāra-kṛtyataḥ dvy-ekatā pañcatā skandha-vighāta-vicikitsanāt
```

## 4. Grammar

**Two abstracts answer two questions.** With the running gloss read
*dvy-ekatā*, literally “the unity of two.” The compound ending in *-taḥ*
supplies the reason. Distribute *eka-* over the counteragent, the
nourishment and the function within each pair.

Then *pañcatā* asks about the whole list. The final ablative *-vicikitsanāt*
joins doubting with obstruction of the Bases. Read the two explanations
separately before trying to match the obstacles with the Bases.

```nltk-fcfg
% start S
# tokens: kāme nivaraṇāni eka-vipakṣa-āhāra-kṛtyataḥ dvy-ekatā pañcatā skandha-vighāta-vicikitsanāt
S[SEM=<(?s0 & ?s1 & ?s2)>] -> REALM[SEM=?s0] UNITY[SEM=?s1] FIVE[SEM=?s2]
REALM[SEM=<Realm(?hindrances,?desire)>] -> DESIRE[CASE=loc,NUM=sg,SEM=?desire] HINDRANCES[CASE=nom,NUM=pl,SEM=?hindrances]
UNITY[SEM=<(By(?pairing,counteragent) & By(?pairing,nourishment) & By(?pairing,function))>] -> SHARED[FORM=ablative] PAIRING[CASE=nom,NUM=sg,GEN=f,SEM=?pairing]
FIVE[SEM=<(By(?five,obstruction) & By(?five,doubt))>] -> FIVEFOLD[CASE=nom,NUM=sg,GEN=f,SEM=?five] REASON[CASE=abl,NUM=sg]
DESIRE[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
HINDRANCES[CASE=nom,NUM=pl,SEM=<hindrances>] -> 'nivaraṇāni'
SHARED[FORM=ablative] -> 'eka-vipakṣa-āhāra-kṛtyataḥ'
PAIRING[CASE=nom,NUM=sg,GEN=f,SEM=<pairing>] -> 'dvy-ekatā'
FIVEFOLD[CASE=nom,NUM=sg,GEN=f,SEM=<five>] -> 'pañcatā'
REASON[CASE=abl,NUM=sg] -> 'skandha-vighāta-vicikitsanāt'
```

```nltk-dep
'nivaraṇāni' -> 'dvy-ekatā' | 'pañcatā' | 'kāme'
'dvy-ekatā' -> 'eka-vipakṣa-āhāra-kṛtyataḥ'
'pañcatā' -> 'skandha-vighāta-vicikitsanāt'
```

## 5. Translation

### Literal Translation

> The hindrances are in desire. Two count as one through sameness of
> counteragent, nourishment and function. There are five on account of
> obstruction of the Bases and doubting.

### Bhāṣya-informed study translation

> The hindrances belong to the Desire Realm. Two factors count as one when
> they share a counteragent, nourishment and function. Five are taught
> because they obstruct the Bases of discipline, concentration and Prajñā
> and leave one in doubt about the Truths.

## 6. Philosophical Translation

> A hindrance is not merely a named mental factor but a practical unit of
> obstruction. Numerically distinct factors can form one intervention-unit
> when they are fed by the same conditions, opposed by the same remedy, and
> disable the same capacity. The five hindrances articulate failures of
> ethical orientation, collectedness, discriminative comprehension, and determinate relation to
> truth. Their unity is functional and Path-relative: it neither erases the
> distinct factors nor derives from their lexical similarity.

The verse thus shifts the question from “what kind of factor is this?” to
“what sustains it, what counters it, and what does it prevent?”

## 7. Technical Vocabulary

**The five `nivaraṇas` — hindrances**

```text
1. kāmacchanda          sensual desire
2. vyāpāda              ill will
3. styāna-middha        torpor and sleepiness
4. auddhatya-kaukṛtya   agitation and remorse
5. vicikitsā            doubt
```

The technical fivefold class belongs to the Desire Realm because the sūtra
characterizes it as a complete unwholesome mass.

**`Nivaraṇa` — hindrance**

A factor or paired structure considered under its obstruction of the Path.
This functional classification does not replace its other determinations as
kleśa, upakleśa, or paryavasthāna.

**`Āhāra` — nourishment**

The conditions that feed, renew, and maintain a hindrance. The analysis treats
obstruction as relationally sustained rather than as an isolated item.

**`Anāhāra`, `vipakṣa`, `pratipakṣa` — non-nourishment and counteragent**

The Bhāṣya gives these one practical meaning here: the contrary condition
that does not feed and directly opposes the hindrance.

**The nourishment of `styāna-middha`**

```text
tandrā              drowsiness or languor
arati               dissatisfaction with engagement
vijṛmbhikā           yawning
bhakte asamatā       immoderation in food
cetaso līnatva       sinking or slackness of Consciousness
```

Its counter-condition is `ālokasaṃjñā`, the perception or conception of
light. Its shared function is `citta-laya`, driving Consciousness toward sinking.

**The nourishment of `auddhatya-kaukṛtya`**

The prose lists discursive preoccupation with relatives, locality, the
transmitted `'maravitarkaḥ`, and recollection of former laughing, play,
amusement, and enjoyment. The third term is preserved as transmitted rather
than conjecturally resolved.

Its counter-condition is `śamatha`, calming or tranquility. Its shared
function is keeping Consciousness unpacified (`avyupaśānta-citta`).

**`Skandha` — Path-Base in this passage**

The prose names `śīla-skandha`, `samādhi-skandha`, and `prajñā-skandha`:
functional accumulations of discipline, concentration, and discriminative comprehension.

**`Vicikitsā` — doubt**

Uncertainty concerning the Truths where concentration and discriminative comprehension fail.
It is counted as its own hindrance rather than folded into either paired unit.

## 8. Logical Determination

**Count seven factors as five hindrances.** Torpor and sleepiness both make
Consciousness sink. Excitation and remorse both leave it unsettled. Each
pair has its own common nourishment and remedy. Sensual desire, ill will and
doubt each stand alone.

**Which pair impairs concentration?** The first account assigns excitation
and remorse to concentration. The objection asks why that pair then comes
second. The alternative follows the order of the list and assigns torpor and
sleepiness to concentration. Both accounts preserve the five. Keep the
speaker in the judgment.

```nltk-sem
realm : Realm(hindrances,desire)
unity : (By(pairing,counteragent) & By(pairing,nourishment) & By(pairing,function))
five : (By(five,obstruction) & By(five,doubt))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Realm(hindrances,desire) & (By(pairing,counteragent) & By(pairing,nourishment) & By(pairing,function)) & (By(five,obstruction) & By(five,doubt)))

# THEORY different
# EXPECT different T
Impairs(first,unrest,concentration) & Impairs(other,sinking,concentration)

# THEORY identical
# EXPECT identical F
all x.(Impairs(first,x,concentration) -> Impairs(other,x,concentration))
```

```nltk-valuation
concentration => concentration
counteragent => counteragent
desire => desire
doubt => doubt
first => first
five => five
function => function
hindrances => hindrances
nourishment => nourishment
obstruction => obstruction
other => other
pairing => pairing
sinking => sinking
unrest => unrest
Realm => {(hindrances,desire)}
By => {(pairing,counteragent), (pairing,nourishment), (pairing,function), (five,obstruction), (five,doubt)}
Together => {(torpor,sleepiness), (excitation,remorse)}
Impairs => {(first,sinking,discernment), (first,unrest,concentration), (other,sinking,concentration), (other,unrest,discernment)}
```

## 9. Interpretive Note

**Desire Realm restriction.** Torpor, agitation, and doubt may be discussed
across realms elsewhere, but the canonical set of five nivaraṇas is here
restricted to the Desire Realm through its characterization as wholly
unwholesome.

**Factor identity versus intervention-unit identity.** Torpor is not
sleepiness, and agitation is not remorse. Each pair counts as one only under
the practical relations of nourishment, counter-condition, and obstructive
function.

**Plural source voices.** A received explanation assigns the pairs to
discriminative comprehension and concentration; `apare` reverses them according
to which factor threatens the practitioner exercising each capacity. A further
view (`anye`) organizes the hindrances around sign-grasping in agreeable and
disagreeable Conditions, entry into concentration, cultivation of calm and
insight, and subsequent examination of Dharma. Its middle sentence lists
three later hindrances beside two practices with `yathākramam`; the exact
mapping remains compressed. The Bhāṣya does not flatten these rationales.

**Internal practical reason.** The passage itself already supplies a complete
intervention schema:

```text
hindrance
    ← nourished by conditions
    → opposed by counter-condition
    → disables Path-capacity
```

No external psychological reconstruction is needed to make the classification
operational.

**Organon interpretation.** A later Dataset can preserve factor-level and
intervention-level identities separately:

```text
HindranceUnit
    hasMember Dharma
    hasNourishment ConditionSet
    hasCounterCondition PathFactor
    hasObstructiveFunction Function
    hasDoctrinalAccount AttributedPosition
    supportedBy SourceSpan
```

This is a source-preserving formalization, not vocabulary back-projected into
the kārikā or Bhāṣya.

## 10. OWL++ Seed

```text
Class: Dharma
Class: Hindrance
Class: HindranceUnit
Class: NourishingCondition
Class: CounterCondition
Class: ObstructiveFunction
Class: PathBase
Class: AttributedAccount

Individual: SensualDesireHindrance
    Types: HindranceUnit
Individual: IllWillHindrance
    Types: HindranceUnit
Individual: TorporSleepinessHindrance
    Types: HindranceUnit
Individual: AgitationRemorseHindrance
    Types: HindranceUnit
Individual: DoubtHindrance
    Types: HindranceUnit

ObjectProperty: hasMember
    Domain: HindranceUnit
    Range: Dharma

ObjectProperty: hasNourishment
    Domain: HindranceUnit
    Range: NourishingCondition

ObjectProperty: hasCounterCondition
    Domain: HindranceUnit
    Range: CounterCondition

ObjectProperty: hasObstructiveFunction
    Domain: HindranceUnit
    Range: ObstructiveFunction

ObjectProperty: obstructsPathBase
    Domain: HindranceUnit
    Range: PathBase

ObjectProperty: assertedByAccount
    Domain: ObstructionAssertion
    Range: AttributedAccount

Assertion: TorporSleepinessHindrance hasMember {Styana, Middha}
Assertion: TorporSleepinessHindrance hasCounterCondition Alokasamjna
Assertion: TorporSleepinessHindrance hasObstructiveFunction CittaLaya

Assertion: AgitationRemorseHindrance hasMember {Auddhatya, Kaukrtya}
Assertion: AgitationRemorseHindrance hasCounterCondition Samatha
Assertion: AgitationRemorseHindrance hasObstructiveFunction AvyupasantaCitta

Rule: SameNourishment(?x, ?y)
      AND SameCounterCondition(?x, ?y)
      AND SameObstructiveFunction(?x, ?y)
    -> MayFormSingleHindranceUnit(?x, ?y)

Constraint: SameHindranceUnit(?x, ?y)
    doesNotEntail SameDharma(?x, ?y)

Constraint: ObstructsPathBase(?unit, ?Base)
    requires assertedByAccount(?assertion, ?account)

View: FiveHindranceInterventionMap
    Preserves: MemberIdentity, FunctionalUnity, Nourishment,
               CounterCondition, ObstructiveFunction, Realm,
               AttributedExplanation, SourceProvenance
```

The seed captures the verse's new criterion: distinct factors can constitute
one practical hindrance when their maintenance, opposition, and operation
coincide.
