# VAK 4.123 — Cultivation and the Conditioning of Consciousness

## 1. Sanskrit (Devanāgarī)

```sanskrit
दौःशील्यतद्धेत्वहतं तद्विपक्षशमाश्रितम् ।
समाहितं तु कुशलं भावना चित्तवासनात् ॥ ४.१२३ ॥
```

## 2. Sanskrit (IAST)

```iast
dauḥśīlyataddhetvahataṃ tadvipakṣaśamāśritam /
samāhitaṃ tu kuśalaṃ bhāvanā cittavāsanāt // 4.123 //
```

The first half completes the four qualities of purified discipline
announced in 4.122. The local Bhāṣya discussion begins with the second
half, defining cultivation.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `dauḥśīlya` | compound member | misconduct |
| `tad-hetu` | compound member | its cause |
| `ahatam` | nominative singular neuter past passive participle | unharmed |
| `tad-vipakṣa` | compound member | its counteragent |
| `śamāśritam` | nominative singular neuter compound | resting on peace |
| `samāhitam` | nominative singular neuter | concentrated; collected |
| `tu` | contrastive particle | however |
| `kuśalam` | nominative singular neuter | wholesomeness |
| `bhāvanā` | nominative singular feminine | cultivation |
| `citta-vāsanāt` | ablative singular neuter compound | because it conditions or perfumes Consciousness |

The four qualities in the first half are explained in the preceding
Bhāṣya unit. The second half defines cultivation through the effect of
concentrated wholesomeness on `citta`, translated here as Consciousness.

```text
# tokens: dauḥśīlya-tad-hetu-ahatam tad-vipakṣa-śama-āśritam samāhitam tu kuśalam bhāvanā citta-vāsanāt
```

## 4. Grammar

Restore purified discipline as the subject from IV.122. Pair two things that leave
it unharmed with two things it rests upon. *Tu* opens the definition of
cultivation. The last ablative explains that name.

```nltk-fcfg
% start S
# tokens: dauḥśīlya-tad-hetu-ahatam tad-vipakṣa-śama-āśritam samāhitam tu kuśalam bhāvanā citta-vāsanāt
S[SEM=<(?unharmed & ?supports & ?definition & ?ground)>] -> UNHARMED[SEM=?unharmed] SUPPORTS[SEM=?supports] DEFINITION[SEM=?definition, CULTIVATION=?ref_cultivation] GROUND[SEM=?ground, CULTIVATION=?ref_cultivation]
UNHARMED[SEM=<(UnharmedBy(purified,?misconduct) & UnharmedBy(purified,?causes))>] -> NEGATIVE[CASE=nom, NUM=sg, SEM=?misconduct, SECOND=?causes]
NEGATIVE[CASE=nom, NUM=sg, SEM=<misconduct>, SECOND=<causes>] -> 'dauḥśīlya-tad-hetu-ahatam'
SUPPORTS[SEM=<(RestsOn(purified,?counteragent) & RestsOn(purified,?peace))>] -> POSITIVE[CASE=nom, NUM=sg, SEM=?counteragent, SECOND=?peace]
POSITIVE[CASE=nom, NUM=sg, SEM=<counteragent>, SECOND=<peace>] -> 'tad-vipakṣa-śama-āśritam'
DEFINITION[SEM=<(DefinedBy(?cultivation,?concentrated,?wholesome))>, CULTIVATION=?cultivation] -> CONCENTRATED[CASE=nom, NUM=sg, SEM=?concentrated] TURN[FORM=particle] GOOD[CASE=nom, NUM=sg, SEM=?wholesome] CULTIVATION[CASE=nom, NUM=sg, SEM=?cultivation]
CONCENTRATED[CASE=nom, NUM=sg, SEM=<concentrated>] -> 'samāhitam'
TURN[FORM=particle] -> 'tu'
GOOD[CASE=nom, NUM=sg, SEM=<wholesome>] -> 'kuśalam'
CULTIVATION[CASE=nom, NUM=sg, SEM=<cultivation>] -> 'bhāvanā'
GROUND[SEM=<(Conditions(?cultivation,?consciousness))>, CULTIVATION=?cultivation] -> REASON[CASE=abl, NUM=sg, SEM=?consciousness]
REASON[CASE=abl, NUM=sg, SEM=<consciousness>] -> 'citta-vāsanāt'
```

```nltk-dep
'dauḥśīlya-tad-hetu-ahatam' -> 'tad-vipakṣa-śama-āśritam' | 'bhāvanā' | 'citta-vāsanāt'
'bhāvanā' -> 'samāhitam' | 'tu' | 'kuśalam'
```

## 5. Translation

### Literal Translation
> Purified discipline is unharmed by misconduct and its causes, rests on
> their counteragent and on peace. Cultivation, however, is concentrated
> wholesomeness because it conditions Consciousness.

### Bhāṣya-informed study translation

> Purified discipline is unharmed by misconduct and its causes, rests on their
> counteragent and on peace. Cultivation, however, is concentrated wholesomeness
> because it conditions Consciousness.

## 6. Philosophical Translation

> Purified discipline is unharmed by misconduct and its causes, rests on their counteragent and on peace. Cultivation, however, is concentrated wholesomeness because it conditions Consciousness.

## 7. Technical Vocabulary

- **`Dauḥśīlya`** — misconduct; the first hemistich describes purified
  discipline as unharmed by it.
- **`Tadhetu`** — cause of misconduct, identified in the Bhāṣya as greed
  and other afflictions and secondary afflictions.
- **`Tadvipakṣa`** — counteragent to misconduct; the preceding Bhāṣya
  identifies its support with the establishments of mindfulness.
- **`Śamāśrita`** — resting on peace; explained as directed toward
  nirvāṇa rather than a particular rebirth.
- **`Samāhita-kuśala`** — wholesome concentration itself and what
  co-arises with it; the Bhāṣya includes both under `samāhita`.
- **`Bhāvanā`** — cultivation, defined by its conditioning effect on
  Consciousness.
- **`Citta-vāsana`** — conditioning or “perfuming” Consciousness; the
  verse has the ablative `cittavāsanāt`, from the action noun `vāsana`.
- **`Saṃtati`** — continuing series or continuum, which comes to partake
  of the cultivated qualities.
- **`Tanmayīkaraṇa`** — making the continuum partake of that nature; the
  Bhāṣya's explanation of how the qualities condition the series.

## 8. Logical Determination

Read the first half with the preceding Bhāṣya. For the second half, follow the
fragrance from flowers to sesame seeds. Which member of the analogy receives a
quality from the other?

```nltk-sem
unharmed : UnharmedBy(purified,misconduct) & UnharmedBy(purified,causes)
supports : RestsOn(purified,counteragent) & RestsOn(purified,peace)
definition : DefinedBy(cultivation,concentrated,wholesome)
ground : Conditions(cultivation,consciousness)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(UnharmedBy(purified,misconduct) & UnharmedBy(purified,causes)) & (RestsOn(purified,counteragent) & RestsOn(purified,peace)) & (DefinedBy(cultivation,concentrated,wholesome)) & (Conditions(cultivation,consciousness))

# THEORY direction
# EXPECT direction T
Conditions(flowers,sesame) & ComparedWith(flowers,cultivation) & ComparedWith(sesame,consciousness)

# THEORY reversal
# EXPECT reversal F
Conditions(flowers,sesame) & Conditions(consciousness,cultivation)
```

```nltk-valuation
purified => purified_d
misconduct => misconduct_d
causes => causes_d
counteragent => counteragent_d
peace => peace_d
cultivation => cultivation_d
concentrated => concentrated_d
wholesome => wholesome_d
consciousness => consciousness_d
flowers => flowers_d
sesame => sesame_d
UnharmedBy => {(purified_d,misconduct_d), (purified_d,causes_d)}
RestsOn => {(purified_d,counteragent_d), (purified_d,peace_d)}
DefinedBy => {(cultivation_d,concentrated_d,wholesome_d)}
Conditions => {(cultivation_d,consciousness_d), (flowers_d,sesame_d)}
ComparedWith => {(flowers_d,cultivation_d), (sesame_d,consciousness_d)}
```

## 9. Interpretive Note

**Translation note.** The first half's four qualities of purified
discipline are explained in the 4.122 Bhāṣya study. The local Bhāṣya
includes both concentration itself and what co-arises with it under
`samāhita`. It says this concentrated wholesome activity strongly
perfumes Consciousness, making the continuing series partake of its
qualities, as flowers perfume sesame seeds.

VAK 4.122 treats discipline as abstention in two modes and announces the
four qualities of purified discipline. VAK 4.123 completes that account,
then defines cultivation as concentrated wholesomeness that conditions
Consciousness. The distinction between `citta` (Consciousness) and
`manas` (Mind) remains in force: the Bhāṣya says the former is conditioned,
not that Mind or a Base is the subject of this transformation.

Read with your stated practice of Samādhi as Dhyāna, Śamatha, and
Vipaśyanā, the passage supplies a criterion of cultivation: concentrated
wholesomeness must condition Consciousness and the continuing series.
Those three practice terms are your project framing; the verse itself
does not enumerate them.

This is a direct occurrence of the perfuming vocabulary relevant to our
earlier vāsanā question: `cittavāsanāt` in the verse and `cittaṃ vāsayati`
in the Bhāṣya. The verse's `-vāsanāt` is the ablative of
`vāsana`, the act of perfuming; it does not by itself specify a class of
latent `vāsanā` tendencies or their composition across actions.

The local Bhāṣya span is `[273|23]–[274|04]`; the first hemistich was
quoted and explained with 4.122. At `[274|03–04]`, the commentary turns
to the results of discipline and cultivation, the subject of 4.124.

**Former Philosophical Translation.**
> Cultivation is not merely the occurrence of a wholesome state. A
> wholesome factor co-arising with concentration conditions Consciousness
> and gives the continuing series its qualities. The flower-and-sesame
> comparison describes formation through sustained relation: the qualities
> of cultivation become qualities of the continuum, rather than remaining
> an isolated episode.

## 10. OWL++ Seed

```text
Class: PurifiedDiscipline
Class: ConcentratedWholesomeness
Class: Cultivation
Class: Consciousness
Class: ContinuingSeries
Class: CultivatedQualities

Rule: CultivationConditionsConsciousness
  ConcentratedWholesomeness -> Cultivation
  Cultivation -> conditions Consciousness
  CultivatedQualities -> condition ContinuingSeries

Attribution: FlowerAndSesameAnalogy
  source = Bhāṣya
```
