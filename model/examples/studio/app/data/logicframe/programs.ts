import { formatScript, initialScript, logic_frame } from '@sdk/sdsl/logicframe';

export const examples = {
  terms: {
    title: 'Terms',
    script: initialScript,
    expected: 'Only doc/1 and doc/2 satisfy Long. The universal claim is false and the existential claim is true.',
    exercise: 'In Language, set the threshold to 3. Apply and collect again. Every document now satisfies Long.',
  },
  repeated: {
    title: 'Repeated texts',
    script: formatScript(logic_frame(['river', 'river', 'stone'], 4).evaluate(['all x.Long(x)', 'exists x.Long(x)'])),
    expected: 'Both claims are true. The two copies of “river” contribute separate IDs to the set of three witnesses.',
    exercise: 'In Corpus, replace doc/0 with “sea”. Apply and collect again. The first document is now a counterexample. The second still witnesses Long.',
  },
  boundary: {
    title: 'Unicode boundary',
    script: formatScript(logic_frame(['🌐', 'é', '水'], 1).evaluate(['exists x.Long(x)'])),
    expected: 'The existential claim is false. Each text has exactly one Unicode code point, so the set of witnesses is empty.',
    exercise: 'In Logic, add the universal claim. Apply and collect again. Both claims are false. Try a threshold of 0 to make both true.',
  },
};
export type Example = keyof typeof examples;
