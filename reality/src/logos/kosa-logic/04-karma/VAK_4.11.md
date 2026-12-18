# VAK_4.11 — Which Cognitions Initiate or Accompany Action?

## 1. Sanskrit (Devanāgarī)

```sanskrit
प्रवर्तकं दृष्टिहेयं विज्ञानमुभयं पुनः ।
मानसं भावनाहेयं पञ्चकं त्वनुवर्तकम् ॥ ४.११ ॥
```

## 2. Sanskrit (IAST)

```text
pravartakaṃ dṛṣṭiheyaṃ vijñānam ubhayaṃ punaḥ /
mānasaṃ bhāvanāheyaṃ pañcakaṃ tv anuvartakam // 4.11 //
```

VAK 4.10 distinguished origination that initiates an action from origination
that accompanies its performance. VAK 4.11 assigns those roles to kinds of
Cognition. The kārikā states three cases; the Bhāṣya completes the
fourfold classification by adding Pure Cognition as neither.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| pravartakam | nominative neuter singular | initiating |
| dṛṣṭi-heyam | nominative neuter singular compound adjective | to be abandoned by seeing |
| vijñānam | nominative neuter singular | Cognition |
| ubhayam | nominative neuter singular | both functions: initiating and accompanying |
| punaḥ | connective adverb | in turn; next |
| mānasam | nominative neuter singular adjective used substantivally | mental; the Bhāṣya identifies Mind-Cognition |
| bhāvanā-heyam | nominative neuter singular compound adjective | to be abandoned through cultivation |
| pañcakam | nominative neuter singular collective | the five sensory Cognitions, as specified by the Bhāṣya |
| tu | contrastive particle | however |
| anuvartakam | nominative neuter singular | accompanying during performance |

```text
# tokens: pravartakam dṛṣṭi-heyam vijñānam ubhayam punaḥ mānasam bhāvanā-heyam pañcakam tu anuvartakam
```

## 4. Grammar

The first clause identifies `dṛṣṭiheyaṃ vijñānam` as `pravartakam`. The next clause predicates `ubhayam` of `mānasaṃ bhāvanāheyam`. The final contrastive `pañcakam tu` is predicated as `anuvartakam`.

*Ubhayam* resumes both roles in 4.10. Read the first and second abandonment predicates with different Cognitions, then supply sensory Cognitions with the collective singular *pañcakam*.

```nltk-fcfg
% start S
# tokens: pravartakam dṛṣṭi-heyam vijñānam ubhayam punaḥ mānasam bhāvanā-heyam pañcakam tu anuvartakam
S[SEM=<(?seeing & ?cultivation & ?sensory)>] -> SEEING[SEM=?seeing] CULTIVATION[SEM=?cultivation] SENSORY[SEM=?sensory]
SEEING[SEM=<(Initiates(?seeing_case))>] -> INITIATOR[CASE=nom, NUM=sg] BYSEEING[CASE=nom, NUM=sg, SEM=?seeing_case] COGNITION[CASE=nom, NUM=sg]
INITIATOR[CASE=nom, NUM=sg] -> 'pravartakam'
BYSEEING[CASE=nom, NUM=sg, SEM=<seeing_case>] -> 'dṛṣṭi-heyam'
COGNITION[CASE=nom, NUM=sg] -> 'vijñānam'
CULTIVATION[SEM=<(Initiates(?cultivation_mind) & Accompanies(?cultivation_mind))>] -> BOTH[CASE=nom, NUM=sg] TURN[FORM=adverb] MIND[CASE=nom, NUM=sg] BYTRAINING[CASE=nom, NUM=sg, SEM=?cultivation_mind]
BOTH[CASE=nom, NUM=sg] -> 'ubhayam'
TURN[FORM=adverb] -> 'punaḥ'
MIND[CASE=nom, NUM=sg] -> 'mānasam'
BYTRAINING[CASE=nom, NUM=sg, SEM=<cultivation_mind>] -> 'bhāvanā-heyam'
SENSORY[SEM=<(Accompanies(?sensory) & -Initiates(?sensory))>] -> FIVE[CASE=nom, NUM=sg, SEM=?sensory] BUT[FORM=particle] FOLLOWER[CASE=nom, NUM=sg]
FIVE[CASE=nom, NUM=sg, SEM=<sensory>] -> 'pañcakam'
BUT[FORM=particle] -> 'tu'
FOLLOWER[CASE=nom, NUM=sg] -> 'anuvartakam'
```

```nltk-dep
'pravartakam' -> 'dṛṣṭi-heyam' | 'vijñānam' | 'ubhayam' | 'anuvartakam'
'ubhayam' -> 'punaḥ' | 'mānasam' | 'bhāvanā-heyam'
'anuvartakam' -> 'pañcakam' | 'tu'
```

## 5. Translation

### Literal Translation
> Cognition abandoned by seeing is initiating. Mind-Cognition abandoned
> through cultivation does both; the five [sensory Cognitions], however, are
> accompanying.

### Bhāṣya-informed study translation

> Cognition abandoned by seeing is initiating. Mind-Cognition abandoned through
> cultivation does both; the five sensory Cognitions, however, are accompanying
> only.

## 6. Philosophical Translation

> Cognition abandoned by seeing is initiating. Mind-Cognition abandoned through cultivation does both; the five [sensory Cognitions], however, are accompanying.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `vijñāna` | Cognition | classified by its role in initiating or accompanying manifestation |
| `manovijñāna` | Mind-Cognition | the mental Cognition identified by the Bhāṣya |
| `citta` | Consciousness | the causal factor discussed in the prose, distinct in expression from the verse's `vijñāna` |
| `vijñapti` | manifestation / disclosure | bodily or verbal action in its outwardly manifest mode |
| `dṛṣṭiheya` | to be abandoned by seeing | path classification of the initiating Cognition |
| `bhāvanāheya` | to be abandoned through cultivation | path classification of Mind-Cognition that performs both roles |
| `pañca vijñānakāyāḥ` | five sensory Cognitions | identified by the Bhāṣya as accompanying only |
| `anāsrava` | Pure | the Bhāṣya's fourth case, which is neither |
| `akliṣṭa` | non-afflicted | distinct from `anāsrava` in the objection |
| `mahābhūta` | Great Element | distinguished from ethical and path classification |
| `rūpa` | Form | the product whose classification is debated |

## 8. Logical Determination

The four cases cross two functions without merging them: seeing-abandoned
Consciousness initiates only; the five sensory Cognitions accompany only;
Mind-Cognition abandoned through cultivation does both; Pure Cognition
does neither. The Bhāṣya's objection tests whether a cause's Path
classification passes to produced Form and Great Elements. Its closing
answer keeps causal initiation distinct from the classification of the
produced Form.

These are examples of role eligibility. A seeing-abandoned Cognition can initiate through intervening factors. The prose excludes it from performance itself.

```nltk-sem
seeing : Initiates(seeing_case)
cultivation : Initiates(cultivation_mind) & Accompanies(cultivation_mind)
sensory : Accompanies(sensory) & -Initiates(sensory)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Initiates(seeing_case)) & (Initiates(cultivation_mind) & Accompanies(cultivation_mind)) & (Accompanies(sensory) & -Initiates(sensory))

# THEORY initiation_alone
# EXPECT initiation_alone T
Initiates(seeing_case) & -Accompanies(seeing_case)

# THEORY converse
# EXPECT converse F
all x.(Accompanies(x) -> Initiates(x))
```

```nltk-valuation
seeing_case => seeing_case_d
cultivation_mind => cultivation_mind_d
sensory => sensory_d
Initiates => {seeing_case_d, cultivation_mind_d}
Accompanies => {cultivation_mind_d, sensory_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya adds a fourth case: Pure Cognition is neither initiating nor accompanying. It also identifies the fivefold group as the five sensory Cognitions; the kārikā does not name this fourth member explicitly.

### Textual Notes

The Bhāṣya unit begins with `tatra ca` at [203|19], gives the first
recitation of VAK 4.11 at [203|20], and ends with `nobhayam anāsravam` at
[204|11] in `Vasubandhu/Sources/kosabhasya.txt`. The following question,
`kiṃ khalu yathā pravartakaṃ`, opens VAK 4.12.

The running witness alternates `pravartaka` and `pravarttaka`. The exchange
concerning produced Form, Great Elements, and abandonment is compressed;
fine speaker assignments and the exact scope of the cited Abhidharma claim
remain provisional. The fourfold conclusion itself is explicit.

### Interpretation

The fourfold account classifies Cognitions by their role relative to
manifestation, not by an all-purpose measure of their efficacy. The Bhāṣya
distinguishes an initiating causal basis from the condition present during
performance and resists automatically transferring a cause's path
classification to produced Form.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; keep it distinct from the
consciousness (*citta*) named in the Bhāṣya's causal explanation and from
manifestation (*vijñapti*). The same `avijñapti` is classified in Form Base
and Dharma Base, with *vijñāna* bearing the stated *prati* relation to it.

## 10. OWL++ Seed
