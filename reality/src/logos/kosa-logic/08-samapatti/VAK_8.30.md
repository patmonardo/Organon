# VAK_8.30 — Equanimity, Aspiration, and the Immeasurables' Range

## 1. Sanskrit (Devanāgarī)

```sanskrit
उपेक्षालोभः आकारः सुखिता दुःखिता वत ।
मोदन्तामिति सत्त्वाश्च कामसत्त्वास्तु गोचरः ॥ ८.३० ॥
```

## 2. Sanskrit (IAST)

```text
upekṣālobhaḥ ākāraḥ sukhitā duḥkhitā vata |
modantām iti sattvāś ca kāmasattvās tu gocaraḥ || 8.30 ||
```

The Sanskrit follows the local kārikā witness. The
running source quotes `upekṣā 'lobhaḥ`, explicitly
showing the alobha division. The prose supplies
all four contemplative forms, including equanimity's
attention simply to beings.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `upekṣā` | nominative singular feminine | equanimity, here the immeasurable |
| `alobhaḥ` | nominative singular masculine | non-greed |
| `ākāraḥ` | nominative singular masculine | aspect or contemplative form |
| `sukhitāḥ` | nominative plural masculine adjective | happy [beings] |
| `duḥkhitāḥ` | nominative plural masculine adjective | suffering [beings] |
| `vata` | exclamatory particle | indeed; alas, according to context |
| `modantām` | third-person plural imperative middle of √mud | may they rejoice |
| `iti` | quotation marker | thus |
| `sattvāḥ` | nominative plural masculine | beings |
| `kāmasattvāḥ` | nominative plural masculine compound | beings of the desire domain |
| `gocaraḥ` | nominative singular masculine | range, here of the immeasurables |

`Upekṣā + alobhaḥ` yields `upekṣālobhaḥ`;
`sattvāḥ + ca` yields `sattvāś ca`; `kāmasattvāḥ
+ tu` yields `kāmasattvās tu`. Sukhitāḥ is
an adjective, not itself an optative verb: the
prose's later santu supplies the aspirational construe.

## 4. Grammar

The opening nominal clause names equanimity's nature; the subsequent quoted forms distribute across the four immeasurables. The surface adjective “happy” is interpreted aspirationally from the Bhāṣya, and the final clause restricts the range to desire-domain beings.

```nltk-fcfg
% start S
# tokens: upekṣā alobhaḥ ākāraḥ ∅-maitrī sukhitāḥ vata ∅-santu ∅-karuṇā duḥkhitāḥ vata ∅-muditā modantām iti sattvāḥ ca kāmasattvāḥ tu gocaraḥ
S[SEM=?formula] -> CL[K=nature,SEM=?formula] CL[K=friendliness] CL[K=compassion] CL[K=joy] CL[K=equanimity_form] CL[K=range]
CL[K=nature,SEM=<?q(?p)>] -> N[CASE=nom,NUM=sg,GEN=f,SEM=?q] N[CASE=nom,NUM=sg,GEN=m,SEM=?p] N[CASE=nom,NUM=sg,GEN=m,ROLE=aspect]
CL[K=friendliness] -> N[CASE=nom,NUM=sg,GEN=f,SUPPLIED=prose] ADJ[CASE=nom,NUM=pl,GEN=m] PTCL[EXCL=yes] V[CASE=none,NUM=pl,GEN=none,PERS=3,TENSE=pres,MOOD=subj,SUPPLIED=prose]
CL[K=compassion] -> N[CASE=nom,NUM=sg,GEN=f,SUPPLIED=prose] ADJ[CASE=nom,NUM=pl,GEN=m] PTCL[EXCL=yes]
CL[K=joy] -> N[CASE=nom,NUM=sg,GEN=f,SUPPLIED=prose] V[CASE=none,NUM=pl,GEN=none,PERS=3,TENSE=pres,MOOD=imper,VOICE=mid] PTCL[QUOTE=yes]
CL[K=equanimity_form] -> N[CASE=nom,NUM=pl,GEN=m] PTCL[ADD=yes]
CL[K=range] -> N[CASE=nom,NUM=pl,GEN=m] PTCL[CONTRAST=yes] N[CASE=nom,NUM=sg,GEN=m]
N[CASE=nom,NUM=sg,GEN=f,SEM=<\P.P(equanimity)>] -> 'upekṣā'
N[CASE=nom,NUM=sg,GEN=m,SEM=<\x.Nature(x,nonGreed)>] -> 'alobhaḥ'
N[CASE=nom,NUM=sg,GEN=m] -> 'ākāraḥ'
N[CASE=nom,NUM=sg,GEN=f,SUPPLIED=prose] -> '∅-maitrī' | '∅-karuṇā' | '∅-muditā'
ADJ[CASE=nom,NUM=pl,GEN=m] -> 'sukhitāḥ' | 'duḥkhitāḥ'
PTCL[CASE=none,NUM=none,GEN=none,EXCL=yes] -> 'vata'
V[CASE=none,NUM=pl,GEN=none,PERS=3,TENSE=pres,MOOD=subj,SUPPLIED=prose] -> '∅-santu'
V[CASE=none,NUM=pl,GEN=none,PERS=3,TENSE=pres,MOOD=imper,VOICE=mid] -> 'modantām'
PTCL[CASE=none,NUM=none,GEN=none,QUOTE=yes] -> 'iti'
N[CASE=nom,NUM=pl,GEN=m] -> 'sattvāḥ' | 'kāmasattvāḥ'
PTCL[CASE=none,NUM=none,GEN=none,ADD=yes] -> 'ca'
PTCL[CASE=none,NUM=none,GEN=none,CONTRAST=yes] -> 'tu'
N[CASE=nom,NUM=sg,GEN=m] -> 'gocaraḥ'
```

```nltk-dep
'upekṣā' -> 'alobhaḥ' | 'ākāraḥ'
'∅-maitrī' -> 'sukhitāḥ' | 'vata' | '∅-santu'
'∅-karuṇā' -> 'duḥkhitāḥ' | 'vata'
'∅-muditā' -> 'modantām' | 'iti' | 'sattvāḥ' | 'ca'
'gocaraḥ' -> 'kāmasattvāḥ' | 'tu'
```

`Sukhitāḥ` itself is not imperative; `∅-santu` records the Bhāṣya's wish-reading.
“Beings” is the fourth form, not a second description of the first three; the
range is not the practitioner's level.


**Close construe.** Equanimity is non-greed. The
forms concern beings as happy, suffering, rejoicing,
and simply beings. Their range consists of
beings of the desire domain.

## 5. Translation

### Literal Translation

> [The nature of] equanimity is non-greed. The forms are “happy,”
> “alas, suffering,” “may they rejoice,” and “beings.”
> Beings of the desire domain are their range.

### Bhāṣya-informed study translation

> Equanimity has non-greed as its nature. The aspects of the immeasurables
> are: “How happy beings are!”, “Alas, beings suffer!”, “May beings
> rejoice!”, and simply “beings.” Their range is beings of the desire
> domain.

## 6. Philosophical Translation

> The cultivation's mental nature, contemplated form,
> intention, range, and Support are distinct determinations.
> Wishing beings happiness does not require asserting
> that they already possess it. Equanimity's minimal
> form, simply beings, expresses impartiality toward
> the specified beings rather than lack of a Support.

The source's own account distinguishes aspiration
from factual description. Its further replies concern
this wholesome cultivation; they do not license
arbitrary false assertions on the grounds of good intention.

## 7. Technical Vocabulary

**`Alobha`.** Non-greed. This is the verse's nature
assignment for equanimity. “Non-appropriation” can serve
as a project interpretation, but should not erase
the established mental-factor term.

**`Lobhākṛṣṭa`.** Drawn by greed. The prose uses
this relation to explain how non-greed counters
ill will. It then adds that a nature comprising
both factors is fitting.

**`Ubhayasvabhāva`.** Having both as its nature.
In context, the pair is non-greed and non-hatred.
The expositor's preferred refinement deserves more
than an unqualified repetition of the verse's
single-factor identification.

**`Mādhyasthya`.** Impartiality or neutrality of stance.
This explains equanimity's “beings” form. It does
not identify this immeasurable with the neutral-feeling
faculty merely because English uses neutral for both.

**`Āśaya / abhiprāya`.** Disposition / intention.
These terms help explain the happiness aspiration
without converting it into an assertion about
beings' present condition.

**`Adhimukti / adhimokṣa`.** Resolve or imaginative
determination. The prose invokes this character of
the cultivation in its discussion of apparent error.
It is not a claim that wished-for happiness
has already been externally produced.

**`Bhājana / bhājanagata`.** Container / what is
contained. The instruction concerning a direction
indicates beings within that spatial field through
reference to the field containing them.

## 8. Logical Determination

The verse and Bhāṣya distinguish mental nature, contemplative form, range, and Support. Three forms concern desire-domain beings—two wishes and a lament—while equanimity attends simply to beings. The prose's replies to the apparent-error objection remain alternatives, not a single factual assertion about present happiness. `[verse]` / `[prose]`.

**Signature.** `Form(m,f)`; `HasRange(m,o)`; `Nature(m,n)`; `RefinedNature(m,n1,n2)`; `HappyWish(m,o)`; `HappyNow(o)`; `RejoiceWish(m,o)`; `ResolveReading(m)`; `WholesomeRoot(m)`; `CountersIllWill(m)`.

```nltk-sem
# derived by the section 4 parse, not typed by hand
Nature(equanimity,nonGreed)
```

```nltk-valuation
friendliness => friendliness
compassion => compassion
joy => joy
equanimity => equanimity
desireBeings => desireBeings
happyForm => happyForm
sufferingForm => sufferingForm
rejoiceForm => rejoiceForm
beingsForm => beingsForm
nonGreed => nonGreed
nonHatred => nonHatred
Form => {(friendliness,happyForm),(compassion,sufferingForm),(joy,rejoiceForm),(equanimity,beingsForm)}
HasRange => {(friendliness,desireBeings),(compassion,desireBeings),(joy,desireBeings),(equanimity,desireBeings)}
HappyWish => {(friendliness,desireBeings)}
RejoiceWish => {(joy,desireBeings)}
HappyNow => {}
Nature => {(equanimity,nonGreed)}
RefinedNature => {(equanimity,nonGreed,nonHatred)}
ResolveReading => {friendliness}
WholesomeRoot => {friendliness}
CountersIllWill => {friendliness}
```

```nltk-fol
# THEORY shared
# [verse, prose] the four forms and their assignments
Form(friendliness,happyForm)
Form(compassion,sufferingForm)
Form(joy,rejoiceForm)
Form(equanimity,beingsForm)
# [derived by the section 4 parse, not typed by hand] equanimity is alobha
Nature(equanimity,nonGreed)
all m.(Form(m,happyForm) -> HasRange(m,desireBeings))
all m.(Form(m,sufferingForm) -> HasRange(m,desireBeings))
all m.(Form(m,rejoiceForm) -> HasRange(m,desireBeings))
all m.(Form(m,beingsForm) -> HasRange(m,desireBeings))
# THEORY aspirational
# [prose] santu supplies the wished-happiness construal
HappyWish(friendliness,desireBeings)
RejoiceWish(joy,desireBeings)
# THEORY resolve_reply
# [prose, alternative] construe the wish as resolve rather than false report
ResolveReading(friendliness)
# THEORY conditional_reply
# [prose, conditional defense] wholesomely rooted cultivation counters ill will
WholesomeRoot(friendliness)
CountersIllWill(friendliness)
# THEORY preferred_nature
# [prose, "this is fitting"] refine the verse's alobha as combined with adveṣa
RefinedNature(equanimity,nonGreed,nonHatred)
```

**Results (NLTK).** The checker reports `shared: T`, `aspirational: T`, `resolve_reply: T`, `conditional_reply: T`, and `preferred_nature: T`. The supplied model satisfies these theories while `HappyNow(desireBeings)` is false, a finite countermodel to inferring present happiness from the wish.

**Scope cautions.** The absent `HappyNow` fact is a countermodel device, not a claim that beings are unhappy. The source also offers resolve-based and conditional wholesome-root replies; no reply licenses arbitrary false descriptions. “Beings” is equanimity's form, and the range is not the practitioner's level.

## 9. Interpretive Note

**Refinements to earlier readings.** The
fourth form, simply beings, must be included.
The adjective sukhitāḥ acquires its aspirational
interpretation from the prose reply, not from
its morphology alone. The combined-nature proposal
for equanimity should also remain explicit rather
than being reduced to a vague possibility.

**Witness control.** The running source preserves
all four attention formulas, the santu explanation,
the alternative replies, and the container/contained
gloss. The clause concerning adhimukti is compressed;
its use here follows the immediate dispute about
resolve and apparent error without claiming a
critical reconstruction. Originals remain unchanged.

**Organon reconstruction — Yoga Vidyā and Yoga Technē.**
Yoga Vidyā distinguishes mental nature, aspect,
intention, range, and Support. Yoga Technē, its
kriyā–karma companion, concerns the cultivation of
those specific attitudes toward beings. The distinction
between wishing and asserting is especially useful:
a practical orientation can have a determinate
Support without representing the desired condition
as already actual.

In the Organon inquiry into Buddha Mind, distinguish
the wish for a being’s welfare from a judgment that this
welfare has already been achieved. How can the wish extend
to all beings while each being’s circumstances call for a
different act? Compare the four contemplations here with
[Great Compassion](../07-jnana/VAK_7.33_bhasya.md#L53-L75).
Their respective ranges and work must be established before
we can determine the relation between them.

**Review status.** Complete [452|18]–[453|11] unit collated
with `kosabhasya.txt`; [452|17] closes 8.29 and the question at
[453|11–12] opens 8.31. The four attention formulas, objection,
three replies, Support rationale, and container gloss are restored
in the paired Bhāṣya study. The compressed resolve clause remains
visible without settling its exact internal attachment.

## 10. OWL++ Seed

```text
Class: ImmeasurableCultivation
Class: ContemplativeForm
Class: AspirationalIntention
Class: CognitiveRange

ObjectProperty: attendsUnderForm
ObjectProperty: hasMentalNatureUnderAccount
ObjectProperty: hasRange

Maitri:
    form: MayBeingsBeHappy
    intentionalCharacter: Aspiration

Karuna:
    form: AlasBeingsSuffer

Mudita:
    form: MayBeingsRejoice

Upeksa:
    form: Beings
    stance: Impartiality
    verseNature: NonGreed
    preferredProseRefinement: NonGreedAndNonHatred

Immeasurables:
    range: DesireDomainBeings
    directionalFormula: ContainerIndicatesContainedBeings

ProjectConstraint: Preserve all four contemplative forms.
ProjectConstraint: Sukhita is adjectival; the prose supplies the wish interpretation.
ProjectConstraint: Aspiration does not assert present fulfillment.
ProjectConstraint: Impartiality is not automatically the neutral-feeling faculty.
ProjectConstraint: Wholesome-root defense is not a universal license for false assertion.
ProjectConstraint: Cognitive range and practitioner attainment level remain distinct.
```

This is a declarative project seed, not executable OWL.
VAK 8.31 next determines the immeasurables' levels
and qualifies their counteractive efficacy.
