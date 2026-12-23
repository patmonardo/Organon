# VAK_6.55 — Where Seeing Begins and Arhatship Completes

## 1. Sanskrit (Devanāgarī)

```sanskrit
कामे त्रयाप्तिरन्त्यस्य त्रिषु नोर्ध्वं हि दृक्पथः ।
असंवेगादिह विधा तत्र निष्ठेति चागमात् ॥ ६.५५ ॥
```

## 2. Sanskrit (IAST)

```text
kāme trayāptir antyasya triṣu nordhvaṃ hi dṛkpathaḥ |
asaṃvegād iha vidhā tatra niṣṭheti cāgamāt || 6.55 ||
```

In [6.54](VAK_6.54.md) the wheel begins to turn in the listener.
Where can that first turn take place? The [Bhāṣya](VAK_6.55_bhasya.md)
asks the question by considering someone already free of passion
for the Desire Realm. Why should such a person, born higher up,
be unable to attain the fruit of non-return there?

`vakobhau.txt` lines 1114–1115 give *trayāptiḥ antyasya* and
*nordhva*. Apply external sandhi in the first and restore the nasal
in the second with *nordhvaṃ* in [Pradhan, p. 372](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=196).
Compare *n ordhvam* in [Gokhale, p. 95, VI.56](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13).

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| **kāme** | masculine locative singular | in the Desire Realm |
| **traya-āptiḥ** | feminine nominative singular compound | attainment of the three [fruits] |
| **antyasya** | neuter genitive singular adjective | of the last [fruit] |
| **triṣu** | locative plural numeral | in the three [Realms] |
| **na** | negation | negates the occurrence of Seeing above |
| **ūrdhvam** | adverb | above [the Desire Realm] |
| **hi** | explanatory particle | for, answering the question about the third fruit |
| **dṛk-pathaḥ** | masculine nominative singular compound | Path of Seeing |
| **asaṃvegāt** | masculine ablative singular | for lack of urgency |
| **iha** | adverb | here, in the Desire Realm |
| **vidhā** | feminine nominative singular | undertaking, glossed as the beginning of the Path |
| **tatra** | adverb | there, above |
| **niṣṭhā** | feminine nominative singular | completion |
| **iti** | quotation particle | closes both clauses of the citation |
| **ca** | coordinating particle | adds a second warrant |
| **āgamāt** | masculine ablative singular | on the authority of scripture |

```text
# tokens: kāme traya-āptiḥ antyasya triṣu na ūrdhvam hi dṛk-pathaḥ asaṃvegāt iha vidhā tatra niṣṭhā iti ca āgamāt
```

## 4. Grammar

**What is counted?** In *traya + āptiḥ* the two vowels coalesce.
The prose expands the compound to *trayāṇāṃ śrāmaṇyaphalānāṃ
prāptiḥ*. The genitive in the second clause makes the same relation
explicit. Supply *antyasya [phalasya āptiḥ] triṣu [dhātuṣu]*.
The first “three” counts fruits. The second counts Realms. The
Bhāṣya supplies the restriction *eva* in *kāmadhātāv eva* and
reinforces it with *nānyatra*, “nowhere else.”

**What does the negation govern?** *Trayāptiḥ + antyasya* gives
*trayāptir antyasya*. In *na + ūrdhvam* the vowels give *o*,
and *-m* before *hi* appears as anusvāra. The commentary restores
both the comparison and the verb in *ūrdhvaṃ hi kāmadhātor
darśanamārgo nāsti*. The subject of *nāsti* is Seeing. The
previous clause has just admitted attainment of the last fruit above.

**Two ablatives.** *Asaṃvegāt + iha* gives *asaṃvegād iha*.
The prose inserts *rūpadhātau tu* immediately before this pāda.
That locative limits the first explanation to Form. With *iha*
a quotation begins. *Niṣṭhā + iti* gives *niṣṭheti*, closing
both nominal clauses. *Ca + āgamāt* gives *cāgamāt*. The second
ablative tells us how we know. The commentary distinguishes the
reasoning (*yukti*) from the textual warrant (*āgama*).

The grammar supplies the ellipsis in *antyasya triṣu*. It takes
the scope of *asaṃvegāt* and the five persons of the quotation
from the prose. The dependency tree attaches *triṣu* to the
surviving genitive in the elliptical clause.

```nltk-fcfg
% start S
# tokens: kāme traya-āptiḥ antyasya triṣu na ūrdhvam hi dṛk-pathaḥ asaṃvegāt iha vidhā tatra niṣṭhā iti ca āgamāt
S[SEM=<(?fruits & ?reason & ?citation)>] -> FRUITS[SEM=?fruits] REASON[SEM=?reason] CITATION[SEM=?citation]
FRUITS[SEM=<(?three(?here) & ?realms(?last))>] -> WHERE[CASE=loc,NUM=sg,SEM=?here] GAIN[CASE=nom,NUM=sg,SEM=?three] LAST[CASE=gen,GEN=n,NUM=sg,SEM=?last] RANGE[CASE=loc,NUM=pl,SEM=?realms]
REASON[SEM=<(?neg(?above(?path)) & ?cause)>] -> NEG[SEM=?neg] ABOVE[SEM=?above] FOR[ROLE=reason] PATH[CASE=nom,NUM=sg,SEM=?path] LACK[CASE=abl,SEM=?cause]
CITATION[SEM=<(?source & ?words)>] -> WORDS[SEM=?words] END[ROLE=quote] AND[ROLE=addition] TEXT[CASE=abl,SEM=?source]
WORDS[SEM=<(?start(?here) & ?finish(?there))>] -> HERE[SEM=?here] START[CASE=nom,GEN=f,NUM=sg,SEM=?start] THERE[SEM=?there] FINISH[CASE=nom,GEN=f,NUM=sg,SEM=?finish]
WHERE[CASE=loc,NUM=sg,SEM=<desire>] -> 'kāme'
GAIN[CASE=nom,NUM=sg,SEM=<\z.all x y.((FirstThree(x) & Realm(y)) -> (Attainable(x,y) <-> (y = z)))>] -> 'traya-āptiḥ'
LAST[CASE=gen,GEN=n,NUM=sg,SEM=<arhat>] -> 'antyasya'
RANGE[CASE=loc,NUM=pl,SEM=<\z.all x.(Realm(x) -> Attainable(z,x))>] -> 'triṣu'
NEG[SEM=<\P.-P>] -> 'na'
ABOVE[SEM=<\z.exists x.(Higher(x) & BeginsIn(z,x))>] -> 'ūrdhvam'
FOR[ROLE=reason] -> 'hi'
PATH[CASE=nom,NUM=sg,SEM=<seeing>] -> 'dṛk-pathaḥ'
LACK[CASE=abl,SEM=<Lacks(ordinaryform,urgency)>] -> 'asaṃvegāt'
HERE[SEM=<desire>] -> 'iha'
START[CASE=nom,GEN=f,NUM=sg,SEM=<\x.BeginsIn(five,x)>] -> 'vidhā'
THERE[SEM=<above>] -> 'tatra'
FINISH[CASE=nom,GEN=f,NUM=sg,SEM=<\x.EndsIn(five,x)>] -> 'niṣṭhā'
END[ROLE=quote] -> 'iti'
AND[ROLE=addition] -> 'ca'
TEXT[CASE=abl,SEM=<Cites(scripture,five)>] -> 'āgamāt'
```

```nltk-dep
'traya-āptiḥ' -> 'kāme' | 'antyasya' | 'dṛk-pathaḥ'
'antyasya' -> 'triṣu'
'dṛk-pathaḥ' -> 'na' | 'ūrdhvam' | 'hi' | 'asaṃvegāt' | 'āgamāt'
'āgamāt' -> 'iti' | 'ca'
'iti' -> 'vidhā' | 'niṣṭhā'
'vidhā' -> 'iha'
'niṣṭhā' -> 'tatra'
```

## 5. Translation

### Literal Translation

> In Desire, attainment of the three. Of the last, in the three.
> For there is no Path of Seeing above, for lack of urgency
> and on scriptural authority, “Here the undertaking, there
> the completion.”

### Bhāṣya-informed study translation

> The first three fruits can be attained only in the Desire Realm,
> arhatship in any of the three Realms. For the Path of Seeing
> does not arise above the Desire Realm. In the Form Realm ordinary
> beings lack urgency. Scripture also says of five non-returners,
> “Here is the beginning of the Path, there its completion.”

## 6. Philosophical Translation

Someone born in the Form Realm may already be free of passion
for the pleasures of Desire. What still holds that person?
The pleasure of attainment itself. Someone else, born in that
same Realm having already entered the Path, can bring it to
completion there. The difference lies in what began here.

## 7. Technical Vocabulary

**Āpti and prāpti.** The question concerns the event of acquiring
a fruit. The non-returner who is born above has already attained
the third fruit. The locatives specify
the Realm of the practitioner's birth. The meditative ground
on which Seeing depends is a separate question.

**Avītarāga and vītarāga.** The first two fruits are attained
while some passion for Desire remains. The third presents the
difficulty. [6.30](VAK_6.30.md) allows a practitioner who has
already abandoned all nine grades to approach non-return directly.
[6.31](VAK_6.31.md) places establishment in that fruit at the
sixteenth moment. How could one get to that moment without the
fifteen moments of Seeing in [6.28](VAK_6.28.md)?

**Śravaṇa and ālambana.** For the Formless Realm the commentary
gives two reasons. A listener needs to hear the teaching. Seeing
also requires a range of Supports which includes the suffering
of the Desire Realm from the very first Acceptance in
[6.26](VAK_6.26.md). Yaśomitra cites [8.21](../08-samapatti/VAK_8.21_bhasya.md)
to specify the restriction on the principal wholesome formless
attainments. Contaminated Things of a lower ground fall outside
their range.

**Saṃvega and saṅga.** In Form, ordinary beings cling to the
pleasure of meditative attainment, *samāpatti-sukha*. Painful
feeling is absent. They experience no urgency to undertake
the Path. The [textual note](VAK_6.55_bhasya.md#5-translation-and-interpretation)
distinguishes the attested *saṅga* in the compound from the
proposed restoration of *saṃvega* in the next sentence.

**Vidhā and niṣṭhā.** The Bhāṣya identifies the undertaking
as *mārgārambha*, beginning the Path, by reference to its
function as a means to Nirvāṇa. “There” belongs to the five
cases cited from [6.37](VAK_6.37.md). [6.38](VAK_6.38.md)
also allows completion in this very life.

## 8. Logical Determination

*Attainable* expresses possibility in a Realm of birth. The
two sets of three in the first line determine twelve answers.
*BeginsIn* records where Seeing can first arise. For the five
persons of the citation it records where their Path began.
*Above* abbreviates the destination in the quotation and is
excluded from the enumeration of Realms.

The direct route to non-return requires entry into Seeing in
the same Realm. Prior dispassion alone would admit the very
case the commentary rules out. The last two tests ask whether
a place of completion must allow entry and whether everyone
must finish above.

```nltk-sem
three : all x y.((FirstThree(x) & Realm(y)) -> (Attainable(x,y) <-> (y = desire)))
last : all x.(Realm(x) -> Attainable(arhat,x))
above : -exists x.(Higher(x) & BeginsIn(seeing,x))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
((all x y.((FirstThree(x) & Realm(y)) -> (Attainable(x,y) <-> (y = desire)))) & (all x.(Realm(x) -> Attainable(arhat,x))) & -exists x.(Higher(x) & BeginsIn(seeing,x)) & Lacks(ordinaryform,urgency) & Cites(scripture,five) & BeginsIn(five,desire) & EndsIn(five,above))
# THEORY direct
# EXPECT direct T
all x.(DirectNonreturn(x) -> (BeginsIn(seeing,x) & Attainable(nonreturn,x)))
# THEORY dispassion_suffices
# EXPECT dispassion_suffices F
all x.(PriorDispassionPossible(x) -> DirectNonreturn(x))
# THEORY form
# EXPECT form T
(ClingsTo(ordinaryform,pleasure) & Lacks(ordinaryform,painfulfeeling) & Requires(entry,urgency))
# THEORY formless
# EXPECT formless T
(Lacks(formless,hearing) & Lacks(formless,lowersupport) & Requires(listener,hearing) & Requires(seeing,lowersupport))
# THEORY completion_implies_entry
# EXPECT completion_implies_entry F
all x.(Attainable(arhat,x) -> BeginsIn(seeing,x))
# THEORY must_finish_above
# EXPECT must_finish_above F
all x.(Attainable(arhat,x) -> Higher(x))
```

```nltk-valuation
desire => desire
form => form
formless => formless
arhat => arhat
nonreturn => nonreturn
seeing => seeing
ordinaryform => ordinaryform
urgency => urgency
scripture => scripture
five => five
above => above
pleasure => pleasure
painfulfeeling => painfulfeeling
entry => entry
listener => listener
hearing => hearing
lowersupport => lowersupport
Realm => {desire,form,formless}
Higher => {form,formless}
FirstThree => {streamentry,oncereturn,nonreturn}
Attainable => {(streamentry,desire),(oncereturn,desire),(nonreturn,desire),(arhat,desire),(arhat,form),(arhat,formless)}
BeginsIn => {(seeing,desire),(five,desire)}
EndsIn => {(five,above)}
Cites => {(scripture,five)}
DirectNonreturn => {desire}
PriorDispassionPossible => {desire,form,formless}
Lacks => {(ordinaryform,urgency),(ordinaryform,painfulfeeling),(formless,hearing),(formless,lowersupport)}
ClingsTo => {(ordinaryform,pleasure)}
Requires => {(entry,urgency),(listener,hearing),(seeing,lowersupport)}
```

## 9. Interpretive Note

**The Bhāṣya's distinction.** *Duḥkhavedanābhāva* means the
absence of painful feeling. In the preceding account of the
wheel, the task concerning *duḥkha* was *parijñeyam*, “to be
fully known.” Freedom from the feeling tells us nothing by itself
about whether the task has been accomplished. Here it helps
explain why an ordinary being might never take up the task.

**Organon reading.** In [6.54](VAK_6.54.md#7-technical-vocabulary)
Right Samādhi was the rim by which the other factors hold together.
Here the pleasure of Samāpatti can itself become what one holds
on to. The difference matters for a genetic account of the Path.
What has the practitioner learned to do with the attainment?
A person may have gone beyond the pleasures of Desire and still
take pleasure as the measure of completion. The wheel's second turn asks what remains to be done.
The absence of pain can leave the task of Knowing suffering
entirely untouched.

## 10. OWL++ Seed

```text
Class: DesireDomain
  SanskritLabel: kāmadhātu
Class: FormDomain
  SanskritLabel: rūpadhātu
Class: FormDomainOrdinaryBeings
  SanskritLabel: rūpāvacarāḥ pṛthagjanāḥ
Class: FormlessDomain
  SanskritLabel: ārūpyadhātu
Class: PathOfSeeing
  SanskritLabel: dṛkpatha
Class: PathCommencement
  SanskritLabel: mārgārambha
Class: PathCompletion
  SanskritLabel: niṣṭhā
Class: SpiritualUrgency
  SanskritLabel: saṃvega
Class: PleasureOfAttainment
  SanskritLabel: samāpattisukha
Class: HearingOfDharma
Class: RequiredLowerRealmSupport
Class: ArhatFruit

ObjectProperty: originatesIn
ObjectProperty: attainableIn
ObjectProperty: requires
ObjectProperty: lacks
ObjectProperty: clingsTo

PathOfSeeing originatesIn DesireDomain
PathOfSeeing requires RequiredLowerRealmSupport
PathCommencement requires SpiritualUrgency
FormlessDomain lacks HearingOfDharma
FormlessDomain lacks RequiredLowerRealmSupport
FormDomainOrdinaryBeings clingsTo PleasureOfAttainment
FormDomainOrdinaryBeings lacks SpiritualUrgency
ArhatFruit attainableIn DesireDomain
ArhatFruit attainableIn FormDomain
ArhatFruit attainableIn FormlessDomain

KārikāRule: The first three fruits are attainable only in Desire and the last in all three Realms.
BhāṣyaRule: Prior dispassion still leaves Seeing necessary for direct attainment of non-return.
ĀgamaRule: The five non-returners begin here and complete there.
ProjectRule: The absence of painful feeling cannot establish full Knowing of suffering.
```
