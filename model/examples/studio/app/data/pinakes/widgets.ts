import type * as Studio from '../../schema/studio';

// A curated index of working examples. Related methods are links to Pinakes,
// not a claim that opening a view invokes those operations.
export const widgets = [
  {
    id: 'concordance', owner: 'baseframe', name: 'BIBFRAME concordance',
    question: 'Which fields mention Hegel?',
    query: 'study=bibframe&view=corpus&word=Hegel',
    model: { mode: 'Kernel', input: 'A word and selected fields from the Library of Congress Hubs recording.' },
    view: { file: 'hub-corpus', component: 'Concordance' },
    controller: [
      { event: 'Find word', target: 'baseframe.findMentions' },
      { event: 'Open Hub', target: 'baseframe.findHubs' },
    ],
    try: 'Turn off MARC headings. Open a Hub, switch to Graph and return to the same concordance.',
    evidence: 'Hegel has three mentions on two Hubs. Excluding headings removes one mention and keeps both Hubs.',
    related: ['logicframe.wordIndex'],
  },
  {
    id: 'frequencies', owner: 'baseframe', name: 'BIBFRAME word frequencies',
    question: 'Which words recur most often?',
    query: 'study=bibframe&view=corpus&word=Mathematics',
    model: { mode: 'Kernel', input: 'The same Corpus word index as the concordance, grouped by spelling.' },
    view: { file: 'hub-corpus', component: 'Frequencies' },
    controller: [{ event: 'Select word', target: 'baseframe.findMentions' }],
    try: 'Choose a bar to see the word in context. Narrow the selection to Hubs tagged English.',
    evidence: 'The bars rank words of at least four letters. Each count is a number of occurrences in the selection.',
    related: ['logicframe.wordIndex'],
  },
  {
    id: 'hubs', owner: 'baseframe', name: 'Hub record and graph',
    question: 'Who is connected to this work?',
    query: 'study=bibframe',
    model: { mode: 'Recording', input: 'One bibliographic Hub, its titles, Agents and relationships.' },
    view: { file: 'hubs', component: 'RecordView' },
    controller: [
      { event: 'Change perspective', target: 'local' },
      { event: 'Follow related work', target: 'baseframe.findHubs' },
    ],
    try: 'Select a record and switch from Record to Graph. Follow a related work and come back.',
    evidence: 'Both perspectives use the same Hub ID. Studio labels its English readings separately.',
    related: [],
  },
  {
    id: 'image', owner: 'baseframe', name: 'Path witnesses',
    question: 'Which paths reach the same Hub?',
    query: 'study=studies&topic=hubs',
    model: { mode: 'Recording', input: 'Contribution paths for a selected BIBFRAME Agent.' },
    view: { file: 'image-study', component: 'ImageStudy' },
    controller: [
      { event: 'Change projection', target: 'local' },
      { event: 'Select witness', target: 'local' },
    ],
    try: 'Compare hub[P] and path[P]. Inspect a Hub reached by several paths.',
    evidence: 'The list keeps the individual inputs behind each distinct output. A shared endpoint can have several witnesses.',
    related: [],
  },
  {
    id: 'directory', owner: 'baseframe', name: 'Directory GQL',
    question: 'Which methods belong to each Plugin?',
    query: 'study=directory&query=counts',
    model: { mode: 'Kernel', input: 'Plugin and method entries in the Pinakes Directory.' },
    view: { file: 'gql', component: 'Query' },
    controller: [
      { event: 'Collect', target: 'baseframe.collect' },
      { event: 'Inspect paths', target: 'local' },
    ],
    try: 'Collect the method counts and select a row to inspect its contributing paths.',
    evidence: 'The study compares the returned counts with the installed Directory entries.',
    related: ['baseframe.collect'],
  },
  {
    id: 'grammar', monitored: true, owner: 'logicframe', name: 'Feature Grammar',
    question: 'How do the relative clause and homage agree?',
    query: 'study=dhatu&mode=grammar',
    model: { mode: 'Studio', input: 'The Corpus tokens and feature grammar of Dhātu 1.01.' },
    view: { file: 'feature-grammar', component: 'FeatureGrammar' },
    controller: [{ event: 'Parse grammar', target: 'logicframe.parseDhatu' }],
    try: 'Select yaḥ and tasmai. Compare their cases and follow number and gender into the sentence.',
    evidence: 'Local NLTK returns the parse tree, token spans, features and semantics before the Logic checks.',
    related: [],
  },
  {
    id: 'dhatu', monitored: true, owner: 'logicframe', name: 'LogicFrame Major Mode',
    question: 'Does the verse identify the teacher?',
    query: 'study=dhatu',
    model: { mode: 'Studio', input: 'Dhātu 1.01 with editable tokens, feature grammar, theories, valuation and goal.' },
    view: { file: 'major-mode', component: 'MajorMode' },
    controller: [{ event: 'Check study', target: 'logicframe.checkDhatu' }],
    try: 'Check the shared witness. Add the Buddha identification to the goal and check again.',
    evidence: 'A local NLTK tableau takes only the parsed sentence as premise. Model checks use the draft valuation.',
    related: [],
  },
  {
    id: 'tokens', monitored: true, owner: 'logicframe', name: 'Token inspector',
    question: 'Where does each token begin and end?',
    query: 'study=tokens',
    model: { mode: 'Kernel', input: 'A short text and the UTF-8 byte spans returned by the Language Component.' },
    view: { file: 'token-inspector', component: 'TokenInspector' },
    controller: [
      { event: 'Tokenize', target: 'logicframe.tokenize' },
      { event: 'Select token', target: 'local' },
    ],
    try: 'Tokenize the café example. Select each occurrence of café and compare its byte range. Try moving with the arrow keys.',
    evidence: 'Each café has four Unicode code points and five UTF-8 bytes. Equal spellings have distinct positions.',
    related: ['logicframe.tokenize'],
  },
  {
    id: 'questions', monitored: true, owner: 'logicframe', name: 'Supplier questions',
    question: 'Can this question call a tool?',
    query: 'study=suppliers',
    model: { mode: 'Kernel', input: 'A short English question, a feature grammar and sample offers.' },
    view: { file: 'supplier-questions', component: 'SupplierQuestions' },
    controller: [
      { event: 'Read question', target: 'logicframe.askSupplier' },
      { event: 'Inspect grammar input', target: 'local' },
      { event: 'Run in Oculus', target: 'logicframe.askSupplier' },
    ],
    try: 'Read “Who supplies paper?” and inspect the parse tree. Then run in Oculus. Try “Who supplies Alder?”',
    evidence: 'The language parser must find one reading. Studio checks the tool signature and compares the returned IDs with the offers.',
    related: ['logicframe.tokenize', 'logicframe.parse', 'metaframe.collect', 'analytics.query'],
  },
  {
    id: 'walks', owner: 'logicframe', name: 'Token and Lemma',
    question: 'Which tokens share a lemma?',
    query: 'study=walks&row=0',
    model: { mode: 'Recording', input: 'NLP token walks from Doctrine 034.' },
    view: { file: 'graph', component: 'Walks' },
    controller: [{ event: 'Select walk', target: 'local' }],
    try: 'Select a matching path, then inspect its row in the GQL and Polars perspectives.',
    evidence: 'The two Link IDs distinguish walks that pass through the same Lemma.',
    related: ['baseframe.walks'],
  },
  {
    id: 'surprisal', owner: 'logicframe', name: 'Unigram surprisal',
    question: 'How unexpected is this word?',
    query: 'study=surprisal&row=1',
    model: { mode: 'Recording', input: 'Eight recorded Tokens grouped by word.' },
    view: { file: 'graph', component: 'Surprisal' },
    controller: [{ event: 'Select word', target: 'local' }],
    try: 'Choose a word and compare its source Tokens with its probability and surprisal.',
    evidence: 'The selected group retains its original Token IDs and its information content in bits.',
    related: ['baseframe.surprisal'],
  },
  {
    id: 'algebra', monitored: true, owner: 'metaframe', name: 'SML algebra',
    question: 'How does a derivative compare with a step?',
    query: 'study=sml&perspective=algebra',
    model: { mode: 'Studio', input: 'A polynomial expression from an SML schema.' },
    view: { file: 'sml-designer', component: 'Algebra' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Select case', target: 'local' },
      { event: 'Choose expression', target: 'local' },
    ],
    try: 'Move the sample input. Compare a derivative with a forward difference.',
    evidence: 'Studio computes the polynomial expressions locally using exact rational coefficients.',
    related: [],
  },
  {
    id: 'cases', monitored: true, owner: 'metaframe', name: 'SML cases',
    question: 'Can a single case refute the claim?',
    query: 'study=sml&perspective=cases',
    model: { mode: 'Studio', input: 'The assumptions and equality in an SML claim.' },
    view: { file: 'sml-designer', component: 'Cases' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Select case', target: 'local' },
    ],
    try: 'Change one side of the claim. Compare the two values on each admissible integer.',
    evidence: 'One failed case refutes the claim. Agreement on a finite sample leaves a general proof open.',
    related: [],
  },
  {
    id: 'pure-rsx', monitored: true, owner: 'metaframe', name: 'Pure RSX reading',
    question: 'What expression tree does SML produce?',
    query: 'study=sml&perspective=rsx',
    model: { mode: 'Studio', input: 'One SML schema, including its definitions and assumptions.' },
    view: { file: 'sml-designer', component: 'Output' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Select case', target: 'local' },
      { event: 'Copy RSX', target: 'local' },
    ],
    try: 'Select an input in Pure RSX. Follow it into Cases and Algebra. Then edit the claim.',
    evidence: 'The TSX widget changes the selected case. Editing SML rebuilds the expression tree. Both readings are local to Studio.',
    related: [],
  },
  {
    id: 'hol', monitored: true, owner: 'metaframe', name: 'HOL Light export',
    question: 'What goal would HOL Light receive?',
    query: 'study=sml&perspective=hol',
    model: { mode: 'Export', input: 'A typed SML equality and its assumptions.' },
    view: { file: 'sml-designer', component: 'Output' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Copy command', target: 'local' },
    ],
    try: 'Compare the claim with the exported goal. Inspect the variables and copy the HOL Light command.',
    evidence: 'Studio emits a goal or a proof command. Only a successful prover run could establish a theorem.',
    related: [],
  },
  {
    id: 'maxima', monitored: true, owner: 'metaframe', name: 'Maxima transformations',
    question: 'How does Maxima factor this polynomial?',
    query: 'study=sml&perspective=maxima',
    model: { mode: 'Maxima', input: 'A polynomial and a selected symbolic operation.' },
    view: { file: 'sml-designer', component: 'MaximaStudy' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Choose operation', target: 'local' },
      { event: 'Run Maxima', target: 'metaframe.maxima' },
    ],
    try: 'Enter n^2 - 1, select factor and run Maxima locally.',
    evidence: 'Compare the returned expression with its operator tree. This requires the local Maxima executable.',
    related: [],
  },
  {
    id: 'rsx', owner: 'metaframe', name: 'RSX function designer',
    question: 'What changes when I edit a function?',
    query: 'study=rsx&example=functions',
    model: { mode: 'Studio', input: 'A function study and a finite set of observations.' },
    view: { file: 'rsx-designer', component: 'RsxDesigner' },
    controller: [{ event: 'Edit function', target: 'local' }, { event: 'Select word', target: 'local' }],
    try: 'Edit the function definition and compare its two applications.',
    evidence: 'Studio evaluates this study in TypeScript. The result depends on the supplied observations.',
    related: [],
  },
  {
    id: 'coverage', owner: 'metaframe', name: 'Supplier coverage',
    question: 'Which products lack a supplier?',
    query: 'study=relations',
    model: { mode: 'Kernel', input: 'Available suppliers and the sample offers relation.' },
    view: { file: 'supplier-coverage', component: 'SupplierCoverage' },
    controller: [
      { event: 'Choose suppliers', target: 'local' },
      { event: 'Check coverage', target: 'metaframe.collect' },
    ],
    try: 'Add a supplier to fill a gap, then check coverage with the Kernel.',
    evidence: 'The preview is local. Two MetaFrame Plans check the covered products and the candidates for the remaining gaps.',
    related: ['metaframe.collect'],
  },
  {
    id: 'table', owner: 'dataframe', name: 'Frame table and cell selection',
    question: 'Which inputs produced this cell?',
    query: 'lesson=arithmetic',
    model: { mode: 'Recording', input: 'Two columns of daily bakery counts and an arithmetic operation.' },
    view: { file: 'frame', component: 'FrameTable' },
    controller: [{ event: 'Select cell', target: 'local' }],
    try: 'Choose Two tables, then select a cell. Follow the selected day and column through the calculation.',
    evidence: 'The selected position ties both input values to the recorded result for that cell.',
    related: ['dataframe.arithmetic'],
  },
  {
    id: 'filter', owner: 'dataframe', name: 'Filter and summarize',
    question: 'What happens to a missing value?',
    query: 'lesson=selection',
    model: { mode: 'Recording', input: 'Six batches and a comparison threshold.' },
    view: { file: 'selection', component: 'SelectionLesson' },
    controller: [
      { event: 'Change threshold', target: 'local' },
      { event: 'Select row', target: 'local' },
    ],
    try: 'Compare Keep matches with Remove matches. Select a row with a missing value.',
    evidence: 'The Boolean mask, selected rows and summary explain how null values affect the result.',
    related: ['dataframe.selection'],
  },
  {
    id: 'labels', owner: 'dataframe', name: 'Normalize labels',
    question: 'Why does café form two groups?',
    query: 'lesson=labels',
    model: { mode: 'Recording', input: 'Labels with mixed case, spaces and accented characters.' },
    view: { file: 'labels', component: 'LabelLesson' },
    controller: [{ event: 'Normalize labels', target: 'local' }],
    try: 'Compare Lowercase and Normalize. Follow the two café spellings into the grouped counts.',
    evidence: 'Character counts, UTF-8 bytes and distinct groups show what changed at each step.',
    related: ['dataframe.labels'],
  },
  {
    id: 'nested', owner: 'dataframe', name: 'Nested order details',
    question: 'What is inside this order?',
    query: 'lesson=nested',
    model: { mode: 'Recording', input: 'Orders represented as List, Array and Struct columns.' },
    view: { file: 'nested', component: 'NestedLesson' },
    controller: [{ event: 'Unnest receipt', target: 'local' }],
    try: 'Open a receipt with Unnest and follow one order through the table.',
    evidence: 'The row identifies the same order as its nested values become separate columns.',
    related: ['dataframe.nested'],
  },
  {
    id: 'topology', owner: 'graphframe', name: 'Directed topology',
    question: 'Which edges have this relationship type?',
    query: '',
    model: { mode: 'Studio', input: 'The nodes and directed edges of a GraphFrame snapshot.' },
    view: { file: 'topology', component: 'Topology' },
    controller: [{ event: 'Highlight relationship type', target: 'local' }],
    try: 'Choose a relationship type in the legend, then inspect the input edges.',
    evidence: 'Highlighting changes the view. Collect runs the separate GraphFrame program.',
    related: ['graphframe.collect'],
  },
] as const satisfies readonly Studio.Widget[];

export const monitoredWidgets = widgets.filter(widget => 'monitored' in widget);
export type MonitoredWidgetId = typeof monitoredWidgets[number]['id'];
export const monitoredActions = [...new Set(monitoredWidgets.flatMap(widget =>
  widget.controller.map(({ target }) => target).filter(target => target !== 'local')))];

export function watchWidget(target: string) {
  return monitoredWidgets.find(w => w.id === target || w.controller.some(c => c.target !== 'local' && c.target === target));
}

// Only the declared event can match a Server Action. Related API names
// describe possible work, and a single Widget may have several bindings.
export function watchesEvent(target: string, widget: MonitoredWidgetId, event: string) {
  if (!target || target === widget) return true;
  return monitoredWidgets.find(w => w.id === widget)?.controller.some(c =>
    c.event === event && c.target !== 'local' && c.target === target) ?? false;
}

export type WidgetId = typeof widgets[number]['id'];
type Interaction<Id extends WidgetId> = Extract<typeof widgets[number], { id: Id }>['controller'][number];
export type LocalEvent<Id extends WidgetId> = Extract<Interaction<Id>, { target: 'local' }>['event'];
export type ServerEvent<Id extends WidgetId> = Exclude<Interaction<Id>, { target: 'local' }>['event'];

export function widgetLinks(method: string) {
  return widgets.filter(widget => widget.related.some(id => id === method))
    .map(({ id, name }) => ({ id, name }));
}
