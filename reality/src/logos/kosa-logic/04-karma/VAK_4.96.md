# VAK_4.96 — Three Obstructions to the Noble Path

## 1. Sanskrit (Devanāgarī)

```sanskrit
आनन्तर्याणि कर्माणि तीव्रक्लेशोऽथ दुर्गतिः ।
कौरवासंज्ञिसत्त्वाश्च मतमावरणत्रयम् ॥ ४.९६ ॥
```

## 2. Sanskrit (IAST)

```iast
ānantaryāṇi karmāṇi tīvrakleśo 'tha durgatiḥ /
kauravāsaṃjñisattvāś ca matam āvaraṇatrayam // 4.96 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ānantaryāṇi` | nominative neuter plural | actions designated by *ānantarya*, explained in the Bhāṣya |
| `karmāṇi` | nominative neuter plural | actions; the Bhāṣya specifies five |
| `tīvra-kleśaḥ` | nominative masculine singular | recurrent affliction, as distinguished from occasional intensity |
| `atha` | connective particle | then; next in the enumeration |
| `durgatiḥ` | nominative feminine singular | bad destiny; expanded by the Bhāṣya as three destinies |
| `kauravāḥ` | nominative masculine plural | people of Uttarakuru |
| `asaṃjñi-sattvāḥ` | nominative masculine plural | non-percipient beings |
| `ca` | coordinating particle | and |
| `matam` | nominative neuter singular participle | is held or regarded |
| `āvaraṇa-trayam` | nominative neuter singular | the triad of obstructions |

The sandhi `kauravāsaṃjñisattvāś ca` is divided as `kauravāḥ
asaṃjñisattvāḥ ca`: people of Uttarakuru and non-percipient beings. The
Bhāṣya supplies the three formal obstruction-types and their precise
instances.

```text
# tokens: ānantaryāṇi karmāṇi tīvra-kleśaḥ atha durgatiḥ kauravāḥ asaṃjñi-sattvāḥ ca matam āvaraṇa-trayam
```

## 4. Grammar

Count kinds of obstruction first. The three subjects after *atha* all belong to
the last kind, maturation. The Bhāṣya reads *tīvra* here as recurrence and
reserves *tīkṣṇa* for sharpness.

```nltk-fcfg
% start S
# tokens: ānantaryāṇi karmāṇi tīvra-kleśaḥ atha durgatiḥ kauravāḥ asaṃjñi-sattvāḥ ca matam āvaraṇa-trayam
S[SEM=<(?action & ?affliction & ?maturation & ?count)>] -> ACTION[SEM=?action] AFFLICTION[SEM=?affliction] MATURATION[SEM=?maturation] COUNT[SEM=?count]
ACTION[SEM=<(Obstruction(?immediate,?action))>] -> QUALIFIER[CASE=nom, NUM=pl, SEM=?immediate] ACTS[CASE=nom, NUM=pl, SEM=?action]
QUALIFIER[CASE=nom, NUM=pl, SEM=<immediate>] -> 'ānantaryāṇi'
ACTS[CASE=nom, NUM=pl, SEM=<action>] -> 'karmāṇi'
AFFLICTION[SEM=<(Obstruction(?recurrence,?affliction))>] -> RECURRENT[CASE=nom, NUM=sg, SEM=?recurrence, SECOND=?affliction]
RECURRENT[CASE=nom, NUM=sg, SEM=<recurrence>, SECOND=<affliction>] -> 'tīvra-kleśaḥ'
MATURATION[SEM=<(Obstruction(?bad_destinies,maturation) & Obstruction(?kuru,maturation) & Obstruction(?nonpercipient,maturation))>] -> NEXT[FORM=particle] DESTINY[CASE=nom, NUM=sg, SEM=?bad_destinies] PEOPLE[CASE=nom, NUM=pl, SEM=?kuru] BEINGS[CASE=nom, NUM=pl, SEM=?nonpercipient] AND[FORM=particle] HELD[CASE=nom, NUM=sg]
NEXT[FORM=particle] -> 'atha'
DESTINY[CASE=nom, NUM=sg, SEM=<bad_destinies>] -> 'durgatiḥ'
PEOPLE[CASE=nom, NUM=pl, SEM=<kuru>] -> 'kauravāḥ'
BEINGS[CASE=nom, NUM=pl, SEM=<nonpercipient>] -> 'asaṃjñi-sattvāḥ'
AND[FORM=particle] -> 'ca'
HELD[CASE=nom, NUM=sg] -> 'matam'
COUNT[SEM=<(Count(?obstructions,?three))>] -> TRIAD[CASE=nom, NUM=sg, SEM=?obstructions, SECOND=?three]
TRIAD[CASE=nom, NUM=sg, SEM=<obstructions>, SECOND=<three>] -> 'āvaraṇa-trayam'
```

```nltk-dep
'karmāṇi' -> 'ānantaryāṇi' | 'tīvra-kleśaḥ' | 'matam' | 'āvaraṇa-trayam'
'matam' -> 'atha' | 'durgatiḥ' | 'kauravāḥ' | 'asaṃjñi-sattvāḥ' | 'ca'
```

## 5. Translation

### Literal Translation
> The actions of *ānantarya*, recurrent affliction, and then bad destinies,
> people of Uttarakuru, and non-percipient beings are held to be the three
> obstructions.

### Bhāṣya-informed study translation

> The *ānantarya* actions form one obstruction, recurrent affliction another,
> and the three bad destinies together with the people of Uttarakuru and
> non-percipient beings the third.

## 6. Philosophical Translation

> The actions of *ānantarya*, recurrent affliction, and then bad destinies, people of Uttarakuru, and non-percipient beings are held to be the three obstructions.

## 7. Technical Vocabulary

- **Obstruction** (*āvaraṇa*) — a condition that obstructs the noble Path or
  its preparatory wholesome roots.
- **Action-obstruction** (*karmāvaraṇa*) — the five actions of
  *ānantarya*.
- **Affliction-obstruction** (*kleśāvaraṇa*) — recurrent affliction that
  prevents an interval for effort toward removal.
- **Maturation-obstruction** (*vipākāvaraṇa*) — resultant existence in the
  three bad destinies, Uttarakuru, or non-percipient states.
- **Recurrent** (*tīvra*, explained as *abhīkṣṇika*) — frequent or continual;
  in this passage, the obstructive condition.
- **Intense** (*tīkṣṇa*, explained as *adhimātra*) — very strong in degree;
  occasional intensity alone does not constitute the obstruction described.
- **Action of *ānantarya*** — one of the five specified actions; the Bhāṣya
  explains the designation through two accounts of non-interruption. It is
  left in Sanskrit here because the accounts differ on what has no interval.
- **Preparatory wholesome roots** (*āryamārga-prāyogika kuśalamūla*) — the
  wholesome roots preparatory to the noble Path, also named as obstructed.

## 8. Logical Determination

Compare a sharp but occasional affliction with one that keeps returning. The
commentary asks whether an interval remains in which to work at removing it.

```nltk-sem
action : Obstruction(immediate,action)
affliction : Obstruction(recurrence,affliction)
maturation : Obstruction(bad_destinies,maturation) & Obstruction(kuru,maturation) & Obstruction(nonpercipient,maturation)
count : Count(obstructions,three)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Obstruction(immediate,action)) & (Obstruction(recurrence,affliction)) & (Obstruction(bad_destinies,maturation) & Obstruction(kuru,maturation) & Obstruction(nonpercipient,maturation)) & (Count(obstructions,three))

# THEORY no_interval
# EXPECT no_interval T
Recurrent(continual) & -Interval(continual) & Blocks(continual)

# THEORY force_alone
# EXPECT force_alone F
all x.(Sharp(x) -> Blocks(x))
```

```nltk-valuation
immediate => immediate_d
action => action_d
recurrence => recurrence_d
affliction => affliction_d
bad_destinies => bad_destinies_d
maturation => maturation_d
kuru => kuru_d
nonpercipient => nonpercipient_d
obstructions => obstructions_d
three => three_d
occasional => occasional_d
continual => continual_d
Obstruction => {(immediate_d,action_d), (recurrence_d,affliction_d), (bad_destinies_d,maturation_d), (kuru_d,maturation_d), (nonpercipient_d,maturation_d)}
Count => {(obstructions_d,three_d)}
Sharp => {occasional_d}
Interval => {occasional_d}
Recurrent => {continual_d}
Blocks => {continual_d}
```

## 9. Interpretive Note

**Translation note.** The five actions, the recurrent-versus-intense distinction, the target of
obstruction, and the explanations of *ānantarya* are specified by the
Bhāṣya. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: The five actions of *ānantarya* are action-obstruction. Recurrent affliction, not merely affliction of occasional extreme force, is affliction-obstruction. The three bad destinies, people of Uttarakuru, and non-percipient beings are maturation-obstruction. These conditions obstruct the noble Path and the wholesome roots preparatory to it.

The Bhāṣya's common criterion is practical: the obstructions concern the
noble Path and the wholesome roots that prepare for it. The three bad
destinies are not the whole of maturation-obstruction; Uttarakuru and
non-percipient existence are also included, showing that painfulness alone
does not define the class. The argument about affliction likewise turns on
recurrence and opportunity for counter-effort, not simply peak force.

**Former Philosophical Translation.**
> Access to the noble Path and its preparation can be closed through three
> distinct determinations: an action whose maturation cannot be displaced,
> an affliction whose recurrence leaves no interval for counter-effort, or a
> resultant mode of existence incompatible with Path-preparation. The
> criterion is not simply painfulness or intensity; each obstruction names
> a different way the practical conditions for the Path are unavailable.

## 10. OWL++ Seed

```text
Class: Obstruction
Class: ActionObstruction
  SubClassOf: Obstruction
Class: AfflictionObstruction
  SubClassOf: Obstruction
Class: MaturationObstruction
  SubClassOf: Obstruction

Class: AnantaryaAction
Class: RecurrentAffliction
Class: OccasionalIntenseAffliction
Class: ThreeBadDestinies
Class: UttarakuruExistence
Class: NonPercipientExistence
Class: ObstructionTarget
Class: NoblePath
  SubClassOf: ObstructionTarget
Class: PreparatoryWholesomeRoot
  SubClassOf: ObstructionTarget

ObjectProperty: obstructs
  Domain: Obstruction
  Range: ObstructionTarget

Rule: ActionObstructionProfile
  groundedIn = {AnantaryaAction}
  obstructs = {NoblePath, PreparatoryWholesomeRoot}
Rule: AfflictionObstructionProfile
  groundedIn = {RecurrentAffliction}
  obstructs = {NoblePath, PreparatoryWholesomeRoot}
Rule: MaturationObstructionProfile
  groundedIn = {ThreeBadDestinies, UttarakuruExistence,
                NonPercipientExistence}
  obstructs = {NoblePath, PreparatoryWholesomeRoot}

Constraint: OccasionalIntensityDoesNotEntailRecurrentObstruction
Constraint: ObstructionClassesRetainDistinctMechanisms
```
