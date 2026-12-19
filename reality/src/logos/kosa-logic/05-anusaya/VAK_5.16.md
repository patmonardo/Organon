# VAK_5.16 — Why Five Afflictions Do Not Take the Uncontaminated

## 1. Sanskrit (Devanāgarī)

```sanskrit
न रागस्तस्य वर्ज्यत्वान्न द्वेषोऽनपकारतः ।
न मानो न परामर्शौ शान्तशुद्ध्यग्रभावतः ॥ ५.१६ ॥
```

## 2. Sanskrit (IAST)

```text
na rāgas tasya varjyatvān na dveṣo 'napakārataḥ |
na māno na parāmarśau śānta-śuddhy-agrabhāvataḥ || 5.16 ||
```

The verse explains why attachment, hostility, conceit, and the two
overvaluations cannot take the uncontaminated cessation and path as their
Supports.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `na` | negative particle | not |
| `rāgaḥ` | nominative singular masculine | attachment, passion |
| `tasya` | genitive singular pronoun | with respect to it; of it |
| `varjyatvāt` | ablative singular abstract noun | because of being relinquishable |
| `dveṣaḥ` | nominative singular masculine | hostility, here glossed by *pratigha* |
| `anapakārataḥ` | ablative singular | because there is no injury or harm |
| `mānaḥ` | nominative singular masculine | conceit, self-elevation |
| `parāmarśau` | nominative dual masculine | the two overvaluations |
| `śānta-śuddhi-agra-bhāvataḥ` | ablative compound | because of being peaceful, pure, and supreme |

Padaccheda: `na | rāgaḥ | tasya | varjyatvāt | na | dveṣaḥ |
anapakārataḥ | na | mānaḥ | na | parāmarśau |
śānta-śuddhi-agra-bhāvataḥ`. The Bhāṣya resolves `tasya` as
attachment itself and distributes the final three grounds across
conceit and the two overvaluations.

The dual `parāmarśau` denotes `dṛṣṭiparāmarśa` and
`śīlavrataparāmarśa`. The repeated ablatives give reasons for the exclusions,
but the Bhāṣya is required to distribute peace, purity, and supremacy across
conceit and the two overvaluations.

```text
# tokens: na rāgaḥ tasya varjyatvāt na dveṣaḥ anapakārataḥ na mānaḥ na parāmarśau śānta-śuddhi-agra-bhāvataḥ
```

## 4. Grammar

What does each *na* deny? Supply “takes an uncontaminated Support” from the
question in the Bhāṣya. The genitive *tasya* points back to attachment. It
is attachment itself that one must relinquish.

Four negatives exclude five afflictions. The last governs a dual,
*parāmarśau*. Read the three members of *śānta-śuddhy-agrabhāvataḥ*
distributively with the help of the prose. Peace answers conceit, genuine
purity answers overvaluation of discipline and observance, and supremacy
answers overvaluation of views.

```nltk-fcfg
% start S
# tokens: na rāgaḥ tasya varjyatvāt na dveṣaḥ anapakārataḥ na mānaḥ na parāmarśau śānta-śuddhi-agra-bhāvataḥ
S[SEM=<(?a & ?h & ?g)>] -> FIRST[SEM=?a] SECOND[SEM=?h] LAST[SEM=?g]
FIRST[SEM=<(-Takes(?a,pure) & Reason(?a,?b))>] -> NEG ATT[NUM=?n,SEM=?a] ITS[CASE=gen,NUM=?n] WHY[CASE=abl,SEM=?b]
SECOND[SEM=<(-Takes(?a,pure) & Reason(?a,?b))>] -> NEG HOST[NUM=sg,SEM=?a] GROUND[SEM=?b]
LAST[SEM=<(-Takes(?a,pure) & -Takes(?b,pure) & ?r)>] -> NEG PRIDE[NUM=sg,SEM=?a] NEG PAIR[NUM=du,SEM=?b] THREE[SEM=?r]
NEG -> 'na'
ATT[NUM=sg,SEM=<attachment>] -> 'rāgaḥ'
ITS[CASE=gen,NUM=sg] -> 'tasya'
WHY[CASE=abl,SEM=<relinquishment>] -> 'varjyatvāt'
HOST[NUM=sg,SEM=<hostility>] -> 'dveṣaḥ'
GROUND[SEM=<harmlessness>] -> 'anapakārataḥ'
PRIDE[NUM=sg,SEM=<conceit>] -> 'mānaḥ'
PAIR[NUM=du,SEM=<overvaluations>] -> 'parāmarśau'
THREE[SEM=<(Reason(conceit,peace) & Reason(observance,purity) & Reason(overviews,supremacy))>] -> 'śānta-śuddhi-agra-bhāvataḥ'
```

```nltk-dep
'rāgaḥ' -> 'na' | 'varjyatvāt' | 'dveṣaḥ' | 'mānaḥ'
'varjyatvāt' -> 'tasya'
'dveṣaḥ' -> 'na' | 'anapakārataḥ'
'mānaḥ' -> 'na' | 'parāmarśau' | 'śānta-śuddhi-agra-bhāvataḥ'
'parāmarśau' -> 'na'
```

## 5. Translation

### Literal Translation

> Neither attachment, because it is to be relinquished, nor hostility, because
> there is no injury, nor conceit nor the two overvaluations, because of
> peace, purity and supremacy.

### Bhāṣya-informed study translation

> Attachment cannot take cessation or the Path as Support, since attachment
> must be relinquished. Neither can hostility, since they do no harm. Conceit
> and the two overvaluations are excluded because cessation and the Path are
> peaceful, genuinely pure and supreme.

## 6. Philosophical Translation

> An affliction is possible only where its characteristic relation can be
> enacted. Cessation and path may be denied, doubted, or left unknown, but they
> cannot sustain every defective relation. They provide no injury for
> hostility, no disturbance for self-elevation, no false purity for the
> overvaluation of observances, and no inferior content to be falsely elevated
> as supreme. A truthful predicate applied to an adequate object is not
> transformed into error merely because the same word can occur in an
> afflicted judgment.

The governing principle is:

```text
affliction-form
    requires a determinate Support character

Support lacks that character
    → the affliction-form is structurally inadmissible
```

This is a semantics of relations, not a blacklist of predicates.

## 7. Technical Vocabulary

**`Rāga` and `kuśaladharmacchanda`**

The Bhāṣya distinguishes afflicted attachment from wholesome aspiration toward
a wholesome dharma. Therefore a positive orientation toward liberation is not
automatically attachment. The mode of relation determines the classification.

**`Varjanīya` — to be relinquished**

Attachment is relinquishable. If an alleged attachment toward an
uncontaminated dharma had the character of wholesome aspiration, it would no
longer be the `rāga` that the path abandons.

**`Dveṣa / pratigha` — hostility**

The verse uses `dveṣa`; the Bhāṣya explains through `pratigha`. Its required
Support character is an `apakāravastu`, something represented as injurious.
Cessation and path do not possess that character.

**`Māna / unnati` — conceit as self-elevation**

Conceit requires an elevation of the appropriated self. The peaceful character
of cessation and path does not provide the appropriate Support for this
operation.

**`Śīlavrataparāmarśa` — overvaluation of discipline and observance**

Its purity-grasp falsely assigns purity or liberative efficacy. Since
cessation and path are `bhūtārthaśuddha`, genuinely pure in their determination,
truthfully recognizing that purity is not this affliction.

**`Dṛṣṭiparāmarśa` — overvaluation of views**

The Bhāṣya defines its relevant operation as taking what is inferior to be
supreme. Since cessation and path are genuinely supreme, predicating supremacy
of them does not instantiate the erroneous relation.

**`Śānta`, `śuddha`, `agra` — peaceful, pure, supreme**

These are positive determinations of cessation and path. Their truth is
what blocks specific afflicted relations; they are not merely honorific
labels.

## 8. Logical Determination

Someone judges the Path supreme. Does that alone establish overvaluation of
views? Recall [5.07](VAK_5.07.md#4-grammar). The error consists in taking
something inferior as supreme. The Path really is supreme. The model gives
the same predicate to the Path and to an inferior view. Only the second
judgment meets the definition of overvaluation.

The argument about attachment turns on a different distinction. If it could
take the uncontaminated as Support, why relinquish it any more than one
would relinquish aspiration for a wholesome dharma?

```nltk-sem
first : (-Takes(attachment,pure) & Reason(attachment,relinquishment))
second : (-Takes(hostility,pure) & Reason(hostility,harmlessness))
last : (-Takes(conceit,pure) & -Takes(overvaluations,pure) & Reason(conceit,peace) & Reason(observance,purity) & Reason(overviews,supremacy))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(-Takes(attachment,pure) & Reason(attachment,relinquishment) & -Takes(hostility,pure) & Reason(hostility,harmlessness) & -Takes(conceit,pure) & -Takes(overvaluations,pure) & Reason(conceit,peace) & Reason(observance,purity) & Reason(overviews,supremacy))

# THEORY two
# EXPECT two T
all x.(Member(x,overvaluations) <-> ((x = observance) | (x = overviews)))

# THEORY exclusion
# EXPECT exclusion T
all x.(Member(x,overvaluations) -> -Takes(x,pure))

# THEORY criterion
# EXPECT criterion T
all x.(Overvalued(x) <-> (Inferior(x) & CalledSupreme(x)))

# THEORY word_alone
# EXPECT word_alone F
all x.(CalledSupreme(x) -> Overvalued(x))

# THEORY aspiration
# EXPECT aspiration F
all x.(Aspires(x) -> ToRelinquish(x))
```

```nltk-valuation
attachment => attachment
conceit => conceit
harmlessness => harmlessness
hostility => hostility
observance => observance
overvaluations => overvaluations
overviews => overviews
peace => peace
pure => pure
purity => purity
relinquishment => relinquishment
supremacy => supremacy
Reason => {(attachment,relinquishment), (hostility,harmlessness), (conceit,peace), (observance,purity), (overviews,supremacy)}
Takes => {(doubt,pure)}
Member => {(observance,overvaluations), (overviews,overvaluations)}
Overvalued => {inferior_view}
Inferior => {inferior_view}
CalledSupreme => {inferior_view, path}
Aspires => {wholesome_desire}
ToRelinquish => {attachment}
```

## 9. Interpretive Note

VAK 5.16 shows the higher Objectivity of Mārga operating as a norm, not merely
appearing as a content. Path and cessation determine which relations are
possible toward them because their objective characters—peace, actual purity,
and supremacy—are already determinate. Objectivity therefore constrains the
Subject's transaction; it is not whatever the Subject happens to predicate.

This makes the unity of Theory and Path-bhūmi exact:

```text
Theory
    determines what cessation and path truly are

Path-bhūmi
    gives that determination achieved actuality

Objective adequacy
    distinguishes a true relation from an afflicted imitation
```

All four terms operate within this Path Objectivity:

```text
hetu
    the actual object-character that grounds or excludes a relation

phala
    the cognition and practical orientation produced through that relation

āśraya
    the achieved Path-level in which wholesome orientation can operate

ālambana
    cessation and path as the objectively determined truth-field
```

Thus `ālambana` is not passive material onto which any predicate may be
projected. Its own determination enters into the possibility of the relation.
Nor is `āśraya` a neutral container: at the higher Path-level it is the
achieved basis capable of `kuśaladharmacchanda` rather than `rāga`. The actual
object-character functions as `hetu`; the resulting adequate or inadequate
cognition is `phala`.

This corrects a merely subjective psychology of affliction. Error is neither
a free-floating state inside the Subject nor a stain located in the Object.
It is the concrete failure of their determinate relation. Conversely, truthful
recognition of purity and supremacy is not overvaluation because the objective
truth answers to the predicate.

The higher Objectivity of Mārga therefore judges and transforms the relation
from within. It preserves positive aspiration while abandoning attachment,
true valuation while abandoning overvaluation, and determinate elevation into
the Path while abandoning self-elevation.

This is Organon reconstruction. Its textual ground is the Bhāṣya's
object-specific compatibility arguments and its explicit distinction between
afflicted attachment and wholesome aspiration.

## 10. OWL++ Seed

```ttl
vak:VAK_5_16 a vak:Karika ;
    rdfs:label "VAK 5.16" ;
    vak:continues vak:VAK_5_15 ;
    vak:hasTopic vak:SupportRelationCompatibility,
                 vak:PathObjectivityNorm .

vak:WholesomeAspiration
    owl:distinctFrom vak:Attachment ;
    vak:hasSupport vak:WholesomeDharma .

vak:Resistance
    vak:requiresSupportCharacter vak:Injury .

vak:DisciplineOvervaluation
    vak:requiresRelation vak:FalsePurityAttribution .

vak:ViewOvervaluation
    vak:requiresRelation vak:InferiorTakenAsSupreme .

vak:CessationAndPath
    a vak:UncontaminatedSupport ;
    vak:hasCharacter vak:Peaceful,
                     vak:GenuinelyPure,
                     vak:GenuinelySupreme ;
    vak:lacksSupportCharacter vak:Injury .

vak:PathObjectivityCompatibilityRule a vak:RelationConstraint ;
    vak:evaluates vak:SupportCharacter,
                  vak:PredicateContent,
                  vak:RelationType ;
    vak:excludes vak:IncompatibleAfflictedRelation .

vak:PathObjectivity
    vak:articulates vak:HetuFunction,
                    vak:PhalaFunction,
                    vak:AsrayaFunction,
                    vak:AlambanaFunction .
```

The seed represents affliction as a typed relation with Support conditions. It
does not infer error from a predicate without testing its correspondence to
the Support and its mode of operation.
