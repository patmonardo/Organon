import { Program } from '@organon/logic/dist/schema/logicframe.js';
import { frameScript, Script } from './frame-script';

export * from '@organon/logic/dist/schema/logicframe.js';
export { Script };

export function logic_frame(documents: string[], threshold: number) {
  return {
    evaluate(formulas: Program['formulas']) {
      return Program.parse({ documents, threshold, formulas });
    },
  };
}

function formatFormulas(formulas: Program['formulas']) {
  return formulas.map(formula => JSON.stringify(formula)).join(',\n  ');
}

export function formatScript(program: Program) {
  const { documents, threshold, formulas } = Program.parse(program);
  return Script.parse(`// Long(x) means length above the threshold
const result = logic_frame(
  [${documents.map(text => JSON.stringify(text)).join(', ')}],
  ${threshold},
).evaluate([
  ${formatFormulas(formulas)},
]);`);
}

export const initialScript = formatScript(
  logic_frame(['café', 'judgment', 'syllogism', 'idea'], 7).evaluate(['all x.Long(x)', 'exists x.Long(x)']),
);

function readScript(text: string) {
  const { peek, take, identifier, list, scalar, fail, offset } = frameScript(text);
  function literal() {
    const start = offset();
    const value = scalar();
    return { start, end: start + peek(-1).length, value };
  }
  if (peek() === 'const') { take(); identifier(); take('='); }
  take('logic_frame'); take('('); take('[');
  const documents = list(']', literal);
  take(',');
  const threshold = literal();
  if (peek() === ',') take();
  take(')'); take('.'); take('evaluate'); take('('); take('[');
  const formulas = list(']', literal);
  take(')');
  if (peek() === ';') take();
  if (peek()) fail('Unexpected statement after evaluate');
  const program = Program.parse({
    documents: documents.map(d => d.value), threshold: threshold.value, formulas: formulas.map(f => f.value),
  });
  return { program, documents, threshold, formulas };
}

export function parseScript(text: string) {
  return readScript(text).program;
}

export type Edit =
  | { component: 'corpus'; index: number; text: string | null }
  | { component: 'language'; threshold: number }
  | { component: 'logic'; formulas: Program['formulas'] };

// Replace just the edited LF literals. Keep the binding, comments and other
// arguments in handwritten scripts. Document IDs follow their list positions.
export function editScript(text: string, edit: Edit) {
  const { documents, threshold, formulas } = readScript(text);
  function replace(start: number, end: number, value: string) {
    const script = text.slice(0, start) + value + text.slice(end);
    parseScript(script);
    return script;
  }
  if (edit.component === 'language') {
    return replace(threshold.start, threshold.end, String(edit.threshold));
  }
  if (edit.component === 'logic') {
    Program.shape.formulas.parse(edit.formulas);
    return replace(formulas[0].start, formulas[formulas.length - 1].end, formatFormulas(edit.formulas));
  }
  const { index } = edit;
  if (index === documents.length && edit.text !== null) {
    const end = documents[index - 1].end;
    return replace(end, end, ', ' + JSON.stringify(edit.text));
  }
  const item = documents[index];
  if (!item) throw new Error('Unknown document');
  if (edit.text !== null) return replace(item.start, item.end, JSON.stringify(edit.text));
  if (documents.length === 1) throw new Error('Keep at least one document.');
  return index ? replace(documents[index - 1].end, item.end, '') : replace(item.start, documents[1].start, '');
}
