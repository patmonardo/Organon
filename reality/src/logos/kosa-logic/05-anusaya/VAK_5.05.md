# VAK_5.05 — From Thirty-Six to Ninety-Eight

## 1. Sanskrit (Devanāgarī)

```sanskrit
चत्वारो भावनाहेयास्त एवाप्रतिघाः पुनः ।
रूपधातौ तथारूप्ये इत्यष्टानवतिर् मताः ॥ ५.५ ॥
```

## 2. Sanskrit (IAST)

```text
catvāro bhāvanāheyās ta evāpratighāḥ punaḥ |
rūpadhātau tathārūpye ity aṣṭānavatir matāḥ || 5.5 ||
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| catvāraḥ | numeral; masculine; nominative plural | four Desire Realm anuśayas |
| bhāvanā-heyāḥ | compound adjective; masculine; nominative plural | to be abandoned through cultivation |
| te | pronoun; masculine; nominative plural (lemma: tad) | those same classes in the completed Desire Realm system |
| eva | indeclinable | precisely those same |
| apratighāḥ | privative adjective; masculine; nominative plural | without hostility (*pratigha*) |
| punaḥ | indeclinable | again, in turn |
| rūpa-dhātau | compound noun; masculine; locative singular | in the Form realm |
| tathā | indeclinable | likewise |
| ārūpye | noun; neuter; locative singular | in the Formless realm |
| iti | indeclinable | concludes the enumeration |
| aṣṭā-navatiḥ | numeral; feminine; nominative singular | ninety-eight |
| matāḥ | past passive participle; masculine; nominative plural (lemma: mata) | held or reckoned of the anuśayas |

Sandhi and word division: *bhāvanāheyās ta* = *bhāvanāheyāḥ te*;
*evāpratighāḥ* = *eva apratighāḥ*; *tathārūpye* = *tathā ārūpye*;
*ity aṣṭānavatir matāḥ* = *iti aṣṭānavatiḥ matāḥ*.

The Bhāṣya resolves the range of *te eva*: it resumes the entire
thirty-sixfold Desire Realm classification, not just the four anuśayas
named at the beginning of the verse.

`A-pratigha` is privative: the higher-realm systems repeat the prior
classification with the five modes of `pratigha` removed.

```text
# tokens: catvāraḥ bhāvanā-heyāḥ te eva apratighāḥ punaḥ rūpa-dhātau tathā ārūpye iti aṣṭā-navatiḥ matāḥ
```

## 4. Grammar

Pause after *catvāraḥ bhāvanā-heyāḥ*. The four complete the Desire Realm
count. How far back does *te eva*, “those very ones,” reach? By the time the
Bhāṣya quotes these words it has counted all thirty-six.

*Apratighāḥ* agrees with *te*. The locatives *rūpa-dhātau* and *ārūpye* name
the two realms where hostility is excluded. *Tathā* carries the exclusion
from one to the other. After *iti*, the feminine singular numeral gives the
total. The masculine plural *matāḥ* agrees with the anuśayas reckoned.

```nltk-fcfg
% start S
# tokens: catvāraḥ bhāvanā-heyāḥ te eva apratighāḥ punaḥ rūpa-dhātau tathā ārūpye iti aṣṭā-navatiḥ matāḥ
S[SEM=<(?c & ?r & ?s)>] -> LAST[SEM=?c] TRANSFER[NUM=?n,SEM=?r] SUM[NUM=?n,SEM=?s]
LAST[SEM=<Size(?k,?c)>] -> FOUR[CASE=nom,NUM=?n,SEM=?c] REMOVED[CASE=nom,NUM=?n,SEM=?k]
TRANSFER[NUM=?n,SEM=<(Exclude(?a,?x) & Exclude(?b,?x))>] -> SAME[NUM=?n,CASE=nom] ONLY WITHOUT[NUM=?n,CASE=nom,SEM=?x] AGAIN REALM[CASE=loc,SEM=?a] LIKEWISE REALM[CASE=loc,SEM=?b]
SUM[NUM=?n,SEM=<Total(anusaya,?t)>] -> END TOTAL[NUM=sg,GEN=f,SEM=?t] HELD[NUM=?n,GEN=m]
FOUR[CASE=nom,NUM=pl,SEM=<four>] -> 'catvāraḥ'
REMOVED[CASE=nom,NUM=pl,SEM=<cultivation>] -> 'bhāvanā-heyāḥ'
SAME[CASE=nom,NUM=pl] -> 'te'
ONLY -> 'eva'
WITHOUT[CASE=nom,NUM=pl,SEM=<hostility>] -> 'apratighāḥ'
AGAIN -> 'punaḥ'
REALM[CASE=loc,SEM=<form>] -> 'rūpa-dhātau'
LIKEWISE -> 'tathā'
REALM[CASE=loc,SEM=<formless>] -> 'ārūpye'
END -> 'iti'
TOTAL[NUM=sg,GEN=f,SEM=<ninety_eight>] -> 'aṣṭā-navatiḥ'
HELD[NUM=pl,GEN=m] -> 'matāḥ'
```

```nltk-dep
'bhāvanā-heyāḥ' -> 'catvāraḥ'
'matāḥ' -> 'bhāvanā-heyāḥ' | 'te' | 'iti' | 'aṣṭā-navatiḥ'
'te' -> 'eva' | 'apratighāḥ'
'apratighāḥ' -> 'punaḥ' | 'rūpa-dhātau'
'ārūpye' -> 'tathā'
'rūpa-dhātau' -> 'ārūpye'
```

## 5. Translation

### Literal Translation

> Four are to be abandoned through Cultivation. Those very ones, again,
> without hostility, in the Form Realm and likewise in the Formless. Thus they
> are held to be ninety-eight.

### Bhāṣya-informed study translation

> Four are to be abandoned through Cultivation. The same classes of anuśayas,
> with hostility excluded, occur in the Form Realm and likewise in the
> Formless Realm. Thus the anuśayas are reckoned as ninety-eight.

## 6. Philosophical Translation

> The abstract sixfold root-system becomes a complete field only through its
> relations. In the Desire Realm, each anuśaya is differentiated according to
> the Support it takes and whether it is abandoned by
> truth-seeing or by subsequent cultivation. The resulting thirty-sixfold
> system is then transposed into the two higher realms under a determinate
> constraint: the five modes of hostility do not occur there. Thirty-six,
> thirty-one, and thirty-one therefore constitute ninety-eight situated forms
> of affliction—not ninety-eight unrelated psychological entities, but a
> generated total of possible systematic positions.

The Bhāṣya supplies the rule connecting affliction with correction:

```text
anuśaya takes a truth-specific Support
    → it is abandoned through seeing that truth

anuśaya falls outside those seeing-specific cases
    → it is abandoned through cultivation
```

## 7. Technical Vocabulary

**`Bhāvanāheya` — to be abandoned through cultivation**

The four in the Desire Realm are attachment, hostility, conceit, and
ignorance. Their cultivation-mode is not a fifth truth but a distinct manner
of removal after the truths have been seen.

**`Dṛṣṭasatya` — one for whom the truths have been seen**

The Bhāṣya's marker of the transformed standpoint from which cultivation
continues. Initial truth-disclosure does not imply that every affective and
habitual determination has already ceased.

**`Mārgābhyāsa` — cultivation of the Path**

Repeated realization of the Path through which the residual four are
abandoned. It distinguishes durable transformation from the initial event of
seeing.

**`Ālambana` — Support**

The decisive relational term in the Bhāṣya's rule:

```text
ye yad-darśana-heya-ālambanāḥ
te tad-darśana-heyāḥ

those whose Supports belong to what is abandoned
through a given seeing are abandoned through that seeing
```

`Ālambana` names what the affliction takes as Support. Its abandonment
class follows the class of that Support; this does not identify Support
with Basis (*āśraya*) or Condition (*viṣaya*).

**`Prakāra` — mode or variety**

Satkāya-view has one removal-mode; several views and doubt have four;
overvaluation of discipline and observance has two; attachment, hostility, conceit,
and ignorance have five each.

**`Ākāra`, `prakāra`, and `dhātubheda`**

The Bhāṣya's closing formula for the differentiation of the basic six:
aspect, mode, and distinction of realm. These are generative coordinates,
not three additional anuśayas.

**`Apratigha` — without hostility**

The form and formless systems omit all five modes of `pratigha`. This passage
states and calculates that exclusion but does not yet give a separate
psychological explanation of why hostility is absent there.

## 8. Logical Determination

Someone has seen the Truths. What still calls for practice? The Bhāṣya names
attachment, hostility, conceit and ignorance. Each also occurs under all
four Truths in 5.04.

How many times must we remove hostility? Once from each of the five classes.
The counts 10, 7, 7, 8 and 4 become 9, 6, 6, 7 and 3 in each higher realm.
Removing hostility only from the last class would leave thirty-five.
Removing all five occurrences gives 36 + 31 + 31 = 98.

```nltk-sem
last : Size(cultivation,four)
transfer : (Exclude(form,hostility) & Exclude(formless,hostility))
sum : Total(anusaya,ninety_eight)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(Size(cultivation,four) & Exclude(form,hostility) & Exclude(formless,hostility) & Total(anusaya,ninety_eight))

# THEORY four
# EXPECT four T
all x.(Practice(x) <-> ((x = attachment) | (x = hostility) | (x = conceit) | (x = ignorance)))

# THEORY throughout
# EXPECT throughout T
all x.(Class(x) <-> Occurs(hostility,x))

# THEORY only_last
# EXPECT only_last F
all x.(Occurs(hostility,x) -> (x = cultivation))

# THEORY higher
# EXPECT higher T
all x.(Exclude(x,hostility) <-> ((x = form) | (x = formless)))
```

```nltk-valuation
anusaya => anusaya
attachment => attachment
conceit => conceit
cultivation => cultivation
form => form
formless => formless
four => four
hostility => hostility
ignorance => ignorance
ninety_eight => ninety_eight
Size => {(cultivation,four)}
Exclude => {(form,hostility), (formless,hostility)}
Total => {(anusaya,ninety_eight)}
Practice => {attachment, hostility, conceit, ignorance}
Class => {suffering, origin, cessation, path, cultivation}
Occurs => {(hostility,suffering), (hostility,origin), (hostility,cessation), (hostility,path), (hostility,cultivation)}
```

## 9. Interpretive Note

VAK 5.05 completes the movement from root to system:

```text
5.01    anuśaya as root of bhava
5.02    internal division of attachment
5.03    internal division of view
5.04    truth-specific removal in the Desire Realm
5.05    cross-realm completion of the ninety-eight
```

This confirms why the chapter feels psychological while remaining an
Organon. The elementary terms name modes of attachment, hostility, conceit,
ignorance, view, and doubt; but none is allowed to remain an isolated inner
state. Each receives its meaning through a system of relations:

```text
afflictive type
    + Support
    + mode of abandonment
    + existential realm
    = determinate anuśaya-position
```

The result is neither merely subjective nor merely objective. The disposition
is subjective as a manner of orientation and appropriation, while its realm,
Support, and correction-condition give it objective systematic
determinateness.

The strongest Interpretation comes from the `ālambana` rule. A failure is
scientifically specified only when its Support relation and its appropriate
correction are known. The taxonomy of affliction is already a virtual
architecture of the Path.

That last formulation is Organon reconstruction. The textual basis is the
Bhāṣya's explicit generation of the ninety-eight through aspect, mode, and
realm, together with its rule relating Support to abandonment.

## 10. OWL++ Seed

```ttl
vak:VAK_5_05 a vak:Karika ;
    rdfs:label "VAK 5.05" ;
    vak:continues vak:VAK_5_04 ;
    vak:completes vak:NinetyEightfoldMatrix .

vak:SeeingAbandonmentAssignment a vak:RelationalRule ;
    vak:determinedBy vak:CognitiveSupport ;
    vak:mapsTo vak:CorrespondingTruthSeeing .

vak:CultivationAbandonment
    vak:appliesAfter vak:TruthsSeen ;
    vak:uses vak:RepeatedPathPractice ;
    vak:removes vak:Raga,
                vak:Pratigha,
                vak:Mana,
                vak:Avidya .

vak:KamaDhatuAnusayaSystem
    vak:hasCount 36 .

vak:RupaDhatuAnusayaSystem
    vak:derivedFrom vak:KamaDhatuAnusayaSystem ;
    vak:excludesModeSeries vak:FivePratighaModes ;
    vak:hasCount 31 .

vak:ArupyaDhatuAnusayaSystem
    vak:derivedFrom vak:KamaDhatuAnusayaSystem ;
    vak:excludesModeSeries vak:FivePratighaModes ;
    vak:hasCount 31 .

vak:NinetyEightfoldMatrix
    vak:generatedBy vak:AspectDifference,
                    vak:ModeDifference,
                    vak:RealmDifference ;
    vak:hasTotalCount 98 .
```

The seed treats the three realm systems as related transformations of one
classification. It does not invent a rationale for the absence of `pratigha`
beyond what this Bhāṣya passage establishes.
