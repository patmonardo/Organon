# VAK_4.49 — Five Grounds of Being Experienced

## 1. Sanskrit (Devanāgarī)

```sanskrit
स्वभावसंप्रयोगाभ्यामालम्बनविपाकतः ।
संमुखीभावतश्चेति पञ्चधा वेदनीयता ॥ ४.४९ ॥
```

## 2. Sanskrit (IAST)

```iast
svabhāvasaṃprayogābhyām ālambanavipākataḥ /
saṃmukhībhāvataś ceti pañcadhā vedanīyatā // 4.49 //
```

Padapāṭha-style separation:

```iast
svabhāva-saṃprayogābhyām ālambana-vipākataḥ /
saṃmukhī-bhāvataḥ ca iti pañcadhā vedanīyatā //
```

The compound expressions expand into five grounds: intrinsic nature,
association, Support, maturation, and present manifestation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `svabhāva` | compound member | intrinsic nature; own character |
| `saṃprayogābhyām` | instrumental dual | by intrinsic nature and association |
| `ālambana` | compound member | Support relation of cognition or feeling |
| `vipākataḥ` | ablative adverbial formation | by or through maturation |
| `saṃmukhībhāvataḥ` | ablative adverbial formation | through present manifestation |
| `ca` | conjunction | and |
| `iti` | quotative particle | thus; completing the enumeration |
| `pañcadhā` | adverb | fivefold; in five ways |
| `vedanīyatā` | nominative feminine singular abstract noun | the condition of being designated “to be experienced” |

**Expansion of the five grounds**

```text
svabhāvataḥ
saṃprayogataḥ
ālambanataḥ
vipākataḥ
saṃmukhībhāvataḥ
```

**`ālambana`**

`Ālambana` is the Support relation under which a Condition (`viṣaya`)
is taken in experience. It is distinct from the Condition's own nature.

**`saṃmukhībhāva`**

This is present manifestation or being made presently actual. It must remain
distinct from continued possession of a determination, as established in VAK
4.44.

```text
# tokens: svabhāva-saṃprayogābhyām ālambana-vipākataḥ saṃmukhī-bhāvataḥ ca iti pañcadhā vedanīyatā
```

## 4. Grammar

**Five instrumental or ablative grounds**

```text
svabhāva-saṃprayogābhyām
ālambana-vipākataḥ
saṃmukhībhāvataḥ ca
```

> By intrinsic nature and association, by Support and maturation, and
> by present manifestation.

The instrumental dual expresses the first pair. The adverbial forms in
`-taḥ` express the remaining grounds.

**The governing assertion**

```text
iti
vedanīyatā
pañcadhā [bhavati]
```

> Thus the condition of being “to be experienced” is fivefold.

The five terms do not enumerate five feelings. They enumerate five relations
that license the designation `vedanīya`.

The instrumental dual carries the first pair. The next compound gives another two
modes, and *ca* adds the fifth. Keep each mode available to interpret *vedanīya*.

```nltk-fcfg
% start S
# tokens: svabhāva-saṃprayogābhyām ālambana-vipākataḥ saṃmukhī-bhāvataḥ ca iti pañcadhā vedanīyatā
S[SEM=<(?firstpair & ?secondpair & ?presence & ?number)>] -> FIRSTPAIR[SEM=?firstpair] SECONDPAIR[SEM=?secondpair] PRESENCE[SEM=?presence] NUMBER[SEM=?number]
FIRSTPAIR[SEM=<(Mode(?nature) & Mode(?association))>] -> MEANS[CASE=ins, NUM=dual, SEM=?nature, SECOND=?association]
MEANS[CASE=ins, NUM=dual, SEM=<nature>, SECOND=<association>] -> 'svabhāva-saṃprayogābhyām'
SECONDPAIR[SEM=<(Mode(?support) & Mode(?maturation))>] -> GROUNDS[FORM=adverb, SEM=?support, SECOND=?maturation]
GROUNDS[FORM=adverb, SEM=<support>, SECOND=<maturation>] -> 'ālambana-vipākataḥ'
PRESENCE[SEM=<(Mode(?manifestation))>] -> OCCURRENCE[FORM=adverb, SEM=?manifestation] AND[FORM=particle] CLOSE[FORM=particle]
OCCURRENCE[FORM=adverb, SEM=<manifestation>] -> 'saṃmukhī-bhāvataḥ'
AND[FORM=particle] -> 'ca'
CLOSE[FORM=particle] -> 'iti'
NUMBER[SEM=<(Count(?experience,?five))>] -> COUNT[FORM=adverb, SEM=?five] TOPIC[CASE=nom, NUM=sg, SEM=?experience]
COUNT[FORM=adverb, SEM=<five>] -> 'pañcadhā'
TOPIC[CASE=nom, NUM=sg, SEM=<experience>] -> 'vedanīyatā'
```

```nltk-dep
'svabhāva-saṃprayogābhyām' -> 'ālambana-vipākataḥ' | 'saṃmukhī-bhāvataḥ' | 'pañcadhā'
'saṃmukhī-bhāvataḥ' -> 'ca' | 'iti'
'pañcadhā' -> 'vedanīyatā'
```

## 5. Translation

### Literal Translation
> The condition of being “to be experienced” is fivefold: by intrinsic nature,
> association, Support, maturation, and present manifestation.

### Bhāṣya-informed study translation

> Being designated “to be experienced” is fivefold: through its own nature,
> association, Support, maturation, and present manifestation.
## 6. Philosophical Translation

> The condition of being “to be experienced” is fivefold: by intrinsic nature, association, Support, maturation, and present manifestation.

## 7. Technical Vocabulary

**1. `svabhāvavedanīyatā`**

```text
vedanā
    is vedanīya by intrinsic nature
```

Here the bearer of the designation is feeling itself.

**2. `saṃprayogavedanīyatā`**

```text
sparśa
    is vedanīya through association with feeling
```

Contact is not identical with feeling; it is conjoined with it.

**3. `ālambanavedanīyatā`**

```text
viṣaya
    is vedanīya as a Condition taken as Support by feeling
```

The Condition is what feeling takes up as Support, not feeling's intrinsic nature.
The antecedent of feminine `tām` in the e-text is uncertain; the translation
does not assign it a more specific referent.

**4. `vipākavedanīyatā`**

```text
karma
    → produces maturation
    → maturation has a feeling-character
    → karma is designated vedanīya
```

This is the precise sense governing the karmic classification.

**5. `saṃmukhībhāvavedanīyatā`**

When pleasant feeling is presently occurring, the other two feelings are
absent. One does not experience the pleasant feeling through a second feeling
standing over against it. By bringing that feeling into present manifestation,
one is said to experience it.

**The preceding bathing analogy**

The bathing comparison occurs at the end of 4.48. It prepares the
relational usage explained here but is not part of the 4.49 unit.

## 8. Logical Determination

**Typed predication**

The apparent proposition:

```text
X IS VEDANIYA
```

remains semantically incomplete until its relation is specified:

```text
VEDANIYA(X, by intrinsic nature)
VEDANIYA(X, by association)
VEDANIYA(X, by Support)
VEDANIYA(X, by maturation)
VEDANIYA(X, by present manifestation)
```

**The karmic mediation**

```text
KARMA(K)
    → PRODUCES(K, MATURATION(R))
    → CHARACTERIZED_BY(R, FEELING(F))
    → VEDANIYA_BY_MATURATION(K, F)
```

Karma, maturation, and feeling remain distinct terms within one causal
relation.

**No illicit conversion**

```text
karma is pleasant-to-be-experienced
    does not entail
karma is pleasant feeling
```

The predicate is transferred through maturation, not through identity.

**Five relations, not five lexical accidents**

The polysemy is controlled by a systematic relation in each case. The word is
not vaguely ambiguous; its determinate Meaning changes with the ground of
predication.

Try replacing contact with karma in the Bhāṣya’s examples. The word “experienced”
survives the substitution. The relation that licenses it changes.

```nltk-sem
firstpair : Mode(nature) & Mode(association)
secondpair : Mode(support) & Mode(maturation)
presence : Mode(manifestation)
number : Count(experience,five)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Mode(nature) & Mode(association)) & (Mode(support) & Mode(maturation)) & (Mode(manifestation)) & (Count(experience,five))

# THEORY five_uses
# EXPECT five_uses T
By(feeling,nature) & By(contact,association) & By(condition,support) & By(karma,maturation) & By(present_feeling,manifestation)

# THEORY same_sense
# EXPECT same_sense F
exists x.(By(contact,x) & By(karma,x))
```

```nltk-valuation
nature => nature_d
association => association_d
support => support_d
maturation => maturation_d
manifestation => manifestation_d
experience => experience_d
five => five_d
feeling => feeling_d
contact => contact_d
condition => condition_d
karma => karma_d
present_feeling => present_feeling_d
Mode => {nature_d, association_d, support_d, maturation_d, manifestation_d}
Count => {(experience_d,five_d)}
By => {(feeling_d,nature_d), (contact_d,association_d), (condition_d,support_d), (karma_d,maturation_d), (present_feeling_d,manifestation_d)}
```

## 9. Interpretive Note

**Translation note.** The assignment of examples to the five grounds and the
concluding application to karma are supplied by the Bhāṣya. The five grounds are
illustrated respectively by feeling itself, contact associated with feeling, an
Condition taken as Support through feeling, karma through its maturation,
and a feeling through present occurrence. On this basis karma is called pleasant-, painful-, or
neutral-to-be-experienced because of its maturation, not because karma itself is
feeling.

**Vasubandhu analyzes the semantic copula**

This verse directly supports the project's insistence that surface syntax
does not settle semantic determination:

```text
X is P
    may conceal
identity, association, Support relation,
causal result, or present manifestation
```

The task is not to reject predication but to recover the mediation that makes
it true.

**Source terms and project architecture**

The source grounds these designations in `svabhāva`, `saṃprayoga`,
`ālambana`, `vipāka`, and `saṃmukhībhāva`. It does not invoke Dhātu or a
feeling-Faculty; those terms should not be inserted into its conventional
analysis.

**Condition and Support in this passage**

`Ālambana-vedanīyatā viṣayāṇām` attributes this designation to
Conditions (`viṣaya`) because of their Support (`ālambana`) relation
to feeling. These are two roles in one account, not interchangeable
English names for the same Sanskrit expression.

**Present manifestation is not reflexive duplication**

The Bhāṣya avoids positing one feeling that separately experiences another.
The actualization of the feeling is itself the relevant experiential event.

This is the Organon contact. The five grounds, their examples, and the return
to karmic designation belong to the Bhāṣya.

**Former Philosophical Translation.**
> One predicate can be valid through several irreducibly different mediations.
> To say that something “is experienced” may express own-nature, association,
> object-relation, causal production, or present actuality. The surface copula
> does not reveal which relation grounds the assertion. In the karmic case,
> the predicate returns from the matured result to its cause: karma is called
> “pleasant-to-be-experienced” because it produces a maturation whose
> experiential character is pleasure.

Semantic identity must therefore not be inferred from sameness of predicate.

## 10. OWL++ Seed

```text
Class: Dharma
Class: Feeling
Class: Contact
Class: Condition
Class: Karma
Class: Maturation
Class: PresentManifestation
Class: ExperientialDesignation
Class: IntrinsicNatureMode
Class: AssociationMode
Class: SupportMode
Class: MaturationMode
Class: PresentManifestationMode

ObjectProperty: hasExperientialDesignation
ObjectProperty: designationGroundedBy
ObjectProperty: associatedWith
ObjectProperty: takesAsSupport
ObjectProperty: producesMaturation
ObjectProperty: characterizedByFeeling
ObjectProperty: presentlyManifests

Feeling SubClassOf Dharma
Contact SubClassOf Dharma
Karma SubClassOf Dharma
Maturation SubClassOf Dharma

Rule: FeelingIsVedaniyaByIntrinsicNature
    Feeling(?f)
    -> designationGroundedBy(?f, IntrinsicNatureMode)

Rule: ContactIsVedaniyaByAssociation
    Contact(?c)
    and associatedWith(?c, ?f)
    and Feeling(?f)
    -> designationGroundedBy(?c, AssociationMode)

Rule: ConditionIsVedaniyaBySupport
    Feeling(?f)
    and takesAsSupport(?f, ?c)
    and Condition(?c)
    -> designationGroundedBy(?c, SupportMode)

Rule: KarmaIsVedaniyaByMaturation
    Karma(?k)
    and producesMaturation(?k, ?r)
    and characterizedByFeeling(?r, ?f)
    -> designationGroundedBy(?k, MaturationMode)

Rule: FeelingIsVedaniyaByPresentManifestation
    Feeling(?f)
    and presentlyManifests(?f, ?t)
    -> designationGroundedBy(?f, PresentManifestationMode)

Constraint: SharedPredicateDoesNotImplySharedRelation
    same ExperientialDesignation
    may be grounded by distinct modes

Constraint: KarmaIsNotFeeling
    vipākavedanīyatā of Karma
    does not entail that Karma is Feeling

Constraint: FiveModesRemainDistinct
    IntrinsicNatureMode
    AssociationMode
    SupportMode
    MaturationMode
    and PresentManifestationMode
    are not interchangeable
```

The seed makes the mediating relation explicit rather than treating
`vedanīya` as one untyped property.
