# VAK_4.30 — Refuge, Lay Status, and Acquired Restraint

## 1. Sanskrit (Devanāgarī)

```sanskrit
अन्यस्याप्युपवासोऽस्ति शरणं त्वगतस्य न ।
उपासकत्वोपगमात्संवृत् उक्तिस्तु भिक्षुवत् ॥ ४.३० ॥
```

## 2. Sanskrit (IAST)

```iast
anyasyāpy upavāso 'sti śaraṇaṃ tv agatasya na /
upāsakatvopagamāt saṃvṛt uktis tu bhikṣuvat // 4.30 //
```



The transmitted `saṃvṛt` is compressed. The Bhāṣya resolves it through
`upāsakasaṃvaro jāyate`: lay restraint arises from undertaking upāsaka status.
The following “statement,” by contrast, serves instruction in the training
rules rather than first producing the restraint.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `anyasya` | genitive masculine singular | for another; for one not already an observer |
| `api` | particle | also; even |
| `upavāsaḥ` | nominative masculine singular | upavāsa restraint |
| `asti` | third-person singular present | exists; arises |
| `śaraṇam` | accusative neuter singular | refuge |
| `tu` | adversative particle | but; however |
| `agatasya` | genitive masculine singular, privative compound | for one who has not gone [for refuge] |
| `upāsakatvopagamāt` | ablative singular compound | from entering or undertaking upāsaka status |
| `saṃvṛt` | compressed transmitted form | restraint [arises], as explained by the Bhāṣya |
| `uktiḥ` | nominative feminine singular | statement; verbal articulation |
| `tu` | contrastive particle | however; in turn |
| `bhikṣuvat` | indeclinable comparative | as in the case of a monk |


**Word division (verse order).** `anyasya api upavāsaḥ asti śaraṇam tu agatasya na / upāsakatva-upagamāt saṃvṛt uktiḥ tu bhikṣu-vat //`

**`anyasya`**

The Bhāṣya explains “another” as a person not previously established as an
upavāsaka. Prior temporary-observer status is not required.

**`śaraṇagamana`**

The verse says “one who has not gone for refuge.” The Bhāṣya specifies refuge
in Buddha, Dharma, and Saṃgha as the required orientation preceding
acquisition of upavāsa.

**`upāsakatvopagama`**

```text
upāsakatva
    the status of an upāsaka

upagama
    entering
    accepting
    undertaking
```

The compound names a practical transition into lay-follower status, not mere
external classification by an observer.

**`ukti`**

`Ukti` is the subsequent statement of the training rules. The Bhāṣya assigns
it the function of `vyutpādana`, instruction or clarification.

```text
# tokens: anyasya api upavāsaḥ asti śaraṇam tu agatasya na upāsakatva-upagamāt saṃvṛt uktiḥ tu bhikṣu-vat
```

## 4. Grammar

**Eligibility for upavāsa**

```text
anyasya api upavāsaḥ asti
```

> Upavāsa restraint also arises for another [not previously an upavāsaka].

The Bhāṣya completes the condition: that person goes for refuge and then
undertakes the day-and-night observance.

**Refuge qualification**

```text
śaraṇam tu agatasya na [asti]
```

> But it does not [arise] for one who has not gone for refuge.

The verb `asti` carries forward. The denial concerns acquisition of the
restraint, not the physical possibility of imitating its outward conduct.

**Acquisition of lay restraint**

```text
upāsakatva-upagamāt saṃvṛt
```

The Bhāṣya resolves the compressed syntax:

```text
upāsakatva-abhyupagamāt eva
upāsaka-saṃvaraḥ jāyate
```

> From undertaking upāsaka status itself, lay restraint arises.

This is the Kāśmīra interpretation presented in the commentary.

**Function of the later statement**

```text
uktiḥ tu bhikṣu-vat
```

> The statement [of the training rules], however, is as in the case of a monk.

The analogy concerns instruction after acquisition. Monks and novices who
already possess restraint are subsequently taught its training rules so they
understand its determinate content.

The initial genitives describe who can receive the temporary observance. The following ablative gives the Kāśmīra explanation of lay restraint. The comparison with a monk concerns the later verbal instruction.

```nltk-fcfg
% start S
# tokens: anyasya api upavāsaḥ asti śaraṇam tu agatasya na upāsakatva-upagamāt saṃvṛt uktiḥ tu bhikṣu-vat
S[SEM=<(?eligibility & ?lay & ?teaching)>] -> ELIGIBILITY[SEM=?eligibility] LAY[SEM=?lay] TEACHING[SEM=?teaching]
ELIGIBILITY[SEM=<(Eligible(?newcomer,?observance) & -Eligible(?without_refuge,?observance))>] -> OTHER[CASE=gen, NUM=sg, SEM=?newcomer] ALSO[FORM=particle] OBSERVANCE[CASE=nom, NUM=sg, SEM=?observance] IS[FORM=finite] REFUGE[CASE=acc, NUM=sg] BUT[FORM=particle] WITHOUT[CASE=gen, NUM=sg, SEM=?without_refuge] NEG[FORM=particle]
OTHER[CASE=gen, NUM=sg, SEM=<newcomer>] -> 'anyasya'
ALSO[FORM=particle] -> 'api'
OBSERVANCE[CASE=nom, NUM=sg, SEM=<observance>] -> 'upavāsaḥ'
IS[FORM=finite] -> 'asti'
REFUGE[CASE=acc, NUM=sg] -> 'śaraṇam'
BUT[FORM=particle] -> 'tu'
WITHOUT[CASE=gen, NUM=sg, SEM=<without_refuge>] -> 'agatasya'
NEG[FORM=particle] -> 'na'
LAY[SEM=<(KashmirGround(?lay_restraint,?acceptance))>] -> ACCEPTANCE[CASE=abl, NUM=sg, SEM=?acceptance] RESTRAINT[CASE=nom, NUM=sg, SEM=?lay_restraint]
ACCEPTANCE[CASE=abl, NUM=sg, SEM=<acceptance>] -> 'upāsakatva-upagamāt'
RESTRAINT[CASE=nom, NUM=sg, SEM=<lay_restraint>] -> 'saṃvṛt'
TEACHING[SEM=<(LaterLike(?instruction,?monk))>] -> STATEMENT[CASE=nom, NUM=sg, SEM=?instruction] TURN[FORM=particle] LIKE[FORM=adverb, SEM=?monk]
STATEMENT[CASE=nom, NUM=sg, SEM=<instruction>] -> 'uktiḥ'
TURN[FORM=particle] -> 'tu'
LIKE[FORM=adverb, SEM=<monk>] -> 'bhikṣu-vat'
```

```nltk-dep
'asti' -> 'anyasya' | 'api' | 'upavāsaḥ' | 'śaraṇam' | 'tu' | 'agatasya' | 'na' | 'saṃvṛt' | 'uktiḥ'
'saṃvṛt' -> 'upāsakatva-upagamāt'
'uktiḥ' -> 'tu' | 'bhikṣu-vat'
```

## 5. Translation

### Literal Translation
> Upavāsa restraint may also arise for another, but not for one who has not
> gone for refuge. From entering upāsaka status restraint arises; the statement
> [of the rules] is subsequent, as in the case of a monk.

### Bhāṣya-informed study translation

> Upavāsa restraint may also belong to another, but not to one who has not
> gone for refuge. Restraint arises from undertaking upāsaka status; the
> training rules are stated afterward, as in the case of a monk.

## 6. Philosophical Translation

> Upavāsa restraint may also arise for another, but not for one who has not gone for refuge. From entering upāsaka status restraint arises; the statement [of the rules] is subsequent, as in the case of a monk.

## 7. Technical Vocabulary

**`anupavāsaka`**

One who was not previously an upavāsaka can still receive the observance. The
procedure creates the relevant temporary status; it does not presuppose the
very status it institutes.

**Refuge as orientation**

```text
Buddha
Dharma
Saṃgha
    ↓
śaraṇagamana
```

For upavāsa acquisition, refuge supplies the required Buddhist orientation.
The verse does not yet analyze what the Three Refuges are; that comes in VAK
4.32.

**Bahirdeśaka position**

```text
going for refuge
    → upāsaka status
```

Teachers of the outer regions take refuge itself as sufficient to establish
the lay follower.

**Kāśmīra position**

```text
refuge alone
    ≠ complete upāsaka status

undertaking upāsaka status
    → upāsakasaṃvara
    → upāsaka status
```

Their controlling claim is that there is no upāsaka without restraint.

**`upāsakasaṃvara`**

Lay restraint is the practical determination produced through undertaking
upāsaka status on the Kāśmīra account. Status and restraint are internally
connected rather than externally paired labels.

**`vyutpādana`**

`Vyutpādana` is instruction, explication, or causing someone to understand.
The training rules articulate what the already acquired restraint requires.

**Elliptical lifelong formula**

The Bhāṣya glosses the undertaking extending “for life, free from taking
life” as an ellipsis for being free from killing and the other transgressions.
This is commentary on the content implicit in undertaking lay status, not a
separate clause of the kārikā.

## 8. Logical Determination

**Three moments**

```text
orientation
    going for refuge

acquisition
    undertaking upāsaka status
    → lay restraint

explication
    statement of training rules
    → knowledge of determinate obligations
```

The moments are ordered but not interchangeable.

**Acquisition is not instruction**

```text
restraint acquired
    before
training rules fully stated
```

Therefore explicit propositional knowledge of every limb is not, on the
Kāśmīra account, the event that first generates the restraint.

**Orientation and status are disputed**

```text
Bahirdeśaka:
    refuge entails status

Kāśmīra:
    refuge is necessary but not sufficient
    undertaking restraint completes status
```

The Bhāṣya preserves a genuine alternative in the analysis of genesis.

**Status is not a free-standing label**

```text
upāsaka status
    ↔ possession of upāsaka restraint
```

For the Kāśmīras, each determines the other. A merely nominal upāsaka without
restraint is rejected.

The first example is a newcomer who has taken refuge. The ignorance qualification remains outside the ordinary case. The regional teachers allow lay status without restraint, a point contested by the Kāśmīras.

```nltk-sem
eligibility : Eligible(newcomer,observance) & -Eligible(without_refuge,observance)
lay : KashmirGround(lay_restraint,acceptance)
teaching : LaterLike(instruction,monk)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Eligible(newcomer,observance) & -Eligible(without_refuge,observance)) & (KashmirGround(lay_restraint,acceptance)) & (LaterLike(instruction,monk))

# THEORY newcomer_with_refuge
# EXPECT newcomer_with_refuge T
TookRefuge(newcomer) & Eligible(newcomer,observance)

# THEORY two_voices
# EXPECT two_voices T
Allows(regional,status_alone) & -Allows(kashmir,status_alone)

# THEORY instruction_confers
# EXPECT instruction_confers F
KashmirGround(lay_restraint,instruction) & LaterLike(instruction,monk)
```

```nltk-valuation
newcomer => newcomer_d
observance => observance_d
lay_restraint => lay_restraint_d
acceptance => acceptance_d
instruction => instruction_d
monk => monk_d
regional => regional_d
status_alone => status_alone_d
without_refuge => without_refuge_d
kashmir => kashmir_d
Eligible => {(newcomer_d,observance_d)}
KashmirGround => {(lay_restraint_d,acceptance_d)}
LaterLike => {(instruction_d,monk_d)}
TookRefuge => {newcomer_d}
Allows => {(regional_d,status_alone_d)}
```

## 9. Interpretive Note

**Translation note.** The Three Refuges, the school attribution, the ignorance qualification, and
the instructional function of rule-recitation are supplied by the Bhāṣya.

**Vasubandhu distinguishes genesis from exposition**

This is precisely the kind of distinction that makes Vasubandhu “one of us.”
The surface sequence might suggest that refuge, declaration, restraint, status,
and statement of rules are one undifferentiated ceremony. The Bhāṣya instead
asks what each moment actually does.

```text
refuge
    establishes orientation

undertaking
    establishes practical form

instruction
    makes the form’s determinations explicit
```

The analysis refuses to substitute the final verbal exposition for the
genetic act by which the status arose.

**Practical form can precede explicit comprehension**

The recipient may acquire restraint before being instructed in every rule it
contains. This does not make the rules accidental. It means the acquired whole
can precede the bearer’s explicit differentiation of its limbs.

VAK 4.29 showed the eightfold whole differentiating into functional limbs.
VAK 4.30 now shows the same movement subjectively:

```text
whole practical status acquired
    → determinate rules subsequently unfolded
    → bearer comes to comprehend what is already binding
```

The genetic order and the order of explicit knowledge are therefore distinct.

**The dispute concerns the Copula of identity**

What makes someone an upāsaka?

```text
this person is an upāsaka
```

The Bahirdeśakas ground the Copula in refuge. The Kāśmīras ground it in
restraint acquired through undertaking. Both reject mere external naming, but
they locate the sufficient determination differently.

At the Organon level, the stronger Kāśmīra structure is:

```text
person undertakes upāsaka status
    → restraint arises

restraint arises
    → person is determinately an upāsaka
```

The status and its practical content reciprocally determine one another.

**Beyond artificial ethical commentary**

An artificial system merely states who belongs to a category and lists the
rules attached to it. Vasubandhu reconstructs the transitions:

```text
who is eligible?
what orientation is presupposed?
what act generates the status?
what does later instruction add?
```

This is a living practical philosophy rather than commentary pasted onto a
failed taxonomy.

This is an Organon development. The school positions, acquisition sequence,
and distinction between restraint and subsequent instruction are explicit in
the Bhāṣya.

**Former Philosophical Translation.**
> Religious orientation, acquisition of practical status, and explicit
> knowledge of that status’s rules are distinct moments. Refuge turns the
> person toward Buddha, Dharma, and Saṃgha; undertaking upāsaka status
> institutes lay restraint; subsequent instruction unfolds the determinate
> content of the form already acquired. Practical identity therefore cannot be
> reduced either to general allegiance or to verbal knowledge of a rule-list.

This philosophical ordering follows the Kāśmīra explanation recorded by the
Bhāṣya. The Bahirdeśaka alternative identifies refuge itself as sufficient.

## 10. OWL++ Seed

```text
Class: Person
Class: UpavasaCandidate
Class: UpavasaRestraint
Class: Upasaka
Class: UpasakaStatus
Class: UpasakaRestraint
Class: GoingForRefuge
Class: BuddhaRefuge
Class: DharmaRefuge
Class: SanghaRefuge
Class: StatusUndertaking
Class: TrainingRule
Class: RuleInstruction
Class: PracticalOrientation
Class: PracticalAcquisition
Class: ExplicitExplication
Class: BahirdesakaPosition
Class: KasmiraPosition

ObjectProperty: goesForRefugeTo
ObjectProperty: undertakes
ObjectProperty: acquires
ObjectProperty: hasStatus
ObjectProperty: possesses
ObjectProperty: instructedIn
ObjectProperty: presupposes
ObjectProperty: sufficientAccordingTo
ObjectProperty: clarifies

UpavasaCandidate SubClassOf Person
Upasaka SubClassOf Person

GoingForRefuge SubClassOf PracticalOrientation
StatusUndertaking SubClassOf PracticalAcquisition
RuleInstruction SubClassOf ExplicitExplication

Rule: UpavasaEligibility
    UpavasaCandidate(?p)
    and goesForRefugeTo(?p, BuddhaRefuge)
    and goesForRefugeTo(?p, DharmaRefuge)
    and goesForRefugeTo(?p, SanghaRefuge)
    -> presupposes(UpavasaRestraint, GoingForRefuge)

KasmiraRule: UpasakaRestraintAcquisition
    Person(?p)
    and undertakes(?p, UpasakaStatus)
    -> acquires(?p, UpasakaRestraint)
    and hasStatus(?p, UpasakaStatus)

BahirdesakaRule: RefugeEstablishesStatus
    Person(?p)
    and GoingForRefuge(?r)
    -> sufficientAccordingTo(?r, BahirdesakaPosition)
    and hasStatus(?p, UpasakaStatus)

Rule: SubsequentInstruction
    Person(?p)
    and possesses(?p, UpasakaRestraint)
    and RuleInstruction(?i)
    -> instructedIn(?p, TrainingRule)
    and clarifies(?i, UpasakaRestraint)

Constraint: AcquisitionIsNotInstruction
    acquisition of UpasakaRestraint
    does not require prior explicit instruction
    in every TrainingRule

Constraint: KasmiraStatusRequiresRestraint
    according to KasmiraPosition
    no UpasakaStatus without UpasakaRestraint

Constraint: SchoolPositionsRemainDistinct
    BahirdesakaPosition and KasmiraPosition
    supply different sufficient conditions
    for UpasakaStatus
```

The formal seed keeps orientation, acquisition, and explication distinct while
preserving the disagreement over which determination suffices for lay status.
