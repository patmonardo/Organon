# Organon QA

The structural audit and paired Kārikā/Bhāṣya alignment test accept a chapter
and verse range, so the same checks can be applied to different study volumes.
For Dhātu, the paired test also enforces the exact two Translation subsection
names and table-first Lexical Analysis layout stated in the Organon README.
For the translation-boundary inventory across chapters 1–4, run
`python3 reality/src/logos/kosa-logic/tests/audit_translation_boundaries.py` from the
repository root; see [the QA record](translation-qa-2026-10-15.md). This
inventory flags editorial symptoms and does not judge translation fidelity.

```sh
python reality/src/logos/kosa-logic/tests/audit_karika_sections.py \
  --chapter 3 --check
python reality/src/logos/kosa-logic/tests/audit_karika_sections.py \
  --chapter 4 --check
python reality/src/logos/kosa-logic/tests/audit_karika_sections.py \
  --chapter 4 --start 42 --end 66 --check
python reality/src/logos/kosa-logic/tests/audit_bhasya_sections.py \
  --chapter 5 --start 1 --end 69 --check
python reality/src/logos/kosa-logic/tests/test_karika_bhasya_alignment.py \
  --chapter 4 --start 1 --end 16
python -m unittest discover \
  -s reality/src/logos/kosa-logic/tests -p 'test_*.py'
```

## NLTK block audit

The [Agency study map](../workbooks/README.md) determines which passages
we take up. This inventory covers the entire Organon copy. All 598 kārikā
studies have §4 Grammar and §8 Logical Determination. The NLTK columns
count studies with feature and dependency grammars in §4 and first-order
theories and valuations in §8. The audit counts require both sections to pass.

| Chapter | Kārikās | NLTK blocks | Standard pass | Strict pass |
| --- | ---: | ---: | ---: | ---: |
| Dhātu | 48 | 48 | 27 | 25 |
| Indriya | 73 | 73 | 72 | 71 |
| Loka | 102 | 44 | 44 | 44 |
| Karma | 127 | 127 | 127 | 127 |
| Anuśaya | 70 | 70 | 70 | 70 |
| Mārga | 79 | 64 | 64 | 64 |
| Jñāna | 56 | 0 | — | — |
| Samāpatti | 43 | 43 | 43 | 0 |
| **Total** | **598** | **469** | **447** | **401** |

The Anuśaya and Mārga checks used Python 3.12.10 and NLTK 3.9.4. The earlier
2026-12-16 comparison with Python 3.13.5 and NLTK 3.10.3 covered the 208
studies available before the Karma review. These checks concern internal
consistency. Textual fidelity and execution in Oculus NLP require separate
verification.

### How to read the results

The standard audit loads the dependency grammar, checks for one feature
parse, looks for a derived `SEM` in §8 when present, and evaluates the
theories against the finite valuation. It checks declared `# EXPECT`
values. Strict mode additionally checks §3 tokens, dependency vocabulary,
a closed truth-valued root `SEM` reused in a FOL theory, formula types,
symbol declarations and an expectation for each theory.

- **Dhātu.** Standard failures occur at 1.11, 1.17–1.19, 1.24–1.25,
  1.27, 1.30–1.31, 1.34–1.40 and 1.43–1.47. The derived semantics fail
  the §8 match at 1.18, 1.24, 1.25 and 1.27. Other errors include missing
  valuation entries and unexpected truth values. Strict mode also flags
  1.05 and 1.16. [1.01–1.03](../workbooks/01-dhatu/OPENING-WORKBOOK.md#executable-judgments)
  pass both modes.
- **Indriya.** Standard mode flags 2.73. Strict mode also flags 2.72.
  The four separate Bhāṣya studies with NLTK blocks, 2.53–2.56, pass
  their own audit and are excluded from the kārikā totals.
- **Loka.** The executable range is exactly 3.01–3.44, the World Theory
  selection. All 44 pass both modes.
- **Karma.** [4.01–4.45](../workbooks/04-karma/REVIEW.md),
  [4.45–4.95](../workbooks/04-karma/COURSES.md) and
  [4.96–4.127](../workbooks/04-karma/COMPLETION.md) pass both
  modes. Each chart derives a closed verse formula. Additional theories
  test Bhāṣya readings and proposed alternatives. The regression tests
  change lexical features and swap model assignments while preserving
  the number of pairs. They also check all ten routes in 4.78 and the
  five possible result relations for each of the 41 entries in 4.87–4.94.
  The closing studies test the roles of merit, activity and basis in
  4.112, the four cases of benefit in 4.114 and the distinction between
  doing and accumulating in 4.120. The Bhāṣyas remain prose studies.
- **Anuśaya.** [5.01](../05-anusaya/VAK_5.01.md#4-grammar) through
  [5.70](../05-anusaya/VAK_5.70.md#8-logical-determination) pass both audits.
  The tests reconstruct the two divisions of the six, the 98 cases across
  the three realms and the nine comparisons of conceit from the valuations.
  They also check the eleven, nine and six cases in 5.12–5.14, the two
  modes of adherence in 5.18 and the rival lists of roots in 5.20–5.21.
  In 5.22–5.28 they check the four ways of answering, the temporal range
  of bondage, the four grounds and four accounts of existence across time,
  and the two cases of abandonment without disconnection.
  The [Support Matrix](../05-anusaya/VAK_5.31.md#8-logical-determination)
  test constructs all sixteen rows from 5.29–5.31 and applies them twice
  to the Pleasure-Faculty example. It checks the failure of reversal and
  traces both additional Formless classes through the intermediate
  Cognition. [5.32ab](../workbooks/05-anusaya/VAK_5.32ab-WORKBOOK.md)
  tests bearing after abandonment, the restriction on non-defiled
  Consciousness and the higher Support excluded in 5.18.
  [5.32cd](../workbooks/05-anusaya/VAK_5.32cd-WORKBOOK.md) parses
  Gokhale’s ablative *mohāt* and tests whether denying suffering of
  one case entails its absence in every case.
  [5.33](../workbooks/05-anusaya/VAK_5.33-WORKBOOK.md) exchanges
  permanence and annihilation and checks both readings of *anyatra*.
  [5.34](../workbooks/05-anusaya/VAK_5.34-WORKBOOK.md) checks all
  three powers, the reference of *tatra* and the reported exception.
  [5.35](../workbooks/05-anusaya/VAK_5.35-WORKBOOK.md) tests the
  scope of *vinā mohena* and *eva*, the singular locative *rūpārūpye*,
  and the difference between occurrence and separate membership.
  [5.36](../workbooks/05-anusaya/VAK_5.36-WORKBOOK.md) checks the
  three shared predicates, the distinct grounds for union and division,
  and the direction of the root relation.
  [5.37](../workbooks/05-anusaya/VAK_5.37-WORKBOOK.md) tests the
  scope of the two negatives and reconstructs the twelve views in each
  realm before moving all thirty-six into a separate class.
  [5.38](../workbooks/05-anusaya/VAK_5.38-WORKBOOK.md) locates
  satkāya-view among the thirty, checks the six by realm and mode of
  abandonment, and keeps the two examples of mistaken efficacy distinct.
  The tests through 5.38 trace the ten afflictions and regroup the same 108
  factors as influxes, floods, yokes and appropriations.
  [5.39](../workbooks/05-anusaya/VAK_5.39-WORKBOOK.md) tests the scope
  of *dvidhā* and distinguishes the effort to produce an affliction
  from the effort to prevent it.
  [5.40](../workbooks/05-anusaya/VAK_5.40-WORKBOOK.md) assigns five
  verbs to four names, checks the subject of each account of flow
  and tests the alternative explanation of *yoga*.
  [5.41](../workbooks/05-anusaya/VAK_5.41-WORKBOOK.md) tests the
  dual and singular, reconstructs both eighteens from 5.03–05 and
  checks the exchange of the two rows of twelve.
  The Anuśaya Workbook tests check cited warrants against the numbered
  studies and resolve claim references in their target entries, including
  links to other Workbooks.
  The [5.42–58](../05-anusaya/VAK_5.42.md#8-logical-determination) checks
  compare the eight and ten envelopments and recover the sixteen factors
  from the groups assigned to Feeling. The closing studies test the
  contrasting grounds of abandonment and the [5.69–70](../05-anusaya/VAK_5.70.md#8-logical-determination)
  distinction between present possession and acquisition at one time.
- **Mārga.** [6.01](../06-marga/VAK_6.01.md#4-grammar) passes both audits.
  The tests check the two singular predicates, exchange the mundane status
  between the Paths and test supramundane Cultivation as a counterexample
  to the converse of the restriction on Seeing.
  [6.02](../06-marga/VAK_6.02.md#8-logical-determination) passes both audits.
  All 24 permutations of the four names parse. Only one teaching sequence
  agrees with the realization order supplied by the Bhāṣya.
  [6.03](../06-marga/VAK_6.03.md#8-logical-determination) passes both audits.
  Tests distinguish the initial three assignments from formation-suffering
  shared across all three classes. They track one pleasant Feeling under
  two ways of seeing and vary the Basis while holding the Condition fixed.
  [6.04](../06-marga/VAK_6.04.md#4-grammar) passes both audits. Tests
  recover the negative in *bhinne na*, distinguish Cognition of a shard
  from pot-Cognition, and check loss, persistence and missing observations
  separately for division and exclusion.
  [6.05](../06-marga/VAK_6.05.md#8-logical-determination) passes both audits.
  Tests permute the three Condition assignments, show why either Support
  leaves two candidates, and check the reciprocal acts of reflection,
  causal origins and reliance on earlier Prajñā separately.
  [6.06](../06-marga/VAK_6.06.md#8-logical-determination) passes both audits.
  Tests distinguish ease of withdrawal from success in cultivation,
  reproduce the objection about a second robe, and vary vexation and
  the desired provision independently in the revised account.
  [6.07](../06-marga/VAK_6.07.md#8-logical-determination) passes both audits.
  Tests check the two uses of *iti vartate*, vary Realm and influx
  independently, and try every subset of four lineages. The verse
  counts three forms of contentment. The prose identifies which three.
  [6.08](../06-marga/VAK_6.08.md#8-logical-determination) passes both audits.
  Tests check the division *karma antena*, exchange livelihood and work,
  and vary the targets of temporary and final pacification. They distinguish
  the four occasions of thirst from the two kinds of desire and separate
  the stated purposes from their accomplishment.
  [6.09](../06-marga/VAK_6.09.md#8-logical-determination) passes both audits.
  Tests check the position of each *ca*, exchange the two means of entry,
  and vary the predominant tendency of one practitioner. They distinguish
  the common Support from a third means of entry and check suppression
  independently of abandonment.
  [6.10](../06-marga/VAK_6.10.md#8-logical-determination) passes both audits.
  Tests distinguish the two grounds of designation from the starting
  ablative, exchange the purposes of expansion and contraction, and vary
  both the half set aside and the half attended to.
  [6.11](../06-marga/VAK_6.11.md#8-logical-determination) passes both audits.
  Tests distinguish practitioner and practice, require all four combinations
  of Support and mastery, count the ten grounds and check the temporal exception.
  [6.12](../06-marga/VAK_6.12.md#8-logical-determination) passes both audits.
  Tests separate name from nature, check the six factors and three faults,
  vary the two roles of Consciousness and distinguish the reported accounts
  of the grounds and of purification.
  [6.13](../06-marga/VAK_6.13.md#8-logical-determination) passes both audits.
  Tests distinguish the conditions of breathing from the grounds of
  discernment and check the dual agreement and causal exclusions.
  [6.14](../06-marga/VAK_6.14.md#8-logical-determination) passes both audits.
  Tests distinguish accomplished calm from the aim of insight and check
  the two kinds of characteristic and the ranges of the common marks.
  [6.15](../06-marga/VAK_6.15.md#8-logical-determination) passes both audits.
  Tests check both explanations of the name, the four counterforces
  and the distinction between continua and mixed Supports.
  [6.16](../06-marga/VAK_6.16.md#8-logical-determination) passes both audits.
  Tests resolve the plural object, distinguish partial combinations
  from all four headings and check the four aspects of seeing.
  [6.17](../06-marga/VAK_6.17.md#8-logical-determination) passes both audits.
  Tests check the shared description of Heat and the Summits, the sixteen
  assignments to the Truths and the two possibilities at the Summits.
  [6.18](../06-marga/VAK_6.18.md#8-logical-determination) passes both audits.
  Tests distinguish first placement from strengthening, the two grades
  compared with the Summits and the rule for all three grades of Acceptance.
  [6.19](../06-marga/VAK_6.19.md#8-logical-determination) passes both audits.
  Tests check the one-moment comparison, the scope of the five Bases
  and nine cases of present and future cultivation.
  [6.20](../06-marga/VAK_6.20.md#8-logical-determination) passes both audits.
  Tests check cultivation and comparative strength, the six grounds and
  Ghoṣaka's alternative, and the distinction between completion and projection.
  [6.21](../06-marga/VAK_6.21.md#8-logical-determination) passes both audits.
  Tests distinguish first arising from manifestation, check the bodily
  Bases of acquisition and vary the ground in the two rules of relinquishment.
  [6.22](../06-marga/VAK_6.22.md#8-logical-determination) passes both audits.
  Tests distinguish the two duals, new acquisition from restoration,
  and the causes and consequences of loss.
  [6.23](../06-marga/VAK_6.23.md#8-logical-determination) through
  [6.25](../06-marga/VAK_6.25.md#8-logical-determination) pass both audits.
  Tests check lineage limits, the two starting points for the single sitting
  in [6.24](../06-marga/VAK_6.24.md#8-logical-determination), and the three
  accounts of the displacement of ordinary status.
  [6.26](../06-marga/VAK_6.26.md#8-logical-determination) passes both audits.
  Tests check the dual, both scopes of *tathā*, immediate succession,
  purity and the shared Support of each pair.
  [6.27](../06-marga/VAK_6.27.md#8-logical-determination) passes both audits.
  Tests distinguish participation by Seeing, Support and Work, compare
  the sixteen moments with 6.26 and vary the common ground.
  [6.28](../06-marga/VAK_6.28.md#8-logical-determination) passes both audits.
  Tests check the order of the two functions and compare all eight pairs
  with 6.26–27, including the last pair across the boundary of Seeing.
  [6.29](../06-marga/VAK_6.29.md#8-logical-determination) passes both audits.
  Tests distinguish the two followers, their earlier ways of following
  Meaning and the conditional approach to the first fruit.
  [6.30](../06-marga/VAK_6.30.md#8-logical-determination) passes both audits.
  Tests cover both followers at every prior grade, higher detachment
  and the thresholds between the three fruits approached.
  [6.31](../06-marga/VAK_6.31.md#8-logical-determination) passes both audits.
  Tests check all nine combinations of fruits from 6.30, the change
  of names and both reasons for excluding initial arhatship.
  [6.32](../06-marga/VAK_6.32.md#8-logical-determination) passes both audits.
  Tests check the five-grade example, renewed application and the
  distinction between acquisition and required manifestation.
  [6.33](../06-marga/VAK_6.33.md#4-grammar) through
  [6.44](../06-marga/VAK_6.44.md#8-logical-determination) pass both audits.
  Tests cover the inverse grades, birth limits, candidate and fruit,
  seven and nine courses, the two accounts of intermingling, recognition
  on emergence and the final Path’s capacity versus its present act.
  [6.45](../06-marga/VAK_6.45.md#4-grammar) passes both audits.
  Tests check the timing of Knowing and arhatship, the two means of
  dispassion from each lower ground and the exclusion at the summit.
  [6.46](../06-marga/VAK_6.46.md#4-grammar) passes both audits.
  Tests distinguish the speakers, the two kinds of attainment and
  which inference each counterexample from 6.47ab bears on.
  [6.47](../06-marga/VAK_6.47.md#4-grammar) passes both audits.
  Tests distinguish the disputed case from both comparisons and
  the first access concentration from the nine grounds in range.
  [6.48](../06-marga/VAK_6.48.md#4-grammar) passes both audits.
  Tests check the scope of the repeated ablative, the origins of the
  last liberation Path, the two groups of eight and the Truths as Support.
  [6.49](../06-marga/VAK_6.49.md#4-grammar) passes both audits.
  Tests vary the aspect and field order independently, distinguish
  sequence from exposition and check the relative sense of an exit.
  [6.50](../06-marga/VAK_6.50.md#4-grammar) passes both audits.
  Tests check the two occurrences of Knowing of exhaustion, the
  reference of *sā*, the successors to Knowing of non-arising and
  the availability of right View for every arhat.
  [6.51](../06-marga/VAK_6.51.md#4-grammar) passes both audits.
  Tests reconstruct the eighty-nine cases from 6.28, 6.33 and 6.47
  and distinguish accompaniment, temporal succession and production.
  [6.52](../06-marga/VAK_6.52.md#4-grammar) passes both audits.
  Tests vary the five grounds at each fruit, check the objection about
  adding a fruit and distinguish a single acquisition from one *parijñā*.
  [6.53](../06-marga/VAK_6.53.md#4-grammar) passes both audits using
  an explicit Bhāṣya-based expansion of the difficult second half.
  Tests check the two counts, the scope of the two middle fruits,
  common acquisition, sustaining and death while fallen.
  [6.54](../06-marga/VAK_6.54.md#4-grammar) passes both audits.
  Tests check the two comparisons, the eight factors, the two counts
  of twelve, the objection to Seeing alone and the distinction between
  beginning to turn and completing the Path.
  [6.55](../06-marga/VAK_6.55.md#4-grammar) passes both audits.
  Tests vary all twelve fruit and Realm combinations, distinguish
  the obstacles in Form and the Formless Realm and check the scope
  of the citation about five non-returners.
  [6.56](../06-marga/VAK_6.56.md#4-grammar) passes both audits.
  Tests distinguish the two genitive plurals, count the five and six,
  locate the dependence on circumstances and compare all six cases
  with the immediate successors of Knowing of exhaustion in 6.50.
  [6.57](../06-marga/VAK_6.57.md#4-grammar) passes both audits.
  Tests check Samādhi at will, the timing of faculty change, the
  two histories of one disposition and the distributions across
  Realms under the two readings of the six names.
  [6.58](../06-marga/VAK_6.58.md#4-grammar) passes both audits.
  Tests check the four and five types, the three through seven
  courses, the two senses of first attainment, false predication,
  the dispute over what can be lost, the *Daśottara* predicates,
  both alternatives in the antidote argument and change during Seeing.
  [6.59](../06-marga/VAK_6.59.md#4-grammar) passes both audits.
  Tests check the three definitions, all nine cases in the distribution,
  the Teacher's example and the distinction between unshakeable
  liberation and the sixth type of arhat.
  [6.60](../06-marga/VAK_6.60.md#4-grammar) passes both audits.
  Tests distinguish the two negations and recovery before death,
  check nine Paths of each kind and trace the earlier disposition
  through training and beyond it while the fruit stays the same.
  [6.61](../06-marga/VAK_6.61.md#4-grammar) passes both audits.
  Tests check one preparation in both cases, the scope of
  *anāsravāḥ*, the human basis, the six and nine grounds against
  6.20 and 6.48, and the reason carried forward by *yataḥ*.
  [6.62](../06-marga/VAK_6.62.md#4-grammar) passes both audits.
  Tests check both occurrences of *phalam*, the restriction to the
  fruit Path, the trainee's six grounds, and the division of six
  dispositions into seven disciples and two Buddhas.
  [6.63](../06-marga/VAK_6.63.md#4-grammar) passes both audits.
  Tests check seven names, two on each Path, the combinations of
  Samāpatti and liberation with those pairs, inclusion of both
  Buddhas and the 147,825 cases of the Faith-Follower.
  [6.64](../06-marga/VAK_6.64.md#4-grammar) passes both audits.
  Tests check the two powers and obstructions, the arhat restriction,
  all seven nonempty combinations of trainee completeness, and the
  final exclusion under both readings of the third example.
- **Jñāna.** See [7.01](../07-jnana/VAK_7.01.md#8-logical-determination)
  for the distinction between Knowledge and View in tabular and symbolic form.
- **Samāpatti.** All 43 run under the standard audit. They lack the
  required matching §3 token annotation and explicit theory expectations
  for strict mode. Of the 43, 24 have a root `SEM` and a separate
  `nltk-sem` block. The remaining 19 have executable grammars and theories
  without this derivation.

### Reproduce the checks

Run from `reality/src/logos/kosa-logic`. Run the kārikā commands again
with `--strict` for the stronger checks. A nonzero exit indicates findings.

```sh
python tests/audit_nltk_blocks.py --chapter 1 --start 1 --end 3 --strict
python tests/audit_nltk_blocks.py --chapter 1
python tests/audit_nltk_blocks.py --chapter 2
python tests/audit_nltk_blocks.py --chapter 3 --end 44
python tests/audit_nltk_blocks.py --chapter 4 --strict
python -B -m unittest discover -s tests -p test_karma_nltk.py
python tests/audit_nltk_blocks.py --chapter 5 --start 1 --end 70 --strict
python -B -m unittest discover -s tests -p 'test_anusaya*.py'
python tests/audit_nltk_blocks.py --chapter 6 --start 1 --end 64 --strict
python -B -m unittest discover -s tests -p test_marga_nltk.py
python tests/audit_nltk_blocks.py --chapter 8
python tests/audit_bhasya_nltk_blocks.py --study 02-indriya/VAK_2.53_bhasya.md
```

## Section and alignment audits

The heading audit applies strict Dhātu Pattern 3 rules to chapter 1 and one
exact ten-section template to every Loka and Karman kārikā study:

1. Sanskrit (Devanāgarī)
2. Sanskrit (IAST)
3. Lexical Analysis
4. Grammar
5. Translation
6. Philosophical Translation
7. Technical Vocabulary
8. Logical Determination
9. Interpretive Note
10. OWL++ Seed

The Loka and Karman checks require those top-level sections in that order,
with those numbers, and reject every other top-level section. They do not
inspect subsections (`###` and deeper) or headings inside fenced code blocks.
Chapters 3 and 4 select their strict profiles automatically; `--profile
generic` cannot disable either in check mode. A section body may be empty; the
audit locks the section headings, not their content.

Chapters 2 and 5–8 remain on the generic profile pending separate damage
assessment. Without `--check`, the audit inventories exact top-level heading
patterns without enforcing them. Add repeated `--require-section` or
`--forbid-section` options for additional scoped checks.

The Bhāṣya Method in the Organon README numbers every top-level section
consecutively, beginning with `## 1. Kārikā Anchor` and ending with a numbered
`Review Status`. It calls for the reviewed kārikā's
Bhāṣya-informed study translation to appear exactly once in the paired
Bhāṣya's Kārikā Anchor, with no translation subheading there. The literal
rendering remains in the kārikā study. The paired-alignment test's default
mode checks for the informed translation; an exact comparison can be requested
with `--translation-match exact` for pairs updated to the current method.
Historical pairs may still have older anchor layouts. The scientific terminology checks read the
[four guides](../essays/README.md), scan the numbered studies and
Workbooks, and retain verse-specific checks for Dhātu. NLTK feature
grammar and semantic identifiers are checked separately from English
prose. Run the terminology checks from the repository root.

```sh
python -B -m unittest discover -s reality/src/logos/kosa-logic/tests -p test_scientific_terminology.py
```

`audit_bhasya_sections.py` inventories top-level Bhāṣya patterns by default.
With `--check`, it requires consecutive section numbers, the standard first
three sections, a numbered final `Review Status`, and one Sanskrit quote plus
one English quote directly under the anchor. Use a verse range to audit only
the pairs already brought up to the current Method; an unreviewed pair such
as 5.02 should fail.
