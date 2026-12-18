"""Exercise the verse grammars and their contested readings in Karma 4.01–127."""

from pathlib import Path
import re
import unittest

from nltk.grammar import FeatureGrammar
from nltk.parse import FeatureChartParser

from audit_nltk_blocks import (
    BLOCK, check_grammar, check_logic, load_valuation, section,
)
from audit_karika_sections import CHAPTER_ENDS


def study(verse):
    return (Path(__file__).resolve().parents[1] / "04-karma" /
            f"VAK_4.{verse:02}.md").read_text(encoding="utf-8")


def valuation(verse):
    blocks = dict(BLOCK.findall(section(study(verse), 8)))
    return load_valuation(blocks["nltk-valuation"])


class KarmaTests(unittest.TestCase):
    def test_grammar_and_model(self):
        for verse in range(1, CHAPTER_ENDS[4] + 1):
            with self.subTest(verse=verse):
                text = study(verse)
                self.assertEqual(check_grammar(text, strict=True)[1], [])
                self.assertEqual(check_logic(text, strict=True)[1], [])
                self.assertRegex(section(text, 8), r"# EXPECT \w+ F\n")
                for number, kinds in [
                    (4, ["nltk-fcfg", "nltk-dep"]),
                    (8, ["nltk-sem", "nltk-fol", "nltk-valuation"]),
                ]:
                    body = section(text, number).split("\n", 1)[1]
                    self.assertTrue(body.split("```", 1)[0].strip())
                    self.assertEqual(re.findall(r"^```(.+)$", body, re.M), kinds)

    def test_mismatched_lexical_feature_blocks_parse(self):
        for verse, word, original, changed in [
            (1, "taj-jam", "SEM=<volition>", "SEM=<karma>"),
            (1, "tat", "SEM=<karma>", "SEM=<volition>"),
            (2, "te", "NUM=dual", "NUM=sg"),
            (4, "kṣaṇāt", "CASE=abl", "CASE=loc"),
            (16, "ādye", "CASE=loc", "CASE=nom"),
            (18, "dve", "NUM=dual", "NUM=pl"),
            (25, "avijñaptyā", "CASE=ins", "CASE=nom"),
            (29, "ekam", "NUM=sg", "NUM=pl"),
            (32, "ubhayān", "SECOND=<beyond>", "SECOND=<training>"),
            (56, "teṣu", "CASE=loc", "CASE=nom"),
            (61, "tat", "VOLITIONS=<twelve_volitions>", "VOLITIONS=<black>"),
            (67, "te", "GROUP=<six>", "GROUP=<seven>"),
            (74, "anyathā-saṃjñinaḥ", "CASE=gen", "CASE=loc"),
            (74, "artha-abhijñe", "CASE=loc", "CASE=gen"),
            (78, "śubha-aśubhe", "NUM=dual", "NUM=sg"),
            (78, "trayaḥ", "SECOND=<hostility>", "SECOND=<false_view>"),
            (93, "te", "THIRD=<retained>", "THIRD=<seeing>"),
            (95, "acitte", "NUM=dual", "NUM=pl"),
            (97, "śeṣe", "NUM=dual", "NUM=sg"),
            (98, "tena", "SEM=<division>", "SEM=<false_speech>"),
            (99, "tena", "SEM=<false_speech>", "SEM=<division>"),
            (102, "abaddhāyām", "CASE=loc", "CASE=abl"),
            (112, "dhī-samādhyoḥ", "NUM=dual", "NUM=pl"),
            (117, "muktāya", "CASE=dat", "CASE=gen"),
            (120, "saṃcetana-samāptibhyām", "NUM=dual", "NUM=sg"),
            (122, "buddhena", "CASE=ins", "CASE=abl"),
            (126, "lipi-mudre", "NUM=dual", "NUM=sg"),
            (127, "mokṣaḥ", "NUM=sg", "NUM=pl"),
        ]:
            with self.subTest(verse=verse, token=word):
                grammar = dict(BLOCK.findall(section(study(verse), 4)))["nltk-fcfg"]
                tokens = re.search(r"^# tokens: (.*)$", grammar, re.M)[1].split()
                rule, = [line for line in grammar.splitlines() if line.endswith(f"-> '{word}'")]
                self.assertIn(original, rule)
                altered = grammar.replace(rule, rule.replace(original, changed))
                parser = FeatureChartParser(FeatureGrammar.fromstring(altered))
                self.assertEqual(list(parser.parse(tokens)), [])

    def test_wrong_pairs_at_constant_size(self):
        for verse, old, new in [
            (1, "(volition_d,verbal_d)", "(volition_d,mental_d)"),
            (4, "(sautrantika_d,changed_continuum_d)", "(sautrantika_d,distinct_form_d)"),
            (16, "(later_d,restraint_d)", "(later_d,release_d)"),
            (25, "(noble_case_d,continuity_d)", "(noble_case_d,disclosure_d)"),
            (29, "(discipline_d,four_d)", "(discipline_d,three_d)"),
            (44, "Operative => {(on_path_d,pure_d)}", "Operative => {(formless_d,pure_d)}"),
            (68, "(aftermath_d,continuity_d)", "(aftermath_d,disclosure_d)"),
            (72, "(army_d,shared_work_d)", "(army_d,new_basis_d)"),
            (74, "(received_d,false_speech_d)", "(missed_d,false_speech_d)"),
            (78, "(coveting_d,volition_d)", "(volition_d,coveting_d)"),
            (81, "(partial_d,eight_d)", "(standard_d,eight_d)"),
            (85, "(dominant_d,loss_of_vitality_d)", "(dominant_d,causing_pain_d)"),
            (91, "(trainee_d,neither_d,three_d)", "(trainee_d,neither_d,two_d)"),
            (95, "(projector_d,birth_d)", "(cessation_d,birth_d)"),
            (98, "(community_d,division_d)", "(divider_d,division_d)"),
            (99, "(divider_d,false_speech_d)", "(divider_d,division_d)"),
            (101, "Minimum => {(wheel_d,nine_d)", "Minimum => {(wheel_d,eight_d)"),
            (110, "(vipasyin_d,third_d)", "(vipasyin_d,first_d)"),
            (115, "(timely_d,on_time_d)", "(timely_d,secure_d)"),
            (116, "(smell_d,renown_d)", "(smell_d,beauty_d)"),
            (126, "(reckoning_d,mental_d)", "(reckoning_d,verbal_d)"),
            (127, "(conditioned_good_d,to_practice_d)", "(stainless_d,to_practice_d)"),
        ]:
            with self.subTest(verse=verse):
                text = study(verse)
                self.assertEqual(text.count(old), 1)
                errors = check_logic(text.replace(old, new), strict=True)[1]
                self.assertTrue(any("expected" in error for error in errors), errors)

    def test_merit_activity_and_basis(self):
        model = valuation(112)
        for role, bearers in [
            ("Merit", ["giving_act", "volition", "kindness", "other_factors"]),
            ("Activity", ["giving_act", "volition"]),
            ("Basis", ["giving_act", "kindness"]),
        ]:
            self.assertEqual(model[role], {(model[x],) for x in bearers}, role)

    def test_four_benefit_cases(self):
        model = valuation(114)
        cases = {
            gift: (gift in model["DonorFruit"], gift in model["Helps"])
            for gift in model["Gift"]
        }
        self.assertEqual(cases, {
            (model["shrine"],): (True, False),
            (model["aid"],): (False, True),
            (model["shared"],): (True, True),
            (model["gratitude"],): (False, False),
        })

    def test_done_and_accumulated(self):
        model = valuation(120)
        self.assertEqual(len(model["Condition"]), 5)
        self.assertEqual(model["Done"] - model["Accumulated"],
                         {(model[x],) for x in ("early", "regretted", "opposed")})
        self.assertEqual(model["Accumulated"], {(model["full"],)})

    def test_routes_of_volition(self):
        model = valuation(78)
        mental = {"coveting", "hostility", "false_view"}
        seven = {"killing", "theft", "misconduct", "false_speech",
                 "divisive", "harsh", "disordered"}
        self.assertEqual(model["RouteFor"],
                         {(model[x], model["volition"]) for x in mental | seven})
        self.assertEqual(model["Action"], {(model[x],) for x in seven | {"volition"}})

    def test_result_relations(self):
        # Read each cell in the order given by the Bhāṣya. A count of three
        # can include correspondence, maturation or disconnection (IV.88, 91).
        columns = {"m": "Maturation", "c": "Corresponding", "x": "Disconnection",
                   "a": "Activity", "d": "Dominant"}
        quality = "good bad neutral"
        training = "trainee beyond neither"
        abandonment = "seeing cultivation retained"
        rows = {
            87: [("stained_path", "all_results", "mcxad"),
                 ("pure_path", "all_results", "cxad"),
                 ("other_influx", "all_results", "mcad")],
            88: [("other_pure", "all_results", "cad"),
                 ("neutral", "all_results", "cad"),
                 ("good", quality, "cxad ad mad")],
            89: [("bad", quality, "ad cad mcad"), ("neutral", quality, "ad cad cad")],
            90: [("past", "past present future", "mcad mcad mcad"),
                 ("present", "present future", "ad mcad"), ("future", "future", "mad")],
            91: [("level", "same other_pure other_influx", "mcad cad ad"),
                 ("trainee", training, "cad cad xad")],
            92: [("beyond", training, "d cad ad"), ("neither", training, "ad ad mcxad")],
            93: [("seeing", abandonment, "cad mcad d"),
                 ("cultivation", abandonment, "ad mcad xad")],
            94: [("retained", abandonment, "d ad cxad")],
        }
        numbers = (None, "one", "two", "three", "four", "five")
        for verse, sources in rows.items():
            with self.subTest(verse=verse):
                model = valuation(verse)
                cells = {
                    (model[source], model[target]): profile
                    for source, targets, profiles in sources
                    for target, profile in zip(targets.split(), profiles.split(), strict=True)
                }
                self.assertEqual(model["Count"], {
                    (source, target, model[numbers[len(profile)]])
                    for (source, target), profile in cells.items()
                })
                for code, relation in columns.items():
                    self.assertEqual(model[relation], {
                        pair for pair, profile in cells.items() if code in profile
                    }, relation)
