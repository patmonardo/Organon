# VAK_5.39 — Why They Are Called Anuśayas

## 1. Sanskrit (Devanāgarī)

```sanskrit
अणवोऽनुगताश्चैते द्विधा चाप्यनुशेरते ।
अनुबध्नन्ति यस्माच्च तस्मादनुशयाः स्मृताः ॥ ५.३९ ॥
```

## 2. Sanskrit (IAST)

```text
aṇavo 'nugatāś caite dvidhā cāpy anuśerate |
anubadhnanti yasmāc ca tasmād anuśayāḥ smṛtāḥ || 5.39 ||
```

The previous verse ended by returning four names to the very same
anuśayas. Now the commentator asks what the names mean. Before
explaining any of the four, he asks about the word *anuśaya* itself.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *aṇavaḥ* | nominative masculine plural of *aṇu* | subtle, minute |
| *anugatāḥ* | past participle of *anu-√gam*, nominative masculine plural | following along |
| *ca* | conjunction | and |
| *ete* | demonstrative, nominative masculine plural | these |
| *dvidhā* | adverb | in two ways |
| *ca api* | connective and additive particles | and also |
| *anuśerate* | present middle, third plural of *anu-√śī* | they adhere |
| *anubadhnanti* | present active, third plural of *anu-√bandh* | they keep binding |
| *yasmāt ca* | ablative relative used causally, with conjunction | and because |
| *tasmāt* | corresponding ablative demonstrative | for that reason |
| *anuśayāḥ* | predicate noun, nominative masculine plural | anuśayas |
| *smṛtāḥ* | past passive participle of *√smṛ*, nominative masculine plural | traditionally called |

```text
# tokens: aṇavaḥ anugatāḥ ca ete dvidhā ca api anuśerate anubadhnanti yasmāt ca tasmāt anuśayāḥ smṛtāḥ
```

## 4. Grammar

**Find “these.”** Read *aṇavo ’nugatāś caite* backwards from *ete*.
Resolve *caite* into *ca* and *ete* and recover the initial *a* of *anugatāḥ* at the
avagraha. Two descriptions are already waiting for their subject.
“These [are] subtle and follow along.” No finite verb has appeared.

**Now listen for the verbs.** In *cāpy anuśerate* separate *ca*,
*api* and *anuśerate*. The ending *-rate* belongs to a third-person
plural middle form here. At the turn of the line *anubadhnanti*
is active. Keep *ete* as the subject of both verbs. What adheres
also keeps binding. The person bound becomes explicit only in the
commentary on the second verb.

**What is twofold?** Move *dvidhā* next to *anuśerate*.
The gloss repeats the verb and expands the adverb to *dvābhyāṃ
prakārābhyām*, “in two ways.” Then come *ālambanataḥ* and
*saṃprayogataḥ*. The two ways belong to adherence. Try moving
*dvidhā* back to *anugatāḥ* and the prose no longer matches.

**How far does “because” reach?** Restore *yasmāt ca* in *yasmāc ca*
and *tasmāt* in *tasmād anuśayāḥ*. We hear the last reason before
we hear the word “because.” The answer comes at the very end,
“therefore they are called anuśayas.” The commentator then goes
back to the first word, explains each expression in turn, and closes
with the plural *ebhiḥ kāraṇaiḥ*, “for these reasons.”

```nltk-fcfg
% start S
# tokens: aṇavaḥ anugatāḥ ca ete dvidhā ca api anuśerate anubadhnanti yasmāt ca tasmāt anuśayāḥ smṛtāḥ
S[SEM=<(?a & ?b & ?c & ?d)>] -> DESCRIPTION[NUM=?n,GEN=?g,REF=?x,SEM=?a] ADHERENCE[NUM=?n,REF=?x,SEM=?b] BINDING[NUM=?n,REF=?x,SEM=?c] NAME[NUM=?n,GEN=?g,REF=?x,SEM=?d]
DESCRIPTION[NUM=?n,GEN=?g,REF=?x,SEM=<(Subtle(?x) & Follows(?x))>] -> FINE[CASE=nom,NUM=?n,GEN=?g] FOLLOW[CASE=nom,NUM=?n,GEN=?g] AND THESE[CASE=nom,NUM=?n,GEN=?g,SEM=?x]
ADHERENCE[NUM=?n,REF=?x,SEM=<Ways(?x,adherence,?k)>] -> TWOFOLD[SEM=?k] AND ALSO ADHERE[NUM=?n,PERS=3,VOICE=middle]
BINDING[NUM=?n,REF=?x,SEM=<Binds(?x)>] -> BIND[NUM=?n,PERS=3,VOICE=active] BECAUSE[CASE=abl] AND
NAME[NUM=?n,GEN=?g,REF=?x,SEM=<Called(?x,?name)>] -> THEREFORE[CASE=abl] TERM[CASE=nom,NUM=?n,GEN=?g,SEM=?name] CALLED[CASE=nom,NUM=?n,GEN=?g]
FINE[CASE=nom,NUM=pl,GEN=m] -> 'aṇavaḥ'
FOLLOW[CASE=nom,NUM=pl,GEN=m] -> 'anugatāḥ'
AND -> 'ca'
THESE[CASE=nom,NUM=pl,GEN=m,SEM=<these>] -> 'ete'
TWOFOLD[SEM=<two>] -> 'dvidhā'
ALSO -> 'api'
ADHERE[NUM=pl,PERS=3,VOICE=middle] -> 'anuśerate'
BIND[NUM=pl,PERS=3,VOICE=active] -> 'anubadhnanti'
BECAUSE[CASE=abl] -> 'yasmāt'
THEREFORE[CASE=abl] -> 'tasmāt'
TERM[CASE=nom,NUM=pl,GEN=m,SEM=<anusaya>] -> 'anuśayāḥ'
CALLED[CASE=nom,NUM=pl,GEN=m] -> 'smṛtāḥ'
```

```nltk-dep
'smṛtāḥ' -> 'ete' | 'tasmāt' | 'anuśayāḥ' | 'anubadhnanti'
'anubadhnanti' -> 'anuśerate' | 'yasmāt' | 'ca'
'anuśerate' -> 'aṇavaḥ' | 'anugatāḥ' | 'dvidhā' | 'ca' | 'api'
'anugatāḥ' -> 'ca'
```

## 5. Translation

### Literal Translation

> These are subtle and follow along. They also adhere in two ways.
> And because they keep binding [one], they are therefore called
> anuśayas.

### Bhāṣya-informed study translation

> Their subtle operation is hard to discern. They follow us through
> acquisition and adhere in two ways, through Support and through
> conjunction. They keep binding us, for they recur without our trying
> to bring them about, even when we try to prevent them. For these
> reasons they are called anuśayas.

## 6. Philosophical Translation

> I made no effort to bring the attachment back. I made an effort
> to prevent it. It came back. What was I doing in the meantime?

The last question belongs to the Organon study. It turns the inquiry
back toward how I was attending to what lay before me.

## 7. Technical Vocabulary

| Expression | Study rendering | Question it answers |
|---|---|---|
| *Sūkṣmapracāratva* | Subtlety of operation | Why is it hard to discern? |
| *Prāptyanuṣaṅga* | Connection with acquisition | In what sense does it follow one? |
| *Ālambanataḥ* | Through Support | To what does it adhere by taking it as Support? |
| *Saṃprayogataḥ* | Through conjunction | With what is it conjoined? |
| *Aprayogeṇa* | Without effort to bring it about | Did I set out to produce it? |
| *Prativārayato ’pi* | Even for one trying to prevent it | Which way was my effort directed? |
| *Punaḥ punaḥ saṃmukhībhāvāt* | Because it becomes manifest again and again | How does continued binding show itself? |

## 8. Logical Determination

**Four reasons for one name.** The Bhāṣya starts each explanation
by repeating the word to be explained. Follow those four cues.
Subtlety concerns discernment. Following concerns acquisition.
Adherence concerns two relations. Binding concerns recurrence.
Only the third cue calls for a count of two.

**Three occurrences of “in two ways.”** Cover the column on the
right. Which word must you recover to decide what to put there?

| Verse | What does *dvidhā* qualify? | The division |
|---|---|---|
| [5.32ab](VAK_5.32.md#4-grammar) | Defiled Consciousness bearing anuśaya | Through those that adhere and those that no longer adhere |
| [5.38](VAK_5.38.md#4-grammar) | Separating the views | Thirty views and the six concerning discipline and observance |
| 5.39 | Adhering | Through Support and through conjunction |

The first and last rows fit inside one another. Both modes in 5.39
belong under the first way of bearing in 5.32ab. In the second way
the conjoined anuśaya has been abandoned. It no longer adheres.
And [5.18](VAK_5.18_bhasya.md#L84-L92) gives a case in which only
conjunction affords adherence, though a Support is taken.

**What effort is absent?** In [5.34](VAK_5.34_bhasya.md#L46-L55)
one attends unwisely to the very dharmas that have come into view.
Here one makes no effort to produce the affliction. Could both
descriptions hold of the same occasion? Try this case.

> I mean to stop thinking about the pleasure of the dish. To check
> whether I still want it, I dwell on the taste. The wanting returns.

For the exercise, suppose this dwelling on the taste is unwise
attention. I have supplied an instance of application in the sense
of 5.34 without giving myself the purpose of producing attachment.
The two descriptions are compatible on this reading. Whether the
actual attention was unwise is a further judgment.

The finite model distinguishes the four glosses from the proposed
example. `check` names the occasion just imagined. `Again` describes
the recurrence reported in the prose. No rule infers that resisting
an affliction brings it about.

```nltk-sem
description : (Subtle(these) & Follows(these))
adherence : Ways(these,adherence,two)
binding : Binds(these)
designation : Called(these,anusaya)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Subtle(these) & Follows(these) & Ways(these,adherence,two) & Binds(these) & Called(these,anusaya))

# THEORY grounds
# EXPECT grounds T
Explains(subtle_operation,difficulty) & Explains(acquisition,following) & Explains(recurrence,binding)

# THEORY two
# EXPECT two T
all x.(Mode(adherence,x) <-> ((x = support) | (x = conjunction)))

# THEORY displaced
# EXPECT displaced F
Ways(these,following,two) | Ways(these,binding,two)

# THEORY recurrence
# EXPECT recurrence T
Again(ordinary) & -Effort(ordinary,produce) & Again(resisted) & Effort(resisted,prevent) & -Effort(resisted,produce)

# THEORY no_effort
# EXPECT no_effort F
all x.(-Effort(x,produce) -> -Effort(x,prevent))

# THEORY exercise
# EXPECT exercise T
AttendsUnwisely(check,taste) & Effort(check,prevent) & -Effort(check,produce) & Again(check)

# THEORY intention
# EXPECT intention F
all x.all y.(AttendsUnwisely(x,y) -> Effort(x,produce))
```

```nltk-valuation
these => these
anusaya => anusaya
adherence => adherence
two => two
subtle_operation => subtle_operation
difficulty => difficulty
acquisition => acquisition
following => following
recurrence => recurrence
binding => binding
support => support
conjunction => conjunction
ordinary => ordinary
resisted => resisted
check => check
taste => taste
produce => produce
prevent => prevent
Subtle => {these}
Follows => {these}
Ways => {(these,adherence,two)}
Binds => {these}
Called => {(these,anusaya)}
Explains => {(subtle_operation,difficulty), (acquisition,following), (recurrence,binding)}
Mode => {(adherence,support), (adherence,conjunction)}
Again => {ordinary, resisted, check}
Effort => {(resisted,prevent), (check,prevent)}
AttendsUnwisely => {(check,taste)}
```

## 9. Interpretive Note

**The living individual.** The speaker in our example can say
truthfully, “I was trying to prevent it.” What that judgment tells
us about the purpose of the effort leaves open how the person
attended to the Condition. That difference gives us a question we
can put to ourselves on the next occasion.

The earlier dispute in [5.02](VAK_5.02_bhasya.md#L115-L144) remains
important. A recurrence invites an account of what makes a further
occurrence possible. The fact of recurrence alone cannot settle
the dispute over the nature of an anuśaya. See the [Workbook](../workbooks/05-anusaya/VAK_5.39-WORKBOOK.md)
and [Distillation](../workbooks/05-anusaya/VAK_5.39-DISTILLATION.md).

## 10. OWL++ Seed

```text
Claim: Accompaniment
    Subject: FollowingAlong
    Ground: ConnectionWithAcquisition

Claim: TwoModes
    Subject: Adherence
    Modes: ThroughSupport, ThroughConjunction

Claim: ContinuingBond
    Subject: ContinuedBinding
    Ground: RepeatedManifestation
    IncludesCase: RecurrenceDespiteRestraint

Example: CheckingForAttachment
    Voice: Organon
    Aim: PreventAttachment
    Attention: UnwiseAttentionToTaste
    Outcome: AttachmentRecurs
```

Keep the example separate from the claim it illustrates. The next
verse [5.40](VAK_5.40.md) returns to the question with which the
commentator opened this one.
