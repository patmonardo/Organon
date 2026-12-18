# VAK_4.10 — Initiating and Accompanying Action

## 1. Sanskrit (Devanāgarī)

```sanskrit
समुत्थानं द्विधा हेतुतत्क्षणोत्थानसंज्ञितम् ।
प्रवर्तकं तयोः आद्यं द्वितीयमनुवर्तकम् ॥ ४.१० ॥
```

## 2. Sanskrit (IAST)

```text
samutthānaṃ dvidhā hetu-tat-kṣaṇotthāna-saṃjñitam /
pravartakaṃ tayoḥ ādyam dvitīyam anuvartakam // 4.10 //
```

VAK 4.09 described actions and related products as wholesome or unwholesome
through their originating condition. VAK 4.10 distinguishes two functions
within that account: a causal condition that initiates action and a
contemporaneous condition that accompanies its performance.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| samutthānam | nominative neuter singular | origination; originating condition |
| dvidhā | indeclinable adverb | in two ways; twofold |
| hetu-tat-kṣaṇa-utthāna-saṃjñitam | nominative neuter singular compound | designated as causal origination and origination in that very moment |
| pravartakam | nominative neuter singular | initiating; setting into operation |
| tayoḥ | genitive dual pronoun | of those two |
| ādyam | nominative neuter singular ordinal adjective | the first |
| dvitīyam | nominative neuter singular ordinal adjective | the second |
| anuvartakam | nominative neuter singular | accompanying; continuing with |

The Bhāṣya resolves the compound as `hetusamutthāna` and
`tatkṣaṇasamutthāna`. It explains the first as projecting or initiating
action, and the second as present during the action's performance.

```text
# tokens: samutthānam dvidhā hetu-tat-kṣaṇa-utthāna-saṃjñitam pravartakam tayoḥ ādyam dvitīyam anuvartakam
```

## 4. Grammar

The first pāda predicates `dvidhā` of `samutthānam` and names its two forms in the compound `hetu-tat-kṣaṇotthāna-saṃjñitam`. In the second, `tayoḥ` introduces the pair; `ādyam` and `dvitīyam` correspond respectively to `pravartakam` and `anuvartakam`.

The first compound enumerates two origins. *Tayoḥ* recalls both, while *ādyam* and *dvitīyam* assign their respective functions.

```nltk-fcfg
% start S
# tokens: samutthānam dvidhā hetu-tat-kṣaṇa-utthāna-saṃjñitam pravartakam tayoḥ ādyam dvitīyam anuvartakam
S[SEM=<(?kinds & ?first & ?second)>] -> KINDS[SEM=?kinds] FIRST[SEM=?first] SECOND[SEM=?second]
KINDS[SEM=<(KindOf(?causal,?origin) & KindOf(?simultaneous,?origin))>] -> ORIGIN[CASE=nom, NUM=sg, SEM=?origin] COUNT[FORM=adverb] NAMES[CASE=nom, NUM=sg, SEM=?causal, SECOND=?simultaneous]
ORIGIN[CASE=nom, NUM=sg, SEM=<origin>] -> 'samutthānam'
COUNT[FORM=adverb] -> 'dvidhā'
NAMES[CASE=nom, NUM=sg, SEM=<causal>, SECOND=<simultaneous>] -> 'hetu-tat-kṣaṇa-utthāna-saṃjñitam'
FIRST[SEM=<(Initiates(?causal))>] -> STARTER[CASE=nom, NUM=sg] PARTITIVE[CASE=gen, NUM=dual] EARLIER[CASE=nom, NUM=sg, SEM=?causal]
STARTER[CASE=nom, NUM=sg] -> 'pravartakam'
PARTITIVE[CASE=gen, NUM=dual] -> 'tayoḥ'
EARLIER[CASE=nom, NUM=sg, SEM=<causal>] -> 'ādyam'
SECOND[SEM=<(Accompanies(?simultaneous))>] -> LATER[CASE=nom, NUM=sg, SEM=?simultaneous] FOLLOWER[CASE=nom, NUM=sg]
LATER[CASE=nom, NUM=sg, SEM=<simultaneous>] -> 'dvitīyam'
FOLLOWER[CASE=nom, NUM=sg] -> 'anuvartakam'
```

```nltk-dep
'samutthānam' -> 'dvidhā' | 'hetu-tat-kṣaṇa-utthāna-saṃjñitam' | 'pravartakam' | 'anuvartakam'
'pravartakam' -> 'tayoḥ' | 'ādyam'
'anuvartakam' -> 'dvitīyam'
```

## 5. Translation

### Literal Translation
> Origination is twofold, designated as causal origination and origination in
> that very moment. Of those two, the first is initiating; the second is
> accompanying.

### Bhāṣya-informed study translation

> Origination is twofold: causal origination and origination in that very
> moment. Of these, the first initiates, and the second accompanies.

## 6. Philosophical Translation

> Origination is twofold, designated as causal origination and origination in that very moment. Of those two, the first is initiating; the second is accompanying.

## 7. Technical Vocabulary

| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| `samutthāna` | origination / originating condition | distinguished into initiating and contemporaneous functions |
| `hetusamutthāna` | causal origination | projects and initiates action |
| `tatkṣaṇasamutthāna` | origination in that very moment | accompanies action during performance |
| `pravartaka` | initiating | function of the causal origination |
| `anuvartaka` | accompanying | function present during execution |
| `ākṣip` | project | causal function attributed to the initiating condition |
| `kriyākālānuvartana` | accompaniment during action | Bhāṣya's explanation of the second condition |
| `vijñapti` | manifestation / disclosure | bodily or verbal action in its outwardly manifest mode |
| `avijñapti` | non-disclosing continuity | discussed in the opening objection |
| `mahābhūta` | Great Element | material support distinguished from the agent's intention |
| `saṃvara` | restraint | its arising without Consciousness is raised as a question |

## 8. Logical Determination

An initiating condition projects action; a contemporaneous condition
accompanies its performance. Their distinct roles explain how an earlier
wrong view can initiate the action named in a scriptural sequence without
being the Consciousness present when the action occurs. The Bhāṣya tests
the need for accompaniment with the corpse comparison, then qualifies it
with restraint arising without Consciousness. Its opening questions about
the ethical status of Great Elements and concentration-born *avijñapti*
remain open.

The commentary asks whether a projected act can be performed without the concomitant condition. Its corpse example supplies the countercase.

```nltk-sem
kinds : KindOf(causal,origin) & KindOf(simultaneous,origin)
first : Initiates(causal)
second : Accompanies(simultaneous)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(KindOf(causal,origin) & KindOf(simultaneous,origin)) & (Initiates(causal)) & (Accompanies(simultaneous))

# THEORY two_roles
# EXPECT two_roles T
Initiates(causal) & Accompanies(simultaneous)

# THEORY projection_suffices
# EXPECT projection_suffices F
all x.(Projected(x) -> Executed(x))
```

```nltk-valuation
causal => causal_d
origin => origin_d
simultaneous => simultaneous_d
interrupted => interrupted_d
performed => performed_d
KindOf => {(causal_d,origin_d), (simultaneous_d,origin_d)}
Initiates => {causal_d}
Accompanies => {simultaneous_d}
Projected => {interrupted_d, performed_d}
Executed => {performed_d}
```

## 9. Interpretive Note

**Translation note.** The Bhāṣya explains the first origination as the prior condition that projects action and the second as the condition present during its performance; without the latter, the projected action would not occur, like action in a corpse. It raises but leaves unresolved the ethical classification of Great Elements and concentration-born *avijñapti*, especially restraint arising without consciousness.

### Textual Notes

The Bhāṣya unit begins at [203|05–06] and runs through [203|18–19] in
`Vasubandhu/Sources/kosabhasya.txt`; `pravartakaṃ dṛṣṭiheyaṃ vijñānam` at
[203|20] begins VAK 4.11.

The running witness reads `kukśalatvaprasaṅgaḥ` and has rough spacing in
`ākṣiptā`; the latter is divided editorially. The quoted sūtra is preserved
as transmitted rather than silently completed. The opening questions about
the ethical status of the Great Elements, concentration-born
`avijñapti`, and the divine Eye and Ear are explicitly left for further
effort in the Bhāṣya.

### Interpretation

The Bhāṣya distinguishes causal initiation from accompaniment during
performance. This lets an earlier condition—such as wrong view in the
scriptural sequence—initiate an action without being identified with the
condition present when bodily or verbal manifestation occurs. The questions
about concentration-born `avijñapti`, divine faculties, and restraint without
consciousness remain unresolved in this unit.

In the Kośa's broader system, Discriminative Cognition (*vijñāna*) governs
Mind (*manas*) and guides Dharma Base; it is distinct from consciousness
(*citta*) in the causal account here. The same `avijñapti` is classified in
Form Base and Dharma Base, with *vijñāna* bearing the stated *prati*
relation to it.

## 10. OWL++ Seed
