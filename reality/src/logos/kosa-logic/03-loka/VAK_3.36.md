# VAK_3.36 — Five Reproductive Functions of Affliction

## 1. Sanskrit (Devanāgarī)


```sanskrit
उक्तं च वक्ष्यते चान्यदत्र तु क्लेश इष्यते ।
बीजवन्नागवन्मूलवृक्षवत्तुषवत्तथा ॥ ३.३६ ॥
```

## 2. Sanskrit (IAST)


```text
uktaṃ ca vakṣyate cānyad atra tu kleśa iṣyate /
bījavan nāgavan mūlavṛkṣavat tuṣavat tathā // 3.36 //
```

## 3. Lexical Analysis

| Pada | Morphology | Force in this passage |
|---|---|---|
| uktaṃ | neuter nominative/accusative singular past passive participle | has been stated |
| vakṣyate | third-person singular future passive | will be explained |
| anyat | neuter nominative/accusative singular | something else; another member or set of members |
| atra | adverb | here, in the present treatment |
| tu | adversative particle | but; isolates the present topic |
| kleśa | masculine singular stem-form in the transmitted verse | affliction as the class presently intended |
| iṣyate | third-person singular present passive | is intended, accepted, or understood |
| bījavat | indeclinable comparative in `-vat` | like a seed |
| nāgavat | indeclinable comparative in `-vat` | like a nāga sustaining its lake |
| mūlavat | indeclinable comparative in `-vat` | like a root |
| vṛkṣavat | indeclinable comparative in `-vat` | like a tree |
| tuṣavat | indeclinable comparative in `-vat` | like a husk |
| tathā | adverb | likewise; completes the analogical series |

The transmitted Sanskrit has `kleśa iṣyate`; its singular sense is secured by
the Bhāṣya's `kleśo ... veditavyaḥ`. The five `-vat` forms predicate distinct
similarities of affliction rather than five names for one entity.

**Grammar tokens.** Sandhi is opened in verse order: `cānyad` becomes `ca
anyat`, and the `-vat` similes are marked with editorial hyphens. The
compound `mūlavṛkṣavat` stays one token, corresponding to the root and tree
comparisons explained in the Bhāṣya. The transmitted `kleśa` is retained.

```text
# tokens: uktaṃ ca vakṣyate ca anyat atra tu kleśa iṣyate bīja-vat nāga-vat mūla-vṛkṣa-vat tuṣa-vat tathā
```

## 4. Grammar


The first hemistich explains the selective scope of the present discussion:

```text
kiñcit [aṅgam] uktam
    = some [limb] has been explained

anyat vakṣyate
    = another will be explained

atra tu kleśa iṣyate
    = here, however, affliction is intended
```

The explicit subjects in the prose are Bhāṣya determinations: Discriminative
Cognition and the six Essences were treated earlier; Formations and Becoming
will be treated in the Karma chapter; Craving and Appropriation in the
Affliction chapter.

The second hemistich is a coordinated series:

```text
kleśaḥ
    bījavat
    nāgavat
    mūlavat
    vṛkṣavat
    tuṣavat
    [veditavyaḥ]

affliction is to be understood
    like seed,
    like nāga,
    like root,
    like tree,
    and like husk
```

`Veditavyaḥ` is supplied by the Bhāṣya; the Kārikā uses `iṣyate` to govern the
topic and its analogical determinations.

The chart separates what was stated, what will be stated, the present
topic, and the comparative series. `TOPIC` connects the affliction admitted
in the first line to the five comparisons. `FORM=transmitted` retains the
witness's `kleśa` without inventing an ending. `SUPPLIED=prose` marks the
Bhāṣya's referents and the unpacking of the root–tree compound. The
semantic predicates identify similes, not identities between Affliction and
seeds, nāgas, roots, trees, or husks.

```nltk-fcfg
% start S
# tokens: uktaṃ ca vakṣyate ca anyat atra tu kleśa iṣyate bīja-vat nāga-vat mūla-vṛkṣa-vat tuṣa-vat tathā
S[SEM=<(?scope & ?topic & ?comparisons)>] -> SCOPE[SEM=?scope] PRESENT[TOPIC=?t, SEM=?topic] COMPARISONS[TOPIC=?t, SEM=?comparisons]
SCOPE[SUPPLIED=prose, SEM=<(PreviouslyExplained(some_members) & WillBeExplained(other_members))>] -> STATED AND FUTURE AND OTHER[CASE=nom, NUM=sg, GENDER=neut]
STATED -> 'uktaṃ'
AND -> 'ca'
FUTURE -> 'vakṣyate'
OTHER[CASE=nom, NUM=sg, GENDER=neut] -> 'anyat'
PRESENT[TOPIC=?t, SEM=<?accepted(?affliction)>] -> HERE BUT AFFLICTION[FORM=transmitted, TOPIC=?t, SEM=?affliction] ACCEPTED[SEM=?accepted]
HERE -> 'atra'
BUT -> 'tu'
AFFLICTION[FORM=transmitted, TOPIC=affliction, SEM=<affliction>] -> 'kleśa'
ACCEPTED[SEM=<\x.PresentTopic(x)>] -> 'iṣyate'
COMPARISONS[TOPIC=affliction, SUPPLIED=prose, SEM=<(?seed(affliction) & ?naga(affliction) & ?root_tree(affliction) & ?husk(affliction))>] -> SEED[SEM=?seed] NAGA[SEM=?naga] ROOT_TREE[SEM=?root_tree] HUSK[SEM=?husk] LIKEWISE
SEED[SEM=<\x.LikeSeed(x)>] -> 'bīja-vat'
NAGA[SEM=<\x.LikeNaga(x)>] -> 'nāga-vat'
ROOT_TREE[SEM=<\x.(LikeRoot(x) & LikeTree(x))>] -> 'mūla-vṛkṣa-vat'
HUSK[SEM=<\x.LikeHusk(x)>] -> 'tuṣa-vat'
LIKEWISE -> 'tathā'
```

```nltk-dep
'iṣyate' -> 'uktaṃ' | 'vakṣyate' | 'atra' | 'tu' | 'kleśa' | 'bīja-vat' | 'nāga-vat' | 'mūla-vṛkṣa-vat' | 'tuṣa-vat'
'uktaṃ' -> 'ca'
'vakṣyate' -> 'ca' | 'anyat'
'tuṣa-vat' -> 'tathā'
```

The chart root spans fourteen tokens. The two occurrences of `ca` are
separate positions; the dependency block is an unindexed structural sketch,
not a second semantic derivation.

## 5. Translation


### Literal Translation
> Some [members] have been explained, and others will be explained. Here,
> however, affliction is intended: like a seed, like a nāga, like a root, like
> a tree, and likewise like a husk.

### Bhāṣya-informed study translation

> Some [members] have been explained; others will be explained. Here, however,
> affliction is intended: like a seed, a nāga, a root, a tree, and likewise a
> husk.

## 6. Philosophical Translation


The five analogies articulate Affliction's different relations to the
Affliction–Karma–Thing complex. The husk makes the condition especially
clear: Karma joined with *kleśaprāpti* can germinate into another birth;
Karma alone cannot. The verse presents causal efficacy, not a permanent
bearer behind the sequence.

The project-level causal reading is limited to this verse's distinction:
Affliction conditions recurrence, but does not become a permanent bearer of
the sequence.

## 7. Technical Vocabulary


| Sanskrit | Controlled rendering | Determination in this unit |
|---|---|---|
| aṅga | limb / member | member of the twelvefold dependent co-arising series |
| pratītyasamutpāda | dependent co-arising | summarized here through Affliction, Karma, and Thing |
| kleśa | Affliction | generative and sustaining condition of recurrence |
| karma | Karma | productive efficacy capable of another birth when joined to Affliction |
| vastu | Thing (Vastu) | the real basis differentiated from Affliction and Karma |
| sādharmya | similarity | Bhāṣya's principle for interpreting each analogy |
| bīja | seed | source of differentiated arising |
| nāga | nāga | sustaining inhabitant or presiding power of the lake |
| adhiṣṭhita | occupied / presided over | relation of the nāga to the lake and Affliction to the birth-series |
| janmasaras | lake of birth | figurative name for the maintained birth-series |
| mūla | root | condition of regeneration while unextracted |
| anapoddhṛta | not extracted | unremoved status that permits renewed growth |
| gati | destination | recurrent mode of existence arising while the root remains |
| vṛkṣa | tree | recurrent producer of flower and fruit |
| asakṛt | repeatedly | marks Affliction's more-than-once productivity |
| tuṣa | husk | enclosing condition preserving a grain's germinative capacity |
| taṇḍula | rice grain | analogue of Karma in the husk comparison |
| kleśaprāpti | acquisition / possession of Affliction | the afflictive enclosure joined to Karma |
| virohaṇa | sprouting / germination | production of another birth |

The five comparisons differentiate a causal profile:

```text
bīja    → generation
nāga    → maintenance
mūla    → regeneration
vṛkṣa   → recurrent production
tuṣa    → preservation of Karma's reproductive capacity
```

## 8. Logical Determination

**Reading the verse formula.** Some members have already been explained and
others will be explained; Affliction is the present topic and is compared to
seed, nāga, root, tree, and husk. The chart says only that these similarities
are asserted. The particular functions of the comparisons come from the
Bhāṣya.

```nltk-sem
scope : PreviouslyExplained(some_members) & WillBeExplained(other_members)
topic : PresentTopic(affliction)
comparisons : LikeSeed(affliction) & LikeNaga(affliction) & (LikeRoot(affliction) & LikeTree(affliction)) & LikeHusk(affliction)
```

```nltk-fol
# THEORY verse
# EXPECT verse T
(PreviouslyExplained(some_members) & WillBeExplained(other_members)) & PresentTopic(affliction) & (LikeSeed(affliction) & LikeNaga(affliction) & (LikeRoot(affliction) & LikeTree(affliction)) & LikeHusk(affliction))

# THEORY seed_and_tree
# EXPECT seed_and_tree T
GeneratesKind(affliction,affliction_kind) & GeneratesKind(affliction,karma_kind) & GeneratesKind(affliction,thing_kind) & RepeatedCauseOf(affliction,karma_kind)

# THEORY root_not_extracted
# EXPECT root_not_extracted T
UnextractedRoot(root_case) & DestinationsRecur(root_case)

# THEORY husk_example
# EXPECT husk_example T
Karma(enclosed_karma) & JoinedToAfflictionPossession(enclosed_karma) & CapableOfAnotherBirth(enclosed_karma) & Karma(bare_karma) & KarmaAlone(bare_karma) & -CapableOfAnotherBirth(bare_karma)

# THEORY bare_and_enclosed_distinct
# EXPECT bare_and_enclosed_distinct T
all x.(KarmaAlone(x) -> -JoinedToAfflictionPossession(x))

# THEORY every_karma_fertile_alone
# EXPECT every_karma_fertile_alone F
all x.(Karma(x) -> CapableOfAnotherBirth(x))
```

```nltk-valuation
some_members => previous_members_d
other_members => later_members_d
affliction => affliction_d
affliction_kind => affliction_kind_d
karma_kind => karma_kind_d
thing_kind => thing_kind_d
root_case => root_case_d
enclosed_karma => enclosed_karma_d
bare_karma => bare_karma_d
PreviouslyExplained => {previous_members_d}
WillBeExplained => {later_members_d}
PresentTopic => {affliction_d}
LikeSeed => {affliction_d}
LikeNaga => {affliction_d}
LikeRoot => {affliction_d}
LikeTree => {affliction_d}
LikeHusk => {affliction_d}
GeneratesKind => {(affliction_d,affliction_kind_d),(affliction_d,karma_kind_d),(affliction_d,thing_kind_d)}
RepeatedCauseOf => {(affliction_d,karma_kind_d),(affliction_d,affliction_kind_d),(affliction_d,thing_kind_d)}
UnextractedRoot => {root_case_d}
DestinationsRecur => {root_case_d}
Karma => {enclosed_karma_d,bare_karma_d}
JoinedToAfflictionPossession => {enclosed_karma_d}
CapableOfAnotherBirth => {enclosed_karma_d}
KarmaAlone => {bare_karma_d}
```

**What the checks say.** The five similarities remain separate predicates.
For the seed the Bhāṣya names Affliction, Karma, and Thing as the resulting
kinds; the tree comparison adds repeated causation. `GeneratesKind` concerns
kinds in an illustrative model, not a claim that one individual Affliction
generates itself. The root example records recurrence with an unextracted
root; it does not establish a universal causal law or specify a chronology.

The husk comparison distinguishes Karma enclosed by possession of Affliction,
which is capable of germinating into another birth, from Karma alone, which
is not. The model illustrates that contrast with two cases; it does not prove
that joining any Karma whatsoever to Affliction is sufficient for a birth.
The compound underlying “possession of Affliction” and the precise force of
the germination wording are provisionally read in the paired Bhāṣya.

The opening cross-reference is also context: the Bhāṣya says Cognition and
the six Essences were explained, while Formations and Becoming are to be
treated in the Karma chapter, and Craving and Appropriation in the Affliction
chapter. The threefold summary Affliction–Karma–Thing does not replace the
twelve members with three new ones.

## 9. Interpretive Note


**Translation note.** The Bhāṣya says some members have already been treated and
others belong to the later Karma and Affliction chapters. Affliction is like a seed
because it generates further affliction, action, and Vastu; like a nāga that keeps
the lake of birth from drying up; like an unextracted root from which destinies grow
again; like a tree that repeatedly produces flowers and fruit; and like a husk
enclosing action with the acquired capacity to germinate into another birth, unlike
action alone. The allocation of each precise causal function to its simile is
supplied by the Bhāṣya.

## 10. OWL++ Seed


```ttl
@prefix vak: <http://127.0.0.1:3000/vak#> .
@prefix loka: <http://127.0.0.1:3000/loka#> .
@prefix organon: <http://127.0.0.1:3000/organon#> .

vak:VAK_3_36
    a vak:Karika ;
    vak:continues vak:VAK_3_35 ;
    vak:hasTopic vak:Affliction ;
    vak:usesAnalogy vak:SeedAnalogy, vak:NagaAnalogy,
        vak:RootAnalogy, vak:TreeAnalogy, vak:HuskAnalogy .

vak:SeedAnalogy
    vak:determinesFunction vak:GenerationOfKlesaKarmaVastu .

vak:NagaAnalogy
    vak:determinesFunction vak:MaintenanceOfBirthSeries .

vak:RootAnalogy
    vak:determinesFunction vak:RegenerationUntilExtraction .

vak:TreeAnalogy
    vak:determinesFunction vak:RecurrentProduction .

vak:HuskAnalogy
    vak:determinesFunction vak:PreservationOfKarmicGermination ;
    vak:hasEnclosingCondition vak:AcquisitionOfAffliction ;
    vak:hasCarrier vak:Karma ;
    vak:hasPossibleResult vak:AnotherBirth .

organon:BEP
    a organon:Abhidharma ;
    organon:hasIntuitionLevel organon:Base, organon:Essence,
        organon:Principle .
```
