"""Check the claim graph and its evidence in the Anuśaya Workbooks."""

from pathlib import Path
import re
import unittest


CHAPTER = Path(__file__).resolve().parents[1] / "workbooks" / "05-anusaya"
WORKBOOKS = sorted(CHAPTER.glob("*-WORKBOOK.md"))


def entries(path):
    text = path.read_text(encoding="utf-8")
    for block in re.split(r"^### Entry ", text, flags=re.M)[1:]:
        yield block.split()[0], block


def claims(block):
    return re.findall(r"^- c\d+\. id: (\S+)", block, re.M)


class AnusayaWorkbooks(unittest.TestCase):
    def test_warrants(self):
        self.assertTrue(WORKBOOKS)
        for path in WORKBOOKS:
            for entry, block in entries(path):
                with self.subTest(entry=entry):
                    evidence = re.findall(
                        r"  - evidence: \[.*?\]\(([^#]+)#L(\d+)-L(\d+)\)\n"
                        r"  - warrant: (.+)", block)
                    self.assertTrue(evidence)
                    self.assertEqual(len(evidence), len(claims(block)))
                    for relative, start, end, quote in evidence:
                        source = (path.parent / relative).read_text(encoding="utf-8")
                        lines = source.splitlines()[int(start) - 1:int(end)]
                        self.assertIn(quote, " ".join(line.removeprefix("> ") for line in lines))

    def test_claim_references(self):
        seen = set()
        for path in WORKBOOKS:
            for entry, block in entries(path):
                self.assertNotIn(entry, seen)
                seen.add(entry)
                local = claims(block)
                self.assertEqual(len(local), len(set(local)))
                for relation in re.split(r"^- r\d+\. type: ", block, flags=re.M)[1:]:
                    with self.subTest(entry=entry, relation=relation.splitlines()[0]):
                        target = re.search(r"targetEntryId: (\S+)", relation)[1]
                        link = re.search(r"targetWorkbook: \[.*?\]\((.*?)\)", relation)
                        other = path.parent / link[1] if link else path
                        target_block = dict(entries(other))[target]
                        for role, valid in [("source", local), ("target", claims(target_block))]:
                            field = re.search(rf"{role}ClaimIds: (.+)", relation)[1]
                            ids = re.findall(r"`([^`]+)`", field)
                            self.assertTrue(ids)
                            self.assertLessEqual(set(ids), set(valid))
        self.assertLessEqual({
            "anusaya-534-powers", "anusaya-534-report", "anusaya-534-dispute",
            "anusaya-535-count", "anusaya-535-pair", "anusaya-535-individual",
            "anusaya-536-union", "anusaya-536-name", "anusaya-536-root",
            "anusaya-537-exception", "anusaya-537-sharpness", "anusaya-537-operation",
            "anusaya-538-count", "anusaya-538-path", "anusaya-538-grasp", "anusaya-538-object",
            "anusaya-539-name", "anusaya-539-adherence", "anusaya-539-return",
            "anusaya-540-names", "anusaya-540-current", "anusaya-540-binding",
            "anusaya-541-pair", "anusaya-541-occasion", "anusaya-541-grounds",
            "anusaya-541-aspect",
        }, seen)
