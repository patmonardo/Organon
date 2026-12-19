# VAK_5.62 — Four Grounds of Distance

## 1. Sanskrit (Devanāgarī)

```sanskrit
वैलक्षण्याद्विपक्षत्वाद्देशविच्छेदकालतः ।
भूतशीलप्रदेशाध्वद्वयानामिव दूरताः ॥ ५.६२ ॥
```

## 2. Sanskrit (IAST)

```text
vailakṣaṇyād vipakṣatvād deśa-viccheda-kālataḥ |
bhūta-śīla-pradeśādhva-dvayānām iva dūratāḥ || 5.62 ||
```

The distancing counteragent of VAK 5.61 raises a prior question: what can
“distance” mean? VAK 5.62 distinguishes four grounds of remoteness and the
Bhāṣya supplies an example for each.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vailakṣaṇyāt` | ablative singular neuter | through difference of characteristic |
| `vipakṣatvāt` | ablative singular neuter | through being opposed or contrary |
| `deśa-vicchedāt` | ablative singular masculine | through separation in place |
| `kālataḥ` | ablatival adverb | with respect to time |
| `bhūta` | compound member | the Great Elements, example of characteristic-distance |
| `śīla` | compound member | discipline, paired with misconduct as opposition-distance |
| `pradeśa` | compound member | regions or places, example of spatial distance |
| `adhva-dvayānām` | genitive plural ending of the whole compound | of the two temporal courses, past and future |
| `iva` | comparative particle | as, like, as in the cases of |
| `dūratāḥ` | nominative plural feminine | distances or modes of remoteness |

The Bhāṣya resolves the compressed illustrative compound: Great Elements;
discipline and misconduct; eastern and western oceans; past and future.

```text
# tokens: vailakṣaṇyāt vipakṣatvāt deśa-viccheda-kālataḥ bhūta-śīla-pradeśa-adhva-dvayānām iva dūratāḥ
```

## 4. Grammar

**Read the two lines in parallel.** Restore *vailakṣaṇyāt* and *vipakṣatvāt*
before the voiced consonants. Resolve the last expression as “from
separation in place and from time.” The commentary expands each member in
turn.

*Iva* introduces examples. The genitive ending in *-dvayānām* serves the
whole series. Here *adhva-dvaya* names the past and future. The local
*dūratāḥ* counts modes of distance. The running *dūratā* names distance
collectively.

```nltk-fcfg
% start S
# tokens: vailakṣaṇyāt vipakṣatvāt deśa-viccheda-kālataḥ bhūta-śīla-pradeśa-adhva-dvayānām iva dūratāḥ
S[SEM=<(?s0 & ?s1)>] -> GROUNDS[SEM=?s0] EXAMPLES[SEM=?s1]
GROUNDS[SEM=<(Ground(?difference) & Ground(?opposition) & Ground(place) & Ground(time))>] -> DIFFERENCE[CASE=abl,NUM=sg,SEM=?difference] OPPOSITION[CASE=abl,NUM=sg,SEM=?opposition] PLACEANDTIME[FORM=ablative]
EXAMPLES[SEM=<(Example(difference,mahabhutas) & Example(opposition,discipline) & Example(place,regions) & Example(time,past_future))>] -> SERIES[CASE=gen,NUM=pl] LIKE DISTANCES[CASE=nom,NUM=pl,GEN=f]
DIFFERENCE[CASE=abl,NUM=sg,SEM=<difference>] -> 'vailakṣaṇyāt'
OPPOSITION[CASE=abl,NUM=sg,SEM=<opposition>] -> 'vipakṣatvāt'
PLACEANDTIME[FORM=ablative] -> 'deśa-viccheda-kālataḥ'
SERIES[CASE=gen,NUM=pl] -> 'bhūta-śīla-pradeśa-adhva-dvayānām'
LIKE -> 'iva'
DISTANCES[CASE=nom,NUM=pl,GEN=f] -> 'dūratāḥ'
```

```nltk-dep
'dūratāḥ' -> 'vailakṣaṇyāt' | 'bhūta-śīla-pradeśa-adhva-dvayānām' | 'iva'
'vailakṣaṇyāt' -> 'vipakṣatvāt' | 'deśa-viccheda-kālataḥ'
```

## 5. Translation

### Literal Translation

> Distance arises from dissimilarity, opposition, separation in place and
> time, as with the Elements, discipline, regions and the two temporal
> courses.

### Bhāṣya-informed study translation

> Distance can arise from difference of characteristic, opposition,
> separation in place or time. Compare the Great Elements, discipline in
> relation to misconduct, widely separated regions, and the past and future.

## 6. Philosophical Translation

> To call something distant does not yet determine the relation. Co-present
> dharmas can be remote by unlike marks; discipline and misconduct are remote
> through active contrariety; regions are remote through place; and past and
> future are remote through a dharma's differing relation to its own
> characteristic. Distance is therefore not reducible to spatial interval or
> mere non-identity. Its meaning emerges only when the ground of separation is
> specified.

For counteraction, this matters especially: a counteragent is distant from an
affliction through opposition, not merely because it is qualitatively other,
elsewhere, or later.

## 7. Technical Vocabulary

**`Dūrībhāva` / `dūratā` — distancing or remoteness**

The general relation differentiated here by four grounds. The immediate
doctrinal context is the `dūrībhāva-pratipakṣa` of VAK 5.61.

**`Vailakṣaṇya-dūratā` — distance by characteristic difference**

Illustrated by the Great Elements. Even when co-arisen, they remain distinct
through their unlike defining characteristics. Co-presence therefore does
not erase qualitative remoteness.

**`Vipakṣa-dūratā` — distance by opposition**

Illustrated by discipline and misconduct. Opposition is stronger than mere
difference: one determination stands contrary to the other.

**`Deśa-viccheda-dūratā` — distance by spatial separation**

Illustrated by widely separated regions, specifically the eastern and western
oceans. This is the ordinary locative form of distance but not its universal
model.

**`Kāla-dūratā` — temporal remoteness**

Illustrated by past and future. The Bhāṣya makes this the dialectically
difficult case and refuses to rest with a merely quantitative interval.

**`Adhvanānātva` — difference of temporal course**

A tested explanation of temporal distance. It is rejected because it would
also make the present distant merely by belonging to a different course.

**`Akāritṛtva` — absence of present activity**

Another rejected ground. If inactivity alone made past and future remote, the
unconditioned could not straightforwardly be maintained as near.

**`Dharmasvalakṣaṇa` — a dharma's own characteristic**

Vasubandhu's preferred reference for temporal remoteness: the future has not
yet attained it (`asaṃprāptatva`), while the past has fallen away from it
(`pracyutatva`).

## 8. Logical Determination

**Can two things arise together and still be distant?** The Great Elements
can. Their characteristics differ even when their arising coincides. A
measure of elapsed time could never account for that case.

**How far away is the immediately past?** An appeal to a long interval fails
at once. The final proposal changes the point of reference. The future has
yet to attain a dharma’s own characteristic. The past has fallen away from
it. Keep this proposed answer distinct from the four examples in the verse.

```nltk-sem
grounds : (Ground(difference) & Ground(opposition) & Ground(place) & Ground(time))
examples : (Example(difference,mahabhutas) & Example(opposition,discipline) & Example(place,regions) & Example(time,past_future))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((Ground(difference) & Ground(opposition) & Ground(place) & Ground(time)) & (Example(difference,mahabhutas) & Example(opposition,discipline) & Example(place,regions) & Example(time,past_future)))

# THEORY coexist
# EXPECT coexist T
Coarise(mahabhutas) & Distant(mahabhutas)

# THEORY excludes_coexistence
# EXPECT excludes_coexistence F
all x.(Distant(x) -> -Coarise(x))
```

```nltk-valuation
difference => difference
discipline => discipline
mahabhutas => mahabhutas
opposition => opposition
past_future => past_future
place => place
regions => regions
time => time
Ground => {difference, opposition, place, time}
Example => {(difference,mahabhutas), (opposition,discipline), (place,regions), (time,past_future)}
Coarise => {mahabhutas}
Distant => {mahabhutas, immediately_past}
```

## 9. Interpretive Note

**Contextual transition.** The fourfold analysis is not an unrelated ontology
of space and time. It clarifies the distance named by the distancing
counteragent, while distinguishing that Path-relation from other legitimate
senses of remoteness.

**Difference is not opposition.** Great Elements can differ while co-arising;
discipline and misconduct stand as contraries. Only the second relation
captures the determinate opposition central to a counteragent.

**Dialectical testing.** The Bhāṣya does not simply report that past and
future are temporally far. It tests different temporal courses, absence of
activity, and mediation by the present, exposing a difficulty in each before
marking the preferred view with `evaṃ tu yuktaṃ syāt`.

**Temporal distance is characteristic-relative.** Future and past are remote
in contrary directions: not-yet-attainment and having-fallen-away. This is not
a claim about measured chronological duration.

**Organon interpretation.** A later model should reify the ground of distance
rather than overload one unqualified edge:

```text
DistanceAssertion
    hasRelatumA
    hasRelatumB
    hasDistanceGround
    hasTemporalOrientation
    hasArgumentStatus
    supportedBy SourceSpan
```

This is a project-level preservation of the source distinction, not formal
vocabulary attributed to Vasubandhu.

## 10. OWL++ Seed

```text
Class: DistanceAssertion
Class: DistanceGround
Class: CharacteristicDifference
    SubClassOf: DistanceGround
Class: Opposition
    SubClassOf: DistanceGround
Class: SpatialSeparation
    SubClassOf: DistanceGround
Class: TemporalRelation
    SubClassOf: DistanceGround
Class: Dharma
Class: OwnCharacteristic
Class: ArgumentStatus

ObjectProperty: hasRelatumA
    Domain: DistanceAssertion

ObjectProperty: hasRelatumB
    Domain: DistanceAssertion

ObjectProperty: hasDistanceGround
    Domain: DistanceAssertion
    Range: DistanceGround

ObjectProperty: hasOwnCharacteristic
    Domain: Dharma
    Range: OwnCharacteristic

ObjectProperty: hasArgumentStatus
    Domain: Explanation
    Range: ArgumentStatus

Assertion: GreatElementDistance hasDistanceGround CharacteristicDifference
Assertion: DisciplineMisconductDistance hasDistanceGround Opposition
Assertion: EasternWesternOceanDistance hasDistanceGround SpatialSeparation
Assertion: PastFutureDistance hasDistanceGround TemporalRelation

Rule: FutureDharma(?d)
      AND hasOwnCharacteristic(?d, ?c)
      AND NotYetAttained(?d, ?c)
    -> TemporallyRemote(?d)

Rule: PastDharma(?d)
      AND hasOwnCharacteristic(?d, ?c)
      AND FallenAwayFrom(?d, ?c)
    -> TemporallyRemote(?d)

Constraint: CharacteristicallyDifferent(?x, ?y)
    doesNotEntail Opposed(?x, ?y)

Constraint: TemporallyRemote(?x)
    doesNotEntail SpatiallyRemote(?x)

View: FourfoldDistanceMap
    Preserves: Relata, DistanceGround, Example, TemporalOrientation,
               ProposedExplanation, ArgumentStatus, SourceProvenance
```

The seed preserves the kārikā's central lesson: remoteness becomes determinate
only through the specific relation that grounds it.
