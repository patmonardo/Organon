"""An NLTK feature grammar for two directions of the Studio offers relation."""
import json
import re
import sys

from nltk.grammar import FeatureGrammar
from nltk.parse import FeatureChartParser

# The tool and its argument travel together to the root through unification.
RULES = """
% start Question
Question[TOOL=suppliersFor, ID=?x] -> AskSupplier Product[ID=?x]
Question[TOOL=productsFrom, ID=?x] -> 'what' 'does' Supplier[ID=?x] Verb
AskSupplier -> 'who' 'supplies' | 'who' 'offers' | 'which' 'suppliers' Verb
Verb -> 'supply' | 'offer'
"""


def parse(question, entities):
    rules = [RULES]
    for i, entity in enumerate(entities):
        words = entity["name"].lower().rstrip(".").split()
        if not all(re.fullmatch("[a-z]+", word) for word in words):
            raise ValueError("Expected an alphabetic name in the sample vocabulary")
        phrases = [words]
        if entity["kind"] == "Supplier" and len(words) > 1:
            phrases.append(words[:1])
        for phrase in phrases:
            rhs = " ".join(repr(word) for word in phrase)
            rules.append(f"{entity['kind']}[ID={i}] -> {rhs}")

    # No text from the question is interpreted as a grammar production.
    tokens = question.strip().lower().removesuffix("?").strip().split()
    tokens = ["co" if word == "co." else word for word in tokens]
    grammar = FeatureGrammar.fromstring("\n".join(rules))
    try:
        grammar.check_coverage(tokens)
    except ValueError:
        return {"error": "Unknown words. Try a product or supplier from the sample directory."}
    trees = list(FeatureChartParser(grammar).parse(tokens))
    if not trees:
        return {"error": "Expected a product after “Who supplies” or a supplier after “What does”."}
    if len(trees) != 1:
        return {"error": "Ambiguous name. Use the full supplier name."}
    tree = trees[0]
    root = tree.label()
    return {"tool": root["TOOL"], "index": root["ID"], "tree": tree.pformat(margin=68)}


if __name__ == "__main__":
    print(json.dumps(parse(**json.load(sys.stdin))))
