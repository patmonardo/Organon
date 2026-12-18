# VAK 4.108 — The Bodhisattva's Determinate Career

## 1. Sanskrit (Devanāgarī)

```sanskrit
बोधिसत्त्वः कुतो यावत् यतो लक्षणकर्मकृत् ।
सुगतिः कुलजोऽव्यक्षः पुमान् जातिस्मरोऽनिवृत् ॥ ४.१०८ ॥
```

## 2. Sanskrit (IAST)

```iast
bodhisattvaḥ kuto yāvat yato lakṣaṇakarmakṛt /
sugatiḥ kulajo 'vyakṣaḥ pumān jātismaro 'nivṛt // 4.108 //
```

The verse asks when one is properly designated a bodhisattva, then lists six
predicates of the resulting career. The Bhāṣya locates the threshold at the
beginning of action whose maturation produces the marks.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `bodhisattvaḥ` | nominative masculine singular | the person whose technical designation is being defined |
| `kutaḥ yāvat` | interrogative adverbial construction | from what point onward |
| `yataḥ` | relative adverb | from the point at which |
| `lakṣaṇa-karma-kṛt` | nominative masculine singular compound | one undertaking action directed to the marks; the Bhāṣya specifies action whose maturation produces them |
| `su-gatiḥ` | nominative masculine singular compound | one whose rebirth destination is favorable |
| `kula-jaḥ` | nominative masculine singular compound | born in an eminent family |
| `a-vyakṣaḥ` | nominative masculine singular | not impaired in Faculties, as glossed by the Bhāṣya |
| `pumān` | nominative masculine singular | male |
| `jāti-smaraḥ` | nominative masculine singular compound | remembering former births |
| `a-nivṛt` | nominative masculine singular | not turning back; non-retrogressing |

The Bhāṣya supplies `prabhṛti` and `nityam` in its explanation: the six
predicates apply continually from the threshold it identifies.

```text
# tokens: bodhisattvaḥ kutaḥ yāvat yataḥ lakṣaṇa-karma-kṛt su-gatiḥ kula-jaḥ a-vyakṣaḥ pumān jāti-smaraḥ a-nivṛt
```

## 4. Grammar

Match the question *kutaḥ* with the answer *yataḥ*. The threshold is undertaking
the action that will mature as the marks. The Bhāṣya carries “from then onward”
through all six predicates in its account.

```nltk-fcfg
% start S
# tokens: bodhisattvaḥ kutaḥ yāvat yataḥ lakṣaṇa-karma-kṛt su-gatiḥ kula-jaḥ a-vyakṣaḥ pumān jāti-smaraḥ a-nivṛt
S[SEM=<(?question & ?answer & ?predicates)>] -> QUESTION[SEM=?question, BODHISATTVA=?ref_bodhisattva] ANSWER[SEM=?answer, BODHISATTVA=?ref_bodhisattva] PREDICATES[SEM=?predicates, BODHISATTVA=?ref_bodhisattva]
QUESTION[SEM=<(AsksFromWhen(?bodhisattva))>, BODHISATTVA=?bodhisattva] -> TITLE[CASE=nom, NUM=sg, SEM=?bodhisattva] FROM[FORM=adverb] LIMIT[FORM=particle]
TITLE[CASE=nom, NUM=sg, SEM=<bodhisattva>] -> 'bodhisattvaḥ'
FROM[FORM=adverb] -> 'kutaḥ'
LIMIT[FORM=particle] -> 'yāvat'
ANSWER[SEM=<(BeginsWith(?bodhisattva,?mark_action))>, BODHISATTVA=?bodhisattva] -> SINCE[FORM=adverb] UNDERTAKING[CASE=nom, NUM=sg, SEM=?mark_action]
SINCE[FORM=adverb] -> 'yataḥ'
UNDERTAKING[CASE=nom, NUM=sg, SEM=<mark_action>] -> 'lakṣaṇa-karma-kṛt'
PREDICATES[SEM=<(Attributes(?bodhisattva,?favorable) & Attributes(?bodhisattva,?eminent) & Attributes(?bodhisattva,?unimpaired) & Attributes(?bodhisattva,?male) & Attributes(?bodhisattva,?recall) & Attributes(?bodhisattva,?persistence))>, BODHISATTVA=?bodhisattva] -> DESTINY[CASE=nom, NUM=sg, SEM=?favorable] BIRTH[CASE=nom, NUM=sg, SEM=?eminent] FACULTIES[CASE=nom, NUM=sg, SEM=?unimpaired] PERSON[CASE=nom, NUM=sg, SEM=?male] MEMORY[CASE=nom, NUM=sg, SEM=?recall] RESOLVE[CASE=nom, NUM=sg, SEM=?persistence]
DESTINY[CASE=nom, NUM=sg, SEM=<favorable>] -> 'su-gatiḥ'
BIRTH[CASE=nom, NUM=sg, SEM=<eminent>] -> 'kula-jaḥ'
FACULTIES[CASE=nom, NUM=sg, SEM=<unimpaired>] -> 'a-vyakṣaḥ'
PERSON[CASE=nom, NUM=sg, SEM=<male>] -> 'pumān'
MEMORY[CASE=nom, NUM=sg, SEM=<recall>] -> 'jāti-smaraḥ'
RESOLVE[CASE=nom, NUM=sg, SEM=<persistence>] -> 'a-nivṛt'
```

```nltk-dep
'kutaḥ' -> 'bodhisattvaḥ' | 'yāvat' | 'lakṣaṇa-karma-kṛt' | 'a-nivṛt'
'lakṣaṇa-karma-kṛt' -> 'yataḥ'
'a-nivṛt' -> 'su-gatiḥ' | 'kula-jaḥ' | 'a-vyakṣaḥ' | 'pumān' | 'jāti-smaraḥ'
```

## 5. Translation

### Literal Translation
> From what point onward is one called a bodhisattva? From the time one
> undertakes action whose maturation produces the marks. Thereafter: a
> favorable rebirth destination, birth in an eminent family, unimpaired
> Faculties, male embodiment, memory of former births, and non-retrogression.

### Bhāṣya-informed study translation

> From what point onward is one called a bodhisattva? From the time one undertakes
> action whose maturation produces the marks. Thereafter one has a favorable
> rebirth destination, is born in an eminent family, has unimpaired Faculties,
> is male, remembers former births, and does not turn back.

## 6. Philosophical Translation

> From what point onward is one called a bodhisattva? From the time one undertakes action whose maturation produces the marks. Thereafter: a favorable rebirth destination, birth in an eminent family, unimpaired Faculties, male embodiment, memory of former births, and non-retrogression.

## 7. Technical Vocabulary

- **`Lakṣaṇa-karmakṛt`** — one undertaking action for the marks. The Bhāṣya
  clarifies this as action whose maturation produces the marks.
- **`Niyatipatita`** — entered into certainty. In the Bhāṣya, this
  determination begins with mark-producing action.
- **`Sugati`** — favorable rebirth destination. The Bhāṣya specifies birth
  among gods or humans.
- **`Kulaja`** — born in an eminent family. The Bhāṣya names kṣatriya,
  brahmin, and wealthy householder lineages; this is its inherited social
  classification.
- **`Avyakṣa`** — unimpaired in Faculties, explicitly glossed by the Bhāṣya
  as `avikalendriya`.
- **`Jātismara`** — remembering former births.
- **`Anivṛt` / `anivartaka`** — not turning back. The Bhāṣya explains this
  as not being wearied in working for beings' welfare by suffering or their
  opposition.
- **`Apaṇakrīta dāsa`** — the Bhāṣya's “unbought slave” image for a bodhisattva
  who, without conceit and from compassion, bears hardship in service of
  beings. It is a historical metaphor, not an endorsement of slavery.

## 8. Logical Determination

The predicates record this text’s account of the bodhisattva in certainty. Use the
temporal distinction between undertaking the action and displaying its marks to
test when this designation begins.

```nltk-sem
question : AsksFromWhen(bodhisattva)
answer : BeginsWith(bodhisattva,mark_action)
predicates : Attributes(bodhisattva,favorable) & Attributes(bodhisattva,eminent) & Attributes(bodhisattva,unimpaired) & Attributes(bodhisattva,male) & Attributes(bodhisattva,recall) & Attributes(bodhisattva,persistence)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(AsksFromWhen(bodhisattva)) & (BeginsWith(bodhisattva,mark_action)) & (Attributes(bodhisattva,favorable) & Attributes(bodhisattva,eminent) & Attributes(bodhisattva,unimpaired) & Attributes(bodhisattva,male) & Attributes(bodhisattva,recall) & Attributes(bodhisattva,persistence))

# THEORY prospective
# EXPECT prospective T
BeginsWith(bodhisattva,mark_action) & MaturesAs(mark_action,marks)

# THEORY await_maturation
# EXPECT await_maturation F
MaturesAs(mark_action,marks) & BeginsWith(bodhisattva,marks)
```

```nltk-valuation
bodhisattva => bodhisattva_d
mark_action => mark_action_d
favorable => favorable_d
eminent => eminent_d
unimpaired => unimpaired_d
male => male_d
recall => recall_d
persistence => persistence_d
marks => marks_d
AsksFromWhen => {bodhisattva_d}
BeginsWith => {(bodhisattva_d,mark_action_d)}
Attributes => {(bodhisattva_d,favorable_d), (bodhisattva_d,eminent_d), (bodhisattva_d,unimpaired_d), (bodhisattva_d,male_d), (bodhisattva_d,recall_d), (bodhisattva_d,persistence_d)}
MaturesAs => {(mark_action_d,marks_d)}
```

## 9. Interpretive Note

**Translation note.** The family and bodily qualifications are reported as the Bhāṣya's own
historical claims. Its servant image and social language are likewise
attributed to the source. The Bhāṣya says that from this point onward these
conditions apply continually and that the person has entered certainty. It explains favorable
destination as birth among gods or humans; specifies kṣatriya, brahmin, and
wealthy householder families; and glosses `avyakṣa` as having unimpaired
Faculties. It defines non-retrogression practically: suffering and the
opposition of beings do not wear down the commitment to their welfare.

Here the text does give a clear “from then onward” account. The Bhāṣya says
`tasmāt kālāt prabhṛti nityam`—from that time onward, continually—and
defines *sugati* as birth among gods or humans. This is the strongest local
basis so far for the intuition of favorable or “proper” births across a
bodhisattva career. The threshold, however, is the beginning of action whose
maturation produces the marks, not *bhavāgra-cetanā*. The previous verse's
worldly maturation ranking and this verse's bodhisattva trajectory are
related topics, not an identity asserted by the source.

The same care applies to the Arya/Tantra connection. This passage offers a
determinate Path trajectory and a continuing pattern across births, but
does not name Tantra. The Bhāṣya's specific family and bodily predicates,
including its male-only claim, are historical doctrine and should not be
silently adopted as contemporary or project-wide norms. Its account of
non-retrogression is also practical: the bodhisattva does not abandon beings'
welfare when faced with suffering or opposition.

The source unit is `[265|10–11]–[265|26]`. It stops before the next question
at `[265|26–27]`, which introduces how the action producing the marks is
undertaken.

**Former Philosophical Translation.**
> The technical designation begins not with aspiration alone, nor only when
> the marks are already manifest, but when action whose maturation is those
> marks has begun. The Bhāṣya treats this as entry into certainty: a future
> career is now organized through recurring rebirth, Faculties, memory, and
> practical non-retrogression.

## 10. OWL++ Seed

```text
Class: BodhisattvaInTechnicalSense
Class: MarkMaturationAction
Class: EntryIntoCertainty
Class: FavorableRebirthDestination
Class: EminentFamily
Class: UnimpairedFaculties
Class: MemoryOfFormerBirths
Class: NonRetrogression
Class: WelfareOfBeings

Rule: BodhisattvaThreshold
  begins = MarkMaturationAction
  resultsIn = EntryIntoCertainty

Rule: CareerPredicates
  appliesFrom = EntryIntoCertainty
  predicates = FavorableRebirthDestination + EminentFamily
               + UnimpairedFaculties + MemoryOfFormerBirths
               + NonRetrogression

Rule: NonRetrogression
  preserves = WelfareOfBeings
  despite = Suffering + OppositionFromBeings

Attribution: EminentFamilyAndMaleEmbodiment
  status = BhāṣyaHistoricalClaim
```
