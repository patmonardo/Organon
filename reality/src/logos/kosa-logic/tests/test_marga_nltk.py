"""Check Mārga through diamond-like concentration in 6.01–44."""

from itertools import pairwise, permutations, product
from pathlib import Path
import re
import unittest

from nltk.grammar import DependencyGrammar, FeatureGrammar
from nltk.parse import FeatureChartParser, ProjectiveDependencyParser
from nltk.sem import Assignment, Model

from audit_nltk_blocks import BLOCK, check_grammar, check_logic, load_valuation, section


class MargaStudy(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        path = Path(__file__).resolve().parents[1] / "06-marga" / cls.filename
        cls.study = path.read_text(encoding="utf-8")
        cls.grammar = dict(BLOCK.findall(section(cls.study, 4)))
        cls.tokens = re.search(r"^# tokens: (.*)$", section(cls.study, 3), re.M)[1].split()

    def check_study(self):
        self.assertEqual(check_grammar(self.study, strict=True)[1], [])
        self.assertEqual(check_logic(self.study, strict=True)[1], [])

    def change_valuation(self, old, new):
        valuation = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        self.assertIn(old, valuation)
        changed = self.study.replace(valuation, valuation.replace(old, new))
        return check_logic(changed, strict=True)

    def check_features(self, changes):
        chart = self.grammar["nltk-fcfg"]
        for word, old, new in changes:
            with self.subTest(word=word):
                entry = next(line for line in chart.splitlines() if line.endswith(f"'{word}'"))
                self.assertIn(old, entry)
                changed = chart.replace(entry, entry.replace(old, new))
                parser = FeatureChartParser(FeatureGrammar.fromstring(changed))
                self.assertEqual(list(parser.parse(self.tokens)), [])


class MargaOpeningTests(MargaStudy):
    filename = "VAK_6.01.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_agreement_and_scope(self):
        self.check_features([
            ("ākhyātam", "GEN=n", "GEN=m"),
            ("satya-darśana-bhāvanāt", "CASE=abl", "CASE=gen"),
            ("dvividhaḥ", "NUM=sg", "NUM=du"),
            ("darśana-ākhyaḥ", "GEN=m", "GEN=n"),
            ("tu", "FORCE=contrast", "FORCE=addition"),
            ("anāsravaḥ", "NUM=sg", "NUM=du"),
        ])

    def test_dependency_predicates(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "ākhyātam")
        self.assertEqual(tree[2].label(), "dvividhaḥ")
        self.assertEqual(tree[2].leaves(), ["bhāvanā-mārgaḥ"])
        self.assertEqual(tree[3].label(), "anāsravaḥ")
        self.assertEqual(tree[3].leaves(), ["darśana-ākhyaḥ", "tu"])

    def test_exchange_mundane_status(self):
        results, errors = self.change_valuation(
            "(cultivationpath,mundane)", "(seeingpath,mundane)"
        )
        self.assertIn("verse=T", results)
        self.assertIn("grounds=T", results)
        self.assertEqual(errors, [
            f"theory {name}: expected T, got F"
            for name in ("two_forms", "eva", "this_power")
        ])

    def test_converse_loses_its_counterexample(self):
        results, errors = self.change_valuation(", (cultivationpath,supramundane)", "")
        self.assertIn("eva=T", results)
        self.assertIn("theory converse: expected F, got T", errors)


class FourTruthsTests(MargaStudy):
    filename = "VAK_6.02.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_agreement_and_resumption(self):
        self.check_features([
            ("uktāni", "GEN=n", "GEN=m"),
            ("catvāri", "NUM=pl", "NUM=du"),
            ("duḥkham", "CASE=nom", "CASE=acc"),
            ("eṣām", "CASE=gen", "CASE=loc"),
            ("eṣām", "NUM=pl", "NUM=du"),
            ("kramaḥ", "NUM=sg", "NUM=pl"),
        ])

    def test_order_of_these(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "uktāni")
        self.assertEqual(tree[-2].leaves()[-1], "iti")
        self.assertEqual(tree[-1].label(), "kramaḥ")
        self.assertEqual(tree[-1].leaves(), ["eṣām", "yathā-abhisamayam"])

    def test_only_realization_order_satisfies_the_verse(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        blocks = dict(BLOCK.findall(section(self.study, 8)))
        valuation = load_valuation(blocks["nltk-valuation"])
        names = {
            "duḥkham": "suffering",
            "samudayaḥ": "origin",
            "nirodhaḥ": "cessation",
            "mārgaḥ": "path",
        }
        slots = [i for i, word in enumerate(self.tokens) if word in names]
        accepted = []
        # Give each candidate its own teaching order. Keep realization fixed.
        other_orders = {edge for edge in valuation["Next"] if edge[0] != "truths"}
        for order in permutations(names):
            words = self.tokens.copy()
            for index, word in zip(slots, order, strict=True):
                words[index] = word
            (tree,) = parser.parse(words)
            reading = tree.label()["SEM"].simplify()
            pairs = [(names[a], names[b]) for a, b in pairwise(order)]
            for first, second in pairs:
                self.assertIn(f"Next(truths,{first},{second})", str(reading))
            valuation["Next"] = other_orders | {("truths", a, b) for a, b in pairs}
            model = Model(valuation.domain, valuation)
            if model.satisfy(reading, Assignment(model.domain)):
                accepted.append(order)
        self.assertEqual(accepted, [tuple(names)])

    def test_examination_is_independent_of_the_verse(self):
        results, errors = self.change_valuation(
            "(examination,suffering,origin)", "(examination,origin,suffering)"
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory prior_examination: expected T, got F"])

    def test_path_is_distinct_from_cessation(self):
        results, errors = self.change_valuation("(path,way)", "(path,disconnection)")
        self.assertIn("two_roles=T", results)
        self.assertEqual(errors, ["theory cessation_and_path: expected T, got F"])


class ThreeModesTests(MargaStudy):
    filename = "VAK_6.03.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_predicate_and_implicit_subject(self):
        self.check_features([
            ("duḥkhāḥ", "GEN=m", "GEN=f"),
            ("tri-duḥkhatā-yogāt", "CASE=abl", "CASE=gen"),
            ("yathā-yogam", "FORM=adv", "FORM=noun"),
            ("manāpāḥ", "NUM=pl", "NUM=sg"),
            ("amanāpāḥ", "GEN=m", "GEN=f"),
            ("tad-anye", "CASE=nom", "CASE=acc"),
            ("sāsravāḥ", "NUM=pl", "NUM=sg"),
        ])

    def test_two_conjunctions(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "duḥkhāḥ")
        self.assertEqual(tree[-1].label(), "sāsravāḥ")
        self.assertEqual(tree[-1][1].label(), "amanāpāḥ")
        self.assertEqual(tree[-1][1].leaves(), ["ca"])
        self.assertEqual(tree[-1][2].label(), "tad-anye")
        self.assertEqual(tree[-1][2][0].label(), "eva")
        self.assertEqual(tree[-1][2].leaves(), ["ca"])

    def test_distinctive_and_shared_modes(self):
        valuation = load_valuation(dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"])
        self.assertEqual(valuation["Mode"], {("change",), ("painfulness",), ("formation",)})
        assignments = {
            (item, mode)
            for category, mode in [
                ("Agreeable", "change"),
                ("Disagreeable", "painfulness"),
                ("Other", "formation"),
            ]
            for item, in valuation[category]
        }
        shared = {(item, "formation") for item, in valuation["WithInflux"]}
        self.assertEqual(valuation["Applies"], assignments)
        self.assertEqual(valuation["Bears"], assignments | shared)
        self.assertEqual(valuation["WithInflux"], valuation["UnderTruth"])
        self.assertEqual(valuation["Conditioned"] - valuation["WithInflux"], {("path",)})

    def test_neutral_only_preserves_initial_assignments(self):
        results, errors = self.change_valuation(
            ", (pleasure,formation), (pleasantcause,formation), (pain,formation), (painfulcause,formation)",
            "",
        )
        self.assertIn("verse=T", results)
        self.assertIn("assignments=T", results)
        self.assertEqual(errors, [
            "theory shared_ground: expected T, got F",
            "theory neutral_only: expected F, got T",
        ])

    def test_remainder_cannot_be_omitted(self):
        results, errors = self.change_valuation(
            "UnderTruth => {pleasure, pain, neutral,", "UnderTruth => {pleasure, pain,"
        )
        self.assertIn("shared_ground=T", results)
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_swap_pain_and_change(self):
        results, errors = self.change_valuation(
            "Applies => {(pleasure,change), (pleasantcause,change), (pain,painfulness)",
            "Applies => {(pleasure,painfulness), (pleasantcause,change), (pain,change)",
        )
        self.assertIn("shared_ground=T", results)
        self.assertEqual(errors, [
            "theory verse: expected T, got F",
            "theory assignments: expected T, got F",
        ])

    def test_one_feeling_two_directions(self):
        results, errors = self.change_valuation(
            "(pleasure,dispassion,release)", "(pain,dispassion,release)"
        )
        self.assertIn("both=T", results)
        self.assertEqual(errors, ["theory two_directions: expected T, got F"])

    def test_hold_basis_fixed(self):
        results, errors = self.change_valuation(
            "(condition,secondbasis,pain)",
            "(condition,secondbasis,pain), (condition,firstbasis,pain)",
        )
        self.assertIn("condition_alone=F", results)
        self.assertEqual(errors, ["theory basis: expected T, got F"])


class TwoTruthsTests(MargaStudy):
    filename = "VAK_6.04.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_word_division_and_agreement(self):
        self.assertEqual(self.tokens[1:3], ["bhinne", "na"])
        self.check_features([
            ("bhinne", "CASE=loc", "CASE=ins"),
            ("tad-buddhiḥ", "GEN=f", "GEN=n"),
            ("anya-apohe", "CASE=loc", "CASE=ins"),
            ("dhiyā", "CASE=ins", "CASE=loc"),
            ("tat", "GEN=n", "GEN=f"),
            ("paramārtha-sat", "NUM=sg", "NUM=pl"),
        ])
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        self.assertEqual(list(parser.parse([w for w in self.tokens if w != "na"])), [])

    def test_negation_and_instrument(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "saṃvṛti-sat")
        self.assertEqual(tree[0].label(), "tad-buddhiḥ")
        self.assertIn("na", tree[0])
        self.assertEqual(tree[0][-1].label(), "anya-apohe")
        self.assertIn("dhiyā", tree[0][-1])
        self.assertEqual(tree[-1].label(), "paramārtha-sat")
        self.assertEqual(tree[-1].leaves(), ["anyathā"])

    def test_either_operation_can_establish_loss(self):
        for remaining in ("pot", "water"):
            with self.subTest(remaining=remaining):
                results, errors = self.change_valuation(
                    "Conventional => {pot, water}", f"Conventional => {{{remaining}}}"
                )
                self.assertIn("true_speech=T", results)
                self.assertIn("theory verse: expected T, got F", errors)

    def test_a_shard_does_not_answer_the_pot_question(self):
        results, errors = self.change_valuation("(pot,division,shard)", "(pot,division,pot)")
        self.assertIn("true_speech=T", results)
        self.assertIn("theory two_cases: expected T, got F", errors)
        self.assertIn("theory any_cognition: expected F, got T", errors)

    def test_form_must_survive_each_operation(self):
        for operation in ("division", "exclusion"):
            with self.subTest(operation=operation):
                results, errors = self.change_valuation(
                    f"(form,{operation},form)", f"(form,{operation},other)"
                )
                self.assertIn("two_cases=T", results)
                self.assertIn("theory verse: expected T, got F", errors)
                self.assertIn("theory own_nature: expected T, got F", errors)

    def test_untested_is_distinct_from_loss(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        verse = tree.label()["SEM"].simplify()
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        # Probe the implications without preassigning either status to the new case.
        for outcomes in product(("untested", "loss", "remains"), repeat=2):
            with self.subTest(outcomes=outcomes):
                valuation = load_valuation(block)
                for operation, outcome in zip(("division", "exclusion"), outcomes):
                    if outcome != "untested":
                        valuation["Tested"].add(("probe", operation))
                    if outcome == "remains":
                        valuation["After"].add(("probe", operation, "probe"))
                model = Model(valuation.domain, valuation)
                assignment = Assignment(model.domain)
                if "loss" in outcomes:
                    self.assertFalse(model.satisfy(verse, assignment))
                    valuation["Conventional"].add(("probe",))
                elif outcomes == ("remains", "remains"):
                    self.assertFalse(model.satisfy(verse, assignment))
                    valuation["Ultimate"].add(("probe",))
                self.assertTrue(model.satisfy(verse, assignment))

    def test_no_untested_division_of_feeling(self):
        results, errors = self.change_valuation("Ultimate => {form, feeling}", "Ultimate => {form}")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory own_nature: expected T, got F"])

    def test_origin_is_separate_from_the_verse(self):
        results, errors = self.change_valuation(
            "(action,specificbirth), (craving,renewal)",
            "(action,renewal), (craving,specificbirth)",
        )
        self.assertIn("verse=T", results)
        self.assertIn("principal=T", results)
        self.assertEqual(errors, ["theory respective_causes: expected T, got F"])


class ThreeUnderstandingsTests(MargaStudy):
    filename = "VAK_6.05.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_agreement_and_case(self):
        self.check_features([
            ("vṛtta-sthaḥ", "GEN=m", "GEN=f"),
            ("śruta-cintā-vān", "NUM=sg", "NUM=pl"),
            ("bhāvanāyām", "CASE=loc", "CASE=ins"),
            ("prayujyate", "NUM=sg", "NUM=pl"),
            ("nāma-ubhaya-artha-viṣayāḥ", "GEN=f", "GEN=m"),
            ("śruta-mayī-ādikāḥ", "CASE=nom", "CASE=acc"),
            ("dhiyaḥ", "NUM=pl", "NUM=sg"),
        ])

    def test_two_clause_heads(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "prayujyate")
        self.assertEqual(tree[:3], self.tokens[:3])
        self.assertEqual(tree[-1].label(), "dhiyaḥ")
        self.assertEqual(tree[-1].leaves(), self.tokens[4:6])

    def test_ordered_conditions(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        verse = tree.label()["SEM"].simplify()
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        order = ("heard", "reflected", "cultivated")
        targets = ({"name"}, {"name", "meaning"}, {"meaning"})
        expected = {(form, target) for form, group in zip(order, targets) for target in group}
        self.assertEqual(valuation["Condition"], expected)
        accepted = []
        for candidate in permutations(targets):
            valuation["Condition"] = {
                (form, target) for form, group in zip(order, candidate) for target in group
            }
            model = Model(valuation.domain, valuation)
            if model.satisfy(verse, Assignment(model.domain)):
                accepted.append(candidate)
        self.assertEqual(accepted, [targets])

    def test_each_support_leaves_two_candidates(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        for target, neighbor in [("name", "heard"), ("meaning", "cultivated")]:
            candidates = {form for form, support in valuation["Support"] if support == target}
            self.assertEqual(candidates, {"reflected", neighbor})
        results, errors = self.change_valuation(
            "Support => {(heard,name), (reflected,name),", "Support => {(heard,name),"
        )
        self.assertIn("verse=T", results)
        self.assertIn("theory name_identifies_hearing: expected F, got T", errors)
        self.assertIn("meaning_identifies_cultivation=F", results)

    def test_two_directions_are_separate_from_the_range(self):
        results, errors = self.change_valuation(", (reflected,meaning,wording)", "")
        self.assertIn("verse=T", results)
        self.assertIn("supports=T", results)
        self.assertEqual(errors, ["theory reciprocal: expected T, got F"])

    def test_distinct_causes_can_still_be_misassigned(self):
        results, errors = self.change_valuation(
            "(reflected,reasoning), (cultivated,samadhi)",
            "(reflected,samadhi), (cultivated,reasoning)",
        )
        self.assertIn("verse=T", results)
        self.assertIn("distinct_grounds=T", results)
        self.assertEqual(errors, ["theory causes: expected T, got F"])

    def test_independence_does_not_erase_reliance(self):
        results, errors = self.change_valuation(", (cultivated,reflected)", "")
        self.assertIn("causes=T", results)
        self.assertEqual(errors, [
            "theory reliance: expected T, got F",
            "theory achieved_independence: expected T, got F",
        ])


class TwoWithdrawalsTests(MargaStudy):
    filename = "VAK_6.06.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_genitives_and_definitions(self):
        self.check_features([
            ("vyapakarṣa-dvaya-vataḥ", "NUM=sg", "NUM=du"),
            ("asantuṣṭa-mahecchayoḥ", "CASE=gen", "CASE=loc"),
            ("asantuṣṭa-mahecchayoḥ", "NUM=du", "NUM=sg"),
            ("labdhe", "CASE=loc", "CASE=gen"),
            ("atuṣṭiḥ", "GEN=f", "GEN=m"),
            ("alabdha-icchā", "NUM=sg", "NUM=du"),
        ])

    def test_negative_and_two_definitions(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "vyapakarṣa-dvaya-vataḥ")
        self.assertEqual(tree[0].label(), "asantuṣṭa-mahecchayoḥ")
        self.assertEqual(tree[0].leaves(), ["na"])
        self.assertEqual(tree[1].label(), "atuṣṭiḥ")
        self.assertEqual(tree[1][0].label(), "spṛhā")
        self.assertEqual(tree[1].leaves(), ["labdhe", "bhūyaḥ"])
        self.assertEqual(tree[2].label(), "mahecchatā")
        self.assertEqual(tree[2].leaves(), ["alabdha-icchā"])

    def test_negative_denies_ease_to_each_but_leaves_success_open(self):
        for person in ("discontented", "desirous"):
            with self.subTest(person=person):
                _, errors = self.change_valuation(
                    "WithdrawalEasyFor => {settled}",
                    f"WithdrawalEasyFor => {{settled, {person}}}",
                )
                self.assertEqual(errors, ["theory verse: expected T, got F"])
                _, errors = self.change_valuation(
                    "CultivationSucceedsFor => {withdrawn}",
                    f"CultivationSucceedsFor => {{withdrawn, {person}}}",
                )
                self.assertEqual(errors, [])

    def test_withdrawals_have_distinct_objects(self):
        results, errors = self.change_valuation(
            "(body,association), (consciousness,unskillfulthought)",
            "(body,unskillfulthought), (consciousness,association)",
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory withdrawals: expected T, got F"])

    def test_second_robe_is_both_additional_and_unobtained(self):
        results, errors = self.change_valuation(
            "Additional => {(secondrobe,robe)}", "Additional => {}"
        )
        self.assertIn("revised_desire=T", results)
        self.assertEqual(errors, [
            "theory more_of_the_same: expected T, got F",
            "theory exclusive_by_possession: expected F, got T",
        ])

    def test_exchange_vexation_while_holding_allotment_fixed(self):
        results, errors = self.change_valuation(
            "VexedBy => {(troubled,allotment)}", "VexedBy => {(settled,allotment)}"
        )
        self.assertIn("possession_suffices=F", results)
        self.assertEqual(errors, ["theory revised_discontent: expected T, got F"])

    def test_wanting_a_patch_counters_the_unqualified_definition(self):
        results, errors = self.change_valuation(", (repair,patch)", "")
        self.assertIn("revised_desire=T", results)
        self.assertEqual(errors, ["theory any_unobtained_good: expected F, got T"])

    def test_supply_must_be_wanted(self):
        results, errors = self.change_valuation(
            "Wants => {(request,secondrobe), (ambition,supply), (repair,patch)}",
            "Wants => {(request,secondrobe), (repair,patch)}",
        )
        self.assertIn("revised_discontent=T", results)
        self.assertEqual(errors, ["theory revised_desire: expected T, got F"])


class NobleLineageTests(MargaStudy):
    filename = "VAK_6.07.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_dual_singular_and_partitive_plural(self):
        self.check_features([
            ("viparyāsāt", "CASE=abl", "CASE=gen"),
            ("tad-vipakṣau", "NUM=du", "NUM=pl"),
            ("tridhātvāptāmalau", "NUM=du", "NUM=sg"),
            ("tau", "GEN=m", "GEN=f"),
            ("alobhaḥ", "NUM=sg", "NUM=du"),
            ("ārya-vaṃśāḥ", "NUM=pl", "NUM=du"),
            ("teṣām", "CASE=gen", "CASE=nom"),
            ("teṣām", "NUM=pl", "NUM=du"),
            ("tuṣṭi-ātmakāḥ", "NUM=pl", "NUM=du"),
            ("trayaḥ", "GEN=m", "GEN=f"),
        ])

    def test_two_conjunctions(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "alobhaḥ")
        self.assertEqual(tree[0].label(), "tridhātvāptāmalau")
        self.assertEqual(tree[0][-2:], ["ca", "tau"])
        self.assertEqual(tree[1].label(), "ārya-vaṃśāḥ")
        self.assertEqual(tree[1][0], "ca")
        self.assertEqual(tree[1][1].leaves(), ["teṣām", "tuṣṭi-ātmakāḥ"])

    def test_each_reversal_has_its_own_target(self):
        _, errors = self.change_valuation(
            "(contentment,discontent), (fewdesires,greatdesire)",
            "(contentment,greatdesire), (fewdesires,discontent)",
        )
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_range_and_influx_are_distinct(self):
        for entry, theory in [
            ("(contentment,formrealm)", "range"),
            ("(fewdesires,formlessrealm)", "range"),
            ("(fewdesires,withinflux)", "influx"),
            ("(contentment,withoutinflux)", "influx"),
        ]:
            with self.subTest(entry=entry):
                results, errors = self.change_valuation(", " + entry, "")
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_three_is_a_count_before_it_is_a_list(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        verse = tree.label()["SEM"].simplify()
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        lineages = sorted(valuation["Lineage"])
        self.assertEqual(len(lineages), 4)
        for mask in product((False, True), repeat=4):
            group = {item for item, keep in zip(lineages, mask) if keep}
            # An extra witness outside the lineages must never affect the count.
            valuation["ContentmentForm"] = group | {("contentment",)}
            model = Model(valuation.domain, valuation)
            with self.subTest(group=group):
                self.assertEqual(model.satisfy(verse, Assignment(model.domain)), len(group) == 3)

    def test_right_count_wrong_lineage(self):
        results, errors = self.change_valuation(
            "ContentmentForm => {robes, food, lodging}",
            "ContentmentForm => {robes, food, delight}",
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory named_three: expected T, got F"])

    def test_shared_nature_reaches_the_fourth(self):
        results, errors = self.change_valuation(", (delight,nongreed)", "")
        self.assertIn("named_three=T", results)
        self.assertEqual(errors, [
            "theory verse: expected T, got F",
            "theory common_nature_suffices: expected F, got T",
        ])

    def test_reason_for_the_fourth_is_given_by_the_prose(self):
        results, errors = self.change_valuation(", (delight,sensualattachment)", "")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory fourth: expected T, got F"])


class LivelihoodAndWorkTests(MargaStudy):
    filename = "VAK_6.08.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_predications_and_single_dative(self):
        self.check_features([
            ("karma", "CASE=nom", "CASE=ins"),
            ("antena", "NUM=sg", "NUM=pl"),
            ("tribhiḥ", "NUM=pl", "NUM=sg"),
            ("vṛttiḥ", "CASE=nom", "CASE=acc"),
            ("tṛṣṇā-utpāda-vipakṣataḥ", "FORM=tas", "FORM=stem"),
            ("icchā", "FORM=stem", "FORM=nom"),
            ("śāntaye", "CASE=dat", "CASE=gen"),
        ])

    def test_paired_instrumentals_and_scope_of_purpose(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "karma")
        self.assertEqual(tree[0], "antena")
        self.assertEqual(tree[1].label(), "vṛttiḥ")
        self.assertEqual(tree[1].leaves(), ["tribhiḥ"])
        self.assertEqual(tree[-1].label(), "śāntaye")
        self.assertEqual(tree[-1][0].label(), "icchā")
        self.assertEqual(tree[-1][1:], ["tat-kāla", "atyanta"])

    def test_work_is_by_the_last(self):
        results, errors = self.change_valuation(
            "(fourth,work), (firstthree,livelihood)",
            "(firstthree,work), (fourth,livelihood)",
        )
        self.assertIn("livelihood_and_work=T", results)
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_each_aim_is_required_independently(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        verse = tree.label()["SEM"].simplify()
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        possessions = {"wantrobe", "wantfood", "wantlodging"}
        aims = {("firstthree", item, "temporary") for item in possessions}
        aims.update(("fourth", item, "final") for item in possessions | {"wantself"})
        self.assertEqual(valuation["AimsToQuiet"], aims)
        for omitted in aims:
            with self.subTest(omitted=omitted):
                valuation["AimsToQuiet"] = aims - {omitted}
                model = Model(valuation.domain, valuation)
                self.assertFalse(model.satisfy(verse, Assignment(model.domain)))

    def test_four_occasions_do_not_set_the_scope_of_the_fourth(self):
        results, errors = self.change_valuation(
            "(fourth,wantrobe,final), (fourth,wantfood,final), (fourth,wantlodging,final), ",
            "",
        )
        self.assertIn("four_occasions=T", results)
        self.assertEqual(errors, [
            "theory verse: expected T, got F",
            "theory stated_scope: expected T, got F",
            "theory disjoint_targets: expected F, got T",
            "theory fourth_only_self: expected F, got T",
        ])

    def test_no_vacuous_reading_of_both(self):
        results, errors = self.change_valuation(", (wantself,embodiedexistence)", "")
        self.assertIn("bases=T", results)
        self.assertIn("theory verse: expected T, got F", errors)

    def test_additional_purpose_exceeds_the_express_distribution(self):
        results, errors = self.change_valuation(
            "(fourth,wantself,final)}", "(fourth,wantself,final), (firstthree,wantself,temporary)}"
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory stated_scope: expected T, got F"])

    def test_changing_accomplishment_leaves_the_dative_unchanged(self):
        results, errors = self.change_valuation(
            "AlreadyQuiet => {}", "AlreadyQuiet => {wantrobe, wantfood, wantlodging, wantself}"
        )
        self.assertIn("verse=T", results)
        self.assertIn("stated_scope=T", results)
        self.assertEqual(errors, ["theory purpose_guarantees_result: expected F, got T"])


class EntryIntoCultivationTests(MargaStudy):
    filename = "VAK_6.09.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_two_instrumentals_and_two_genitives(self):
        self.check_features([
            ("avatāraḥ", "CASE=nom", "CASE=acc"),
            ("aśubhayā", "CASE=ins", "CASE=gen"),
            ("ānāpāna-smṛtena", "GEN=n", "GEN=f"),
            ("adhi-rāga-vitarkāṇām", "NUM=pl", "NUM=du"),
            ("śaṅkalā", "CASE=nom", "CASE=ins"),
            ("sarva-rāgiṇām", "CASE=gen", "CASE=loc"),
        ])

    def test_each_ca_follows_its_own_means(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        self.assertEqual(tree[0][2].leaves(), ["aśubhayā", "ca", "ānāpāna-smṛtena", "ca"])
        misplaced = self.tokens.copy()
        misplaced[3], misplaced[4] = misplaced[4], misplaced[3]
        self.assertEqual(list(parser.parse(misplaced)), [])

        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        # The lexical dependency rules alone cannot distinguish the two particles.
        candidates = ProjectiveDependencyParser(grammar).parse(self.tokens)
        (reading,) = (
            t for t in candidates
            if all(list(t[i]) == ["ca"] for i in (1, 2))
        )
        self.assertEqual(reading.label(), "avatāraḥ")
        self.assertEqual([reading[i].label() for i in (1, 2)], self.tokens[2:6:2])
        self.assertEqual(reading[-1].label(), "śaṅkalā")
        self.assertEqual(reading[-1].leaves(), ["sarva-rāgiṇām"])

    def test_respective_order(self):
        results, errors = self.change_valuation(
            "(attachment,asubha,cultivation), (discursiveness,breath,cultivation)",
            "(attachment,breath,cultivation), (discursiveness,asubha,cultivation)",
        )
        self.assertIn("common_support=T", results)
        self.assertEqual(errors, [
            "theory verse: expected T, got F",
            "theory distribution: expected T, got F",
        ])

    def test_predominance_can_change_while_attachment_remains(self):
        results, errors = self.change_valuation("(four,discursiveness)", "(four,attachment)")
        self.assertIn("verse=T", results)
        self.assertIn("four_kinds=T", results)
        self.assertEqual(errors, ["theory distribution: expected T, got F"])

    def test_each_kind_shares_the_recommendation(self):
        parser = FeatureChartParser(FeatureGrammar.fromstring(self.grammar["nltk-fcfg"]))
        (tree,) = parser.parse(self.tokens)
        verse = tree.label()["SEM"].simplify()
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        recipients = {("skeleton", person) for (person,) in valuation["Attached"]}
        self.assertEqual(len(recipients), 4)
        self.assertEqual(valuation["Recommended"], recipients)
        for omitted in recipients:
            with self.subTest(omitted=omitted):
                valuation["Recommended"] = recipients - {omitted}
                model = Model(valuation.domain, valuation)
                self.assertFalse(model.satisfy(verse, Assignment(model.domain)))

    def test_skeleton_is_a_support_within_the_first_practice(self):
        results, errors = self.change_valuation(
            "(discursiveness,breath,cultivation)}",
            "(discursiveness,breath,cultivation), (attachment,skeleton,cultivation)}",
        )
        self.assertIn("verse=T", results)
        self.assertIn("theory common_support: expected T, got F", errors)

    def test_two_accounts_are_distinct_from_the_assignment(self):
        for entry, theory in [
            ("(firstgroup,breath,unvaried), ", "first_account"),
            ("(others,breath,notoutward), ", "second_account"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(entry, "")
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_scope_of_the_denial_of_abandonment(self):
        _, errors = self.change_valuation("Abandons => {}", "Abandons => {(asubha,affliction)}")
        self.assertEqual(errors, [
            "theory limit: expected T, got F",
            "theory suppression_suffices: expected F, got T",
        ])
        # The closing sentence is silent about this hypothetical change to breath.
        _, errors = self.change_valuation("Abandons => {}", "Abandons => {(breath,affliction)}")
        self.assertEqual(errors, [])


class ExpansionAndReturnTests(MargaStudy):
    filename = "VAK_6.10.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_ablatives_and_agreement(self):
        self.check_features([
            ("saṃkṣepāt", "CASE=abl", "CASE=gen"),
            ("ādikarmikaḥ", "GEN=m", "GEN=n"),
            ("pāda-asthnaḥ", "CASE=abl", "CASE=gen"),
            ("pāda-asthnaḥ", "NUM=sg", "NUM=pl"),
            ("tyāgāt", "CASE=abl", "CASE=ins"),
            ("kṛta-jayaḥ", "NUM=sg", "NUM=du"),
            ("smṛtaḥ", "CASE=nom", "CASE=acc"),
        ])

    def test_one_predicate_two_designations(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "smṛtaḥ")
        self.assertEqual([node.label() for node in tree], ["ādikarmikaḥ", "kṛta-jayaḥ"])
        self.assertEqual(tree[0][0].label(), "saṃkṣepāt")
        self.assertEqual(tree[1][0].label(), "tyāgāt")
        self.assertEqual(tree[1][0][0], "pāda-asthnaḥ")
        self.assertEqual(tree[1][0][1].label(), "kapāla-ardha")
        self.assertEqual(tree[1][0][1].leaves(), ["ā"])

    def test_the_return_belongs_to_the_beginner(self):
        results, errors = self.change_valuation(
            "(beginner,contraction)", "(mastery,contraction)"
        )
        self.assertIn("sequence=T", results)
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_same_support_does_not_establish_a_return(self):
        results, errors = self.change_valuation("Returned => {back}", "Returned => {initial, back}")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, [
            "theory sequence: expected T, got F",
            "theory support_suffices: expected F, got T",
        ])

    def test_reverse_the_order_without_changing_the_verse(self):
        results, errors = self.change_valuation(
            "(second,extent), (extent,back)", "(second,back), (back,extent)"
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory sequence: expected T, got F"])

    def test_purposes_are_supplied_by_the_prose(self):
        results, errors = self.change_valuation(
            "(expansion,strengthenresolve), (contraction,gather)",
            "(expansion,gather), (contraction,strengthenresolve)",
        )
        self.assertIn("verse=T", results)
        self.assertIn("sequence=T", results)
        self.assertEqual(errors, ["theory purposes: expected T, got F"])

    def test_two_occurrences_of_half_are_complementary(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        halves = ("halfa", "halfb")
        choices = [set(), {halves[0]}, {halves[1]}, set(halves)]

        def last_step(items):
            return "".join(f", (lastcut,{item})" for item in sorted(items))

        for removed, attended in product(choices, repeat=2):
            with self.subTest(removed=removed, attended=attended):
                changed = block.replace(
                    "Leaves => {(startcut,footbones), (lastcut,halfa)}",
                    "Leaves => {(startcut,footbones)" + last_step(removed) + "}",
                ).replace(
                    "Attends => {(startcut,rest), (lastcut,halfb)}",
                    "Attends => {(startcut,rest)" + last_step(attended) + "}",
                )
                _, errors = check_logic(self.study.replace(block, changed), strict=True)
                valid = len(removed) == 1 and attended == set(halves) - removed
                self.assertEqual(not errors, valid, errors)

    def test_third_is_named_only(self):
        results, errors = self.change_valuation(
            "(mastery,relinquishment)}", "(mastery,relinquishment), (third,contraction)}"
        )
        self.assertIn("enumeration=T", results)
        self.assertEqual(errors, ["theory third_already_defined: expected F, got T"])


class SupportAndMasteryTests(MargaStudy):
    filename = "VAK_6.11.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_practitioner_and_practice(self):
        self.check_features([
            ("atikrānta-manaskāraḥ", "GEN=m", "GEN=f"),
            ("bhrū-madhye", "CASE=loc", "CASE=gen"),
            ("citta-dhāraṇāt", "CASE=abl", "CASE=ins"),
            ("alobhaḥ", "GEN=m", "GEN=f"),
            ("daśa-bhūḥ", "GEN=f", "GEN=m"),
            ("kāma-dṛśya-ālambā", "NUM=sg", "NUM=pl"),
            ("nṛ-jā", "GEN=f", "GEN=m"),
            ("aśubhā", "CASE=nom", "CASE=acc"),
        ])

    def test_four_predicates_of_the_last_word(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "atikrānta-manaskāraḥ")
        self.assertEqual(tree[0].label(), "citta-dhāraṇāt")
        self.assertEqual(tree[0].leaves(), ["bhrū-madhye"])
        self.assertEqual(tree[1].label(), "aśubhā")
        self.assertEqual(tree[1].leaves(), self.tokens[3:7])

    def test_each_combination_is_indispensable(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        extent = dict(valuation["Extent"])
        command = dict(valuation["Command"])
        self.assertEqual(set(extent), set(command))
        self.assertEqual(len(extent), 4)
        self.assertEqual(
            {(extent[x], command[x]) for x in extent},
            set(product(("own", "ocean"), ("mastered", "unmastered"))),
        )
        for case, value in command.items():
            with self.subTest(case=case):
                other = "unmastered" if value == "mastered" else "mastered"
                results, errors = self.change_valuation(f"({case},{value})", f"({case},{other})")
                self.assertIn("verse=T", results)
                self.assertIn("theory four_cases: expected T, got F", errors)

    def test_count_and_composition_of_the_grounds(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        self.assertEqual(len(valuation["Dhyana"]), 4)
        self.assertEqual(len(valuation["Adjacent"]), 4)
        self.assertEqual(len(valuation["Ground"]), 10)
        results, errors = self.change_valuation(", intermediate, desirerealm}", ", desirerealm}")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory grounds: expected T, got F"])

    def test_meaning_is_the_commentators_inference(self):
        results, errors = self.change_valuation(", (asubha,meaning)", "")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory meaning: expected T, got F"])

    def test_temporal_exception(self):
        for old, new in [
            (", (neverarising,past)", ""),
            ("(present,present)", "(present,present), (present,future)"),
        ]:
            with self.subTest(old=old):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, ["theory time: expected T, got F"])

    def test_influx_is_independent_of_extent_and_command(self):
        results, errors = self.change_valuation("WithInflux => {asubha}", "WithInflux => {}")
        self.assertIn("verse=T", results)
        self.assertIn("four_cases=T", results)
        self.assertEqual(errors, [
            "theory status: expected T, got F",
            "theory nongreed_implies_no_influx: expected F, got T",
        ])


class BreathRecollectionTests(MargaStudy):
    filename = "VAK_6.12.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_feminine_subject_genitive_and_instrumental(self):
        self.check_features([
            ("ānāpāna-smṛtiḥ", "NUM=sg", "NUM=pl"),
            ("prajñā", "CASE=nom", "CASE=acc"),
            ("pañca-bhūḥ", "GEN=f", "GEN=m"),
            ("vāyu-gocarā", "GEN=f", "GEN=n"),
            ("kāma-āśrayā", "CASE=nom", "CASE=loc"),
            ("bāhyānām", "CASE=gen", "CASE=dat"),
            ("ṣaṭ-vidhā", "NUM=sg", "NUM=pl"),
            ("gaṇanā-ādibhiḥ", "CASE=ins", "CASE=abl"),
        ])

    def test_negative_and_means_of_completion(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        (tree,) = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "ānāpāna-smṛtiḥ")
        self.assertEqual(tree[-2].label(), "bāhyānām")
        self.assertEqual(tree[-2].leaves(), ["na"])
        self.assertEqual(tree[-1].label(), "ṣaṭ-vidhā")
        self.assertEqual(tree[-1].leaves(), ["gaṇanā-ādibhiḥ"])

    def test_name_is_insufficient_to_determine_nature(self):
        results, errors = self.change_valuation("(practice,prajna)", "(practice,recollection)")
        self.assertIn("sustaining_power=T", results)
        self.assertEqual(errors, [
            "theory verse: expected T, got F",
            "theory name_fixes_nature: expected F, got T",
        ])

    def test_support_and_basis_are_separate(self):
        results, errors = self.change_valuation(
            "Support => {(practice,wind)}", "Support => {(practice,desirerealm)}"
        )
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory sustaining_power: expected T, got F"])

    def test_six_factors_in_order(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        modes = ("counting", "following", "establishing", "discerning", "turning", "purification")
        self.assertEqual(valuation["Next"], set(pairwise(modes)))
        self.assertEqual(valuation["BeginsWith"], {("practice", modes[0])})

    def test_counting_faults(self):
        for fault in ("undercount", "overcount", "reversed"):
            with self.subTest(fault=fault):
                _, errors = self.change_valuation(
                    "Correct => {accurate}", f"Correct => {{accurate, {fault}}}"
                )
                expected = ["theory counting: expected T, got F"]
                if fault == "reversed":
                    # This is the only case with correct number but wrong direction.
                    expected.append("theory number_suffices: expected F, got T")
                self.assertEqual(errors, expected)

    def test_consciousness_in_counting_and_discerning(self):
        for fact in ("(counting,consciousness,breaths)", ", (discerning,consciousness)"):
            with self.subTest(fact=fact):
                results, errors = self.change_valuation(fact, "")
                self.assertIn("verse=T", results)
                self.assertIn("five_bases=T", results)
                self.assertEqual(errors, ["theory consciousness: expected T, got F"])

    def test_two_distinct_attributions(self):
        for old, new, theory in [
            ("(alternative,eight)", "(alternative,five)", "grounds"),
            ("(others,purification,exhaustionknowledge)", "(others,purification,seeing)", "turning_points"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class BreathClassificationTests(MargaStudy):
    filename = "VAK_6.13.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_dual_and_instrumental_agreement(self):
        self.check_features([
            ("ānāpānau", "NUM=du", "NUM=sg"),
            ("kāyaḥ", "NUM=sg", "NUM=du"),
            ("anupāttakau", "GEN=m", "GEN=f"),
            ("adhareṇa", "GEN=n", "GEN=m"),
            ("manasā", "CASE=ins", "CASE=nom"),
            ("lakṣyete", "VOICE=pass", "VOICE=act"),
            ("tau", "REF=<breaths>", "REF=<body>"),
        ])

    def test_resumption_and_relative(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "ānāpānau")
        self.assertEqual(tree[0].leaves(), ["yataḥ"])
        self.assertEqual(tree[-1].label(), "lakṣyete")
        self.assertEqual(tree[-1].leaves(), ["na", "adhareṇa", "manasā", "ca", "tau"])

    def test_lower_mind_is_excluded_by_the_verse(self):
        _, errors = self.change_valuation("(own,breaths)", "(lower,breaths),(own,breaths)")
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_commentary_adds_independent_claims(self):
        for old, new, theory in [
            ("Breathing => {both}", "Breathing => {both,neither}", "occurrence"),
            ("Leaves => {death,entry}", "Leaves => {death,emergence}", "direction"),
            ("{growthform}", "{growthform,breaths}", "growth"),
            ("{maturedform}", "{maturedform,breaths}", "resumption"),
            (",(higher,breaths)", "", "access"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class ExaminationTests(MargaStudy):
    filename = "VAK_6.14.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_prescription_and_means(self):
        self.check_features([
            ("niṣpanna-śamathaḥ", "NUM=sg", "NUM=pl"),
            ("kuryāt", "MOOD=opt", "MOOD=ind"),
            ("smṛtyupasthāna-bhāvanām", "CASE=acc", "CASE=gen"),
            ("kāya-vid-citta-dharmāṇām", "CASE=gen", "CASE=acc"),
            ("dvi-lakṣaṇa-parīkṣaṇāt", "CASE=abl", "CASE=ins"),
        ])

    def test_genitive_modifies_examination(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "kuryāt")
        self.assertEqual(tree[-1].label(), self.tokens[-1])
        self.assertEqual(tree[-1].leaves(), [self.tokens[-2]])

    def test_calm_does_not_establish_insight(self):
        _, errors = self.change_valuation(
            "{(student,calm)}", "{(student,calm),(student,insight)}"
        )
        self.assertEqual(errors, ["theory calm_suffices: expected F, got T"])

    def test_path_separates_the_first_two_ranges(self):
        _, errors = self.change_valuation(
            "Suffering => {bodilyform}", "Suffering => {bodilyform,path}"
        )
        self.assertCountEqual(errors, [
            "theory suffering: expected T, got F",
            "theory conditioned_suffices: expected F, got T",
        ])

    def test_scope_and_reported_completion(self):
        for old, new, theory in [
            ("(cultivation,insight)", "(cultivation,calm)", "purpose"),
            (",(citta,common)", "", "two_kinds"),
            ("Impermanent => {bodilyform,path}", "Impermanent => {bodilyform}", "impermanence"),
            ("Empty => {bodilyform,path,space}", "Empty => {bodilyform,path}", "all_dharmas"),
            ("WithoutSelf => {bodilyform,path,space}", "WithoutSelf => {space}", "all_dharmas"),
            ("(body,momentary)", "(citta,momentary)", "reported_completion"),
        ]:
            with self.subTest(old=old):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class EstablishmentTests(MargaStudy):
    filename = "VAK_6.15.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_predicates_and_local_plural(self):
        self.check_features([
            ("śruta-ādi-mayī", "GEN=f", "GEN=n"),
            ("anye", "NUM=pl", "NUM=du"),
            ("saṃsarga-ālambanāḥ", "CASE=nom", "CASE=abl"),
            ("catuṣkam", "GEN=n", "GEN=m"),
            ("viparyāsa-vipakṣataḥ", "FORM=tas", "FORM=ins"),
        ])

    def test_arising_and_counteraction_modify_different_heads(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree[-2].label(), "kramaḥ")
        self.assertEqual(tree[-2].leaves(), ["yathā-utpatti"])
        self.assertEqual(tree[-1].label(), "catuṣkam")
        self.assertEqual(tree[-1].leaves(), ["tu", "viparyāsa-vipakṣataḥ"])

    def test_explanations_have_direction(self):
        for old, new, theory in [
            ("{(recollection,prajna)}", "{(prajna,recollection)}", "vaibhasika"),
            ("{(prajna,recollection)}", "{(recollection,prajna)}", "preferred"),
            ("{(food,body)}", "{(body,food)}", "food"),
            ("{(factor,prajna)}", "{(prajna,factor)}", "association"),
            ("(citta,permanence)", "(citta,selfhood)", "inversions"),
            (",(body,both)", "", "continua"),
            ("(dharmas,three)", "(feeling,three)", "mixed"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_support_is_not_intrinsic_nature(self):
        _, errors = self.change_valuation(
            "(contemplation,prajna)", "(contemplation,prajna),(body,prajna)"
        )
        self.assertEqual(errors, ["theory name_implies_nature: expected F, got T"])

    def test_two_continua_do_not_license_mixed_support_for_first_three(self):
        _, errors = self.change_valuation(
            "(dharmas,two)", "(body,two),(feeling,two),(citta,two),(dharmas,two)"
        )
        self.assertCountEqual(errors, [
            "theory mixed: expected T, got F",
            "theory both_implies_mixed: expected F, got T",
        ])


class CombinedSupportTests(MargaStudy):
    filename = "VAK_6.16.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_agreement_and_aspects(self):
        self.check_features([
            ("saḥ", "GEN=m", "GEN=n"),
            ("dharma-smṛtyupasthāne", "CASE=loc", "CASE=acc"),
            ("samasta-ālambane", "NUM=sg", "NUM=pl"),
            ("sthitaḥ", "NUM=sg", "NUM=pl"),
            ("anitya-duḥkhataḥ", "FORM=tas", "FORM=nom"),
            ("śūnya-anātmataḥ", "FORM=tas", "FORM=nom"),
            ("tān", "GEN=m", "GEN=n"),
            ("tān", "NUM=pl", "NUM=sg"),
            ("vipaśyati", "NUM=sg", "NUM=pl"),
        ])

    def test_locatives_and_adverbs(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "vipaśyati")
        self.assertEqual(tree[1].label(), "sthitaḥ")
        self.assertEqual(tree[1][0].label(), "dharma-smṛtyupasthāne")
        self.assertEqual(tree[1][0].leaves(), ["samasta-ālambane"])
        self.assertEqual(tree[-3:], self.tokens[-4:-1])

    def test_practices_and_objects_are_distinct(self):
        _, errors = self.change_valuation("those => whole", "those => establishments")
        self.assertCountEqual(errors, [
            f"theory {name}: expected T, got F"
            for name in ("reference", "preparation", "verse")
        ])

    def test_a_mixed_support_can_still_be_incomplete(self):
        for member in ("body", "feeling", "citta", "dharmas"):
            with self.subTest(member=member):
                results, errors = self.change_valuation(f",(whole,{member})", "")
                self.assertIn("verse=T", results)
                self.assertIn("mixed_suffices=F", results)
                self.assertEqual(errors, ["theory all_four: expected T, got F"])

    def test_aspects_are_distinct_from_headings(self):
        for aspect in ("impermanence", "suffering", "emptiness", "nonself"):
            with self.subTest(aspect=aspect):
                _, errors = self.change_valuation(f"(seeing,{aspect})", "(seeing,body)")
                self.assertCountEqual(errors, [
                    "theory verse: expected T, got F",
                    "theory four_aspects: expected T, got F",
                    "theory heading_is_aspect: expected F, got T",
                ])


class HeatAndSummitsTests(MargaStudy):
    filename = "VAK_6.17.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_neuter_description_and_plural_resumption(self):
        self.check_features([
            ("tat", "GEN=n", "GEN=f"),
            ("ṣoḍaśa-ākāram", "NUM=sg", "NUM=pl"),
            ("ūṣmabhyaḥ", "CASE=abl", "CASE=dat"),
            ("mūrdhānaḥ", "GEN=m", "GEN=n"),
            ("te", "REF=<summits>", "REF=<heat>"),
            ("tādṛśāḥ", "NUM=pl", "NUM=sg"),
        ])

    def test_two_predicates_and_their_resumption(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree[1].label(), "tat")
        self.assertEqual(tree[1].leaves(), self.tokens[3:5])
        self.assertEqual(tree[2].label(), "mūrdhānaḥ")
        self.assertEqual(tree[2][1].label(), "te")
        self.assertEqual(tree[2][1].leaves(), ["api", "tādṛśāḥ"])

    def test_sixteen_and_the_first_four(self):
        def valuation(study):
            return load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])

        previous = Path(__file__).resolve().parents[1] / "06-marga" / "VAK_6.16.md"
        first = valuation(previous.read_text(encoding="utf-8"))["Aspect"]
        rows = valuation(self.study)["AspectOf"]
        self.assertEqual(len(rows), 16)
        self.assertEqual(len({aspect for _, aspect in rows}), 16)
        self.assertEqual({truth for truth, _ in rows}, {"duhkha", "samudaya", "nirodha", "marga"})
        self.assertEqual({a for t, a in rows if t == "duhkha"}, {a for _, a in first})

    def test_reassignment_preserves_count_but_changes_two_truths(self):
        results, errors = self.change_valuation("(nirodha,escape)", "(marga,escape)")
        self.assertIn("verse=T", results)
        self.assertCountEqual(errors, [
            "theory cessation: expected T, got F",
            "theory path: expected T, got F",
        ])

    def test_summits_share_both_predicates(self):
        for old in ("(summits,truths)", "(summits,sixteen)"):
            with self.subTest(old=old):
                _, errors = self.change_valuation(old, old.replace("summits", "heat"))
                self.assertIn("theory verse: expected T, got F", errors)

    def test_degrees_and_reversibility(self):
        _, errors = self.change_valuation("(heat,weak,medium)", "(summits,weak,medium)")
        self.assertEqual(errors, ["theory degrees: expected T, got F"])
        _, errors = self.change_valuation("(summits,falling),", "")
        self.assertCountEqual(errors, [
            "theory alternatives: expected T, got F",
            "theory irreversible: expected F, got T",
        ])


class AcceptanceTests(MargaStudy):
    filename = "VAK_6.18.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_origin_genitive_and_means(self):
        self.check_features([
            ("tebhyaḥ", "CASE=abl", "CASE=dat"),
            ("kṣāntiḥ", "CASE=nom", "CASE=gen"),
            ("kṣāntyāḥ", "CASE=gen", "CASE=ins"),
            ("dharmeṇa", "CASE=ins", "CASE=loc"),
            ("anyaiḥ", "NUM=pl", "NUM=sg"),
            ("vardhanam₂", "OCC=last", "OCC=first"),
        ])

    def test_two_strengthening_clauses(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree[0][0], "dharmeṇa")
        self.assertEqual(tree[0][1].label(), "vardhanam₁")
        self.assertEqual(tree[0][1][0].label(), "anyaiḥ")
        self.assertEqual(tree[-1].label(), "vardhanam₂")
        self.assertEqual(tree[-1].leaves(), ["kṣāntyāḥ", "dharmeṇa"])

    def test_means_by_stage_and_grade(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        earlier = {"heat", "summits"}
        means = {"body", "feeling", "citta", "dharma"}
        grades = {"weak", "medium", "strong"}
        self.assertEqual(valuation["GrowsBy"], set(product(earlier, means)) |
                         set(product(grades, {"dharma"})))
        specified = earlier | {"weak", "medium"}
        self.assertEqual({pair for pair in valuation["BeginsBy"] if pair[0] in specified},
                         set(product(specified, {"dharma"})))

    def test_stated_scope_of_the_comparison(self):
        _, errors = self.change_valuation("Compared => {weak,medium}",
                                          "Compared => {weak,medium,strong}")
        self.assertIn("theory comparison: expected T, got F", errors)
        # The comparison leaves the initial means for strong Acceptance open.
        _, errors = self.change_valuation("BeginsBy => {", "BeginsBy => {(strong,dharma),")
        self.assertEqual(errors, [])

    def test_independent_commentary_claims(self):
        for old, new, theory in [
            ("BeginsBy => {", "BeginsBy => {(heat,body),", "placement"),
            ("(summits,feeling),", "", "four_means"),
            ("GrowsBy => {", "GrowsBy => {(strong,citta),", "every_grade"),
            ("PresentAgain => {}", "PresentAgain => {earlier}", "earlier_attainment"),
            ("CanDecline => {summits}", "CanDecline => {summits,acceptance}", "nondecline"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class MundaneThresholdTests(MargaStudy):
    filename = "VAK_6.19.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_subject_duration_and_exception(self):
        self.check_features([
            ("kāma-āpta-duḥkha-viṣayā", "GEN=f", "GEN=m"),
            ("kṣaṇam", "CASE=acc", "CASE=nom"),
            ("sā", "REF=<strong>", "REF=<highest>"),
            ("agra-dharmāḥ", "NUM=pl", "NUM=sg"),
            ("sarve", "GEN=m", "GEN=f"),
            ("āptibhiḥ", "CASE=ins", "CASE=gen"),
        ])

    def test_comparison_and_exclusion(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree[3].label(), "agra-dharmāḥ")
        self.assertEqual(tree[3].leaves(), ["tathā"])
        self.assertEqual(tree[-1].label(), "pañca-skandhāḥ")
        self.assertEqual(tree[-1][-1].label(), "vinā")
        self.assertEqual(tree[-1][-1].leaves(), ["āptibhiḥ"])

    def test_both_properties_and_all_four_roots(self):
        for old in ("(highest,one)", "(strong,one)", "(highest,desiresuffering)",
                    "(strong,desiresuffering)", "(heat,fivebases)", "(summits,acquisitions)"):
            with self.subTest(old=old):
                _, errors = self.change_valuation(old, "(unrelated,other)")
                self.assertIn("theory verse: expected T, got F", errors)

    def test_terminal_medium_acceptance_has_same_support_but_two_moments(self):
        results, errors = self.change_valuation("(endmedium,two)", "(endmedium,one)")
        self.assertIn("verse=T", results)
        self.assertCountEqual(errors, [
            "theory contraction: expected T, got F",
            "theory support_fixes_duration: expected F, got T",
        ])

    def test_nine_cases_have_one_entry_per_column(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        cases = {"heatfirst", "heatfirstcessation", "heatgrowth", "heatgrowthcessation",
                 "summitfirst", "summitgrowth", "summitgrowthcessation", "acceptance", "highest"}
        self.assertEqual(valuation["Case"], {(case,) for case in cases})
        for column in ("Present", "Future", "Aspects"):
            with self.subTest(column=column):
                self.assertCountEqual([case for case, _ in valuation[column]], cases)

    def test_present_future_and_aspects_vary_independently(self):
        for old, new, theory in [
            ("(heatgrowth,anyone)", "(heatgrowth,dharma)", "present"),
            ("(heatfirstcessation,dharma)", "(heatfirstcessation,four)", "future"),
            ("(acceptance,four)", "(acceptance,dharma)", "future"),
            ("(highest,fouralone)", "(highest,full)", "aspects"),
            ("(acceptance,prajna)", "(acceptance,fivebases)", "intrinsic"),
            ("HomogeneousCause => {}", "HomogeneousCause => {(highest,path)}", "threshold"),
        ]:
            with self.subTest(old=old):
                if old == "(heatfirstcessation,dharma)":
                    old = "Future => {(heatfirst,four)," + old
                    new = "Future => {(heatfirst,four)," + new
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class PenetrationRootsTests(MargaStudy):
    filename = "VAK_6.20.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_class_and_dual_agreement(self):
        self.check_features([
            ("nirvedha-bhāgīyam", "NUM=sg", "NUM=pl"),
            ("bhāvanā-mayam", "GEN=n", "GEN=f"),
            ("anāgamya-antara-dhyāna-bhūmikam", "CASE=nom", "CASE=loc"),
            ("dve", "NUM=du", "NUM=pl"),
            ("dve", "GEN=n", "GEN=m"),
        ])

    def test_alternative_has_dual_scope(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "nirvedha-bhāgīyam")
        self.assertEqual(tree[-1].label(), "dve")
        self.assertEqual(tree[-1][-1], "vā")
        self.assertEqual(tree[-1][1].label(), "adhaḥ")
        self.assertEqual(tree[-1][1].leaves(), ["api"])

    def test_six_and_seven_grounds(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        roots = {"heat", "summits", "acceptance", "highest"}
        grounds = {"access", "intermediate", "first", "second", "third", "fourth"}
        principal = set(product(roots, grounds))
        self.assertEqual(valuation["Principal"], principal)
        self.assertEqual(valuation["Ghosaka"],
                         principal | {("heat", "desire"), ("summits", "desire")})

    def test_opinions_and_support_are_independent(self):
        for old, new, theory in [
            ("Principal => {", "Principal => {(heat,desire),", "principal"),
            ("Ghosaka => {", "Ghosaka => {(acceptance,desire),", "alternative"),
            ("(heat,desire),", "", "alternative"),
            ("(seeing,desire)", "(seeing,formrealm)", "support"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_formation_rank_and_effects(self):
        for old, new, theory in [
            ("(heat,cultivation)", "(heat,hearing)", "formation"),
            ("(acceptance,medium)", "(acceptance,strong)", "strength"),
            ("(roots,seeing)", "(roots,birth)", "penetration"),
            ("Projects => {}", "Projects => {(roots,birth)}", "maturation"),
            ("Completes => {(roots,birth)}", "Completes => {}", "maturation"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class RootAcquisitionTests(MargaStudy):
    filename = "VAK_6.21.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_agreement_and_ellipsis(self):
        self.check_features([
            ("dvi-āśrayān", "GEN=m", "GEN=n"),
            ("aṅganā", "CASE=nom", "CASE=acc"),
            ("labhate", "VOICE=middle", "VOICE=active"),
            ("bhūmi-tyāgāt", "CASE=abl", "CASE=ins"),
            ("tāni", "REF=<roots>", "REF=<highest>"),
            ("tāni", "GEN=n", "GEN=m"),
            ("anāryaḥ", "NUM=sg", "NUM=pl"),
            ("mṛtyunā", "CASE=ins", "CASE=abl"),
        ])

    def test_two_bases_qualify_the_object(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree.label(), "tyajati")
        self.assertEqual(tree[1].label(), "labhate")
        self.assertEqual(tree[1][0].label(), "agra-dharmān")
        self.assertEqual(tree[1][0].leaves(), ["dvi-āśrayān"])
        self.assertEqual(tree[-1].label(), "anāryaḥ")
        self.assertEqual(tree[-1].leaves(), ["tu", "mṛtyunā"])

    def test_acquired_bases_by_practitioner_and_root(self):
        block = dict(BLOCK.findall(section(self.study, 8)))["nltk-valuation"]
        valuation = load_valuation(block)
        roots = {"heat", "summits", "acceptance", "highest"}
        expected = set(product(("woman", "man"), roots, ("female", "male")))
        expected.remove(("man", "highest", "female"))
        self.assertEqual(valuation["Obtains"], expected)

    def test_initial_and_later_cases(self):
        for old, new, theory in [
            ("First => {", "First => {(heat,gods),", "arising"),
            ("(acceptance,gods,prior)", "(acceptance,gods,fresh)", "manifestation"),
            ("Obtains => {", "Obtains => {(man,highest,female),", "bodily_bases"),
            ("(summits,desire)", "(summits,form)", "living_basis"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_only_acquisitions_on_departed_ground_are_lost(self):
        _, errors = self.change_valuation("Leaves => {grounda}", "Leaves => {groundb}")
        self.assertEqual(errors, ["theory acquired_ground: expected T, got F"])

    def test_death_without_ground_change(self):
        _, errors = self.change_valuation("OrdinaryLoss => {changed,unchanged}",
                                          "OrdinaryLoss => {changed}")
        self.assertCountEqual(errors, [
            "theory death: expected T, got F",
            "theory change_required: expected F, got T",
        ])


class ReacquisitionTests(MargaStudy):
    filename = "VAK_6.22.md"

    def test_verse_and_commentary(self):
        self.check_study()

    def test_two_duals_and_instrumental(self):
        self.check_features([
            ("ādye", "CASE=acc", "CASE=nom"),
            ("dve₁", "GEN=n", "GEN=f"),
            ("maulaiḥ", "NUM=pl", "NUM=sg"),
            ("vihīneṣu", "CASE=loc", "CASE=acc"),
            ("hānī", "CASE=nom", "CASE=acc"),
            ("dve₂", "GEN=f", "GEN=n"),
            ("asamanvitiḥ", "NUM=sg", "NUM=du"),
        ])

    def test_two_pairs_in_the_dependency_tree(self):
        grammar = DependencyGrammar.fromstring(self.grammar["nltk-dep"])
        tree, = ProjectiveDependencyParser(grammar).parse(self.tokens)
        self.assertEqual(tree[0].label(), "dve₁")
        self.assertEqual(tree[0][0], "ādye")
        self.assertEqual(tree[-1].label(), "hānī")
        self.assertEqual(tree[-1].leaves(), ["dve₂", "asamanvitiḥ"])

    def test_regression_scope(self):
        for extra in ("(noble,heat)", "(noble,summits)", "(ordinary,acceptance)",
                      "(ordinary,highest)"):
            with self.subTest(extra=extra):
                _, errors = self.change_valuation("RegressesFrom => {", "RegressesFrom => {" + extra + ",")
                self.assertEqual(errors, ["theory regression_scope: expected T, got F"])

    def test_old_root_cannot_be_restored(self):
        _, errors = self.change_valuation("(freshheat,relinquishment)", "(oldheat,relinquishment)")
        self.assertCountEqual(errors, [
            "theory verse: expected T, got F",
            "theory renewal: expected T, got F",
            "theory restoration: expected F, got T",
        ])

    def test_shared_nature_does_not_imply_shared_cause(self):
        results, errors = self.change_valuation("RequiresFault => {regression}",
                                                "RequiresFault => {regression,relinquishment}")
        self.assertIn("shared_nature=T", results)
        self.assertCountEqual(errors, [
            "theory causes: expected T, got F",
            "theory loss_implies_fault: expected F, got T",
        ])

    def test_guidance_and_temporal_claims(self):
        for old, new, theory in [
            ("(guided,later)", "(guided,beginning)", "guidance"),
            ("(practitioner,samebirth)", "(practitioner,later)", "same_birth"),
            ("Obstructed => {}", "Obstructed => {caseone}", "proximity"),
            ("(caseone,finalnirvana)", "(caseone,samebirth)", "heat"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class LineageLimitsTests(MargaStudy):
    filename = "VAK_6.23.md"

    def test_numbers_and_mood(self):
        self.check_study()
        self.check_features([("dve", "NUM=du", "NUM=pl"),
                             ("trīṇi", "NUM=pl", "NUM=du"),
                             ("syāt", "MOOD=opt", "MOOD=ind")])

    def test_third_root_limits_redirection(self):
        results, errors = self.change_valuation("Route => {", "Route => {(disciple,three,buddha),")
        self.assertIn("verse=T", results)
        self.assertEqual(errors, ["theory third_root: expected F, got T"])

    def test_limits_of_acceptance(self):
        _, errors = self.change_valuation("(strong,laterlives)", "(weak,laterlives)")
        self.assertCountEqual(errors, [f"theory {level}: expected T, got F" for level in ("weak", "strong")])


class PriorRootTests(MargaStudy):
    filename = "VAK_6.24.md"

    def test_practitioners_roots_and_births(self):
        self.check_study()
        self.check_features([("śāstṛ-khaḍgayoḥ", "NUM=du", "NUM=pl"),
                             ("tebhyaḥ", "CASE=abl", "CASE=gen"),
                             ("tribhiḥ", "NUM=pl", "NUM=du")])

    def test_two_starting_points_and_birth_order(self):
        for old, new, theory in [
            ("(others,impure)", "(others,penetrationroots)", "starts"),
            ("(third,noblepath)", "(second,noblepath)", "order"),
            ("(second,maturation)", "(third,maturation)", "continuum"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class EntryTests(MargaStudy):
    filename = "VAK_6.25.md"

    def test_subject_change(self):
        self.check_study()
        self.check_features([("ākṣipyate", "NUM=sg", "NUM=pl"),
                             ("trīṇi", "NUM=pl", "NUM=sg"),
                             ("laukikebhyaḥ", "CASE=abl", "CASE=dat"),
                             ("anāsravā", "GEN=f", "GEN=n")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "ākṣipyate")
        self.assertEqual(tree[-1].label(), "dharma-kṣāntiḥ")

    def test_future_function_and_alternatives(self):
        for old, new, theory in [
            ("(acceptance,removal)", "(acceptance,removal),(acceptance,knowing)", "timing"),
            ("(first,acceptance)", "(first,highest)", "accounts"),
            ("(second,highest)", "(second,acceptance)", "accounts"),
            ("(third,highest)", "(third,acceptance)", "accounts"),
            ("(acceptance,desiresuffering)", "(acceptance,knowing)", "threshold"),
        ]:
            with self.subTest(new=new):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class DharmaAnvayaTests(MargaStudy):
    filename = "VAK_6.26.md"

    def test_dual_and_two_scopes(self):
        self.check_study()
        self.check_features([("śeṣe", "NUM=sg", "NUM=du"),
                             ("anvaya-kṣānti-jñāne", "NUM=du", "NUM=sg"),
                             ("satya-traye", "NUM=sg", "NUM=pl")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree[-2][0].label(), "tathā")
        self.assertEqual(tree[-1][0], "tathā")

    def test_support_and_succession(self):
        for old, new, theory in [
            ("(sv,oa)", "(sv,ok)", "order"),
            ("(ck,desirecessation)", "(ck,uppercessation)", "pairs"),
            ("(upperpain,formless)", "(upperpain,formrealm)", "combined"),
            ("InfluxFree => {sa,sk,", "InfluxFree => {sa,", "purity"),
            ("(pu,upperpath)", "(pu,upperpath),(pu,counterpath)", "single"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])


class ThreeSensesOfRealizationTests(MargaStudy):
    filename = "VAK_6.27.md"

    def test_singular_reference_and_three_names(self):
        self.check_study()
        self.check_features([("ṣoḍaśa-cittaḥ", "NUM=sg", "NUM=pl"),
                             ("tridhā", "SIZE=three", "SIZE=two"),
                             ("saḥ", "REF=<realization>", "REF=<highest>"),
                             ("agra-dharma-eka-bhūmikaḥ", "GEN=m", "GEN=f")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "satya-abhisamayaḥ")
        self.assertEqual(tree[-2][0], "tridhā")
        self.assertEqual(tree[-1][0], "saḥ")

    def test_distinctions_while_suffering_is_seen(self):
        for old, new, theory in [
            ("Participates => {", "Participates => {(feeling,seeing),", "scope"),
            ("Participates => {", "Participates => {(discipline,support),", "scope"),
            ("Realized => {", "Realized => {(origin,seeing),", "seeing_now"),
            ("Realized => {", "Realized => {(path,support),", "seeing_now"),
            ("(cessation,actualize)", "(cessation,abandon)", "work_now"),
            ("(path,work)", "(origin,work)", "work_now"),
            ("Admitted => {", "Admitted => {singlevision,", "unity"),
            ("Open => {emergence}", "Open => {}", "unity"),
        ]:
            with self.subTest(new=new):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_moments_match_previous_verse(self):
        def valuation(study):
            return load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])

        moments = valuation(self.study)["Moment"]
        self.assertEqual(len(moments), 16)
        previous = Path(__file__).resolve().parents[1] / "06-marga" / "VAK_6.26.md"
        sequence = valuation(previous.read_text(encoding="utf-8"))
        self.assertEqual(moments, sequence["Acceptance"] | sequence["Knowing"])
        self.assertEqual(moments, {(m,) for pair in sequence["Next"] for m in pair})

    def test_ground_is_shared_for_every_choice(self):
        for ground in ("access", "intermediate", "first", "second", "third", "fourth"):
            with self.subTest(ground=ground):
                _, errors = self.change_valuation(",first)", f",{ground})")
                self.assertEqual(errors, [])
        for moment in ("highest", "sa", "cv", "pv"):
            with self.subTest(moment=moment):
                _, errors = self.change_valuation(f"({moment},first)", f"({moment},second)")
                self.assertEqual(errors, ["theory ground: expected T, got F"])


class SeeingBoundaryTests(MargaStudy):
    filename = "VAK_6.28.md"

    def test_ordered_compounds_and_causal_ablative(self):
        self.check_study()
        self.check_features([("jñānāni", "NUM=pl", "NUM=sg"),
                             ("mārgāḥ", "GEN=m", "GEN=n"),
                             ("adṛṣṭa-dṛṣṭeḥ", "CASE=abl", "CASE=gen"),
                             ("kṣaṇāḥ", "NUM=pl", "NUM=sg")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "mārgāḥ")
        self.assertEqual(tree[-1].label(), "dṛṅ-mārgaḥ")

    def test_yathakramam_cannot_reverse_functions(self):
        reversed_order = self.study.replace("Function(x,z) & Function(y,w)",
                                            "Function(x,w) & Function(y,z)")
        _, errors = check_grammar(reversed_order, strict=True)
        self.assertIn("Function(acceptance,release) & Function(knowing,immediacy)",
                      " ".join(errors))

    def test_last_pair_crosses_boundary_on_same_support(self):
        def valuation(number):
            folder = Path(__file__).resolve().parents[1] / "06-marga"
            study = (folder / f"VAK_6.{number}.md").read_text(encoding="utf-8")
            return load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])

        sequence, realization, current = map(valuation, (26, 27, 28))
        for kind in ("Acceptance", "Knowing"):
            self.assertEqual(current[kind], sequence[kind])
        supports = dict(sequence["Support"])
        expected = {(a, k) for a, k in sequence["Next"] if (a,) in sequence["Acceptance"]}
        self.assertEqual(current["Paired"], expected)
        self.assertEqual(len(expected), 8)
        for a, k in expected:
            self.assertEqual(supports[a], supports[k])
        self.assertEqual(current["Seeing"], realization["Moment"] - {("pv",)})
        self.assertEqual(current["Cultivation"], {("pv",)})
        self.assertEqual(len(current["Seeing"] & current["Knowing"]), 7)
        self.assertEqual({(a, k) for a, k in expected if (k,) in current["Cultivation"]},
                         {("pu", "pv")})

    def test_severance_novelty_and_completion(self):
        for old, new, theory in [
            ("(knowing,disconnectionacquisition)", "(acceptance,disconnectionacquisition)", "acts"),
            ("UnseenTruthAt => {}", "UnseenTruthAt => {pv}", "last"),
            ("IncompleteAt => {sk,", "IncompleteAt => {", "boundary"),
            ("MaintainsAbandonment => {pv}", "MaintainsAbandonment => {pu}", "overreach"),
            ("(pv,eightknowings)", "(pu,eightknowings)", "reasons"),
        ]:
            with self.subTest(theory=theory):
                results, errors = self.change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertEqual(len(errors), 1)
                self.assertIn(f"theory {theory}:", errors[0])


class TwoFollowersTests(MargaStudy):
    filename = "VAK_6.29.md"

    def test_two_people_in_fifteen_moments(self):
        self.check_study()
        self.check_features([("teṣu", "NUM=pl", "NUM=du"),
                             ("tīkṣṇa-indriyau", "NUM=du", "NUM=pl"),
                             ("dharma-anusāriṇau", "NUM=du", "NUM=pl"),
                             ("ahīna-bhāvanā-heyau", "NUM=du", "NUM=sg"),
                             ("phala-ādya-pratipannakau", "NUM=du", "NUM=sg")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "dharma-anusāriṇau")
        self.assertEqual(tree[-1][0], "ahīna-bhāvanā-heyau")

    def test_prior_route_is_distinct_from_faculty(self):
        for old, new, theory in [
            ("(faithfollower,gentle)", "(faithfollower,sharp)", "verse"),
            ("(faithfollower,meaning,trustanother)", "(faithfollower,meaning,personalstudy)", "meaning"),
            ("(dharmafollower,meaning,personalstudy)", "(dharmafollower,meaning,trustanother)", "meaning"),
            ("FullyBound => {faithfollower,dharmafollower}", "FullyBound => {faithfollower}", "bonds"),
        ]:
            with self.subTest(old=old):
                _, errors = self.change_valuation(old, new)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])

    def test_condition_applies_individually_and_only_in_one_direction(self):
        for bound, other in permutations(("faithfollower", "dharmafollower")):
            with self.subTest(bound=bound):
                study = self.study.replace("{faithfollower,dharmafollower}", "{" + bound + "}")
                # The other practitioner can still approach the first fruit (6.30).
                self.assertEqual(check_logic(study, strict=True)[1], [])
                for remaining in (bound, other):
                    changed = study.replace(
                        "Approaches => {(faithfollower,streamentry),(dharmafollower,streamentry)}",
                        f"Approaches => {{({remaining},streamentry)}}")
                    expected = [] if remaining == bound else ["theory verse: expected T, got F"]
                    self.assertEqual(check_logic(changed, strict=True)[1], expected)

    def test_approaching_is_distinct_from_attainment(self):
        for person in ("faithfollower", "dharmafollower"):
            with self.subTest(person=person):
                results, errors = self.change_valuation("Established => {}",
                                                        f"Established => {{({person},streamentry)}}")
                self.assertIn("verse=T", results)
                self.assertEqual(errors, ["theory first: expected T, got F"])


class PriorAbandonmentFruitTests(MargaStudy):
    filename = "VAK_6.30.md"

    def test_duals_limits_and_direction(self):
        self.check_study()
        self.check_features([("pañca-prakāra-ghnau", "NUM=du", "NUM=sg"),
                             ("dvitīye", "CASE=loc", "CASE=nom"),
                             ("nava-kṣayāt", "CASE=abl", "CASE=loc"),
                             ("kāmāt", "CASE=abl", "CASE=loc"),
                             ("viraktau", "LIMIT=<nine>", "LIMIT=<eight>"),
                             ("tṛtīya-pratipannakau", "NUM=du", "NUM=pl")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree[1][0].label(), "arvāk")
        self.assertEqual(tree[-1][0].label(), "viraktau")

    def test_all_prior_histories_for_both_followers(self):
        def valuation(study):
            return load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])

        current = valuation(self.study)
        previous = Path(__file__).resolve().parents[1] / "06-marga" / "VAK_6.29.md"
        preceding = valuation(previous.read_text(encoding="utf-8"))
        histories = "zero one two three four five six seven eight nine higher".split()
        followers = {person for person, faculty in preceding["Faculty"]}
        self.assertEqual(current["Follower"], {(p,) for p in followers})
        self.assertEqual(current["Approaches"], {
            (p, history, "streamentry" if i <= 5 else "oncereturn" if i < 9 else "nonreturn")
            for p in followers for i, history in enumerate(histories)
        })
        self.assertEqual({(p, fruit) for p, h, fruit in current["Approaches"] if h == "zero"},
                         preceding["Approaches"])

    def test_misplacing_either_boundary(self):
        for person, (grade, fruit, wrong, theory) in product(
            ("faithfollower", "dharmafollower"),
            [("five", "streamentry", "oncereturn", "first"),
             ("six", "oncereturn", "streamentry", "second"),
             ("eight", "oncereturn", "nonreturn", "second"),
             ("nine", "nonreturn", "oncereturn", "third"),
             ("higher", "nonreturn", "oncereturn", "third")],
        ):
            with self.subTest(person=person, grade=grade):
                results, errors = self.change_valuation(f"({person},{grade},{fruit})",
                                                        f"({person},{grade},{wrong})")
                self.assertIn("verse=T", results)
                self.assertCountEqual(errors, [f"theory {theory}: expected T, got F",
                                               "theory unique: expected T, got F"])


class FruitEstablishmentTests(MargaStudy):
    filename = "VAK_6.31.md"

    def test_dual_singular_and_time(self):
        self.check_study()
        self.check_features([("ṣoḍaśe", "CASE=loc", "CASE=nom"),
                             ("tau", "NUM=du", "NUM=sg"),
                             ("yaḥ", "NUM=sg", "NUM=du"),
                             ("pratipannakaḥ", "NUM=sg", "NUM=du"),
                             ("dṛṣṭi-āptau", "NUM=du", "NUM=sg"),
                             ("tadā", "TIME=<sixteenth>", "TIME=<fifteenth>")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "phala-sthau")
        self.assertEqual(tree[-2].label(), "pratipannakaḥ")
        self.assertEqual(tree[-1][-1], "tadā")

    def test_each_retains_the_fruit_approached(self):
        path = Path(__file__).resolve().parents[1] / "06-marga" / "VAK_6.30.md"
        block = dict(BLOCK.findall(section(path.read_text(encoding="utf-8"), 8)))["nltk-valuation"]
        approaches = load_valuation(block)["Approaches"]
        outcomes = [{fruit for person, _, fruit in approaches if person == follower}
                    for follower in ("faithfollower", "dharmafollower")]
        self.assertEqual([len(values) for values in outcomes], [3, 3])
        for gentle, sharp in product(*outcomes):
            with self.subTest(gentle=gentle, sharp=sharp):
                study = self.study.replace("(personone,streamentry", f"(personone,{gentle}")
                study = study.replace("(persontwo,nonreturn", f"(persontwo,{sharp}")
                self.assertEqual(check_logic(study, strict=True)[1], [])
                if gentle != sharp:
                    swapped = study.replace(f"(personone,{gentle},sixteenth)", f"(personone,{sharp},sixteenth)")
                    swapped = swapped.replace(f"(persontwo,{sharp},sixteenth)", f"(persontwo,{gentle},sixteenth)")
                    self.assertCountEqual(check_logic(swapped, strict=True)[1], [
                        "theory verse: expected T, got F", "theory same_fruit: expected T, got F"])

    def test_old_names_and_initial_limit(self):
        for old, new, theory in [
            ("Candidate => {}", "Candidate => {(personone,sixteenth)}", "designations"),
            ("Named => {", "Named => {(sharp,dharmafollower,sixteenth),", "designations"),
            ("(gentle,faithresolved,sixteenth)", "(gentle,throughseeing,sixteenth)", "verse"),
            ("(sharp,prajna)", "(sharp,faith)", "predominance"),
            ("Abandons => {}", "Abandons => {(seeingpath,cultivationafflictions)}", "initial_limit"),
            ("PriorDispassion => {}", "PriorDispassion => {summit}", "initial_limit"),
        ]:
            with self.subTest(new=new):
                _, errors = self.change_valuation(old, new)
                self.assertEqual(errors, [f"theory {theory}: expected T, got F"])
        self.assertEqual(self.change_valuation("personone,streamentry", "personone,arhatship")[1],
                         ["theory initial_limit: expected T, got F"])


class FurtherPathTests(MargaStudy):
    filename = "VAK_6.32.md"

    def test_separated_genitives_and_negation(self):
        self.check_study()
        self.check_features([("phale", "CASE=loc", "CASE=gen"),
                             ("phala-viśiṣṭasya", "REF=<furtherpath>", "REF=<fruit>"),
                             ("mārgasya", "GEN=m", "GEN=n"),
                             ("viśeṣāya", "CASE=dat", "CASE=loc"),
                             ("pratipannakaḥ", "NUM=sg", "NUM=du")])
        parser = ProjectiveDependencyParser(DependencyGrammar.fromstring(self.grammar["nltk-dep"]))
        tree, = parser.parse(self.tokens)
        self.assertEqual(tree.label(), "asti")
        self.assertEqual(tree[-1].label(), "pratipannakaḥ")
        self.assertIn("na", tree)
        self.assertIn("na", tree[-1])

    def test_five_grades_still_lead_to_stream_entry(self):
        def valuation(study):
            return load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])

        folder = Path(__file__).resolve().parents[1] / "06-marga"
        previous = valuation((folder / "VAK_6.30.md").read_text(encoding="utf-8"))
        current = valuation(self.study)
        grade = dict(current["Abandoned"])["fivecase"]
        fruit = dict(current["Established"])["fivecase"]
        for person, in previous["Follower"]:
            self.assertIn((person, grade, fruit), previous["Approaches"])
        _, errors = self.change_valuation("Proceeding => {secondcase}", "Proceeding => {secondcase,fivecase}")
        self.assertCountEqual(errors, ["theory verse: expected T, got F",
                                       "theory example: expected T, got F"])

    def test_application_is_necessary_and_converse_is_open(self):
        _, errors = self.change_valuation("Applies => {(secondcase,distinction)}", "Applies => {}")
        self.assertEqual(errors, ["theory verse: expected T, got F"])
        _, errors = self.change_valuation("Proceeding => {secondcase}", "Proceeding => {}")
        self.assertEqual(errors, [])
        _, errors = self.change_valuation("Proceeding => {secondcase}",
                                          "Proceeding => {secondcase,thirdcase}")
        self.assertEqual(errors, ["theory verse: expected T, got F"])

    def test_manifestation_and_acquisition_are_distinct(self):
        _, errors = self.change_valuation("AcquiredAt => {}", "AcquiredAt => {(furtherpath,attainment)}")
        self.assertEqual(errors, ["theory verse: expected T, got F"])
        results, errors = self.change_valuation("MustManifest => {(special,furtherpath)}",
                                                "MustManifest => {}")
        self.assertIn("verse=T", results)
        self.assertCountEqual(errors, ["theory qualification: expected T, got F",
                                       "theory instance: expected T, got F"])


class CultivationTests(unittest.TestCase):
    def study(self, number):
        class Verse(MargaStudy):
            filename = f"VAK_6.{number}.md"

        Verse.setUpClass()
        return Verse()

    def test_verse_and_commentary(self):
        for number in range(33, 45):
            with self.subTest(verse=number):
                self.study(number).check_study()

    def test_case_and_agreement(self):
        cases = [
            ("bhūmau", "CASE=loc", "CASE=gen"),
            ("dvi-tri-janmā", "NUM=sg", "NUM=du"),
            ("asau", "NUM=sg", "NUM=pl"),
            ("nava-kṣayāt", "CASE=abl", "CASE=loc"),
            ("dhyāne", "CASE=loc", "CASE=acc"),
            ("sarva-cyutaḥ", "NUM=sg", "NUM=pl"),
            ("trividhān", "CASE=acc", "CASE=nom"),
            ("sat-asat-vṛtti-avṛttibhyām", "NUM=du", "NUM=pl"),
            ("kāme", "CASE=loc", "CASE=nom"),
            ("caturtham", "NUM=sg", "NUM=pl"),
            ("kāya-sākṣī", "NUM=sg", "NUM=du"),
            ("navamasya", "CASE=gen", "CASE=loc"),
        ]
        for number, change in enumerate(cases, 33):
            with self.subTest(verse=number):
                self.study(number).check_features([change])

    def test_predicates_and_repeated_forms(self):
        for number in range(33, 45):
            with self.subTest(verse=number):
                verse = self.study(number)
                grammar = DependencyGrammar.fromstring(verse.grammar["nltk-dep"])
                trees = list(ProjectiveDependencyParser(grammar).parse(verse.tokens))
                # The dependency lexicon cannot distinguish two occurrences
                # of saḥ or ca. Check that the intended attachment is available.
                if number == 37:
                    trees = [t for t in trees if "saḥ" in t[-1]]
                if number == 41:
                    trees = [t for t in trees if not isinstance(t[-1][0], str)
                             and t[-1][0].leaves() == ["ca"]]
                self.assertEqual(len(trees), 1)
                if number == 44:
                    self.assertEqual(trees[0].label(), "pratipannakaḥ")
                    self.assertEqual(trees[0][-1].label(), "vajra-upamaḥ")
                    self.assertIn("saḥ", trees[0][-1])

    def test_full_inverse_order(self):
        study = self.study(33).study
        valuation = load_valuation(dict(BLOCK.findall(section(study, 8)))["nltk-valuation"])
        grades = [a + b for a, b in product(("low", "mid", "high"), repeat=2)]
        self.assertEqual(valuation["Opposes"], set(zip(grades, reversed(grades))))

    def test_commentary_distinctions(self):
        changes = [
            ("inverse", "(lowlow,highhigh)", "(lowlow,lowlow)"),
            ("obligatory", "Required => {}", "Required => {(entrant,seven)}"),
            ("boundary", "Once => {later}", "Once => {later,throughfive}"),
            ("prior", "{(interval,third)}", "{(interval,third),(prior,third)}"),
            ("scope", "{(upward,akanistha)}", "{(upward,akanistha),(nonreturn,akanistha)}"),
            ("maximum", "Required => {}", "Required => {(unmixed,summit)}"),
            ("inverse", "(upward,mild)", "(upward,strong)"),
            ("qualified", "Unqualified => {courses}", "Unqualified => {courses,trainee}"),
            ("extension", "CrossesFrom => {(higher,form)}", "CrossesFrom => {}"),
            ("agreement", "(author,streams)", "(author,moments)"),
            ("simultaneous", "{(vijnana,after)", "{(citta,during),(vijnana,after)"),
            ("act", "BreaksNow => {(finalpath,last)}",
             "BreaksNow => {(finalpath,last),(finalpath,earlier)}"),
        ]
        for number, (name, old, new) in enumerate(changes, 33):
            with self.subTest(verse=number):
                results, errors = self.study(number).change_valuation(old, new)
                self.assertIn("verse=T", results)
                self.assertTrue(any(e.startswith(f"theory {name}:") for e in errors), errors)

    def test_capacity_and_fruit_at_the_last_grade(self):
        verse = self.study(44)
        results, errors = verse.change_valuation("(finalpath,earlier),(finalpath,last)",
                                                 "(finalpath,last)")
        self.assertIn("act=F", results)
        self.assertEqual(errors, ["theory power: expected T, got F"])
        _, errors = verse.change_valuation("FruitAt => {}", "FruitAt => {ninth}")
        self.assertEqual(errors, ["theory last: expected T, got F"])


if __name__ == "__main__":
    unittest.main()
