# VAK_6.43 — Five Pure Abodes and the Bodily Witness

## 1. Sanskrit (Devanāgarī)

```sanskrit
तत्पाञ्चविध्यात् पञ्चैव शुद्धावासोपपत्तयः ।
निरोधलाभ्यनागामी कायसाक्षी पुनर्मतः ॥ ६.४३ ॥
```

## 2. Sanskrit (IAST)

```text
tad-pāñcavidhyāt pañcaiva śuddhāvāsopapattayaḥ |
nirodha-lābhy anāgāmī kāya-sākṣī punar mataḥ || 6.43 ||
```

The first half completes the question about intermingling. The second introduces
a new designation and asks how the peace of cessation can be witnessed.

The study follows `Vasubandhu/Sources/vakobhau.txt`, lines 1090–1091.
Compare [Pradhan, pp. 363–364](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=191) and [Gokhale, p. 94, VI.44](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **tat-pāñcavidhyāt** | neuter ablative singular compound | because of its fivefold differentiation |
| **pañca eva** | numeral plus emphatic particle | exactly five |
| **śuddhāvāsa-upapattayaḥ** | feminine nominative plural compound | rebirths in the Pure Abodes |
| **nirodha-lābhī** | masculine nominative singular compound | one who possesses attainment of cessation |
| **anāgāmī** | masculine nominative singular | non-returner |
| **kāya-sākṣī** | masculine nominative singular compound | bodily witness |
| **punaḥ** | indeclinable | further, in turn |
| **mataḥ** | masculine nominative singular past participle | is regarded or held to be |

```text
# tokens: tat-pāñcavidhyāt pañca eva śuddhāvāsa-upapattayaḥ nirodha-lābhī anāgāmī kāya-sākṣī punaḥ mataḥ
```

## 4. Grammar

The ablative *tat-pāñcavidhyāt* looks back to the cultivation just described.
*Eva* restricts the number. *Punaḥ* changes the inquiry. Resolve *lābhy anāgāmī*
to *lābhī + anāgāmī*. The prose explains possession by *nirodhalābho ’syāsti*.
The three singular nominatives share the subject of *mataḥ*.

```nltk-fcfg
% start S
# tokens: tat-pāñcavidhyāt pañca eva śuddhāvāsa-upapattayaḥ nirodha-lābhī anāgāmī kāya-sākṣī punaḥ mataḥ
S[SEM=<(?abodes & ?name)>] -> ABODES[SEM=?abodes] NAME[SEM=?name]
ABODES[SEM=<(?why(mixing)&?five(?births))>] -> WHY[CASE=abl,NUM=sg,SEM=?why] FIVE[SEM=?five] ONLY BIRTHS[CASE=nom,NUM=pl,SEM=?births]
NAME[SEM=<(?possess(?person)&?witness(?person))>] -> POSSESS[CASE=nom,NUM=?n,SEM=?possess] PERSON[CASE=nom,NUM=?n,SEM=?person] WITNESS[CASE=nom,NUM=?n,SEM=?witness] AGAIN HELD[CASE=nom,NUM=?n]
WHY[CASE=abl,NUM=sg,SEM=<\x.FiveGrades(x)>] -> 'tat-pāñcavidhyāt'
FIVE[SEM=<\x.Five(x)>] -> 'pañca'
ONLY -> 'eva'
BIRTHS[CASE=nom,NUM=pl,SEM=<births>] -> 'śuddhāvāsa-upapattayaḥ'
POSSESS[CASE=nom,NUM=sg,SEM=<\x.Has(x,cessation)>] -> 'nirodha-lābhī'
PERSON[CASE=nom,NUM=sg,SEM=<practitioner>] -> 'anāgāmī'
WITNESS[CASE=nom,NUM=sg,SEM=<\x.BodilyWitness(x)>] -> 'kāya-sākṣī'
AGAIN -> 'punaḥ'
HELD[CASE=nom,NUM=sg] -> 'mataḥ'
```

```nltk-dep
'śuddhāvāsa-upapattayaḥ' -> 'tat-pāñcavidhyāt' | 'pañca' | 'mataḥ'
'pañca' -> 'eva'
'anāgāmī' -> 'nirodha-lābhī'
'mataḥ' -> 'anāgāmī' | 'kāya-sākṣī' | 'punaḥ'
```

## 5. Translation

### Literal Translation

> From its fivefold differentiation there are precisely five rebirths in the
> Pure Abodes. Further, the non-returner possessing cessation is regarded as a
> bodily witness.

### Bhāṣya-informed study translation

> The five grades of intermingled cultivation of the fourth dhyāna account for
> exactly five kinds of rebirth in the Pure Abodes. A non-returner who possesses
> the attainment of cessation is called a bodily witness.

## 6. Philosophical Translation

“How does one realize it directly through the body?” The answer turns on
*vyutthāya*, having emerged. The body is the Basis during cessation. On
emergence the practitioner experiences a previously unknown bodily peace
accompanied by Cognition and recognizes what the attainment was like.

## 7. Technical Vocabulary

**`Vyavakīrṇa-bhāvanā` — five grades of intermingled cultivation**

The Bhāṣya grades mixed cultivation in five progressively developed forms. It
gives the following Consciousness-moment counts:

| Grade | Moments of Consciousness |
|---|---:|
| first | 3 |
| second | 6 |
| third | 9 |
| fourth | 12 |
| fifth | 15 |

Each grade preserves the same contaminated–uncontaminated architecture while
extending its cultivated scope. The numbers belong to the reported technical
analysis; they should be read with VAK 6.42's caution concerning exact
moment-level control.

**`Śuddhāvāsa-upapatti` — five Pure-Abode rebirths**

The five cultivation grades correspond in order to the five Pure-Abode rebirths:

```text
MixedCultivationGrade[n]
    → PureAbodeRebirth[n]
```

The Bhāṣya says specifically that the **sāsrava**, contaminated, component
causes rebirth there. The uncontaminated component does not produce rebirth
merely because it participates in the same mixed practice.

A reported alternative derives the five Pure Abodes from predominance of the
five faculties beginning with faith. The Bhāṣya records but does not develop
that view here.

**`Nirodha-lābhin` — attainer of cessation**

A **nirodhalābhin** possesses attainment of **nirodha-samāpatti**, the
attainment of cessation. In the present classification this person is already a
non-returner.

**`Kāya-sākṣin` — bodily witness**

Any non-returner who has attained cessation is called a **bodily witness**. The
initial explanation says that a nirvāṇa-like dharma is directly realized through
the body because Consciousness is absent and the occurrence depends upon the
bodily Basis.

Vasubandhu then refines this explanation. The witnessing is not a concealed
cognitive perception during cessation:

```text
entry into cessation attainment
    → Consciousness absent
    → cessation supported by bodily continuum
    → emergence
    → unprecedented bodily tranquility with Cognition
    → recognition: cessation is peaceful and nirvāṇa-like
    → bodily witnessing established
```

The body bears the attained transformation; Cognition recognizes its peace upon emergence.

**`Sākṣātkriyā` — direct realization**

The Bhāṣya defines direct realization or making-present through two factors:

```text
prāpti
    attainment

jñāna
    Knowing

prāpti + jñāna
    → pratyakṣīkāra / sākṣātkriyā
```

These factors need not occur as one simultaneous conscious event. In
this case, attainment belongs to cessation without Consciousness and Knowing
to emergence from it.

**`Śaikṣa-bheda` — no additional trainee class**

The bodily witness is not separately counted among the eighteen trainees. Those
basic classifications rest upon the three uncontaminated trainings and their
fruits, whereas cessation attainment supplies neither such a training nor its
fruit. **Kāyasākṣin** is therefore a cross-cutting qualification of a
non-returner, not another Noble fruit-position.

**`Sthūla / sūkṣma-bheda` — coarse and fine classification**

Vasubandhu closes by calling the foregoing non-returner distinctions coarse.
Fine differentiation yields thousands of variants through faculty grade, ground,
lineage type, station, and degree of detachment. For an intermediate-existence
completer, the explicit reckoning is six lineages times nine detachment
positions times sixteen stations times three faculty grades, or 2,592. Repeating
it for the five form-realm non-returner types gives 12,960. The named classes
are stable projections over a much richer causal field, not exhaustive personal
essences.

## 8. Logical Determination

The first judgment relates two fivefold series. The second names one qualified
non-returner. The prose tests use two occasions so that the subsequent
recognition cannot be read back into cessation.

```nltk-sem
abodes : (FiveGrades(mixing) & Five(births))
name : (Has(practitioner,cessation) & BodilyWitness(practitioner))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((FiveGrades(mixing) & Five(births)) & (Has(practitioner,cessation) & BodilyWitness(practitioner)))
# THEORY emergence
# EXPECT emergence T
(-Present(citta,during) & Present(vijnana,after) & Present(peace,after))
# THEORY simultaneous
# EXPECT simultaneous F
(Present(citta,during) & Present(peace,after))
```

```nltk-valuation
mixing => mixing
births => births
practitioner => practitioner
cessation => cessation
citta => citta
during => during
vijnana => vijnana
after => after
peace => peace
FiveGrades => {mixing}
Five => {births}
Has => {(practitioner,cessation)}
BodilyWitness => {practitioner}
Present => {(vijnana,after),(peace,after)}
```

## 9. Interpretive Note

The first explanation appeals to *cittābhāva*. The second begins *evaṃ tu
bhavitavyam*, “but it should be understood this way”. The text distinguishes
direct realization through attainment and through Knowing. It supplies no report
of a Citta observing its own absence.

## 10. OWL++ Seed

```text
Class: MixedCultivationGrade
Class: PureAbodeRebirth
Class: ContaminatedComponent
Class: NonReturner
Class: AttainmentOfCessation
  SanskritLabel: nirodhasamāpatti
Class: BodilyWitness
  SanskritLabel: kāyasākṣin
Class: BodilyTranquility
Class: Attainment
  SanskritLabel: prāpti
Class: Knowing
  SanskritLabel: jñāna
Class: DirectRealization
  SanskritLabel: sākṣātkriyā

ObjectProperty: correspondsInOrderTo
ObjectProperty: containsComponent
ObjectProperty: causesRebirthIn
ObjectProperty: attains
ObjectProperty: supportedBy
ObjectProperty: emergesWith
ObjectProperty: recognizes
ObjectProperty: jointlyConstitutes

MixedCultivationGrade correspondsInOrderTo PureAbodeRebirth
MixedCultivationGrade containsComponent ContaminatedComponent
ContaminatedComponent causesRebirthIn PureAbode
NonReturner attains AttainmentOfCessation
AttainmentOfCessation supportedBy BodilyContinuum
BodilyWitness emergesWith BodilyTranquility
Knowing recognizes BodilyTranquility
Attainment jointlyConstitutes DirectRealization
Knowing jointlyConstitutes DirectRealization

KārikāRule: Fivefold mixed cultivation corresponds to five Pure-Abode rebirths.
KārikāRule: A non-returner possessing cessation attainment is a bodily witness.
BhāṣyaRule: Citta is absent during cessation. Bodily peace is accompanied by Vijñāna upon emergence.
BhāṣyaRule: Direct realization is making-present through attainment and Knowing.
```
