# VAK_4.64 — Three Silences and Threefold Purity

## 1. Sanskrit (Devanāgarī)

```sanskrit
अशैक्षं कायवाक्कर्म मनश्चैव यथाक्रमम् ।
मौनत्रयं त्रिधा शौचं सर्वं सुचरितत्रयम् ॥ ४.६४ ॥
```

## 2. Sanskrit (IAST)

```iast
aśaikṣaṃ kāyavākkarma manaś caiva yathākramam /
maunatrayaṃ tridhā śaucaṃ sarvaṃ sucaritatrayam // 4.64 //
```

The base kārikā witness prints `sarva`; the official study follows the
Bhāṣya-supported syntactic normalization `sarvaṃ` in agreement with neuter
`sucaritatrayam`, while recording the witness variation here.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `a-śaikṣam` | nominative neuter singular | beyond training; belonging to the arhat |
| `kāya-vāk-karma` | nominative neuter singular compound | bodily and verbal karma |
| `manaḥ` | nominative neuter singular | Mind |
| `ca eva` | particles | and precisely; and also |
| `yathākramam` | adverb | respectively; in order |
| `mauna-trayam` | nominative neuter singular compound | the three silences |
| `tridhā` | adverb | threefold; in three ways |
| `śaucam` | nominative neuter singular | purity |
| `sarvam` | nominative neuter singular | all; the complete whole |
| `sucarita-trayam` | nominative neuter singular compound | the threefold good conduct |

**`aśaikṣa`**

`Aśaikṣa` means beyond training, not untrained. It names one for whom nothing
further remains to be cultivated: the arhat.

**The grammatical asymmetry**

```text
bodily karma
verbal karma
Mind
```

The third member is Mind (`manas`), not mental karma. The Bhāṣya makes this difference
explicit and doctrinally decisive.

**`mauna`**

True silence is perfected restraint, not acoustic muteness or mere absence of
outward activity.

```text
# tokens: a-śaikṣam kāya-vāk-karma manaḥ ca eva yathākramam mauna-trayam tridhā śaucam sarvam sucarita-trayam
```

## 4. Grammar

**The three silences**

```text
aśaikṣam kāya-karma
aśaikṣam vāk-karma
aśaikṣam manaḥ

yathā-kramam
mauna-trayam [bhavati]
```

> The bodily karma, verbal karma, and Mind of the one beyond training are,
> respectively, the three silences.

The Bhāṣya restricts `karma` to the bodily and verbal members. Mental silence
is the restrained Mind itself.

**Threefold purity**

```text
tridhā śaucam
sarvam sucarita-trayam [bhavati]
```

> Threefold purity is the complete threefold good conduct.

The three members are bodily, verbal, and mental good conduct. `Sarvam`
indicates the whole extension of each.

The qualification *aśaikṣam* governs both the action compound and *manaḥ*. The
third silence is Mind itself. Start a new equation at *tridhā*.

```nltk-fcfg
% start S
# tokens: a-śaikṣam kāya-vāk-karma manaḥ ca eva yathākramam mauna-trayam tridhā śaucam sarvam sucarita-trayam
S[SEM=<(?silences & ?purity)>] -> SILENCES[SEM=?silences] PURITY[SEM=?purity]
SILENCES[SEM=<(Silence(?beyond,?bodily) & Silence(?beyond,?verbal) & Silence(?beyond,?mind))>] -> STATUS[CASE=nom, NUM=sg, SEM=?beyond] ACTIONS[CASE=nom, NUM=sg, SEM=?bodily, SECOND=?verbal] MIND[CASE=nom, NUM=sg, SEM=?mind] AND[FORM=particle] EMPH[FORM=particle] ORDERED[FORM=adverb] TRIAD[CASE=nom, NUM=sg]
STATUS[CASE=nom, NUM=sg, SEM=<beyond>] -> 'a-śaikṣam'
ACTIONS[CASE=nom, NUM=sg, SEM=<bodily>, SECOND=<verbal>] -> 'kāya-vāk-karma'
MIND[CASE=nom, NUM=sg, SEM=<mind>] -> 'manaḥ'
AND[FORM=particle] -> 'ca'
EMPH[FORM=particle] -> 'eva'
ORDERED[FORM=adverb] -> 'yathākramam'
TRIAD[CASE=nom, NUM=sg] -> 'mauna-trayam'
PURITY[SEM=<(Count(?purity,?three) & Covers(?purity,?good_conduct))>] -> NUMBER[FORM=adverb, SEM=?three] PURE[CASE=nom, NUM=sg, SEM=?purity] WHOLE[CASE=nom, NUM=sg] CONDUCT[CASE=nom, NUM=sg, SEM=?good_conduct]
NUMBER[FORM=adverb, SEM=<three>] -> 'tridhā'
PURE[CASE=nom, NUM=sg, SEM=<purity>] -> 'śaucam'
WHOLE[CASE=nom, NUM=sg] -> 'sarvam'
CONDUCT[CASE=nom, NUM=sg, SEM=<good_conduct>] -> 'sucarita-trayam'
```

```nltk-dep
'mauna-trayam' -> 'a-śaikṣam' | 'kāya-vāk-karma' | 'manaḥ' | 'ca' | 'eva' | 'yathākramam' | 'śaucam'
'śaucam' -> 'tridhā' | 'sarvam' | 'sucarita-trayam'
```

## 5. Translation

### Literal Translation
> The bodily karma, verbal karma, and Mind of one beyond training are,
> respectively, the three silences. Threefold purity is the complete threefold
> good conduct.

### Bhāṣya-informed study translation

> The bodily and verbal actions, and the Mind, of one beyond training are
> respectively the three silences. Threefold purity is the whole threefold
> range of good conduct.

## 6. Philosophical Translation

> The bodily karma, verbal karma, and Mind of one beyond training are, respectively, the three silences. Threefold purity is the complete threefold good conduct.

## 7. Technical Vocabulary

**Bodily and verbal silence**

```text
aśaikṣa bodily karma
    → bodily silence

aśaikṣa verbal karma
    → verbal silence
```

These can be `virati-svabhāva`, abstention by nature.

**Mental silence**

```text
the aśaikṣa Mind itself
    → mental silence

not
    mental karma modeled as a third avijñapti
```

The Bhāṣya gives the reason: there is no `avijñapti` of Consciousness
corresponding to bodily and verbal abstention.

**`cittaṃ hi paramārthamuniḥ`**

```text
for Consciousness is the sage in the highest sense
```

The inward condition is inferred from bodily and verbal karmas. Their outward
appearance is evidence from which Consciousness is inferred, not a replacement
for it.

**Why only the arhat**

```text
sarva-kleśa-jalpa-uparati
    cessation of all afflictive chatter
    → paramārtha-muni
    → genuine aśaikṣa mauna
```

Silence is not merely the temporary suppression of speech.

**Threefold purity**

```text
all bodily good conduct
    → bodily purity

all verbal good conduct
    → verbal purity

all mental good conduct
    → mental purity
```

Purity removes the stain of bad conduct either temporarily or completely.

**Pedagogical purpose**

The Bhāṣya says this teaching discriminates genuine silence and purity from
false constructions of them—especially merely external muteness or ritual
cleanliness.

## 8. Logical Determination

**Enumeration and inference**

```text
Bhāṣya's epistemic direction
    bodily and verbal action
        → inference
        → Consciousness (citta)
```

The passage identifies Mind itself as the third silence but says Consciousness
is inferred from bodily and verbal action. It does not state a direct causal
sequence from restrained Mind to those actions.

**No artificial symmetry**

```text
body     → karma / avijñapti / abstention
speech   → karma / avijñapti / abstention
Mind     → Mind itself restrained
```

The triplicity does not license repetition of one mechanism at every level.

**Silence as determinate negation**

```text
abstract silence
    = lack of outward occurrence

true mauna
    = perfected activity
      after cessation of kleśa-jalpa
```

**Purity generated through removal**

```text
bad-conduct stain
    → removed by good conduct
    → purity
```

Purity is determined through its genetic relation to the contrary it removes.

Try completing the series bodily action, verbal action, mental action. The
commentary explicitly blocks that completion. Mind and mental karma occupy
different places in the model.

```nltk-sem
silences : Silence(beyond,bodily) & Silence(beyond,verbal) & Silence(beyond,mind)
purity : Count(purity,three) & Covers(purity,good_conduct)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Silence(beyond,bodily) & Silence(beyond,verbal) & Silence(beyond,mind)) & (Count(purity,three) & Covers(purity,good_conduct))

# THEORY third_silence
# EXPECT third_silence T
Silence(beyond,mind) & -Silence(beyond,mental)

# THEORY uniform_series
# EXPECT uniform_series F
all x.(Silence(beyond,x) -> Action(x))
```

```nltk-valuation
beyond => beyond_d
bodily => bodily_d
verbal => verbal_d
mind => mind_d
purity => purity_d
three => three_d
good_conduct => good_conduct_d
mental => mental_d
Silence => {(beyond_d,bodily_d), (beyond_d,verbal_d), (beyond_d,mind_d)}
Count => {(purity_d,three_d)}
Covers => {(purity_d,good_conduct_d)}
Action => {bodily_d, verbal_d, mental_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya specifies that bodily and verbal silence are the bodily and verbal
karma of one beyond training, while the third is Mind itself, not mental
karma. It calls Consciousness the sage in the highest sense and says that
Consciousness is inferred from bodily and verbal karma. Since silence means
abstention, Mind itself, when restrained, is called silence. The arhat
qualifies because all afflictive chatter has ceased. Purity comprises all
bodily, verbal, and mental good conduct, removing the stain of bad conduct
temporarily or completely.

The asymmetry of the mental member, absence of a Consciousness `avijñapti`, restriction
to the arhat, and genetic definition of purity are supplied by the Bhāṣya.

**The *abhāva* of kleśa becomes silence**

VAK 4.64 gives positive content to cessation:

```text
kleśa-jalpa absent
    → not blank Mind
    → Mind as paramārtha-muni
    → perfected bodily and verbal restraint
```

The absence of the afflictive Ground frees activity rather than abolishing it.

**The limit of avijñapti**

Body and speech admit abstention-forms. Mind must not be
forced into that structure by inventing an `avijñapti` of Consciousness. The Bhāṣya itself
protects the difference of levels.

**Appearance and inference**

Another person does not directly inspect the inward determination. Body and
speech provide its appearances; inference returns from those appearances to
Consciousness. This is a disciplined relation between inward Ground and outward sign.

**Threshold into conduct**

The preceding block analyzed how karmic reproduction is exhausted. This verse
now establishes the positive normative field:

```text
exhaustion of afflictive relation
    → perfected silence
    → threefold purity
    → analysis of good and bad conduct
```

This is the Organon contact. The mental asymmetry, inference, abstention,
afflictive chatter, three purities, and pedagogical purpose belong to the
Bhāṣya.

**Former Philosophical Translation.**
> True silence is not blank muteness but perfected abstention. Bodily and
> verbal karma can be abstentions by nature; mental silence is Mind itself
> when restrained, not a third mental `avijñapti` parallel to bodily and
> verbal abstention. The Organon distinguishes this Mind from Consciousness,
> which the Bhāṣya calls the sage in the highest sense and says is inferred from
> bodily and verbal karma. Read through the Techne, this asymmetry lets inward
> determination and outward evidence remain related without reducing one to
> the other. Purity, likewise, is good conduct that removes the stain of bad
> conduct, temporarily or completely.

The inner is neither reduced to outward behavior nor sealed away from it.

## 10. OWL++ Seed

```text
Class: Person
Class: Arhat
Class: BeyondTraining
Class: Mind
Class: RestrainedMind
Class: Consciousness
Class: BodilyOrVerbalKarma
Class: BodilyKarma
Class: VerbalKarma
Class: BodilySilence
Class: VerbalSilence
Class: MentalSilence
Class: ThreefoldSilence
Class: BodilyGoodConduct
Class: VerbalGoodConduct
Class: MentalGoodConduct
Class: ThreefoldPurity
Class: BadConductStain
Class: AfflictiveChatter
Class: Manifestation
Class: Inference

ObjectProperty: hasPathStatus
ObjectProperty: hasMind
ObjectProperty: hasConsciousness
ObjectProperty: manifestsThrough
ObjectProperty: inferredFrom
ObjectProperty: constitutesSilence
ObjectProperty: constitutesPurity
ObjectProperty: removesStain

Arhat SubClassOf Person
Arhat SubClassOf BeyondTraining
RestrainedMind SubClassOf Mind
BodilyKarma SubClassOf BodilyOrVerbalKarma
VerbalKarma SubClassOf BodilyOrVerbalKarma
BodilySilence SubClassOf BodilyKarma
VerbalSilence SubClassOf VerbalKarma

Rule: PerfectedBodyConstitutesBodilySilence
    Arhat(?p)
    and BodilyKarma(?k)
    and manifestsThrough(?p, ?k)
    -> constitutesSilence(?k, BodilySilence)

Rule: PerfectedSpeechConstitutesVerbalSilence
    Arhat(?p)
    and VerbalKarma(?k)
    and manifestsThrough(?p, ?k)
    -> constitutesSilence(?k, VerbalSilence)

Rule: RestrainedMindConstitutesMentalSilence
    Arhat(?p)
    and RestrainedMind(?m)
    and hasMind(?p, ?m)
    -> constitutesSilence(?m, MentalSilence)

Rule: OutwardActionSupportsInferenceToConsciousness
    Person(?p)
    and Consciousness(?c)
    and hasConsciousness(?p, ?c)
    and manifestsThrough(?p, ?k)
    and BodilyOrVerbalKarma(?k)
    -> inferredFrom(?c, ?k)

Constraint: MentalSilenceIsNotMentalVijnapti
    MentalSilence
    is Mind itself when restrained
    not a third manifestation parallel to bodily and verbal Vijnapti

Constraint: TrueSilenceRequiresCessationOfAfflictiveChatter
    ThreefoldSilence of Arhat
    is grounded in absence of AfflictiveChatter

Constraint: PurityIsCompleteGoodConduct
    BodilyGoodConduct VerbalGoodConduct and MentalGoodConduct
    constitute ThreefoldPurity
```

The seed preserves the asymmetry between outward karmic silence and Mind
itself as inward silence.
