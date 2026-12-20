# VAK_6.03 — Dharma Talk: Three Modes of Suffering and the Reality of Pleasure

## 1. Sanskrit (Devanāgarī)

```sanskrit
दुःखास्त्रिदुःखतायोगाद्यथायोगमशेषतः ।
मनापा अमनापाश्च तदन्ये चैव सास्रवाः ॥ ६.३ ॥
```

## 2. Sanskrit (IAST)

```text
duḥkhās tri-duḥkhatā-yogād yathāyogam aśeṣataḥ |
manāpā amanāpāś ca tadanye caiva sāsravāḥ || 6.3 ||
```

[6.02](VAK_6.02.md#8-logical-determination) put suffering first. The
[Bhāṣya](VAK_6.03_bhasya.md#3-continuous-translation) opens with the
difficulty. If only one kind of Feeling is painful by nature, how can
every formation with influx be called suffering?

**Textual note.** The running text [328|25–26] gives
*duḥkhāstriduḥkhatāyogād…* and *manāṣā*. The separate kārikā in
`vakobhau.txt` has *duḥkhā stridūḥkhatāyogād…* and *manāpā*.
The study follows the running text for *tri-duḥkhatā-* and the separate
verse for *manāpā*. The prose itself has *ke punar manāpāḥ* [329|03–04].

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `duḥkhāḥ` | predicate adjective, nominative plural masculine | are suffering |
| `tri-duḥkhatā-yogāt` | ablative singular compound | because of connection with the three modes of suffering |
| `yathā-yogam` | adverbial compound | according to applicability in each case |
| `aśeṣataḥ` | indeclinable adverb | without remainder, exhaustively |
| `manāpāḥ` | nominative plural masculine | agreeable or pleasing [formations] |
| `amanāpāḥ` | nominative plural masculine | disagreeable or displeasing [formations] |
| `ca` | connective particle | and |
| `tad-anye` | nominative plural masculine | those other than the preceding two |
| `ca` | second connective | and |
| `eva` | emphatic particle | indeed |
| `sāsravāḥ` | nominative plural masculine | contaminated, accompanied by influx |

```text
# tokens: duḥkhāḥ tri-duḥkhatā-yogāt yathā-yogam aśeṣataḥ manāpāḥ amanāpāḥ ca tad-anye ca eva sāsravāḥ
```

## 4. Grammar

**Why the masculine plural?** Read the first and last words together,
*duḥkhāḥ … sāsravāḥ*. The opening question supplies the missing noun,
*sarve sāsravāḥ saṃskārāḥ*, “all formations with influx.” The verse
predicates *duḥkhāḥ* of them. In the prose we also meet *duḥkhā vedanā*,
“painful Feeling,” feminine singular. The two predicates look alike on
the page. Their agreement tells us which question each answers.

| Surface | Restore | What to hear |
|---|---|---|
| *duḥkhās tri-* | *duḥkhāḥ tri-* | The final visarga becomes *s* before *t*. |
| *-yogād yathā-* | *-yogāt yathā-* | The ablative ending voices before *y*. |
| *manāpā amanāpāś ca* | *manāpāḥ amanāpāḥ ca* | The first visarga drops before the vowel. The second becomes *ś* before *c*. |
| *tadanye caiva* | *tad-anye ca eva* | *Ca* and *eva* coalesce. The prose expands *tad-anye* as *tebhyo ’nye*, “others than those.” |

**Why does *yoga* occur twice?** *Tri-duḥkhatā-yogāt* gives the ground,
“because of connection with the three modes of suffering.” The prose
resumes the feminine plural *duḥkhatāḥ* with instrumental *tābhiḥ*,
“by those [three].” *Yathā-yogam* asks which connection holds in each
case. *Aśeṣataḥ* says how far the judgment extends. No formation with
influx is left over. Read the two adverbs together before assigning the
modes.

**Where does “respectively” belong?** At [329|01] the modes are listed
as pain, formation, transformation. Pairing that list by position with
the three adjectives in the verse would assign pain to the agreeable.
Vasubandhu instead gives three explicit instrumentals [329|02–03].
Only then does he say *tisro vedanā yathākramam*, “the three Feelings,
in that order.” The order there answers the question about the agreeable,
the disagreeable and what is neither.

| Formation in the verse | Feeling that gives it its name | Instrumental giving the initial ground |
|---|---|---|
| *manāpāḥ* | *sukhā*, pleasant | *vipariṇāma-duḥkhatayā*, through transformation-suffering |
| *amanāpāḥ* | *duḥkhā*, painful | *duḥkha-duḥkhatayā*, through pain-suffering |
| *tad-anye* | *aduḥkhāsukhā*, neither painful nor pleasant | *saṃskāra-duḥkhatayā*, through formation-suffering |

The chart keeps *saṃskārāḥ* implicit. The five masculine plurals share
case, number and gender. The two occurrences of *ca* coordinate the
division. The dependency reading groups the second *ca* with *eva*
in *caiva*. *Aśeṣataḥ* quantifies over formations with influx. Within that
scope *yathā-yogam* asks for an applicable mode for each formation.

```nltk-fcfg
% start S
# tokens: duḥkhāḥ tri-duḥkhatā-yogāt yathā-yogam aśeṣataḥ manāpāḥ amanāpāḥ ca tad-anye ca eva sāsravāḥ
S[SEM=<?all(?scope,\x.(?kinds(x) & ?pred(x) & ?grounds(x)))>] -> PRED[CASE=nom,NUM=?n,GEN=?g,SEM=?pred] GROUND[SEM=?grounds] TOTAL[SEM=?all] GROUP[CASE=nom,NUM=?n,GEN=?g,SEM=?kinds] SCOPE[CASE=nom,NUM=?n,GEN=?g,SEM=?scope]
GROUND[SEM=<?each(?link)>] -> LINK[CASE=abl,NUM=sg,SEM=?link] EACH[FORM=adv,SEM=?each]
GROUP[CASE=?c,NUM=?n,GEN=?g,SEM=<\x.(?a(x) | ?b(x) | ?other(x))>] -> FIRST[CASE=?c,NUM=?n,GEN=?g,SEM=?a] SECOND[CASE=?c,NUM=?n,GEN=?g,SEM=?b] AND OTHER[CASE=?c,NUM=?n,GEN=?g,SEM=?other] AND EMPH
PRED[CASE=nom,NUM=pl,GEN=m,SEM=<\x.UnderTruth(x)>] -> 'duḥkhāḥ'
LINK[CASE=abl,NUM=sg,SEM=<\x y.(Mode(y) & Bears(x,y))>] -> 'tri-duḥkhatā-yogāt'
EACH[FORM=adv,SEM=<\R x.exists y.(Applies(x,y) & R(x,y))>] -> 'yathā-yogam'
TOTAL[SEM=<\P Q.all x.(P(x) -> Q(x))>] -> 'aśeṣataḥ'
FIRST[CASE=nom,NUM=pl,GEN=m,SEM=<\x.Agreeable(x)>] -> 'manāpāḥ'
SECOND[CASE=nom,NUM=pl,GEN=m,SEM=<\x.Disagreeable(x)>] -> 'amanāpāḥ'
AND -> 'ca'
OTHER[CASE=nom,NUM=pl,GEN=m,SEM=<\x.Other(x)>] -> 'tad-anye'
EMPH -> 'eva'
SCOPE[CASE=nom,NUM=pl,GEN=m,SEM=<\x.WithInflux(x)>] -> 'sāsravāḥ'
```

```nltk-dep
'duḥkhāḥ' -> 'tri-duḥkhatā-yogāt' | 'aśeṣataḥ' | 'sāsravāḥ'
'tri-duḥkhatā-yogāt' -> 'yathā-yogam'
'sāsravāḥ' -> 'manāpāḥ' | 'amanāpāḥ' | 'tad-anye'
'amanāpāḥ' -> 'ca'
'tad-anye' -> 'eva'
'eva' -> 'ca'
```

## 5. Translation

### Literal Translation

> The agreeable, the disagreeable and those other than these, all with
> influx, are suffering without exception, through connection with the
> three modes of suffering as each applies.

### Bhāṣya-informed study translation

> All formations with influx, whether agreeable, disagreeable or
> neither, are suffering without exception. Each bears one or more
> of the three modes of suffering, as applicable.

## 6. Philosophical Translation

> What must I see in pleasure if I am to become free of attachment
> to it? I must recognize both its genuine agreeableness and the
> conditions under which it arises, lasts and changes. The pleasure
> that invites savoring is the very pleasure in which I can discern
> adversity. Dispassion becomes intelligible once I can see both.

In this Organon reading the practical force of the first Truth appears
in the instruction to see. The distinction between a Feeling and the
aspect under which it is seen makes that instruction possible.

## 7. Technical Vocabulary

**`Sāsrava-saṃskāra` — contaminated formation**

The entire field classified as duḥkha in this verse. The qualification
`sāsrava` is indispensable: the Bhāṣya rejects the inference that the Path
must be duḥkha merely because the Path too is conditioned.

**`Tri-duḥkhatā` — the three modes of suffering**

```text
duḥkha-duḥkhatā
    suffering as painful experience

vipariṇāma-duḥkhatā
    suffering through transformation

saṃskāra-duḥkhatā
    suffering through conditioned formation
```

These modes explain how the full contaminated field belongs to duḥkha-satya
without making every experience phenomenally painful.

**`Duḥkha-duḥkhatā` — suffering as suffering**

The intrinsic painfulness of disagreeable feeling and the formations that
produce it. This is the gross mode ordinary cognition most readily detects.

**`Vipariṇāma-duḥkhatā` — suffering through transformation**

The adversity disclosed in agreeable experience because it changes, cannot be
securely maintained, and can become the basis of heedlessness and attachment.
Its application does not require denying the present pleasantness of pleasure.

**`Saṃskāra-duḥkhatā` — suffering through conditioned formation**

The deepest and most comprehensive mode. Although the initial distribution
associates it especially with the neither-agreeable-nor-disagreeable remainder,
the Bhāṣya states that formations generally are duḥkha through this structural
mode. In the present context, its universal target is the contaminated field.

**`Manāpa` and `amanāpa` — agreeable and disagreeable**

These preserve ordinary affective determinations. The verse does not simply
rename the agreeable as disagreeable. It places both within a truth whose range
is governed by contamination and the three duḥkhatās.

**`Yathāyogam` — according to applicability**

The distributive control. It prevents an undifferentiated assertion that every
formation bears all three modes identically.

**`Aśeṣataḥ` — without remainder**

The extensional control. Every contaminated formation is included, even when
its immediate affective character does not announce itself as pain.

**`Pratikūla` — adverse or contrary**

The Bhāṣya's decisive definition: `pratikūlaṃ hi duḥkham`, suffering is what
is adverse. Because the arising of the Path brings about the exhaustion of all
suffering, it is not adverse to noble persons and is not classified under
duḥkha-satya merely because it is conditioned.

**`Svalakṣaṇa` — own characteristic**

The Abhidharmika defense of genuine pleasure rests here. Pleasant feeling is
pleasant by its own characteristic. Noble seeing does not erase this local
determination; it apprehends the same feeling under another relevant aspect.

**`Paryāya` — mode or aspect**

The relation under which the same pleasant feeling is understood as duḥkha:
it is impermanent, difficult to maintain, transformable, and liable to support
attachment.

**`Anitya-ākāra` and `duḥkha-ākāra` — aspects of impermanence and suffering**

The first apprehends arising and passing away. The second apprehends adversity.
Impermanence mediates the disclosure of adversity without converting the
pleasant feeling's own characteristic into intrinsic pain.

**`Vairāgya` — dispassion**

The practical result of seeing contaminated pleasure under duḥkha. This
redetermination is taught because it conduces to liberation rather than
enjoyment and attachment.

## 8. Logical Determination

**What would falsify “without remainder”?** Take a pleasant Feeling
while it is still pleasant. If suffering meant only pain by nature,
that one case would defeat the verse. The [Dharma
Talk](VAK_6.03_bhasya.md#4-movement-of-the-commentary) spends most of
its length establishing that this is a genuine case of pleasure.

**What work does *tu* do?** At [329|11] *asādhāraṇatvāt* explains
why transformation and pain were singled out. Each distinguishes its
class. Now separate *sarve tu saṃskārāḥ …*. The very formations already
accounted for through transformation or pain also bear formation-suffering.
Read back from this sentence to *yathā-yogam*. An applicable ground
suffices for each case. Several grounds can hold of the same case.
The hair on the palm and in the eye makes a further distinction. Who
discerns the adversity of conditioned formation is a different question
from which formations bear it.

**Does this include the Path?** The objection *saṃskṛtatvāt*, “because
it is conditioned,” changes the subject of the universal claim. It
drops *sāsravāḥ*. The reply gives the criterion *pratikūlaṃ hi duḥkham*,
“suffering is what is adverse.” The arising of the Path brings about the
exhaustion of suffering [329|18–21]. When the noble see cessation as
peace, what ceases is precisely what they saw as suffering. The Path
itself would be the wrong object of that cessation.

**Does pleasure count as suffering because it causes pain?** That
answer would put the judgment under *samudayākāra*, the aspect of
origin [330|04–07]. Recall [6.02](VAK_6.02.md#8-logical-determination).
The question here concerns the first Truth. Arising and passing away
are discerned under the aspect of impermanence. Adversity is discerned
under the aspect of suffering. The verb *ākarṣati* says that seeing
the former draws forth the latter [330|09–10].

**What survives the objection that pleasure is unreal?** At [331|15]
*ubhayam tasyām asti* means “both are present in it.” Feminine singular
*tasyām* holds one Feeling fixed. The paired expressions *svabhāvataḥ*
and *paryāyataḥ* change the respect in which we judge it. Pleasure is
agreeable by nature and vulnerable to transformation. The error is to
take it as *ekānta-sukhā*, pleasant without qualification [331|23–24].

Now keep that same subject through *sā … dṛśyamānā … kalpate*.
The feminine participle agrees with *sā*. The adverbs *sukhataḥ*
and *duḥkhataḥ* specify how the Feeling is seen, as pleasant or as
suffering. The two datives *bandhāya* and *mokṣāya* give the practical directions. The
ablatives *tad-āsvādanāt* and *tad-vairāgyāt* tell us why. Savoring it
conduces to bondage. Dispassion toward it conduces to release. The
injunction concerns how to see an actual pleasure [331|16–19].

**How to read the tests.** The six examples with influx are three
Feelings and three formations named after the Feelings they occasion.
*Applies* records the initial assignments. *Bears* records all the
grounds affirmed here. The verse requires an applicable ground for
every case. The prose supplies the assignments and the shared ground.
The Path tests the limit of the quantifier.

The last two tests use a schematic example from [332|15–20]. Hold the
Condition (*viṣaya*) fixed and vary the state of the Basis (*āśraya*).
A change of effect then gives no reason to deny the pleasure experienced
in the first state. These are finite checks on the reading. The chart
derives only the first theory.

```nltk-sem
division : \x.(Agreeable(x) | Disagreeable(x) | Other(x))
applicability : \x.exists y.(Applies(x,y) & (Mode(y) & Bears(x,y)))
scope : \P Q.all x.(P(x) -> Q(x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
all x.(WithInflux(x) -> ((Agreeable(x) | Disagreeable(x) | Other(x)) & UnderTruth(x) & exists y.(Applies(x,y) & (Mode(y) & Bears(x,y)))))

# THEORY assignments
# EXPECT assignments T
all x.(Agreeable(x) <-> Applies(x,change))
all x.(Disagreeable(x) <-> Applies(x,painfulness))
all x.(Other(x) <-> Applies(x,formation))

# THEORY shared_ground
# EXPECT shared_ground T
all x.(WithInflux(x) -> Bears(x,formation))

# THEORY neutral_only
# EXPECT neutral_only F
all x.(Bears(x,formation) -> Other(x))

# THEORY all_modes
# EXPECT all_modes F
all x y.((WithInflux(x) & Mode(y)) -> Bears(x,y))

# THEORY path
# EXPECT path T
Conditioned(path) & -WithInflux(path) & EndsSuffering(path) & -AdverseToNoble(path) & -UnderTruth(path)

# THEORY conditioned_only
# EXPECT conditioned_only F
all x.(Conditioned(x) -> UnderTruth(x))

# THEORY intrinsic_pain
# EXPECT intrinsic_pain F
all x.((Feeling(x) & UnderTruth(x)) -> Own(x,painful))

# THEORY both
# EXPECT both T
Feeling(pleasure) & Own(pleasure,pleasant) & -Own(pleasure,painful) & Bears(pleasure,change) & UnderTruth(pleasure)

# THEORY two_directions
# EXPECT two_directions T
Conduces(pleasure,savoring,bondage) & Conduces(pleasure,dispassion,release)

# THEORY basis
# EXPECT basis T
Effect(condition,firstbasis,pleasure) & Effect(condition,secondbasis,pain) & -(firstbasis = secondbasis)
all x y.(Effect(x,y,pleasure) -> -Effect(x,y,pain))

# THEORY condition_alone
# EXPECT condition_alone F
all x.((exists y.Effect(x,y,pleasure)) -> -(exists z.Effect(x,z,pain)))
```

```nltk-valuation
pleasure => pleasure
pain => pain
pleasant => pleasant
painful => painful
change => change
painfulness => painfulness
formation => formation
path => path
savoring => savoring
dispassion => dispassion
bondage => bondage
release => release
condition => condition
firstbasis => firstbasis
secondbasis => secondbasis
Feeling => {pleasure, pain, neutral}
Own => {(pleasure,pleasant), (pain,painful), (neutral,neither)}
Agreeable => {pleasure, pleasantcause}
Disagreeable => {pain, painfulcause}
Other => {neutral, neutralcause}
WithInflux => {pleasure, pain, neutral, pleasantcause, painfulcause, neutralcause}
Conditioned => {pleasure, pain, neutral, pleasantcause, painfulcause, neutralcause, path}
UnderTruth => {pleasure, pain, neutral, pleasantcause, painfulcause, neutralcause}
Mode => {change, painfulness, formation}
Applies => {(pleasure,change), (pleasantcause,change), (pain,painfulness), (painfulcause,painfulness), (neutral,formation), (neutralcause,formation)}
Bears => {(pleasure,change), (pleasantcause,change), (pain,painfulness), (painfulcause,painfulness), (neutral,formation), (neutralcause,formation), (pleasure,formation), (pleasantcause,formation), (pain,formation), (painfulcause,formation)}
EndsSuffering => {path}
AdverseToNoble => {pleasure, pain, neutral, pleasantcause, painfulcause, neutralcause}
Conduces => {(pleasure,savoring,bondage), (pleasure,dispassion,release)}
Effect => {(condition,firstbasis,pleasure), (condition,secondbasis,pain)}
```

## 9. Interpretive Note

**The threefold map is not an exclusive partition.** Pain and pleasure have
distinctive suffering-modes, while formation-suffering supplies the universal
depth of the contaminated field. The Bhāṣya explicitly prevents us from
restricting `saṃskāra-duḥkhatā` to neutral feeling alone.

**Pleasure is not secretly pain.** Vasubandhu presents and rejects the thesis
that pleasant feeling does not really exist. The Abhidharmika conclusion is
explicit: pleasure exists and is pleasant by `svalakṣaṇa`.

**One content receives two non-contradictory determinations.** Pleasure is
pleasant intrinsically and duḥkha under transformation, impermanence, and
contamination. These predicates answer different relational questions; their
coexistence is not equivocation or contradiction.

**The Path is conditioned but not duḥkha-satya.** Conditionedness alone is not
the sufficient criterion. The Path is directed toward the exhaustion of
suffering and therefore is not adverse to the noble ones. This distinction
keeps the liberating mediation from being swallowed by the field it negates.

**Noble seeing is finer discrimination.** The hair-in-the-eye analogy does not
mean that noble persons merely feel more gross pain. It indicates their exact
apprehension of structural adversity even at the summit of conditioned
existence.

**Organon interpretation.** VAK 6.03 gives a concrete case of the Ideal Copula
as Practical Meaning. This is an Organon reconstruction, not terminology
attributed to Vasubandhu:

```text
immediate determination
    pleasure is genuinely pleasant

reflective relation
    pleasure is impermanent, transformable, and contaminated

systematic determination
    pleasure belongs to duḥkha-satya

practical consequence
    enjoyment can become dispassion
    bondage can give way to liberation
```

Meaning here is not a replacement label inserted between a datum and its
knowledge. It is the determinate relation under which the same content acquires
a different practical consequence. The Path-power opened in 6.01 now becomes
visible in a specific operation: adequate seeing changes what pleasure does
without falsifying what pleasure immediately is.

## 10. OWL++ Seed

```text
Class: Dharma
Class: ConditionedDharma
Class: SasravaFormation
    SubClassOf: ConditionedDharma
Class: PathDharma
    SubClassOf: ConditionedDharma
Class: DuhkhaSatyaObject
Class: AgreeableFormation
    SubClassOf: SasravaFormation
Class: DisagreeableFormation
    SubClassOf: SasravaFormation
Class: OtherSasravaFormation
    SubClassOf: SasravaFormation
Class: Duhkhata
Class: DuhkhaDuhkhata
    SubClassOf: Duhkhata
Class: ViparinamaDuhkhata
    SubClassOf: Duhkhata
Class: SamskaraDuhkhata
    SubClassOf: Duhkhata
Class: PracticalApprehension

ObjectProperty: bearsDuhkhata
    Domain: SasravaFormation
    Range: Duhkhata

ObjectProperty: hasOwnCharacteristic
    Domain: Dharma
    Range: DharmaCharacteristic

ObjectProperty: apprehendsUnderAspect
    Domain: PracticalApprehension
    Range: DharmaAspect

ObjectProperty: conducesTo
    Domain: PracticalApprehension
    Range: PathConsequence

Axiom: SasravaFormation SubClassOf DuhkhaSatyaObject
Axiom: SasravaFormation SubClassOf bearsDuhkhata some SamskaraDuhkhata
Axiom: AgreeableFormation SubClassOf bearsDuhkhata some ViparinamaDuhkhata
Axiom: DisagreeableFormation SubClassOf bearsDuhkhata some DuhkhaDuhkhata

Constraint: AgreeableFormation
    preserves hasOwnCharacteristic Pleasantness

Constraint: ConditionedDharma
    doesNotEntail membershipIn DuhkhaSatyaObject

Assertion: PathDharma bringsAbout ExhaustionOfAllDuhkha
Assertion: PleasureAsEnjoyable conducesTo Bondage
Assertion: PleasureUnderImpermanenceAndTransformation conducesTo Dispassion
Assertion: Dispassion conducesTo Liberation

View: LiberativeRedeterminationOfPleasure
    Preserves: OwnCharacteristic, ImmediateAffectiveQuality,
               ContaminationStatus, TransformationAspect,
               PracticalApprehension, ResultingConsequence,
               SourceProvenance
```

The seed preserves pleasure's immediate characteristic while representing its
systematic inclusion under duḥkha-satya. It also prevents the conditioned Path
from being inferred to be suffering merely from its conditioned status.
