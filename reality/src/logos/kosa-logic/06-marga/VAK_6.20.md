# VAK_6.20 — The Four Roots Conducive to Penetration

## 1. Sanskrit (Devanāgarī)

```sanskrit
इति निर्वेधभागीयं चतुर्धा भावनामयम् ।
अनागम्यान्तरध्यानभूमिकं द्वे त्वधोऽपि वा ॥ ६.२० ॥
```

## 2. Sanskrit (IAST)

```text
iti nirvedhabhāgīyaṃ caturdhā bhāvanāmayam |
anāgamyāntaradhyānabhūmikaṃ dve tv adho 'pi vā || 6.20 ||
```

*Iti* gathers the sequence begun in [6.17](VAK_6.17.md).
What kind of preparation do Heat, the Summits, Acceptance
and the Highest Mundane Dharmas have in common? The singular
*nirvedhabhāgīyam* gives one name to the four. The final
dual *dve* limits a difference of opinion to two of them.

The study joins the broken *anāgamyā ntara-* of `vakobhau.txt`,
lines 1044–1045. Compare [Pradhan, pp. 345–346, VI.20](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_bhasya_1967.pdf#page=182)
and [Gokhale, p. 93, VI.21](https://theosnet.net/dzyan/sanskrit/abhidharmakosa_1946.pdf#page=12).
The latter marks the division *anāgamyā’ntara-*.

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| *iti* | concluding particle | thus, gathering the preceding determinations |
| *nirvedha-bhāgīyam* | neuter nominative singular, used substantivally | what conduces to determinate penetration |
| *caturdhā* | adverb of division in *-dhā* | in four kinds |
| *bhāvanā-mayam* | neuter nominative singular adjective in *-maya* | formed through cultivation |
| *anāgamya-antara-dhyāna-bhūmikam* | neuter nominative singular, compound in *-bhūmika* | having the first access, intermediate Dhyāna and the Dhyānas as grounds |
| *dve* | neuter nominative dual of *dvi* | two [wholesome roots] |
| *tu* | particle marking a qualification | introduces a narrower subject |
| *adhaḥ* | adverb of place | below [the grounds just named] |
| *api* | additive particle | also |
| *vā* | alternative particle | or, according to another opinion |

```text
# tokens: iti nirvedha-bhāgīyam caturdhā bhāvanā-mayam anāgamya-antara-dhyāna-bhūmikam dve tu adhaḥ api vā
```

## 4. Grammar

**One class, four members.** The opening gloss expands the
singular into *etāni catvāri nirvedhabhāgīyāni kuśalamūlāni*.
It then gathers the four back into the singular *tac caitac
caturvidham api nirvedhabhāgīyam* before quoting *bhāvanāmayam*.
Both *-mayam* and *-bhūmikam* agree with the singular. The
first tells how the roots are formed, the second where they
can occur.

**How many grounds are in the compound?** In *anāgamya +
antara* the vowels give long *ā*. The prose restores the
full middle term and supplies the number belonging to the last.

| Verse member | Expansion in the Bhāṣya | Count |
|---|---|---|
| *anāgamya* | *anāgamyam*, the first access | 1 |
| *antara* | *dhyānāntaram*, intermediate Dhyāna | 1 |
| *dhyāna* | *catvāri ca dhyānāni*, the four Dhyānas | 4 |

The gloss continues *asya bhūmiḥ*, “its ground.” This resolves
the ending of the compound. Compare the treatment of access
and intermediate Dhyāna in [Volume IV](../essays/technical-expressions-vol-iv.md).

**What does *vā* qualify?** Resolve *tv adho 'pi* as *tu
adhaḥ api*. Before *a*, *tu* gives *tv* and *adhaḥ* gives
*adho* with elision of the following initial *a*. In the
prose *dve prathame nirvedhabhāgīye saptabhūmike* is a chain
of neuter duals. *Prathame* identifies the pair. *Api* adds
a ground to the existing six. *Vā* marks the attribution of
that additional possibility to another account.

The grammar leaves the pair and the lower ground unnamed
until the commentary identifies them. A separate predicate
records the alternative so that it cannot silently change
the principal account.

```nltk-fcfg
% start S
# tokens: iti nirvedha-bhāgīyam caturdhā bhāvanā-mayam anāgamya-antara-dhyāna-bhūmikam dve tu adhaḥ api vā
S[SEM=<(?general & ?alternative)>] -> GENERAL[SEM=?general] ALTERNATIVE[SEM=?alternative]
GENERAL[SEM=<(?class(?r) & ?division(?r) & ?source(?r) & ?grounds(?r))>] -> CLOSE CLASS[CASE=nom,NUM=?n,GEN=?g,REF=?r,SEM=?class] FOUR[SEM=?division] SOURCE[CASE=nom,NUM=?n,GEN=?g,SEM=?source] GROUNDS[CASE=nom,NUM=?n,GEN=?g,SEM=?grounds]
ALTERNATIVE[SEM=<?view(?pair,?where)>] -> PAIR[CASE=nom,NUM=du,GEN=n,SEM=?pair] TURN BELOW[SEM=?where] ALSO OR[SEM=?view]
CLOSE -> 'iti'
CLASS[CASE=nom,NUM=sg,GEN=n,REF=<roots>,SEM=<\x.ConducesTo(x,penetration)>] -> 'nirvedha-bhāgīyam'
FOUR[SEM=<\x.Kinds(x,four)>] -> 'caturdhā'
SOURCE[CASE=nom,NUM=sg,GEN=n,SEM=<\x.FormedFrom(x,cultivation)>] -> 'bhāvanā-mayam'
GROUNDS[CASE=nom,NUM=sg,GEN=n,SEM=<\x.(Ground(x,access) & Ground(x,intermediate) & Ground(x,dhyanas))>] -> 'anāgamya-antara-dhyāna-bhūmikam'
PAIR[CASE=nom,NUM=du,GEN=n,SEM=<pair>] -> 'dve'
TURN -> 'tu'
BELOW[SEM=<below>] -> 'adhaḥ'
ALSO -> 'api'
OR[SEM=<\x y.AlternativeAdds(x,y)>] -> 'vā'
```

```nltk-dep
'nirvedha-bhāgīyam' -> 'iti' | 'caturdhā' | 'bhāvanā-mayam' | 'anāgamya-antara-dhyāna-bhūmikam' | 'dve'
'dve' -> 'tu' | 'adhaḥ' | 'vā'
'adhaḥ' -> 'api'
```

## 5. Translation

### Literal Translation

> Thus what conduces to penetration is fourfold, formed through
> cultivation, with the first access, intermediate Dhyāna and
> the Dhyānas as its grounds. Or two [occur] also below.

### Bhāṣya-informed study translation

> Heat, the Summits, Acceptance and the Highest Mundane Dharmas
> are the four wholesome roots conducive to determinate penetration.
> All four are formed through cultivation. Their six grounds are
> the first access, intermediate Dhyāna and the four Dhyānas.
> In Ghoṣaka's account Heat and the Summits can also occur on
> the ground of the Desire Realm.

## 6. Philosophical Translation

> I have heard the distinctions among the Truths and reflected
> on their Meaning. What have I cultivated if I can now
> distinguish “This is suffering” and “This is the Path”?
> What power does that cultivation have to bring about Seeing?

This Organon question returns to [6.05](VAK_6.05.md), where
Prajñā formed through cultivation takes Meaning as its Condition.
The Bhāṣya here attributes the abandonment of doubt and the
decisive discrimination of the Truths to the Noble Path.
The four roots prepare that act.

## 7. Technical Vocabulary

**Nirvedha — determinate penetration.** The gloss brings
together *niścita*, determinate, and the sense of division in
*vidha vibhāge*. The Noble Path settles doubt and distinguishes
the Truths. Their difference matters to the meaning of
penetration itself.

**Bhāga and āvāhaka — portion and that which brings it about.**
The gloss singles out Seeing within the Noble Path. The roots
receive their name from what they help bring about. See the
[compound in the commentary](VAK_6.20_bhasya.md#5-translation-and-interpretation).

**Bhāvanāmaya — formed through cultivation.** The threefold
account of Prajñā in [6.15](VAK_6.15.md) includes hearing,
reflection and cultivation. Here only the third applies to
the formation of these four wholesome roots. The earlier
preparation through hearing and reflection retains its place.

**Bhūmi — ground.** The question is on which levels these
roots occur. The Desire Realm also enters the argument as
Support of the Path of Seeing. The following verse asks a
further question about [Basis](VAK_6.21.md).

## 8. Logical Determination

**Two distributions of the same four roots.** The strength
assigned here compares the four roots with one another.
In [6.18](VAK_6.18.md) weak, medium and strong were grades
within Acceptance. Even strong Acceptance belongs to the root
ranked medium in this comparison.

| Root | Comparative strength | Principal grounds | Grounds in Ghoṣaka's account |
|---|---|---|---|
| Heat | Weak | Six | Six plus Desire Realm |
| Summits | Weak | Six | Six plus Desire Realm |
| Acceptance | Medium | Six | Six |
| Highest Mundane Dharmas | Strong | Six | Six |

**Ground and Support.** The verse names the Dhyānas collectively.
The prose expands them into four. *CommonGround* gives the six
grounds shared by all four roots. *Principal* and *Ghosaka*
are two relations from a root to a permitted ground. The tests
compare their full extensions, including what each excludes.
The constant *below* resolves to the Desire Realm in the model.
The Path of Seeing takes that realm as Support in the argument
against higher grounds. This fact is common to the discussion
even where no lower ground is admitted.

```nltk-sem
classification : (ConducesTo(roots,penetration) & Kinds(roots,four) & FormedFrom(roots,cultivation))
grounds : (Ground(roots,access) & Ground(roots,intermediate) & Ground(roots,dhyanas))
alternative : AlternativeAdds(pair,below)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(ConducesTo(roots,penetration) & Kinds(roots,four) & FormedFrom(roots,cultivation) & Ground(roots,access) & Ground(roots,intermediate) & Ground(roots,dhyanas) & AlternativeAdds(pair,below))
# THEORY four_roots
# EXPECT four_roots T
all x.(Root(x) <-> ((x = heat) | (x = summits) | (x = acceptance) | (x = highest)))
# THEORY first_pair
# EXPECT first_pair T
all x.(Member(x,pair) <-> ((x = heat) | (x = summits)))
# THEORY strength
# EXPECT strength T
all x y.(Rank(x,y) <-> ((Member(x,pair) & (y = weak)) | ((x = acceptance) & (y = medium)) | ((x = highest) & (y = strong))))
# THEORY formation
# EXPECT formation T
all x y.(Root(x) -> (FormedFrom(x,y) <-> (y = cultivation)))
# THEORY penetration
# EXPECT penetration T
(Identifies(penetration,noblepath) & Removes(noblepath,doubt) & Distinguishes(noblepath,truths) & PartOf(seeing,noblepath) & HelpsBringAbout(roots,seeing))
# THEORY preparation_is_seeing
# EXPECT preparation_is_seeing F
exists x.(Root(x) & (x = seeing))
# THEORY six
# EXPECT six T
all x.(CommonGround(x) <-> ((x = access) | (x = intermediate) | (x = first) | (x = second) | (x = third) | (x = fourth)))
# THEORY principal
# EXPECT principal T
all x y.(Principal(x,y) <-> (Root(x) & CommonGround(y)))
# THEORY alternative
# EXPECT alternative T
all x y.(Ghosaka(x,y) <-> ((Root(x) & CommonGround(y)) | (Member(x,pair) & (y = below))))
# THEORY support
# EXPECT support T
((below = desire) & TakesSupport(seeing,desire) & FirstToKnow(desire) & FirstToAbandon(desire))
# THEORY maturation
# EXPECT maturation T
(MaturesAs(roots,formrealm,fivebases) & Completes(roots,birth) & -Projects(roots,birth) & Opposes(roots,becoming))
```

```nltk-valuation
roots => roots
penetration => penetration
four => four
cultivation => cultivation
access => access
intermediate => intermediate
dhyanas => dhyanas
pair => pair
below => desire
heat => heat
summits => summits
acceptance => acceptance
highest => highest
weak => weak
medium => medium
strong => strong
noblepath => noblepath
doubt => doubt
truths => truths
seeing => seeing
first => first
second => second
third => third
fourth => fourth
desire => desire
formrealm => formrealm
fivebases => fivebases
birth => birth
becoming => becoming
ConducesTo => {(roots,penetration)}
Kinds => {(roots,four)}
FormedFrom => {(roots,cultivation),(heat,cultivation),(summits,cultivation),(acceptance,cultivation),(highest,cultivation)}
Ground => {(roots,access),(roots,intermediate),(roots,dhyanas)}
AlternativeAdds => {(pair,desire)}
Root => {heat,summits,acceptance,highest}
Member => {(heat,pair),(summits,pair)}
Rank => {(heat,weak),(summits,weak),(acceptance,medium),(highest,strong)}
Identifies => {(penetration,noblepath)}
Removes => {(noblepath,doubt)}
Distinguishes => {(noblepath,truths)}
PartOf => {(seeing,noblepath)}
HelpsBringAbout => {(roots,seeing)}
CommonGround => {access,intermediate,first,second,third,fourth}
Principal => {(heat,access),(heat,intermediate),(heat,first),(heat,second),(heat,third),(heat,fourth),(summits,access),(summits,intermediate),(summits,first),(summits,second),(summits,third),(summits,fourth),(acceptance,access),(acceptance,intermediate),(acceptance,first),(acceptance,second),(acceptance,third),(acceptance,fourth),(highest,access),(highest,intermediate),(highest,first),(highest,second),(highest,third),(highest,fourth)}
Ghosaka => {(heat,access),(heat,intermediate),(heat,first),(heat,second),(heat,third),(heat,fourth),(summits,access),(summits,intermediate),(summits,first),(summits,second),(summits,third),(summits,fourth),(acceptance,access),(acceptance,intermediate),(acceptance,first),(acceptance,second),(acceptance,third),(acceptance,fourth),(highest,access),(highest,intermediate),(highest,first),(highest,second),(highest,third),(highest,fourth),(heat,desire),(summits,desire)}
TakesSupport => {(seeing,desire)}
FirstToKnow => {desire}
FirstToAbandon => {desire}
MaturesAs => {(roots,formrealm,fivebases)}
Completes => {(roots,birth)}
Projects => {}
Opposes => {(roots,becoming)}
```

The maturation test concerns the effect these roots can have
in the Form Realm. The five Bases here describe maturation.
In [6.19](VAK_6.19.md) the same count described the roots
taken together with their accompanying factors.

## 9. Interpretive Note

The distinction between projection and completion in
[4.95](../04-karma/VAK_4.95.md) returns within the account of
the Path. These roots can complete the determinations of a
birth while opposing the continuation of becoming. What they
help bring about in the order of Knowledge is Seeing.

For the Organon reading of the Wheel, this places a limit on
what we can infer from “future cultivation” in 6.19. We must
ask what is cultivated for the future, what can become present
and what can project a new birth. An answer to one of these
questions still leaves the other two to be determined.

## 10. OWL++ Seed

```text
Class: FactorConduciveToPenetration
  SanskritLabel: nirvedhabhāgīya
Class: Heat
  SubClassOf: FactorConduciveToPenetration
Class: Summit
  SubClassOf: FactorConduciveToPenetration
Class: Acceptance
  SubClassOf: FactorConduciveToPenetration
Class: HighestMundaneDharma
  SubClassOf: FactorConduciveToPenetration

Class: CultivationBornPrajñā
Class: DeterminatePenetration
Class: PathOfSeeing
Class: PreliminaryConcentration
Class: IntermediateConcentration
Class: FirstDhyāna
Class: SecondDhyāna
Class: ThirdDhyāna
Class: FourthDhyāna
Class: DesireRealm

ObjectProperty: producedThrough
ObjectProperty: helpsBringAbout
ObjectProperty: occursOnGround
ObjectProperty: mayOccurOnGround
ObjectProperty: strongerThan

FactorConduciveToPenetration Facts:
  producedThrough CultivationBornPrajñā
  helpsBringAbout PathOfSeeing
  occursOnGround PreliminaryConcentration
  occursOnGround IntermediateConcentration
  occursOnGround FirstDhyāna
  occursOnGround SecondDhyāna
  occursOnGround ThirdDhyāna
  occursOnGround FourthDhyāna

Acceptance strongerThan Summit
HighestMundaneDharma strongerThan Acceptance

AlternativeView_Ghoṣaka:
  Heat mayOccurOnGround DesireRealm
  Summit mayOccurOnGround DesireRealm

Constraint: The four preparatory stages are cultivation-born, not hearing-born or reflection-born.
Constraint: Being conducive to penetration does not entail already being DeterminatePenetration.
BhāṣyaRule: The four roots have five-Base maturation in the Form Realm. They complete a birth without projecting it.
```
