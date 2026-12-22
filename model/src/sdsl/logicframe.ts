import { Program } from '@organon/logic/dist/schema/logicframe.js';
import { frameScript } from './frame-script';

export * from '@organon/logic/dist/schema/logicframe.js';
export { Script } from './frame-script';

export function logic_frame(documents: string[], threshold: number) {
  return {
    evaluate(formulas: Program['formulas']) {
      return Program.parse({ documents, threshold, formulas });
    },
  };
}

export const initialScript = `// Long(x) means length above the threshold
const result = logic_frame(
  ["café", "judgment", "syllogism", "idea"],
  7,
).evaluate([
  "all x.Long(x)",
  "exists x.Long(x)",
]);`;

export function parseScript(text: string) {
  const { peek, take, identifier, list, scalar, fail } = frameScript(text);
  if (peek() === 'const') { take(); identifier(); take('='); }
  take('logic_frame'); take('('); take('[');
  const documents = list(']', scalar);
  take(',');
  const threshold = scalar();
  if (peek() === ',') take();
  take(')'); take('.'); take('evaluate'); take('('); take('[');
  const formulas = list(']', scalar);
  take(')');
  if (peek() === ';') take();
  if (peek()) fail('Unexpected statement after evaluate');
  return Program.parse({ documents, threshold, formulas });
}
