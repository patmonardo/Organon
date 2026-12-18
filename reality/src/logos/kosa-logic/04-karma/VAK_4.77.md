# VAK_4.77 — Residual Discourse and Covetousness

## 1. Sanskrit (Devanāgarī)

```sanskrit
अतोऽन्यत् क्लिष्टमित्यन्ये लपनागीतनाट्यवत् ।
कुशास्त्रवच्चाभिध्या तु परस्वविषमा स्पृहा ॥ ४.७७ ॥
```

## 2. Sanskrit (IAST)

```iast
ato 'nyat kliṣṭamityanye lapanāgītanāṭyavat /
kuśāstravaccābhidhyā tu parasvaviṣamaspṛhā // 4.77 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| `ataḥ` | ablative singular pronoun used comparatively | other than these; apart from the preceding courses |
| `anyat` | nominative neuter singular | what is other; the remainder |
| `kliṣṭam` | nominative neuter singular | afflicted |
| `iti anye` | quotative plus nominative plural | so say others |
| `lapanā` | compound member | flattering or ingratiating talk |
| `gīta` | compound member | song |
| `nāṭya` | compound member | dramatic or theatrical speech |
| `-vat` | comparative suffix | like; as in the case of |
| `ku-śāstra` | compound | bad, corrupt, or defective treatise |
| `abhidhyā` | nominative feminine singular | covetousness |
| `tu` | adversative or transitional particle | but; however |
| `para-sva` | compound member | another's possession |
| `viṣamā` | nominative feminine singular | improper; wrongful; contrary to proper order |
| `spṛhā` | nominative feminine singular | longing; aspiration |

**Two movements in one verse**

The first half gives an attributed residual definition of
`saṃbhinnapralāpa`. The second begins the exact definition of the three mental
unwholesome courses with `abhidhyā`.

```text
# tokens: ataḥ anyat kliṣṭam iti anye lapanā-gīta-nāṭya-vat ku-śāstra-vat ca abhidhyā tu para-sva-viṣama-spṛhā
```

## 4. Grammar

**Residual afflicted speech**

```text
ataḥ anyat kliṣṭam [vacanam]
    [saṃbhinnapralāpaḥ]
    iti anye [āhuḥ]

lapanā-gīta-nāṭya-vat
kuśāstra-vat ca
```

> Others say that afflicted speech other than these is disordered or
> frivolous speech, as with flattery, song, drama, and corrupt treatises.

The understood comparison is with false, divisive, and harsh speech. `Anye`
explicitly marks this residual taxonomy as an attributed position.

**Definition of covetousness**

```text
para-sve
    viṣamā spṛhā
        abhidhyā [bhavati]
```

> Covetousness, however, is wrongful longing for another's possession.

The compound is relational: `para-sva` supplies the possession belonging to
another; `viṣamā` qualifies the longing as improper or unjust rather than
desire as such.

*Ataḥ anyat* subtracts the preceding kinds of speech. *Iti anye* assigns this
restriction to other teachers. End their speech examples before *abhidhyā tu*,
where the object of desire becomes decisive.

```nltk-fcfg
% start S
# tokens: ataḥ anyat kliṣṭam iti anye lapanā-gīta-nāṭya-vat ku-śāstra-vat ca abhidhyā tu para-sva-viṣama-spṛhā
S[SEM=<(?restriction & ?examples & ?coveting)>] -> RESTRICTION[SEM=?restriction] EXAMPLES[SEM=?examples] COVETING[SEM=?coveting]
RESTRICTION[SEM=<(RestrictTo(?others,?remainder))>] -> FROM[FORM=adverb] OTHER[CASE=nom, NUM=sg, SEM=?remainder] AFFLICTED[CASE=nom, NUM=sg] QUOTE[FORM=particle] OTHERS[CASE=nom, NUM=pl, SEM=?others]
FROM[FORM=adverb] -> 'ataḥ'
OTHER[CASE=nom, NUM=sg, SEM=<remainder>] -> 'anyat'
AFFLICTED[CASE=nom, NUM=sg] -> 'kliṣṭam'
QUOTE[FORM=particle] -> 'iti'
OTHERS[CASE=nom, NUM=pl, SEM=<others>] -> 'anye'
EXAMPLES[SEM=<(Example(?flattery) & Example(?song) & Example(?drama) & Example(?bad_treatise))>] -> KINDS[FORM=adverb, SEM=?flattery, SECOND=?song, THIRD=?drama] TEXT[FORM=adverb, SEM=?bad_treatise] AND[FORM=particle]
KINDS[FORM=adverb, SEM=<flattery>, SECOND=<song>, THIRD=<drama>] -> 'lapanā-gīta-nāṭya-vat'
TEXT[FORM=adverb, SEM=<bad_treatise>] -> 'ku-śāstra-vat'
AND[FORM=particle] -> 'ca'
COVETING[SEM=<(WrongfulLonging(?coveting,?another_property))>] -> COURSE[CASE=nom, NUM=sg, SEM=?coveting] TURN[FORM=particle] LONGING[CASE=nom, NUM=sg, SEM=?another_property]
COURSE[CASE=nom, NUM=sg, SEM=<coveting>] -> 'abhidhyā'
TURN[FORM=particle] -> 'tu'
LONGING[CASE=nom, NUM=sg, SEM=<another_property>] -> 'para-sva-viṣama-spṛhā'
```

```nltk-dep
'anye' -> 'ataḥ' | 'anyat' | 'kliṣṭam' | 'iti' | 'lapanā-gīta-nāṭya-vat' | 'para-sva-viṣama-spṛhā'
'lapanā-gīta-nāṭya-vat' -> 'ku-śāstra-vat' | 'ca'
'para-sva-viṣama-spṛhā' -> 'abhidhyā' | 'tu'
```

## 5. Translation

### Literal Translation
> Afflicted [speech] other than these [is disordered discourse], say others,
> as with flattering talk, song, drama, and corrupt treatises.
> Covetousness, however, is wrongful longing for another's possession.

### Bhāṣya-informed study translation

> Others say that afflicted speech other than these is disordered discourse,
> as with flattering talk, song, drama, and corrupt treatises. Covetousness,
> however, is wrongful longing for another's possession.

## 6. Philosophical Translation

> Others say that afflicted speech other than these is disordered discourse, as with flattering talk, song, drama, and corrupt treatises. Covetousness, however, is wrongful longing for another's possession.

## 7. Technical Vocabulary

**`Saṃbhinnapralāpa` — disordered or frivolous afflicted speech**

Under the position marked by `anye`, afflicted verbal action remaining after
false, divisive, and harsh speech have been excluded. VAK 4.76 preserved the
broader competing view under which all afflicted speech bears this name.

**`Lapanā` — flattering or ingratiating talk**

The Bhāṣya associates it particularly with wrong livelihood: speech shaped to
gain advantage through pleasing another.

**`Gīta` and `nāṭya` — song and dramatic expression**

Surface forms whose ethical determination varies by orientation. The Bhāṣya
contrasts sensual or vulgar taste (`grāmyarasa`) with connection to
renunciation (`naiṣkramya`).

**`Kuśāstra` — corrupt treatise**

A defective or ethically corrupt systematic discourse. Its inclusion shows
that `saṃbhinnapralāpa` can possess internal organization and intelligible
argument rather than being mere nonsense.

**`Abhidhyā` — covetousness**

The first of the three mental unwholesome karmapathas. It is a determinate
appropriative project directed toward another's possession.

**`Viṣamā spṛhā` — wrongful longing**

The Bhāṣya glosses `viṣamā` through `anyāya`, injustice or improper order. The
longing becomes karmically decisive because it negates the rightful possessive
relation.

**`Svīkaraṇecchā` — wish to make one's own**

The Bhāṣya's exact practical gloss of covetousness:

```text
aho vata yat pareṣāṃ tan mama syāt
    Ah, may what belongs to others become mine.
```

The contemplated appropriation may be by force (`balāt`) or by a device or
stratagem (`upāyāt`).

**`Kāmāvacarī tṛṣṇā` — Desire Realm craving**

One reported view uses `abhidhyā` broadly for all Desire Realm craving.
Another allows the broad usage but restricts `abhidhyā` as a karmapatha to the
gross, ethically decisive form selected among bad conduct.

## 8. Logical Determination

**Three levels in the verbal field**

The Bhāṣya's cakravartin discussion distinguishes:

```text
verbal activity
    ≠ necessarily afflicted verbal activity

afflicted verbal activity
    ≠ necessarily a completed karmapatha
```

For example:

```text
song + sensual-afflictive orientation
    → afflicted speech

song + renunciation orientation
    → not afflicted in that way

ordinary afflicted chatter
    → may exist without reaching karmapatha status
      according to one transmitted view
```

**Residual taxonomic rule**

```text
AfflictedSpeech(x)
and not FalseSpeech(x)
and not DivisiveSpeech(x)
and not HarshSpeech(x)
    → Saṃbhinnapralāpa(x)
```

This belongs to the position explicitly introduced as that of “others.”

**Constitutive form of covetousness**

```text
actual relation
    belongsTo(object, other)

projected wrongful relation
    belongsTo(object, self)

appropriative wish
    projects the second by negating the first
        = abhidhyā-karmapatha
```

**Root, mental course, bodily course**

```text
lobha
    general unwholesome root
        ↓
abhidhyā
    determinate projected appropriation
        ↓
adattādāna
    completed bodily appropriation
```

The sequence is genetic, not an identity. Covetousness need not culminate in
theft, and theft remains a distinct bodily karmapatha.

**Broad term and selected course**

```text
abhidhyā in broad scriptural usage
    may include Desire Realm craving

abhidhyā as karmapatha
    selected gross and decisive wrongful appropriation-project
```

This applies the `audārika-saṃgraha` principle of VAK 4.66: karmapathas select
principal forms from a wider conduct-field.

Apply the narrower account to the insult from IV.76. Then vary the example of
song. The commentary distinguishes singing under passion from a song connected
with renunciation.

```nltk-sem
restriction : RestrictTo(others,remainder)
examples : Example(flattery) & Example(song) & Example(drama) & Example(bad_treatise)
coveting : WrongfulLonging(coveting,another_property)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(RestrictTo(others,remainder)) & (Example(flattery) & Example(song) & Example(drama) & Example(bad_treatise)) & (WrongfulLonging(coveting,another_property))

# THEORY residue
# EXPECT residue T
all x.(Narrow(x) <-> (AfflictedSpeech(x) & -Specified(x)))

# THEORY genre_alone
# EXPECT genre_alone F
all x.(Song(x) -> Narrow(x))

# THEORY insult
# EXPECT insult F
Specified(insult) & Narrow(insult)
```

```nltk-valuation
others => others_d
remainder => remainder_d
flattery => flattery_d
song => song_d
drama => drama_d
bad_treatise => bad_treatise_d
coveting => coveting_d
another_property => another_property_d
insult => insult_d
passionate_song => passionate_song_d
renunciation_song => renunciation_song_d
RestrictTo => {(others_d,remainder_d)}
Example => {flattery_d, song_d, drama_d, bad_treatise_d}
WrongfulLonging => {(coveting_d,another_property_d)}
AfflictedSpeech => {insult_d, passionate_song_d}
Specified => {insult_d}
Narrow => {passionate_song_d}
Song => {passionate_song_d, renunciation_song_d}
```

## 9. Interpretive Note

**Translation note.** The examples, song qualification, non-karmapatha
chatter, and competing extensions of `abhidhyā` are supplied by the Bhāṣya.
The residual account excludes false, divisive, and harsh speech from the
fourth class. The examples show that expressive forms are not intrinsically
unwholesome: their classification depends on their afflictive orientation, and
some afflicted talk may fail to reach karmapatha status. One account defines
covetousness as the wrongful wish to make another's possession one's own by
force or stratagem. Other views call all Desire Realm craving `abhidhyā`,
while another holds that not every instance of this broad class reaches
karmapatha status: the courses select gross and decisive forms of misconduct.
It is not desire in general under every account, and it is distinct from
bodily theft.

**A mental course is already practical**

`Abhidhyā` is not an inert private item hidden inside a subject. It has an
objective relational content:

```text
another's possession
    → projected as mine
    → without rightful transfer
```

The body has not yet executed the appropriation, but practical determination
has already posited the relation otherwise.

**Coherence and governing end**

The `kuśāstra` example prevents formal organization from serving as a proxy
for truth or ethical validity. A discourse can be fluent, systematic, and
inferentially elaborate while being generated by an afflicted orientation.
The relevant question is how its form, ground, purpose, and consequence belong
together.

**Do not identify analogy with source category**

Modern phenomena such as coherent fabrication or false explanatory closure
may illuminate the structural problem, but they are not simply identical with
the ancient classification. The Bhāṣya's direct determination concerns
afflicted verbal activity and its disputed relation to karmapatha status.

This is the project's interpretive synthesis. The residual view, examples,
song qualification, three extensions of `abhidhyā`, and selection principle
belong to the Bhāṣya; the projected-relational-transition analysis is the
project synthesis.

**Former Philosophical Translation.**
> Formal coherence does not guarantee wholesome discourse. Speech may possess
> grammar, rhythm, dramatic organization, or systematic argument while its
> practical orientation remains afflicted. Likewise, desire becomes the
> mental course of covetousness only when it projects a wrongful
> transformation of an existing relation: what belongs to another is
> practically posited as what should become mine. The course is already
> relationally determinate before bodily appropriation occurs.

The verse distinguishes two kinds of form:

```text
organized verbal form
    may lack wholesome practical orientation

mental practical form
    may project an objective transformation
    before bodily execution
```

## 10. OWL++ Seed

```text
Class: AfflictedSpeech
Class: DisorderedAfflictedSpeech
Class: FormalCoherence
Class: AfflictedOrientation
Class: RenunciationOrientation
Class: MentalUnwholesomeKarmicCourse
Class: Covetousness
Class: AnotherPersonsPossession
Class: WrongfulAppropriativeLonging
Class: TakingWhatIsNotGiven
Class: Greed

ObjectProperty: governedByOrientation
ObjectProperty: belongsTo
ObjectProperty: desiresAsOwn
ObjectProperty: projectsRelation
ObjectProperty: hasCompletionRoot
ObjectProperty: geneticallyPrecedes

Covetousness SubClassOf MentalUnwholesomeKarmicCourse

Rule: ResidualDisorderedSpeech
    AfflictedSpeech(?u)
    and not FalseSpeech(?u)
    and not DivisiveSpeech(?u)
    and not HarshSpeech(?u)
    -> DisorderedAfflictedSpeech(?u)

Rule: CovetousnessProjectsWrongfulAppropriation
    AnotherPersonsPossession(?object)
    and belongsTo(?object, ?other)
    and desiresAsOwn(?agent, ?object)
    and WrongfulAppropriativeLonging(?desire)
    -> Covetousness(?agent)

Constraint: DesireInGeneralIsNotCovetousnessKarmapatha
    desire or craving without wrongful appropriation of another's possession
    does not imply
    Covetousness as a completed karmapatha

Constraint: FormalCoherenceDoesNotEstablishWholesomeOrientation
    FormalCoherence
    is compatible with
    AfflictedOrientation

Constraint: AfflictedSpeechNeedNotReachKarmapathaStatus
    afflicted verbal activity
    and completed verbal karmapatha
    remain separately representable determinations
```
