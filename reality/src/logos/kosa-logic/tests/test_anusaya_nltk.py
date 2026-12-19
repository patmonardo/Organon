"""Check the counts and contrasting readings in Anuśaya 5.01–5.38."""

from pathlib import Path
import re
import unittest

from nltk.grammar import FeatureGrammar
from nltk.parse import FeatureChartParser

from audit_nltk_blocks import BLOCK, check_grammar, check_logic, load_valuation, section


def study(number):
    path = Path(__file__).resolve().parents[1] / "05-anusaya" / f"VAK_5.{number:02}.md"
    return path.read_text(encoding="utf-8")


def valuation(number):
    blocks = dict(BLOCK.findall(section(study(number), 8)))
    return load_valuation(blocks["nltk-valuation"])


def members(model, name):
    return {value for value, in model[name]}


class AnusayaTests(unittest.TestCase):
    def test_verse_readings(self):
        for number in range(1, 39):
            with self.subTest(verse=number):
                text = study(number)
                self.assertEqual(check_grammar(text, strict=True)[1], [])
                self.assertEqual(check_logic(text, strict=True)[1], [])
                self.assertRegex(section(text, 8), r"# EXPECT \w+ F\n")

    def test_agreement_and_case(self):
        for number, word, old, new in [
            (1, "te", "NUM=pl", "NUM=sg"),
            (2, "tat-mokṣa-saṃjñā-vyāvṛttaye", "CASE=dat", "CASE=abl"),
            (3, "dṛṣṭi-śīlavrata-parāmarśau", "NUM=du", "NUM=pl"),
            (4, "kāme", "CASE=loc", "CASE=ins"),
            (5, "apratighāḥ", "NUM=pl", "NUM=sg"),
            (6, "dṛg-bhāvanābhyām", "NUM=du", "NUM=sg"),
            (7, "etāḥ", "GEN=f", "GEN=m"),
            (8, "saḥ", "NUM=sg", "NUM=pl"),
            (9, "saṃjñā-citte", "NUM=du", "NUM=sg"),
            (10, "heyam", "GEN=n", "GEN=m"),
            (11, "aśubham", "GEN=n", "GEN=m"),
            (12, "tābhiḥ", "CASE=ins", "CASE=gen"),
            (13, "eṣām", "CASE=gen", "CASE=loc"),
            (14, "tābhyām", "NUM=du", "NUM=pl"),
            (15, "tad-gocarāṇām", "CASE=gen", "CASE=ins"),
            (16, "parāmarśau", "NUM=du", "NUM=sg"),
            (17, "sakalām", "GEN=f", "GEN=m"),
            (18, "tasmin", "CASE=loc", "CASE=ins"),
            (19, "ābhyām", "NUM=du", "NUM=pl"),
            (20, "sā", "GEN=f", "GEN=n"),
            (21, "avidyayā", "CASE=ins", "CASE=abl"),
            (22, "vibhajya", "FORM=abs", "FORM=gerundive"),
            (23, "vastuni", "CASE=loc", "CASE=nom"),
            (24, "sva-ādhvike", "CASE=loc", "CASE=gen"),
            (25, "phalāt", "CASE=abl", "CASE=ins"),
            (26, "kāritreṇa", "CASE=ins", "CASE=gen"),
            (27, "sataḥ", "CASE=gen", "CASE=nom"),
            (28, "tad-viṣayaiḥ", "NUM=pl", "NUM=sg"),
            (29, "kāma-dhātu-jāḥ", "NUM=pl", "NUM=sg"),
            (30, "amalānām", "CASE=gen", "CASE=nom"),
            (31, "sarve", "NUM=pl", "NUM=sg"),
            (32, "sa-anuśayam", "CASE=nom", "CASE=acc"),
            (32, "akliṣṭam", "GEN=n", "GEN=m"),
            (32, "anuśāyakaiḥ", "CASE=ins", "CASE=nom"),
            (32, "mohāt", "CASE=abl", "CASE=nom"),
            (32, "kāṅkṣā", "CASE=nom", "CASE=abl"),
            (33, "dṛśaḥ", "CASE=gen", "CASE=loc"),
            (34, "pratyupasthitāt", "CASE=abl", "CASE=ins"),
            (35, "mohena", "CASE=ins", "CASE=nom"),
            (36, "te", "NUM=pl", "NUM=sg"),
            (37, "asahāyānām", "CASE=gen", "CASE=dat"),
            (38, "miśritā", "GEN=f", "GEN=m"),
        ]:
            with self.subTest(verse=number, word=word):
                grammar = dict(BLOCK.findall(section(study(number), 4)))["nltk-fcfg"]
                tokens = re.search(r"^# tokens: (.*)$", grammar, re.M)[1].split()
                rule, = (line for line in grammar.splitlines() if line.endswith(f"-> '{word}'"))
                self.assertIn(old, rule)
                changed = grammar.replace(rule, rule.replace(old, new))
                parser = FeatureChartParser(FeatureGrammar.fromstring(changed))
                self.assertEqual(list(parser.parse(tokens)), [])

    def test_two_divisions_of_the_six(self):
        six = members(valuation(1), "Member")
        self.assertEqual(len(six), 6)
        branches = {kind for parent, kind in valuation(2)["Branch"] if parent == "attachment"}
        seven = (six - {"attachment"}) | branches
        self.assertEqual(len(seven), 7)
        third = valuation(3)
        self.assertEqual(members(third, "Original"), six)
        views = members(third, "View")
        self.assertEqual(len(views), 5)
        ten = (six - {"view"}) | views
        self.assertEqual(ten, members(third, "Expanded"))
        self.assertEqual(len(ten), 10)

    def test_reconstruct_realm_counts(self):
        ten = members(valuation(3), "Expanded")
        omissions = valuation(4)["Omit"]
        fifth = valuation(5)
        rows = {truth: ten - {view for t, view in omissions if t == truth}
                for truth in ("suffering", "origin", "cessation", "path")}
        rows["cultivation"] = members(fifth, "Practice")
        self.assertEqual([len(row) for row in rows.values()], [10, 7, 7, 8, 4])
        cases = {(kind, truth) for truth, row in rows.items() for kind in row}
        self.assertEqual({pair for pair in cases if pair[0] == "hostility"}, fifth["Occurs"])
        counts = [sum((realm, kind) not in fifth["Exclude"] for kind, _ in cases)
                  for realm in ("desire", "form", "formless")]
        self.assertEqual(counts, [36, 31, 31])
        self.assertEqual(sum(counts), 98)

    def test_nine_comparisons(self):
        modes = valuation(10)["Mode"]
        self.assertEqual(len(modes), 9)
        for construction, expected in [
            ("am", ("atimana", "mana", "unamana")),
            ("have", ("unamana", "mana", "atimana")),
            ("none", ("mana", "atimana", "unamana")),
        ]:
            for rank, kind in zip(("superior", "equal", "inferior"), expected):
                self.assertIn((construction, rank, kind), modes)

    def test_support_ranges(self):
        # Apply the exclusions from 5.04 before counting the views in 5.12.
        kinds = members(valuation(3), "View") | {"doubt", "ignorance"}
        excluded = valuation(4)["Omit"]
        eleven = {(truth, kind) for truth in ("suffering", "origin")
                  for kind in kinds if (truth, kind) not in excluded}
        self.assertEqual(len(eleven), 11)
        self.assertEqual(valuation(12)["Universal"], eleven)
        nine = eleven - {("suffering", "satkaya"), ("suffering", "extreme")}
        self.assertEqual(valuation(13)["Higher"], nine)
        self.assertEqual(len(nine), 9)
        six = {(truth, kind) for truth in ("cessation", "path")
               for kind in ("denial", "doubt", "ignorance")}
        self.assertEqual(valuation(14)["Slot"], six)

    def test_conjunction_and_support(self):
        model = valuation(18)
        self.assertIn(("view", "higher"), model["Takes"])
        self.assertNotIn(("view", "higher"), model["BySupport"])
        self.assertEqual(model["ByConjunction"], {
            (factor, companion) for factor, companion in model["Joined"]
            if factor in members(model, "Remains")
        })

    def test_rival_lists(self):
        three = {factor for factor, status in valuation(20)["Root"]
                 if status == "indeterminate"}
        accounts = valuation(21)["Accepts"]
        self.assertEqual({x for school, x in accounts if school == "kashmira"}, three)
        four = {x for school, x in accounts if school == "others"}
        self.assertEqual(four, (three - {"prajna"}) | {"view", "conceit"})
        self.assertEqual({x for _, x in valuation(21)["Dominant"]}, four - {"ignorance"})

    def test_answers_and_presuppositions(self):
        cases = valuation(22)
        self.assertEqual(cases["Reply"], {
            ("death", "categorical"), ("rebirth", "divide"),
            ("rank", "ask_back"), ("otherness", "set_aside"),
        })
        self.assertEqual(members(cases, "Dies"), members(cases, "Being"))
        self.assertTrue(members(cases, "Reborn") < members(cases, "Dies"))

    def test_persistence_and_range(self):
        past = valuation(23)
        self.assertEqual(past["Bound"], {
            (person, occurrence, thing) for person, occurrence, thing in past["Arose"]
            if (person, occurrence) in past["Remains"]
            and occurrence in members(past, "Eligible")
        })
        future = valuation(24)
        times = members(future, "Time")
        self.assertEqual(times, {"past", "present", "future"})
        for kind in ("mental", "arising", "never_arising", "general"):
            self.assertEqual({time for k, time in future["Reaches"] if k == kind},
                             {"future"} if kind == "arising" else times)

    def test_grounds_accounts_and_activity(self):
        grounds = valuation(25)
        self.assertEqual(members(grounds, "Scripture"), {"statement", "pair"})
        self.assertEqual(members(grounds, "Reason"), {"existent_condition", "fruit"})
        accounts = valuation(26)
        authors = dict(accounts["Author"])
        self.assertEqual(len(authors), 4)
        self.assertEqual(dict(accounts["Account"])[authors["vasumitra"]], "state")
        self.assertEqual(members(accounts, "Preferred"), {authors["vasumitra"]})
        dispute = valuation(27)
        self.assertIn(("defender", "activity", "dharma"), dispute["DeniesDistinct"])
        self.assertIn(("critic", "times"), dispute["DisputesCriterion"])
        self.assertIn(("memory", "feeling"), dispute["Support"])
        self.assertIn(("anticipation", "event"), dispute["Support"])
        self.assertNotIn(("event", "anticipation"), dispute["Produces"])

    def test_abandoned_but_still_bound(self):
        cases = valuation(28)
        abandoned = members(cases, "Abandoned")
        disconnected = members(cases, "Disconnected")
        self.assertTrue(disconnected)
        self.assertEqual(abandoned - disconnected, {"suffering_class", "earlier_grade"})
        self.assertEqual(cases["BoundThrough"], {
            (thing, factor) for factor, thing in cases["Support"]
            if factor in members(cases, "Remains") and thing in abandoned
        })

    def test_support_matrix_and_pleasure_faculty(self):
        opening, continuation, last = map(valuation, (29, 30, 31))
        self.assertEqual(continuation["DesireRow"], opening["Takes"])
        common = {
            "desire": opening["Takes"],
            "form": continuation["FormRow"],
            "formless": continuation["FormlessRow"],
        }
        own = members(last, "AddOwn")
        pure = ("free", "pure")
        classes = {kind for _, kind in opening["Row"]}
        self.assertEqual(classes, {"suffering", "origin", "cultivation"})
        self.assertEqual(own, {"cessation", "path"})
        self.assertEqual(members(last, "Last"), own | {"cultivation"})
        matrix = {pure: {(r, k) for r in common for k in members(last, "Last")} | {pure}}
        for realm, row in common.items():
            for kind in classes:
                matrix[realm, kind] = row
            for kind in own:
                matrix[realm, kind] = row | {(realm, kind)}
        self.assertEqual(len(matrix), 16)
        self.assertEqual(len(matrix[pure]), 10)
        for realm, base in [("desire", 5), ("form", 8), ("formless", 10)]:
            for kind in classes | own:
                row = matrix[realm, kind]
                self.assertLessEqual(row, matrix.keys())
                self.assertEqual(len(row), base + (kind in own))

        # Reversing the realms while keeping the abandonment class fixed (5.30).
        desire = ("desire", "suffering")
        form = ("form", "suffering")
        self.assertIn(desire, matrix[form])
        self.assertNotIn(form, matrix[desire])

        # The last row includes cessation and Path. Both the Pleasure-Faculty
        # and a Cognition taking it as Support are conditioned (5.14–15).
        def taking_conditioned(supports):
            return {target for source in supports for target in matrix[source]
                    if source != pure or target[1] != "cessation"}

        pleasure = last["Pleasure"]
        self.assertEqual(pleasure, {("desire", "cultivation"), pure} |
                         {("form", kind) for kind in classes | own})
        first = taking_conditioned(pleasure)
        second = taking_conditioned(first)
        self.assertEqual((len(pleasure), len(first), len(second)), (7, 12, 14))
        self.assertEqual(first, last["First"])
        self.assertEqual(second, last["Second"])
        self.assertEqual(second - first, {("formless", "suffering"), ("formless", "origin")})
        # Trace both new classes through one particular intermediate Cognition.
        faculty = ("form", "cultivation")
        middle = ("formless", "cultivation")
        self.assertIn(faculty, pleasure)
        self.assertIn(middle, matrix[faculty])
        self.assertEqual(matrix[middle] - first, second - first)
        unrestricted = set().union(*(matrix[source] for source in pleasure))
        self.assertEqual(unrestricted - first, {("desire", "cessation"), ("formless", "cessation")})

    def test_bearing_and_adherence(self):
        bearing = valuation(32)
        # Follow the explanation after 5.32ab. See 5.18 for eligible Supports.
        self.assertLessEqual(bearing["Eligible"], bearing["Takes"])
        self.assertEqual(bearing["Adheres"], {
            (a, c) for a, c in bearing["Joined"] | bearing["Eligible"]
            if a in members(bearing, "Remains")
        })
        accompanying = {(c, a) for a, c in bearing["Joined"]}
        adhering = {(c, a) for a, c in bearing["Adheres"]}
        self.assertEqual(bearing["Bears"], accompanying | adhering)
        self.assertEqual(accompanying - adhering, {("tainted", "old")})
        self.assertEqual({a for c, a in bearing["Bears"] if c == "clear"}, {"active"})
        self.assertFalse(any(c == "clear" for a, c in bearing["Joined"]))
        self.assertIn(("abandoned", "clear"), bearing["Takes"])
        self.assertNotIn("abandoned", members(bearing, "Remains"))
        self.assertIn(("lower", "higher"), bearing["Takes"])
        self.assertIn("lower", members(bearing, "Remains"))
        self.assertNotIn(("lower", "higher"), bearing["Adheres"])

    def test_denial_of_suffering(self):
        model = valuation(32)
        examples = members(model, "Example")
        suffering = members(model, "IsSuffering")
        self.assertIn(model["this_case"], examples - suffering)
        self.assertTrue(examples & suffering)
        self.assertEqual(len(examples), 2)

    def test_order_of_arising(self):
        bearing, views, causes = map(valuation, (32, 33, 34))
        sequence = ["ignorance", "doubt", "denial", "satkaya",
                    "extreme", "observance", "overviews"]
        self.assertEqual(bearing["Next"] | views["Next"], set(zip(sequence, sequence[1:])))
        self.assertEqual(set(sequence) | {a for a, _ in views["Directed"]},
                         members(valuation(3), "Expanded"))
        self.assertEqual(members(causes, "Arises") - members(causes, "Complete"), {"fall"})

    def test_reclassifying_the_same_factors(self):
        ten = members(valuation(3), "Expanded")
        views = members(valuation(3), "View")
        omitted = valuation(4)["Omit"]
        higher = valuation(5)
        rows = {t: {a for a in ten if (t, a) not in omitted}
                for t in ("suffering", "origin", "cessation", "path")}
        rows["cultivation"] = members(higher, "Practice")
        factors = {(realm, row, a) for realm in ("desire", "form", "formless")
                   for row, kinds in rows.items() for a in kinds
                   if (realm, a) not in higher["Exclude"]}
        self.assertEqual(len(factors), 98)
        factors.update(("desire", "envelopment", n) for n in range(10))

        def check_partition(groups, *verses):
            sizes = {kind: int(n.removeprefix("count_")) for verse in verses
                     for kind, n in valuation(verse)["Size"]}
            self.assertEqual(set().union(*groups.values()), factors)
            self.assertEqual(sum(map(len, groups.values())), len(factors))
            self.assertEqual({k: len(v) for k, v in groups.items()}, sizes)

        ignorance = {x for x in factors if x[2] == "ignorance"}
        lower = {x for x in factors if x[0] == "desire"}
        influxes = {"desire_influx": lower - ignorance,
                    "existence_influx": factors - lower - ignorance,
                    "ignorance_influx": ignorance}
        check_partition(influxes, 35, 36)
        view_cases = {x for x in factors if x[2] in views}
        yokes = {"desire": influxes["desire_influx"] - view_cases,
                 "existence": influxes["existence_influx"] - view_cases,
                 "views": view_cases, "ignorance": ignorance}
        check_partition(yokes, 37)
        for kind in ("flood", "yoke"):
            self.assertEqual({x for k, x in valuation(37)["Separate"] if k == kind}, set(yokes))

        six = {x for x in view_cases if x[2] == "observance"}
        self.assertEqual({x[1] for x in six}, {"suffering", "path"})
        sources = {"desire_yoke": yokes["desire"], "existence_yoke": yokes["existence"],
                   "desire_ignorance": ignorance & lower, "higher_ignorance": ignorance - lower,
                   "observance": six, "remaining_views": view_cases - six}
        groups = {name: set() for name in members(valuation(38), "Heading")}
        for source, target in valuation(38)["Goes"]:
            groups[target].update(sources[source])
        check_partition(groups, 38)


if __name__ == "__main__":
    unittest.main()
