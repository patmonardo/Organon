# VAK_6.59 — Three Senses of Falling Away

## 1. Sanskrit (Devanāgarī)

```sanskrit
परिहाणिस्त्रिधा ज्ञेया प्राप्ताप्राप्तोपभोगतः ।
अन्त्या शास्तुरकोप्यस्य मध्या चान्यस्य तु त्रिधा ॥ ६.५९ ॥
```

## 2. Sanskrit (IAST)

```text
parihāṇis tridhā jñeyā prāptāprāptopabhogataḥ |
antyā śāstur akopyasya madhyā cānyasya tu tridhā || 6.59 ||
```

[6.58](VAK_6.58_bhasya.md) asked what an arhat can lose.
The same discourse to Ānanda now raises a more difficult case.
How can someone with mastery of the four pleasant abidings be
said to fall away from any one of them? The answer reaches
even the Teacher.

The text follows `vakobhau.txt` lines 1122–1123 and
[Pradhan, p. 377](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=198).
[Gokhale, p. 95, VI.60](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=13)
puts the three members first, with the ablative plural ending
*-ebhyaḥ*, and reads *parihāṇis tridhā matā*. His *madhyā 'py*
makes the additive force of *madhyā ca* especially clear.

## 3. Lexical Analysis

| Pada | Morphology | Force here |
|---|---|---|
| **parihāṇiḥ** | feminine nominative singular | falling away, decline |
| **tridhā** | numeral adverb | in three ways, introducing a division |
| **jñeyā** | gerundive of √jñā, feminine nominative singular | is to be understood |
| **prāpta-** | past passive participle of *pra-√āp* | what one has attained |
| **aprāpta-** | negated participial stem | what one has yet to attain |
| **upabhogataḥ** | final member with adverbial *-tas* | with respect to use or enjoyment |
| **antyā** | feminine nominative singular | the last [kind of falling away] |
| **śāstuḥ** | genitive singular of *śāstṛ* | of the Teacher |
| **akopyasya** | masculine genitive singular | of the immovable [arhat] |
| **madhyā** | feminine nominative singular | the middle [kind] |
| **ca** | additive particle | also, retaining the last kind |
| **anyasya** | masculine genitive singular | of another [arhat] |
| **tu** | contrastive particle | marks the remaining case |
| **tridhā** | numeral adverb | in all three ways, now applied to a person |

```text
# tokens: parihāṇiḥ tridhā₁ jñeyā prāpta- aprāpta- upabhogataḥ antyā śāstuḥ akopyasya madhyā ca anyasya tu tridhā₂
```

## 4. Grammar

**One noun and three respects.** *Parihāṇiḥ* becomes *parihāṇis*
before *tridhā*. The gerundive *jñeyā* agrees with the noun.
Read *prāpta + aprāpta + upabhogataḥ*. The first junction gives
*ā*, the second *o*. The ending *-tas* serves the entire list.
The commentary repeats *parihāṇiḥ* with each member and gives
each its own *yadi* clause.

**What the prose supplies.** *Antyā* and *madhyā*
are feminine because they resume *parihāṇiḥ*. The masculine
genitives tell us to whom each applies. Read *śāstuḥ + akopyasya*
as *śāstur akopyasya*. The break in sense comes between these
genitives. Supply *antyā [parihāṇiḥ] śāstuḥ* and *akopyasya
[madhyā ca antyā ca]*. The prose actually says *sā ca
aprāptaparihāṇiś ca*. “That one” (*sā*) carries the last kind
forward. In *anyasyārhataḥ* the prose supplies the noun qualified
by “another,” and *api* adds the first kind to the other two.

**Where the list ends.** *Ca + anyasya* gives *cānyasya*.
Syntactically *ca* belongs with *madhyā*. *Anyasya tu* begins
the final case. The opening *tridhā* counts the senses of a word.
The closing *tridhā* says how many apply to this arhat. The
indices distinguish these two occurrences in the grammar.

The grammar passes the ordered members into the second line.
The scope of *antyā* is fixed by the prose's *eva nānyā*,
“only that one.” The second clause inherits the last member.
The final clause uses the full list.

```nltk-fcfg
% start S
# tokens: parihāṇiḥ tridhā₁ jñeyā prāpta- aprāpta- upabhogataḥ antyā śāstuḥ akopyasya madhyā ca anyasya tu tridhā₂
S[SEM=<(?division & ?cases)>] -> DIVISION[GEN=?g,NUM=?n,FIRST=?a,MID=?b,LAST=?c,SEM=?division] CASES[GEN=?g,NUM=?n,FIRST=?a,MID=?b,LAST=?c,SEM=?cases]
DIVISION[GEN=?g,NUM=?n,FIRST=?a,MID=?b,LAST=?c,SEM=<Order(?term,?a,?b,?c)>] -> LOSS[CASE=nom,GEN=?g,NUM=?n,SEM=?term] THREE[ROLE=division] KNOW[CASE=nom,GEN=?g,NUM=?n] LIST[FIRST=?a,MID=?b,LAST=?c]
LIST[FIRST=?a,MID=?b,LAST=?c] -> GAIN[FORM=stem,SEM=?a] UNGAINED[FORM=stem,SEM=?b] USE[ENDING=tas,SEM=?c]
CASES[GEN=?g,NUM=?n,FIRST=?a,MID=?b,LAST=?c,SEM=<((all x.(Applies(?teacher,x) <-> (x = ?c))) & (all x.(Applies(?fixed,x) <-> ((x = ?b) | (x = ?c)))) & (all x.(Applies(?other,x) <-> ((x = ?a) | (x = ?b) | (x = ?c)))))>] -> LAST[CASE=nom,GEN=?g,NUM=?n] TEACHER[CASE=gen,NUM=sg,SEM=?teacher] FIXED[CASE=gen,NUM=sg,SEM=?fixed] MIDDLE[CASE=nom,GEN=?g,NUM=?n] AND[ROLE=addition] OTHER[CASE=gen,NUM=sg,SEM=?other] BUT[ROLE=contrast] THREE[ROLE=distribution]
LOSS[CASE=nom,GEN=f,NUM=sg,SEM=<decline>] -> 'parihāṇiḥ'
THREE[ROLE=division] -> 'tridhā₁'
KNOW[CASE=nom,GEN=f,NUM=sg] -> 'jñeyā'
GAIN[FORM=stem,SEM=<loss>] -> 'prāpta-'
UNGAINED[FORM=stem,SEM=<shortfall>] -> 'aprāpta-'
USE[ENDING=tas,SEM=<nonuse>] -> 'upabhogataḥ'
LAST[CASE=nom,GEN=f,NUM=sg] -> 'antyā'
TEACHER[CASE=gen,NUM=sg,SEM=<buddha>] -> 'śāstuḥ'
FIXED[CASE=gen,NUM=sg,SEM=<fixed>] -> 'akopyasya'
MIDDLE[CASE=nom,GEN=f,NUM=sg] -> 'madhyā'
AND[ROLE=addition] -> 'ca'
OTHER[CASE=gen,NUM=sg,SEM=<other>] -> 'anyasya'
BUT[ROLE=contrast] -> 'tu'
THREE[ROLE=distribution] -> 'tridhā₂'
```

```nltk-dep
'jñeyā' -> 'parihāṇiḥ' | 'tridhā₁' | 'upabhogataḥ' | 'antyā'
'upabhogataḥ' -> 'prāpta-' | 'aprāpta-'
'antyā' -> 'śāstuḥ' | 'madhyā' | 'tridhā₂'
'madhyā' -> 'akopyasya' | 'ca'
'tridhā₂' -> 'anyasya' | 'tu'
```

## 5. Translation

### Literal Translation

> Falling away is to be understood in three ways, with respect
> to the attained, the unattained and use. For the Teacher the
> last, for the immovable the middle also, but for another all three.

### Bhāṣya-informed study translation

> “Falling away” has three senses. One loses a quality already
> attained, fails to attain a quality within reach, or leaves an
> attained quality unexercised. Only the last applies to the Buddha.
> The middle sense also applies to the immovable arhat. All three
> can apply to an arhat of another kind.

## 6. Philosophical Translation

The Buddha is attending to a disciple. The pleasant abiding
which he could enter is absent from this moment. What has
fallen away? Only the exercise of that particular attainment.
The work before him gives us the reason for its absence.

## 7. Technical Vocabulary

**Three tests for a quality, *guṇa*.** The first definition asks
about something one had. The second asks about something one
could attain. The third asks about something one still has.

| Kind | Decisive Sanskrit | Question |
|---|---|---|
| *prāptaparihāṇi* | *pratilabdhād guṇāt parihīyate* | Has a quality already gained been lost? |
| *aprāptaparihāṇi* | *prāpyaṃ guṇaṃ na prāpnoti* | Does an attainable quality remain unattained? |
| *upabhogaparihāṇi* | *prāptaguṇaṃ na saṃmukhīkaroti* | Does an attained quality remain unexercised now? |

**Prāpya and prāpta.** The gerundive *prāpyam* qualifies
*guṇam*. The second definition has a standard of attainment.
Simply naming something the practitioner lacks will not do.
[Yaśomitra, VI.61, pp. 592–593](https://gretil.sub.uni-goettingen.de/gretil/corpustei/transformations/html/sa_yazomitra-sphuTArthA-abhidharmakozavyAkhyA.htm)
compares the special qualities of great disciples such as
Śāriputra and Maudgalyāyana with those of other immovable
arhats. The comparison does not promise that every individual
will eventually acquire every excellence.

**Saṃmukhībhāva and saṃmukhīkaroti.** In [6.57](VAK_6.57.md)
Samādhi **comes to presence** at will. Now the prose asks whether
the person **brings it to presence**. The negative governs
*karoti*. The quality remains *prāpta*. Yaśomitra supplies the
example behind §6. The Buddha is occupied with those he teaches.
The text calls even this a *parihāṇi* in the third sense.

## 8. Logical Determination

`Applies` records which senses are available in each row of
the verse. The list is ordered, so exchanging the first and
last changes what “the last” designates. The tests check all
nine entries, including the three exclusions.

A `Case` is one person in relation to one quality at a given
time. The four examples are loss of a gain, an excellence still
unattained, a teacher occupied with a pupil, and an attainment
in present use. `HeldBefore` refers to prior possession in the
history under review. `WithinReach` makes explicit the restriction
in *prāpyam*. The fourth example is a control. No kind of loss
applies to that particular exercise.

The closing speaker's claim about the security of uncontaminated
liberation has its own predicate. The tests use the six arhat
types of [6.56](VAK_6.56.md). Universal security of that liberation
would still leave the special designation *akopyadharman* to be
explained. The final counterexample tests precisely that inference.

```nltk-sem
order : Order(decline,loss,shortfall,nonuse)
teacher : all x.(Applies(buddha,x) <-> (x = nonuse))
immovable : all x.(Applies(fixed,x) <-> ((x = shortfall) | (x = nonuse)))
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Order(decline,loss,shortfall,nonuse) & (all x.(Applies(buddha,x) <-> (x = nonuse))) & (all x.(Applies(fixed,x) <-> ((x = shortfall) | (x = nonuse)))) & (all x.(Applies(other,x) <-> ((x = loss) | (x = shortfall) | (x = nonuse)))))
# THEORY attained
# EXPECT attained T
all x.(Case(x) -> (Kind(x,loss) <-> (HeldBefore(x) & -HeldNow(x))))
# THEORY unattained
# EXPECT unattained T
all x.(Case(x) -> (Kind(x,shortfall) <-> (WithinReach(x) & -HeldBefore(x) & -HeldNow(x))))
# THEORY exercise
# EXPECT exercise T
all x.(Case(x) -> (Kind(x,nonuse) <-> (HeldNow(x) & -Manifest(x))))
# THEORY teaching
# EXPECT teaching T
(Occupied(buddha,pupils) & Example(buddha,teaching) & Kind(teaching,nonuse) & HeldNow(teaching))
# THEORY constant_presence
# EXPECT constant_presence F
all x.(HeldNow(x) -> Manifest(x))
# THEORY nonuse_is_loss
# EXPECT nonuse_is_loss F
all x.(Kind(x,nonuse) -> Kind(x,loss))
# THEORY reply
# EXPECT reply T
all x.(Arhat(x) -> (SecureFor(opponentofloss,x,liberation) & (ImmovableType(x) <-> (x = fixed))))
# THEORY same_designation
# EXPECT same_designation F
all x.((Arhat(x) & SecureFor(opponentofloss,x,liberation)) -> ImmovableType(x))
```

```nltk-valuation
decline => decline
loss => loss
shortfall => shortfall
nonuse => nonuse
buddha => buddha
fixed => fixed
other => other
teaching => teaching
pupils => pupils
opponentofloss => opponentofloss
liberation => liberation
Order => {(decline,loss,shortfall,nonuse)}
Applies => {(buddha,nonuse),(fixed,shortfall),(fixed,nonuse),(other,loss),(other,shortfall),(other,nonuse)}
Case => {lostgain,excellence,teaching,using}
HeldBefore => {lostgain,teaching,using}
HeldNow => {teaching,using}
WithinReach => {excellence}
Manifest => {using}
Kind => {(lostgain,loss),(excellence,shortfall),(teaching,nonuse)}
Occupied => {(buddha,pupils)}
Example => {(buddha,teaching)}
Arhat => {fallible,volition,guarding,steady,penetration,fixed}
SecureFor => {(opponentofloss,fallible,liberation),(opponentofloss,volition,liberation),(opponentofloss,guarding,liberation),(opponentofloss,steady,liberation),(opponentofloss,penetration,liberation),(opponentofloss,fixed,liberation)}
ImmovableType => {fixed}
```

## 9. Interpretive Note

**Why the Teacher matters.** If the passage only spoke of an
arhat distracted by gain and honour, one might hear a reproach
in every use of *parihāṇi*. The Teacher's case rules that out.
The same Sanskrit expression can describe a moment in which
he is doing what makes him the Teacher.

**Organon reading.** In 6.57 we distinguished having Samādhi
at will from remaining in it continuously. Here we can give
that distinction a positive content. What fills the moment
in which the Buddha leaves a pleasant abiding unexercised?
Yaśomitra answers with the work of teaching. Recall
[6.54](VAK_6.54.md), where the wheel begins to turn in the
listener. The Teacher can exercise the power to make a meaning
known while leaving another power unexercised. This is one
concrete answer to our question about activity beyond the End.

## 10. OWL++ Seed

```text
Class: FallingAway
  SanskritLabel: parihāṇi
Class: LossOfAttainedQuality
  SanskritLabel: prāptaparihāṇi
Class: ShortfallInAttainment
  SanskritLabel: aprāptaparihāṇi
Class: NonExercise
  SanskritLabel: upabhogaparihāṇi
Class: ImmovableArhat
  SanskritLabel: akopyadharman
Class: UncontaminatedLiberation
  SanskritLabel: anāsravā vimuktiḥ

ObjectProperty: admitsSense
ObjectProperty: presupposes
ObjectProperty: doesNotEntail

Buddha admitsSense NonExercise
ImmovableArhat admitsSense ShortfallInAttainment
ImmovableArhat admitsSense NonExercise
OtherArhat admitsSense LossOfAttainedQuality
OtherArhat admitsSense ShortfallInAttainment
OtherArhat admitsSense NonExercise
NonExercise presupposes Possession
NonExercise doesNotEntail LossOfAttainedQuality

KārikāRule: The Teacher admits only the last sense, the immovable arhat the last two, another arhat all three.
BhāṣyaRule: The advocate of non-regression distinguishes unshakeable liberation from the special designation of the sixth arhat.
ProjectRule: A quality may remain unexercised while the Teacher attends to a disciple.
```
