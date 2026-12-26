"""Local reference evaluator for the LogicFrame study. Only JSON crosses stdin/stdout."""
import json
import re
import sys
from itertools import islice
from pathlib import Path

from nltk.featstruct import TYPE
from nltk.grammar import FeatureGrammar
from nltk.inference import TableauProverCommand
from nltk.parse import FeatureChartParser
from nltk.sem import Assignment, Expression, Model
from nltk.tree import Tree

# Reuse the Workbook convention for empty predicate extensions.
sys.path.insert(0, str(Path(__file__).resolve().parents[5] / 'reality/src/logos/kosa-logic/tests'))
from audit_nltk_blocks import load_valuation


def sentence(expression):
    expression.typecheck()
    if expression.free() or str(expression.type) != 't':
        raise ValueError('Expected a closed sentence')
    return expression


def parse(draft):
    tokens = draft['tokens'].split()
    grammar = FeatureGrammar.fromstring(draft['grammar'])
    chart = FeatureChartParser(grammar).chart_parse(tokens)
    trees = list(islice(chart.parses(grammar.start()), 2))
    if not trees:
        raise ValueError('No complete parse. Check the token order and feature agreement.')
    if len(trees) > 1:
        raise ValueError('Multiple complete parses. This study requires one reading.')
    return trees[0], chart.num_edges()


def describe(tree, edges):
    """Preorder of the selected parse. Keep each occurrence and its actual bindings."""
    nodes = []

    def visit(branch, start, depth):
        label = branch.label()
        node = dict(label=label[TYPE], start=start, depth=depth,
                    features={str(k): str(v) for k, v in label.items() if k not in (TYPE, 'SEM')},
                    sem=str(label['SEM'].simplify()) if 'SEM' in label else None)
        nodes.append(node)
        end = start
        for child in branch:
            end = visit(child, end, depth + 1) if isinstance(child, Tree) else end + 1
        node['end'] = end
        return end

    visit(tree, 0, 0)
    return dict(nodes=nodes, edges=edges)


def check(draft):
    tree, edges = parse(draft)
    if 'goal' not in draft:
        return describe(tree, edges)
    sem = sentence(tree.label()['SEM'].simplify())
    spans, start = [], 0
    for part in tree:
        end = start + len(part.leaves())
        spans.append(dict(label=part.label()[TYPE], start=start, end=end))
        start = end

    valuation = load_valuation(draft['valuation'])
    model = Model(valuation.domain, valuation)

    def evaluate(expression):
        missing = {str(p) for p in expression.predicates() | expression.constants()} - set(valuation)
        if missing:
            raise ValueError('Missing in valuation: ' + ', '.join(sorted(missing)))
        truth = model.satisfy(expression, Assignment(model.domain))
        if not isinstance(truth, bool):
            raise ValueError('Expected a truth value')
        return truth

    checks = []
    verse = None
    for section in re.split(r'(?m)(?=^# THEORY )', draft['theories'].strip()):
        if not section:
            continue
        lines = [line.strip() for line in section.splitlines() if line.strip()]
        header = re.fullmatch(r'# THEORY (\w+)', lines[0])
        if len(lines) != 3 or not header:
            raise ValueError('Each theory needs a name, an expectation and one formula.')
        name = header[1]
        expect = re.fullmatch(r'# EXPECT ' + name + r' ([TF])', lines[1])
        if not expect or any(row['name'] == name for row in checks):
            raise ValueError('Check the name and expectation for ' + name)
        formula = sentence(Expression.fromstring(lines[2]))
        if name == 'verse':
            verse = formula
        checks.append(dict(name=name, truth=evaluate(formula), expected=expect[1] == 'T'))
    if verse is None:
        raise ValueError('Keep the verse theory for comparison with the parse.')

    goal = sentence(Expression.fromstring(draft['goal']))
    sem_true, goal_true = evaluate(sem), evaluate(goal)
    # Neither the finite valuation nor the commentary is a premise.
    proof = TableauProverCommand(goal, [sem])
    proved = proof.prove()
    return dict(spans=spans, sem=str(sem), verseMatches=str(sem) == str(verse),
                semTrue=sem_true, goalTrue=goal_true, checks=checks, proved=proved,
                trace=proof.proof())


if __name__ == '__main__':
    # Bound chart expansion and tableau search as well as the server wall clock.
    if sys.platform.startswith('linux'):
        import resource
        soft, hard = resource.getrlimit(resource.RLIMIT_AS)
        limit = 1024 ** 3
        if soft == resource.RLIM_INFINITY or soft > limit:
            resource.setrlimit(resource.RLIMIT_AS, (limit, hard))
    try:
        print(json.dumps(dict(ok=True, result=check(json.load(sys.stdin)))))
    except Exception as error:
        print(json.dumps(dict(ok=False, error=str(error)[:400] or 'Check the grammar and logical forms.')))
