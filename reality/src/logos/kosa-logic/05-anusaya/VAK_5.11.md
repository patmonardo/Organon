# VAK_5.11 — View-Nourished Afflictions

## 1. Sanskrit (Devanāgarī)

```sanskrit
विभवेच्छा न चार्यस्य सम्भवन्ति विधादयः ।
नास्मिता दृष्टिपुष्टत्वात् कौकृत्यं नापि चाशुभम् ॥ ५.११ ॥
```

## 2. Sanskrit (IAST)

```text
vibhavecchā na cāryasya saṃbhavanti vidhādayaḥ |
nāsmitā dṛṣṭipuṣṭatvāt kaukṛtyaṃ nāpi cāśubham || 5.11 ||
```

The verse continues the `tathā` of VAK 5.10. It asks why several formations
classified as cultivation-abandonable nevertheless do not manifest in an
`ārya`.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `vibhava-icchā` | nominative singular feminine compound | wish or craving for nonexistence |
| `āryasya` | genitive singular masculine | for or in the noble practitioner |
| `saṃbhavanti` | third-person plural present | arise, occur, become manifest |
| `vidhā-ādayaḥ` | nominative plural masculine | the modes beginning with the conceit-forms |
| `asmitā` | nominative singular feminine | I-am determination; here interpreted as `asmimāna` |
| `dṛṣṭi-puṣṭatvāt` | ablative singular compound | because of being nourished by views |
| `kaukṛtyam` | nominative singular neuter | remorse, regret over what has been done |
| `aśubham` | nominative singular neuter | unwholesome |

Padaccheda: `vibhava-icchā | na | ca | āryasya | saṃbhavanti |
vidhā-ādayaḥ | na | asmitā | dṛṣṭi-puṣṭatvāt |
kaukṛtyam | na | api | ca | aśubham`. The final `aśubham`
qualifies `kaukṛtyam`; the Bhāṣya treats them as one subject,
unwholesome remorse.

The Bhāṣya glosses `vibhavecchā` as `vibhavatṛṣṇā`, craving for nonexistence,
and reads the series marked by `ādi` as extending through that craving.

```text
# tokens: vibhava-icchā na ca āryasya saṃbhavanti vidhā-ādayaḥ na asmitā dṛṣṭi-puṣṭatvāt kaukṛtyam na api ca aśubham
```

## 4. Grammar

Pause after *vibhavecchā*. Read it first with *tathā* at the end of
[5.10](VAK_5.10.md). Supply *heyā bhāvanayā*, “to be abandoned through
Cultivation,” in the feminine singular.

Now begin a new sentence with *na ca*. The genitive *āryasya* tells us in
whom these things fail to arise. The plural *saṃbhavanti* goes with
*vidhādayaḥ*. Supply the singular verb with *asmitā* and again with
*kaukṛtyam*. Read across *nāpi ca* to join *aśubham* to *kaukṛtyam*. The
restriction falls on unwholesome remorse.

```nltk-fcfg
% start S
# tokens: vibhava-icchā na ca āryasya saṃbhavanti vidhā-ādayaḥ na asmitā dṛṣṭi-puṣṭatvāt kaukṛtyam na api ca aśubham
S[SEM=<(?w & ?p & ?r(?x))>] -> CONTINUATION[SEM=?w] ABSENCE[WHO=?x,SEM=?p] FINAL[SEM=?r]
CONTINUATION[SEM=<By(?w,cultivation)>] -> WISH[NUM=sg,GEN=f,SEM=?w]
ABSENCE[WHO=?x,SEM=<(-Arises(?a,?x) & -Arises(?b,?x) & FedBy(?a,?v) & FedBy(?b,?v))>] -> NEG AND PERSON[CASE=gen,SEM=?x] ARISE[NUM=?n] SERIES[NUM=?n,SEM=?a] NEG SELF[NUM=sg,SEM=?b] WHY[CASE=abl,SEM=?v]
FINAL[SEM=<\x.(Kind(?a,?q) & -Arises(?a,x))>] -> REGRET[NUM=?n,GEN=?g,SEM=?a] NEG ALSO AND QUALITY[NUM=?n,GEN=?g,SEM=?q]
WISH[NUM=sg,GEN=f,SEM=<nonexistence>] -> 'vibhava-icchā'
NEG -> 'na'
AND -> 'ca'
PERSON[CASE=gen,SEM=<noble>] -> 'āryasya'
ARISE[NUM=pl] -> 'saṃbhavanti'
SERIES[NUM=pl,SEM=<modes>] -> 'vidhā-ādayaḥ'
SELF[NUM=sg,SEM=<iam>] -> 'asmitā'
WHY[CASE=abl,SEM=<view>] -> 'dṛṣṭi-puṣṭatvāt'
REGRET[NUM=sg,GEN=n,SEM=<remorse>] -> 'kaukṛtyam'
ALSO -> 'api'
QUALITY[NUM=sg,GEN=n,SEM=<unwholesome>] -> 'aśubham'
```

```nltk-dep
'saṃbhavanti' -> 'vibhava-icchā' | 'na' | 'ca' | 'āryasya' | 'vidhā-ādayaḥ' | 'asmitā' | 'dṛṣṭi-puṣṭatvāt' | 'kaukṛtyam'
'asmitā' -> 'na'
'kaukṛtyam' -> 'na' | 'ca' | 'aśubham'
'na' -> 'api'
```

## 5. Translation

### Literal Translation

> The wish for nonexistence [likewise]. In a noble person the modes and the
> rest do not arise, nor does the sense “I am,” because views have nourished
> them. Nor does unwholesome remorse arise.

### Bhāṣya-informed study translation

> Likewise, the wish for nonexistence is to be abandoned through Cultivation.
> In a noble practitioner neither the series beginning with the modes of
> conceit nor the conceit “I am” arises, for views have nourished them. Nor
> does unwholesome remorse arise.

## 6. Philosophical Translation

> Truth-seeing transforms more than explicit belief. By destroying a governing
> view, it disables formations that depended upon that view for their power of
> manifestation. Those formations may remain formally assigned to later
> cultivation, yet they can no longer become active in the noble continuum.
> Seeing therefore acts both directly, by abandoning view, and indirectly, by
> disabling the conceit, craving, and harmful occupation nourished by those
> views. Unwholesome remorse has a separate dependency on doubt. Classification,
> availability, manifestation, and completed abandonment must remain distinct
> in the account of liberation.

The Bhāṣya's image is `bhagnapṛṣṭha`, “broken-backed”:

```text
nourishing view destroyed
    → dependent affliction loses its nourishing source
        → it no longer rises into manifestation
```

## 7. Technical Vocabulary

**`Vibhavatṛṣṇā` — craving for nonexistence**

The Bhāṣya defines `vibhava` here as `traidhātukī anityatā`, impermanence
belonging to the three realms, and `tṛṣṇā` as wishing directed toward that.
This is not liberation: annihilationist desire remains an afflicted relation
to the passing away of appropriated existence.

**A portion of `bhavatṛṣṇā` — craving for existence**

The `tathā` carried from VAK 5.10 also includes a particular form of craving for
existence, nourished by eternalist view. Attachment to being and desire for
non-being oppose one another in content while remaining dependent on extreme
views.

**`Vidhādayaḥ` — the series beginning with conceit-modes**

The Bhāṣya includes the ninefold comparative conceits, `asmimāna`, harmful
manifest affliction, the relevant craving for existence, and craving for
nonexistence within the view-nourished series.

**`Asmitā` — I-am conceit in this unit**

The commentary interprets the kārikā through `asmimāna`, the conceit “I am,”
nourished by satkāya-view. It should not be silently equated with every use of
Yoga's technical `asmitā` without comparative analysis.

**`Dṛṣṭipuṣṭa` — nourished by view**

A dependency relation, not mere agreement with a doctrine. The view nourishes
the secondary formation so that it can manifest. This relation is distinct
from `ālambana`, cognitive Support.

**`Bhagnapṛṣṭhatva` — having its back broken**

The Bhāṣya's metaphor for causal disablement. The dependent formation has not
necessarily completed its formal cultivation-abandonment, but its sustaining
structure has been broken.

**`Kaukṛtya` — remorse**

The relevant member is unwholesome remorse. It is cultivation-abandonable but
does not arise in an ārya because it is generated from doubt, already
abandoned through seeing.

## 8. Logical Determination

Can something still await abandonment and yet fail to arise? Take the
conceit “I am.” The Bhāṣya says that satkāya-view nourished it. Once that
view has been abandoned, the conceit has lost the strength to rise even if
its own abandonment still lies ahead.

Try extending that explanation to the last phrase. The result is the same,
but the Bhāṣya traces unwholesome remorse to doubt. The model keeps the two
dependencies separate.

```nltk-sem
continuation : By(nonexistence,cultivation)
absence : (-Arises(modes,noble) & -Arises(iam,noble) & FedBy(modes,view) & FedBy(iam,view))
final : \x.(Kind(remorse,unwholesome) & -Arises(remorse,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(By(nonexistence,cultivation) & -Arises(modes,noble) & -Arises(iam,noble) & FedBy(modes,view) & FedBy(iam,view) & Kind(remorse,unwholesome) & -Arises(remorse,noble))

# THEORY remaining
# EXPECT remaining T
Remains(iam,noble) & -Arises(iam,noble)

# THEORY dependence
# EXPECT dependence T
all x.all y.all z.((Depends(x,y) & Abandoned(y,z)) -> -Arises(x,z))

# THEORY necessary_occurrence
# EXPECT necessary_occurrence F
all x.(Remains(x,noble) -> Arises(x,noble))

# THEORY grounds
# EXPECT grounds T
Depends(iam,satkaya) & Depends(modes,satkaya) & Depends(killing,false_view) & Depends(nonexistence,annihilation) & Depends(airavana,eternalism)

# THEORY remorse
# EXPECT remorse T
Depends(remorse,doubt) & -FedBy(remorse,view)

# THEORY one_ground
# EXPECT one_ground F
all x.(Depends(remorse,x) -> (x = satkaya))
```

```nltk-valuation
airavana => airavana
annihilation => annihilation
cultivation => cultivation
doubt => doubt
eternalism => eternalism
false_view => false_view
iam => iam
killing => killing
modes => modes
noble => noble
nonexistence => nonexistence
remorse => remorse
satkaya => satkaya
unwholesome => unwholesome
view => view
By => {(nonexistence,cultivation)}
Arises => {(iam,ordinary)}
FedBy => {(modes,view), (iam,view)}
Kind => {(remorse,unwholesome)}
Remains => {(iam,noble)}
Abandoned => {(satkaya,noble), (false_view,noble), (annihilation,noble), (eternalism,noble), (doubt,noble)}
Depends => {(iam,satkaya), (modes,satkaya), (killing,false_view), (nonexistence,annihilation), (airavana,eternalism), (remorse,doubt)}
```

## 9. Interpretive Note

This verse gives the Product an internal state architecture. A determination
cannot be represented adequately by one Boolean property such as present or
absent. Its status includes its type, remaining dependencies, capacity to
execute, actual manifestation, and stage of transformation.

```text
Anuśaya
    available disposition

View-nourishment
    enabling relation for manifestation

Paryavasthāna / samudācāra
    active occurrence

Karma
    enacted consequence

Prahāṇa
    completed removal
```

The noble Subject is not defined merely by possessing a true proposition. Its
truth-seeing has altered what operations remain possible within Concrete
Existence. The Subject's achieved state is manifested as a changed field of
possible transactions.

This supplies an implementation principle of unusual precision:

```text
remove or transform a nourishing view
    → dependent operations become non-executable
without pretending
    → their full lifecycle has already been erased
```

That is a determinate result of Reason in the Product. It prevents both errors:
reporting an affliction as active merely because it remains classified as
un-abandoned, and reporting it as completely eliminated merely because its
the nourishing view has been removed.

This is Organon reconstruction. The textual basis is Vasubandhu's distinction
between cultivation-abandonable status and actual manifestation, together
with the Bhāṣya's explicit dependency graph of view-nourished formations.

## 10. OWL++ Seed

```ttl
vak:VAK_5_11 a vak:Karika ;
    rdfs:label "VAK 5.11" ;
    vak:continues vak:VAK_5_10 ;
    vak:hasTopic vak:ViewNourishedDependency,
                 vak:ManifestationDisablement .

vak:ConceitModes
    vak:nourishedBy vak:SatkayaDrsti .

vak:IAmConceit
    vak:nourishedBy vak:SatkayaDrsti .

vak:HarmfulAfflictiveOccupation
    vak:nourishedBy vak:MithyaDrsti .

vak:ThirstForNonexistence
    vak:nourishedBy vak:AnnihilationistExtremeView .

vak:PortionOfThirstForExistence
    vak:nourishedBy vak:EternalistExtremeView .

vak:UnwholesomeRemorse
    vak:generatedFrom vak:Doubt ;
    vak:hasAbandonmentMode vak:CultivationAbandonment .

vak:ManifestationDisablementRule a vak:TransformationRule ;
    vak:requires vak:UpstreamViewAbandoned,
                 vak:ManifestationDependency ;
    vak:produces vak:NotManifestableInArya ;
    vak:doesNotEntail vak:CompletedFormalAbandonment .
```

The seed represents causal disablement separately from formal abandonment and
does not infer present manifestation from the persistence of a classificatory
status.
