# VAK_6.51 — Stainless Path and Its Twofold Fruit

## 1. Sanskrit (Devanāgarī)

```sanskrit
श्रामण्यममलो मार्गः संस्कृतासंस्कृतं फलम् ।
एकान्ननवतिस्तानि मुक्तिमार्गाः सह क्षयैः ॥ ६.५१ ॥
```

## 2. Sanskrit (IAST)

```text
śrāmaṇyam amalo mārgaḥ saṃskṛtāsaṃskṛtaṃ phalam |
ekānnanavatis tāni muktimārgāḥ saha kṣayaiḥ || 6.51 ||
```

The question changes. [6.50](VAK_6.50.md) asked what arises next.
Here the Bhāṣya asks *kasyaitāni phalāni*, “Of what are these fruits?”
The first question orders moments. The second asks what makes
something a fruit of the Path.

For *śrāmaṇyam amalo mārgaḥ* follow `vakobhau.txt` line 1106 and
[Pradhan, p. 369](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=194).
For *ekānnanavatis tāni* follow Pradhan and the running text
[369|17], repeated in the reckoning at [370|02]. The standalone
*ekānnavatis tāni* at line 1107 gives seven syllables in that pāda.
The adopted reading gives eight, *e-kān-na-na-va-tis tā-ni*.
[Gokhale, p. 95, VI.52](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
prints *ekā na navatis tāni*. See the [Bhāṣya collation](VAK_6.51_bhasya.md#2-continuous-sanskrit).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **śrāmaṇyam** | neuter nominative singular abstract noun | what constitutes being a śramaṇa |
| **amalaḥ** | masculine nominative singular adjective | stainless, glossed *anāsrava* |
| **mārgaḥ** | masculine nominative singular | Path |
| **saṃskṛta-asaṃskṛtam** | neuter nominative singular, coordinated members | conditioned and unconditioned |
| **phalam** | neuter nominative singular | fruit of śrāmaṇya |
| **ekānna-navatiḥ** | feminine numeral, nominative singular | one short of ninety |
| **tāni** | neuter nominative plural demonstrative | those [fruits] |
| **mukti-mārgāḥ** | masculine nominative plural compound | liberation Paths |
| **saha** | indeclinable with instrumental | together with |
| **kṣayaiḥ** | masculine instrumental plural | with the exhaustions, glossed as abandonments of afflictions |

```text
# tokens: śrāmaṇyam amalaḥ mārgaḥ saṃskṛta-asaṃskṛtam phalam ekānna-navatiḥ tāni mukti-mārgāḥ saha kṣayaiḥ
```

## 4. Grammar

**What is śrāmaṇya?** The opening nominatives form an equation.
*Amalaḥ* agrees with *mārgaḥ* and becomes *amalo* before *m*.
The abstract noun *śrāmaṇyam* retains its own gender. The prose
reverses the terms in its gloss, *anāsravo mārgaḥ śrāmaṇyam*.

**Whose fruit?** The commentary supplies *tasya punaḥ śrāmaṇyasya*,
“of that śrāmaṇya, in turn.” In *saṃskṛtāsaṃskṛtam*, final *a* and
initial *a* coalesce. The privative *a-* of *asaṃskṛta* is essential.
The whole compound agrees with *phalam*. The prose restates the
predication in the plural and assigns its members separately.

**What is counted?** The singular *phalam* names fruit generally.
*Tāni* resumes the plural *phalāni* made explicit by the prose.
The numeral in *-navatiḥ* takes singular form and becomes *-navatis*
before *tāni*. The commentary asks *kāni punas tāni*, “Which are
they?” The answer puts *muktimārgāḥ* in the nominative and *kṣayaiḥ*
in the instrumental governed by *saha*. The instrumental accompanies
the counted Paths. It supplies no temporal “after.”

```nltk-fcfg
% start S
# tokens: śrāmaṇyam amalaḥ mārgaḥ saṃskṛta-asaṃskṛtam phalam ekānna-navatiḥ tāni mukti-mārgāḥ saha kṣayaiḥ
S[SEM=<(?definition & ?kinds & ?count & ?pair)>] -> DEFINITION[SEM=?definition] FRUIT[REF=?ref,SEM=?kinds] COUNT[REF=?ref,SEM=?count] PAIR[SEM=?pair]
DEFINITION[SEM=<(DefinedAs(?term,?path) & ?pure(?path))>] -> TERM[CASE=nom,GEN=n,NUM=sg,SEM=?term] PURE[CASE=nom,GEN=?g,NUM=?n,SEM=?pure] PATH[CASE=nom,GEN=?g,NUM=?n,SEM=?path]
FRUIT[REF=?fruit,SEM=<?both(?fruit)>] -> BOTH[CASE=nom,NUM=?n,GEN=?g,SEM=?both] RESULT[CASE=nom,NUM=?n,GEN=?g,SEM=?fruit]
COUNT[REF=?ref,SEM=<?number(?ref)>] -> NUMBER[CASE=nom,GEN=f,NUM=sg,SEM=?number] THOSE[CASE=nom,NUM=pl,GEN=n,REF=?ref]
PAIR[SEM=<?with(?paths)(?ends)>] -> RELEASE[CASE=nom,NUM=pl,SEM=?paths] WITH[SEM=?with] ENDS[CASE=ins,NUM=pl,SEM=?ends]
TERM[CASE=nom,GEN=n,NUM=sg,SEM=<sramanya>] -> 'śrāmaṇyam'
PURE[CASE=nom,GEN=m,NUM=sg,SEM=<\x.Stainless(x)>] -> 'amalaḥ'
PATH[CASE=nom,GEN=m,NUM=sg,SEM=<path>] -> 'mārgaḥ'
BOTH[CASE=nom,GEN=n,NUM=sg,SEM=<\x.(Kind(x,conditioned) & Kind(x,unconditioned))>] -> 'saṃskṛta-asaṃskṛtam'
RESULT[CASE=nom,GEN=n,NUM=sg,SEM=<fruit>] -> 'phalam'
NUMBER[CASE=nom,GEN=f,NUM=sg,SEM=<\x.Count(x,eightynine)>] -> 'ekānna-navatiḥ'
THOSE[CASE=nom,NUM=pl,GEN=n,REF=<fruit>] -> 'tāni'
RELEASE[CASE=nom,GEN=m,NUM=pl,SEM=<release>] -> 'mukti-mārgāḥ'
WITH[SEM=<\x y.Paired(x,y)>] -> 'saha'
ENDS[CASE=ins,GEN=m,NUM=pl,SEM=<abandonment>] -> 'kṣayaiḥ'
```

```nltk-dep
'mārgaḥ' -> 'śrāmaṇyam' | 'amalaḥ' | 'phalam'
'phalam' -> 'saṃskṛta-asaṃskṛtam' | 'tāni'
'tāni' -> 'ekānna-navatiḥ' | 'mukti-mārgāḥ'
'mukti-mārgāḥ' -> 'saha'
'saha' -> 'kṣayaiḥ'
```

## 5. Translation

### Literal Translation

> Śrāmaṇya [is] the stainless Path. [Its] fruit [is] conditioned
> and unconditioned. Those [fruits number] eighty-nine, the liberation
> Paths together with the exhaustions.

### Bhāṣya-informed study translation

> Śrāmaṇya is the stainless Path. Its fruit is conditioned and
> unconditioned. The fruits are reckoned in eighty-nine cases, each
> comprising a liberation Path together with the corresponding
> abandonment of afflictions.

## 6. Philosophical Translation

We can ask when the liberation Path arose. Can we ask at what later
moment the abandonment arose? The verse gives us a reason to stop
before asking that second question. It counts the cessation with the
liberation Path, and the commentary calls the cessation unconditioned.
The relation we have to understand is how the Path brings one to
something it does not produce.

## 7. Technical Vocabulary

**`Śrāmaṇya / śramaṇa` — the Path and the person**

The commentary explains the name of the person through the pacification
of afflictions, *kleśasaṃśamana*. An ordinary person's pacification
remains incomplete. This is why the designation *śramaṇa* in the strict
sense depends on the uncontaminated Path.

**`Ānantaryamārga / vimuktimārga / kṣaya` — the work and its fruit**

| What is distinguished | Role in the reckoning |
|---|---|
| Uninterrupted Path | Śrāmaṇya in the act of abandonment |
| Liberation Path | Conditioned fruit of the preceding uninterrupted Path |
| Abandonment of the afflictions | Unconditioned fruit of that same Path |

The opening definition includes the whole stainless Path. When the
commentary asks what counts as fruit **of the preceding operation**,
a liberation Path can itself be fruit. It calls this Path both a
homogeneous outflow (*niṣyandaphala*) and a fruit of activity
(*puruṣakāraphala*). See [2.56](../02-indriya/VAK_2.56_bhasya.md).

**`Ekānnanavati` — eighty-nine**

| What must be abandoned | Basis of the count | Corresponding liberation Paths |
|---|---|---:|
| By Seeing | Eight uninterrupted Paths | 8 |
| By Cultivation | Nine grades on each of nine grounds | 81 |
| Total | Each liberation Path with the corresponding abandonment | 89 |

The first eight concern *darśanaheya*, what Seeing abandons.
[6.28](VAK_6.28.md) counts fifteen moments on the Path of Seeing.
The last Knowing of the sixteen belongs to Cultivation even though
it completes the eighth pair. [6.52](VAK_6.52.md) asks why the sūtra
selects four fruits from this more detailed reckoning.

**`Prāpti / visaṃyoga` — acquisition and separation**

[2.55](../02-indriya/VAK_2.55_bhasya.md#3-continuous-translation)
asks how separation can be the Path's fruit. The answer distinguishes
the power by which the Path produces acquisition from the power by
which it brings one to separation. This explains why calling something
a fruit need not make it a produced event. The later dispute there
over the status of the unconditioned remains open here.

## 8. Logical Determination

The grammar attributes two kinds to the category *fruit*. The Bhāṣya
assigns one to each member of the pair. The model represents the
roles in a single case. The test suite checks the number separately
by enumerating the eight Seeing pairs and the nine grades on each of
nine grounds. The succession check restricts the next moment to what can arise.
The last two checks draw on the distinction in 2.55.

```nltk-sem
definition : (DefinedAs(sramanya,path) & Stainless(path))
kinds : (Kind(fruit,conditioned) & Kind(fruit,unconditioned))
count : Count(fruit,eightynine)
accompaniment : Paired(release,abandonment)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(DefinedAs(sramanya,path) & Stainless(path) & Kind(fruit,conditioned) & Kind(fruit,unconditioned) & Count(fruit,eightynine) & Paired(release,abandonment))
# THEORY work
# EXPECT work T
(InstanceOf(uninterrupted,sramanya) & ImmediatelyAfter(release,uninterrupted) & FruitOf(release,uninterrupted) & FruitOf(abandonment,uninterrupted))
# THEORY assignment
# EXPECT assignment T
(Conditioned(release) & Unconditioned(abandonment) & OutflowOf(release,uninterrupted) & ActivityFruitOf(release,uninterrupted))
# THEORY distinct
# EXPECT distinct T
(all x.(Conditioned(x) -> -Unconditioned(x)))
# THEORY succession
# EXPECT succession T
(all x y.(ImmediatelyAfter(x,y) -> Conditioned(x)))
# THEORY acquisition
# EXPECT acquisition T
(Produces(uninterrupted,acquisition) & -Produces(uninterrupted,abandonment))
# THEORY production
# EXPECT production F
(all x y.(FruitOf(x,y) -> Produces(y,x)))
```

```nltk-valuation
sramanya => sramanya
path => path
fruit => fruit
conditioned => conditioned
unconditioned => unconditioned
eightynine => eightynine
release => release
abandonment => abandonment
uninterrupted => uninterrupted
acquisition => acquisition
DefinedAs => {(sramanya,path)}
Stainless => {path}
Kind => {(fruit,conditioned),(fruit,unconditioned)}
Count => {(fruit,eightynine)}
Paired => {(release,abandonment)}
InstanceOf => {(uninterrupted,sramanya)}
ImmediatelyAfter => {(release,uninterrupted)}
FruitOf => {(release,uninterrupted),(abandonment,uninterrupted)}
Conditioned => {release,uninterrupted,acquisition}
Unconditioned => {abandonment}
OutflowOf => {(release,uninterrupted)}
ActivityFruitOf => {(release,uninterrupted)}
Produces => {(uninterrupted,release),(uninterrupted,acquisition)}
```

## 9. Interpretive Note

**The moment beyond the End.** In [6.50](VAK_6.50.md) we can go on
asking what follows Knowing of non-arising. Each answer names a
cognition that can arise. In 6.51 *saha*, “together with,” changes
the relation we are considering. The abandonment belongs in the
reckoning of the fruit even though it can never be the next cognition.

For the Organon inquiry into *brahma-nirvāṇa*, compare
[Bhagavad Gītā 5.24 and Śaṅkara's gloss](https://heritage.iitk.ac.in/SBG/5.24/read).
The verse says *brahmabhūto 'dhigacchati*. The yogin, having become
Brahman, attains *brahma-nirvāṇa*. Śaṅkara adds *iha jīvann eva*,
“here, while still living.” What does it mean to **attain** when
the course of life and Knowing can continue?

That is the point of comparison. The Gītā predicates *brahmabhūta*
of the yogin. The Kośa distributes conditioned and unconditioned
fruit between the liberation Path and abandonment. The comparison
leaves their relation an open question. It supplies no identification
of Brahman with *kṣaya*.

## 10. OWL++ Seed

```text
Class: Sramanya
  SanskritLabel: śrāmaṇya
Class: UncontaminatedPath
  SanskritLabel: anāsravamārga
Class: UninterruptedPath
Class: LiberationPath
Class: AbandonmentOfAfflictions
  SanskritLabel: kleśaprahāṇa
Class: Acquisition
  SanskritLabel: prāpti

ObjectProperty: equivalentInDefinitionTo
ObjectProperty: immediatelyFollows
ObjectProperty: conditionedFruitOf
ObjectProperty: unconditionedFruitOf
ObjectProperty: countedWith
ObjectProperty: produces

Sramanya equivalentInDefinitionTo UncontaminatedPath
LiberationPath immediatelyFollows UninterruptedPath
LiberationPath conditionedFruitOf UninterruptedPath
AbandonmentOfAfflictions unconditionedFruitOf UninterruptedPath
LiberationPath countedWith AbandonmentOfAfflictions
UninterruptedPath produces Acquisition

KārikāRule: The eighty-nine liberation Paths are counted with the corresponding exhaustions.
BhāṣyaRule: The liberation Paths are conditioned fruits and the abandonments unconditioned fruits.
ProjectRule: Distinguish the temporal successor from what is attained through the Path.
```
