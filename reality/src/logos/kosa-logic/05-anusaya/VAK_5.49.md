# VAK_5.49 — Completing the Ten, Opening the Six Stains

## 1. Sanskrit (Devanāgarī)

```sanskrit
कौकृत्यं विचिकित्सातः क्रोधेर्ष्ये प्रतिघान्वये ।
अन्ये च षट्क्लेशमलाः माया शाठ्यं मदस्तथा ॥ ५.४९ ॥
```

## 2. Sanskrit (IAST)

```text
kaukṛtyaṃ vicikitsātaḥ krodherṣye pratighānvaye |
anye ca ṣaṭ kleśa-malāḥ māyā śāṭhyaṃ madas tathā || 5.49 ||
```

VAK 5.49 completes the genetic account of the ten Vaibhāṣika
`paryavasthānas` and then opens a new sixfold class, the stains of affliction.
The Bhāṣya closes the tenfold derivation and announces the new class; its
remaining members and definitions belong to the distributed 5.50 unit.

**Textual caution.** The working Bhāṣya e-text reads `kodherṣye` where the
kārikā witness has `krodherṣye`. Its explanatory prose `pratighasamutthe`
makes the intended relation unambiguous, but the source variant is not silently
normalized.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `kaukṛtyam` | nominative singular neuter | remorse or regret |
| `vicikitsātaḥ` | adverb in *-tas* with ablative force | from doubt |
| `krodha-īrṣye` | nominative dual | anger and envy |
| `pratigha-anvaye` | nominative dual predicate compound | belonging to the lineage of hostility; glossed as arising from it |
| `anye ca` | nominative plural with conjunction | and other [factors] |
| `ṣaṭ kleśa-malāḥ` | nominative plural masculine | six stains of affliction |
| `māyā` | nominative singular feminine | deceit |
| `śāṭhyam` | nominative singular neuter | crookedness or duplicity |
| `madaḥ` | nominative singular masculine | intoxication or infatuation |
| `tathā` | indeclinable adverb | likewise, with the remaining members following |

The Bhāṣya glosses `pratighānvaye` as `pratighasamutthe`, “arisen from
hostility,” giving the compound a genetic rather than merely taxonomic force.

```text
# tokens: kaukṛtyam vicikitsātaḥ krodha-īrṣye pratigha-anvaye anye ca ṣaṭ kleśa-malāḥ māyā śāṭhyam madaḥ tathā
```

## 4. Grammar

**Two endings that look alike.** In *krodherṣye pratighānvaye*, restore
*krodha-īrṣye* and *pratigha-anvaye*. The first dual names anger and envy.
The second says that both belong to the lineage of hostility. The dual gloss
*pratighasamutthe*, “arisen from hostility,” confirms the construction.

*Anye ca ṣaṭ* starts a new count. The plural *kleśa-malāḥ* names the class.
The three singulars that follow get us only halfway. Read on to *iti* in
5.50.

```nltk-fcfg
% start S
# tokens: kaukṛtyam vicikitsātaḥ krodha-īrṣye pratigha-anvaye anye ca ṣaṭ kleśa-malāḥ māyā śāṭhyam madaḥ tathā
S[SEM=<(?s0 & ?s1 & ?s2 & ?s3)>] -> DOUBT[SEM=?s0] LINEAGE[SEM=?s1] COUNT[SEM=?s2] START[SEM=?s3]
DOUBT[SEM=<Source(?remorse,?doubt)>] -> REMORSE[CASE=nom,NUM=sg,GEN=n,SEM=?remorse] FROMDOUBT[FORM=ablative,SEM=?doubt]
LINEAGE[SEM=<(Source(anger,?hostility) & Source(envy,?hostility))>] -> ANGERENVY[CASE=nom,NUM=du,GEN=f] LEXLINEAGE[CASE=nom,NUM=du,GEN=f,SEM=?hostility]
COUNT[SEM=<Count(?stains,?six)>] -> OTHER[CASE=nom,NUM=pl] AND SIX[SEM=?six] STAINS[CASE=nom,NUM=pl,SEM=?stains]
START[SEM=<(Stain(?deceit) & Stain(?crookedness) & Stain(?intoxication))>] -> DECEIT[CASE=nom,NUM=sg,GEN=f,SEM=?deceit] CROOKEDNESS[CASE=nom,NUM=sg,GEN=n,SEM=?crookedness] INTOXICATION[CASE=nom,NUM=sg,GEN=m,SEM=?intoxication] LIKEWISE
REMORSE[CASE=nom,NUM=sg,GEN=n,SEM=<remorse>] -> 'kaukṛtyam'
FROMDOUBT[FORM=ablative,SEM=<doubt>] -> 'vicikitsātaḥ'
ANGERENVY[CASE=nom,NUM=du,GEN=f] -> 'krodha-īrṣye'
LEXLINEAGE[CASE=nom,NUM=du,GEN=f,SEM=<hostility>] -> 'pratigha-anvaye'
OTHER[CASE=nom,NUM=pl] -> 'anye'
AND -> 'ca'
SIX[SEM=<six>] -> 'ṣaṭ'
STAINS[CASE=nom,NUM=pl,SEM=<stains>] -> 'kleśa-malāḥ'
DECEIT[CASE=nom,NUM=sg,GEN=f,SEM=<deceit>] -> 'māyā'
CROOKEDNESS[CASE=nom,NUM=sg,GEN=n,SEM=<crookedness>] -> 'śāṭhyam'
INTOXICATION[CASE=nom,NUM=sg,GEN=m,SEM=<intoxication>] -> 'madaḥ'
LIKEWISE -> 'tathā'
```

```nltk-dep
'kaukṛtyam' -> 'pratigha-anvaye' | 'kleśa-malāḥ' | 'māyā' | 'vicikitsātaḥ'
'pratigha-anvaye' -> 'krodha-īrṣye'
'kleśa-malāḥ' -> 'anye' | 'ca' | 'ṣaṭ'
'māyā' -> 'śāṭhyam' | 'madaḥ' | 'tathā'
```

## 5. Translation

### Literal Translation

> Remorse arises from doubt; anger and envy arise in dependence upon
> hostility. There are also six other stains of affliction: deceit,
> crookedness, intoxication, and likewise [three further stains].

### Bhāṣya-informed study translation

> Remorse derives from doubt, anger and envy from hostility. There are six
> further secondary afflictions called stains of affliction. The first three
> are deceit, crookedness and intoxication.

## 6. Philosophical Translation

> The source inquiry into the ten envelopments closes: remorse is assigned to
> doubt, anger and envy to hostility, and the ten are gathered as derivatives
> of affliction. The next determination opens a different sixfold class, the
> stains of affliction. Its first three names are given here; the class is not
> yet fully enumerated or explained.

The verse's transition distinguishes an established derivation from an
announced classification. The meaning of `mala` remains open here.

## 7. Technical Vocabulary

**`Kaukṛtya` — remorse**

Assigned here to doubt (`vicikitsā`). The verse gives its source, not a
psychological account of how doubt produces it.

**`Pratighānvaya` — belonging to hostility's lineage**

The Bhāṣya glosses the compound with `pratighasamutthe`, “arisen from
hostility,” for anger and envy. This establishes their local derivation.

**`Kleśa-niḥṣyanda` — derivative of affliction**

The Bhāṣya gathers the ten envelopments as upakleśas derivative of kleśas.
That collective statement retains the reported disagreement about
concealment's particular source in 5.48.

**`Kleśa-mala` — stain of affliction**

The new sixfold group is named here. The verse names `māyā` (deceit),
`śāṭhya` (crookedness), and `mada` (intoxication); the other three and the
individual definitions begin in 5.50. This unit does not define the general
force of “stain.”

## 8. Logical Determination

**Which side of the break does anger belong to?** Add remorse to the seven
cases accounted for in 5.48. Add the dual anger and envy. Ten sources have
now been considered, including the disputed case. Anger has a place among
the ten even though it occurs in the same line as the transition to the
stains.

The six stains are additional. Deceit opens their list. It cannot fill a
supposed gap in the ten.

```nltk-sem
doubt : Source(remorse,doubt)
lineage : (Source(anger,hostility) & Source(envy,hostility))
count : Count(stains,six)
start : (Stain(deceit) & Stain(crookedness) & Stain(intoxication))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Source(remorse,doubt) & (Source(anger,hostility) & Source(envy,hostility)) & Count(stains,six) & (Stain(deceit) & Stain(crookedness) & Stain(intoxication)))

# THEORY completion
# EXPECT completion T
Envelopment(anger) & Envelopment(envy) & Envelopment(remorse)

# THEORY crossed
# EXPECT crossed F
Stain(anger) | Envelopment(deceit)
```

```nltk-valuation
anger => anger
crookedness => crookedness
deceit => deceit
doubt => doubt
envy => envy
hostility => hostility
intoxication => intoxication
remorse => remorse
six => six
stains => stains
Source => {(remorse,doubt), (anger,hostility), (envy,hostility)}
Count => {(stains,six)}
Stain => {deceit, crookedness, intoxication}
Envelopment => {anger, envy, remorse}
```

## 9. Interpretive Note

**Source determination.** The Bhāṣya gloss `pratighasamutthe` licenses “arise
from hostility” for anger and envy. Its following collective statement closes
the tenfold envelopment account. `Anye ca` then opens another group of six
upakleśas under the name `kleśa-mala`.

**Verse boundary.** Only deceit, crookedness, and intoxication are named at
[313|09–11]. The next three names and their definitions begin at [313|12] in
the distributed 5.50 verse. Their derivations follow later. This study leaves
that work to 5.50.

**Organon determination.** A completed source relation and a newly announced
class are distinct determinations. The latter can be recorded with its stated
count and three attested members before its full inventory is available.

## 10. OWL++ Seed

```text
Class: Paryavasthana
    SubClassOf: Upaklesa
Class: KlesaMala
    SubClassOf: Upaklesa

Rule: Remorse(?x)
    -> isNihsyandaOf(?x, Doubt)
Rule: Anger(?x) OR Envy(?x)
    -> arisesFrom(?x, Hostility)

Assertion: Count(KlesaMala, 6)
Assertion: NamedHere(Maya, KlesaMala)
Assertion: NamedHere(Sathya, KlesaMala)
Assertion: NamedHere(Mada, KlesaMala)

Constraint: CollectiveKlesaDerivation(TenParyavasthanas)
    doesNotSettle ParticularSource(Mraksa)
```

The seed records this verse's closure and the new class without importing the
continuation's names, definitions, or derivations.
