# VAK_4.103 — Exceptional Relations in Immediate-Result Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
उपकारिगुणक्षेत्रनिराकृतिविपादनात् ।
व्यञ्जनान्तरितोऽपि स्यान्माता यच्छोणितोद्भवः ॥ ४.१०३ ॥
```

## 2. Sanskrit (IAST)

```iast
upakāriguṇakṣetranirākṛtivipādanāt /
vyañjanāntarito 'pi syān mātā yacchoṇitodbhavaḥ // 4.103 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `upakāri` | compound member from `upakārin` | benefactor; the Bhāṣya applies it to parents |
| `guṇa-kṣetra` | compound member | field of qualities; the Bhāṣya applies it to an arhat |
| `nirākṛti` | compound member from `nir-ā-√kṛ` | repudiation; glossed as abandonment |
| `vipādanāt` | ablative singular action noun | because of destruction or killing |
| `vyañjana-antaritaḥ` | nominative masculine singular | even with a changed sexual characteristic |
| `api` | concessive particle | even |
| `syāt` | third-person singular optative of `√as` | may be, would remain |
| `mātā` | nominative feminine singular | mother |
| `yat-śoṇita-udbhavaḥ` | relative compound, nominative masculine singular | a living being whose arising is from whose maternal blood |

The first compound compresses two relations that the Bhāṣya distinguishes:
repudiation of a benefactor and destruction of a field of qualities.

```text
# tokens: upakāri-guṇa-kṣetra-nirākṛti-vipādanāt vyañjana-antaritaḥ api syāt mātā yat-śoṇita-udbhavaḥ
```

## 4. Grammar

The long ablative answers “on what ground?” Pair the benefactor with repudiation
and the field of qualities with destruction. The optative *syāt* allows the
parental relation to persist through a change. The last compound gives the text’s
criterion for identifying the mother.

```nltk-fcfg
% start S
# tokens: upakāri-guṇa-kṣetra-nirākṛti-vipādanāt vyañjana-antaritaḥ api syāt mātā yat-śoṇita-udbhavaḥ
S[SEM=<(?grounds & ?change & ?origin)>] -> GROUNDS[SEM=?grounds] CHANGE[SEM=?change] ORIGIN[SEM=?origin]
GROUNDS[SEM=<(Ground(?benefactor,?repudiation) & Ground(?field,?destruction))>] -> REASONS[CASE=abl, NUM=sg, SEM=?benefactor, SECOND=?field, THIRD=?repudiation, FOURTH=?destruction]
REASONS[CASE=abl, NUM=sg, SEM=<benefactor>, SECOND=<field>, THIRD=<repudiation>, FOURTH=<destruction>] -> 'upakāri-guṇa-kṣetra-nirākṛti-vipādanāt'
CHANGE[SEM=<(MayRemainParent(?changed))>] -> CHANGED[CASE=nom, NUM=sg, SEM=?changed] EVEN[FORM=particle] POSSIBLE[FORM=optative]
CHANGED[CASE=nom, NUM=sg, SEM=<changed>] -> 'vyañjana-antaritaḥ'
EVEN[FORM=particle] -> 'api'
POSSIBLE[FORM=optative] -> 'syāt'
ORIGIN[SEM=<(Criterion(?mother,?maternal_blood))>] -> MOTHER[CASE=nom, NUM=sg, SEM=?mother] FROM[CASE=nom, NUM=sg, SEM=?maternal_blood]
MOTHER[CASE=nom, NUM=sg, SEM=<mother>] -> 'mātā'
FROM[CASE=nom, NUM=sg, SEM=<maternal_blood>] -> 'yat-śoṇita-udbhavaḥ'
```

```nltk-dep
'syāt' -> 'vyañjana-antaritaḥ' | 'api'
'upakāri-guṇa-kṣetra-nirākṛti-vipādanāt' -> 'syāt' | 'yat-śoṇita-udbhavaḥ'
'yat-śoṇita-udbhavaḥ' -> 'mātā'
```

## 5. Translation

### Literal Translation
> Because of repudiating a benefactor and destroying a field of qualities.
> Even with a change in sexual characteristic, parentage may remain; the
> mother is the one from whose maternal blood the living being arose.

### Bhāṣya-informed study translation

> These are *ānantarya* actions because they repudiate benefactors or destroy
> a field of qualities. Even when a parent's sexual characteristic has changed,
> the parental relation can remain: the mother is the one from whose blood the
> living being arose.

## 6. Philosophical Translation

> Because of repudiating a benefactor and destroying a field of qualities. Even with a change in sexual characteristic, parentage may remain; the mother is the one from whose maternal blood the living being arose.

## 7. Technical Vocabulary

- **`Upakārin`** — benefactor. The Bhāṣya grounds the parents' role in the
  agent's embodied existence arising through them.
- **`Nirākṛti`** — repudiation; the Bhāṣya glosses it as `parityāga`,
  abandonment.
- **`Guṇakṣetra`** — field of qualities; here the arhat.
- **`Vyañjana`** — sexual characteristic in the Bhāṣya's historical
  categories. The study does not map this classification onto present
  medical or social taxonomies.
- **`Śoṇita`** — blood, used in the Bhāṣya's ancient embryological
  account of technical maternity.
- **`Ānantarya`** — the immediate-result classification discussed in this
  passage; render the associated *karman* as action, not as an automatic
  moral reward or result.
- **`Āśraya`** — Basis: the particular person fixed as the intended victim,
  and the one Basis when a father is also an arhat.
- **`Vijñapti / avijñapti`** — disclosure / non-disclosing continuity.
  The Bhāṣya records differing counts of these factors in one case.
- **`Abhiprāya`** — intention in the distinctions between intending to
  kill and intending only to strike. This passage does not use
  *cetanā*; do not silently identify the terms.

## 8. Logical Determination

The Bhāṣya considers a father who is also an arhat. Two grounds apply to the same
person. Does counting the grounds tell us how many immediate-result actions to
count?

```nltk-sem
grounds : Ground(benefactor,repudiation) & Ground(field,destruction)
change : MayRemainParent(changed)
origin : Criterion(mother,maternal_blood)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Ground(benefactor,repudiation) & Ground(field,destruction)) & (MayRemainParent(changed)) & (Criterion(mother,maternal_blood))

# THEORY shared_basis
# EXPECT shared_basis T
exists x.(Role(x,benefactor) & Role(x,field))

# THEORY count_by_ground
# EXPECT count_by_ground F
exists x.(Count(grounds,x) & Count(actions,x))
```

```nltk-valuation
benefactor => benefactor_d
repudiation => repudiation_d
field => field_d
destruction => destruction_d
changed => changed_d
mother => mother_d
maternal_blood => maternal_blood_d
person => person_d
grounds => grounds_d
two => two_d
actions => actions_d
one => one_d
Ground => {(benefactor_d,repudiation_d), (field_d,destruction_d)}
MayRemainParent => {changed_d}
Criterion => {(mother_d,maternal_blood_d)}
Role => {(person_d,benefactor_d), (person_d,field_d)}
Count => {(grounds_d,two_d), (actions_d,one_d)}
```

## 9. Interpretive Note

**Translation note.** The maternal-blood criterion is the Bhāṣya's historical doctrine, not a
modern biological definition. The caregiving relation remains explicit
in the same passage. The Bhāṣya-based expansion formerly embedded in the study translation is retained here: The immediate-result classification arises from repudiating a benefactor and destroying a field of qualities. A change in sexual characteristic does not erase parentage; for the technical maternity criterion, the mother is the woman from whose maternal blood the living being arose. The Bhāṣya explains parental killing through the agent's relation to parents from whom embodied existence arose, and arhat-killing through the arhat's status as a field of qualities. In its exceptional case of two maternal relations, the source assigns technical maternity by maternal origin while preserving the other woman's roles of bearing, nourishing, and rearing. The further cases distinguish intended target, actual victim, status at the time of action, and the number of disclosure and non-disclosing-continuity factors.

This unit returns to the *ānantarya* analysis after 4.102's account of
Saṅgha division, examining how
exceptional status depends on relations, not merely on a bodily event.
Parents, an arhat, a technical maternal relation, and a caregiving relation
occupy distinct positions in the Bhāṣya's reasoning. The later questions
add the intended person, actual victim, and status at the time of action.

The text's uses of intention (`abhiprāya`) are relevant to its case
distinctions, but *cetanā* is not named here. The study therefore preserves
the specific intention statements without turning them into a general
definition of volition. The historical account of sexual characteristics
and maternity is attributed to the Bhāṣya and not generalized beyond its
technical question.

The source unit runs from the question at `[262|20]` through the answer at
`[263|23]`, ending before the next question at `[263|23–24]`.

**Former Philosophical Translation.**
> The exceptional classification depends on the relation that grounds the
> action's target: parents are treated as benefactors through the origin of
> the agent's embodied existence, while an arhat is treated as a field of
> qualities. The maternity discussion distinguishes origin from bearing
> and care, selecting one relation for the technical rule without denying
> the others. The remaining cases show that intended target, actual victim,
> and the target's status at the time of action are not interchangeable.

## 10. OWL++ Seed

```text
Class: ImmediateResultAction
Class: ParentBenefactorRelation
Class: QualityField
Class: Arhat
Class: MaternalOriginRelation
Class: BearingRelation
Class: NourishingRelation
Class: RearingRelation
Class: Disclosure
Class: NonDisclosingContinuity

ObjectProperty: directedAt
  Domain: ImmediateResultAction
ObjectProperty: hasActualVictim
  Domain: ImmediateResultAction
ObjectProperty: groundedIn
  Domain: ParentBenefactorRelation
ObjectProperty: hasMaternalOriginRelation
  Domain: LivingBeing

Rule: ParentRelatedImmediateResult
  ground = ParentBenefactorRelation
  relation = EmbodiedOrigin

Rule: ArhatRelatedImmediateResult
  ground = QualityField
  target = Arhat

Rule: DistinctMaternalRelations
  technicalClassification = MaternalOriginRelation
  practicalRelations = {BearingRelation, NourishingRelation, RearingRelation}
  constraint = OneRelationDoesNotEraseTheOther

Rule: MultipleVictimActionFactors
  bhāṣyaPosition = TwoNonDisclosingContinuities
  disclosureCount = Disputed
```
