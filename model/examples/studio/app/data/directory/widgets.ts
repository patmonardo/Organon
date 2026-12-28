import type * as Studio from '../../schema/studio';

// A curated index of working examples. Related methods are links to Directory,
// not a claim that opening a view invokes those operations.
export const widgets = [
  {
    id: 'table', owner: 'dataframe', name: 'DataFrame table',
    question: 'What values are in the selected column?',
    query: '',
    model: { mode: 'Studio', input: 'The current input table or a collected DataFrame.' },
    view: { file: 'frame', component: 'FrameTable' },
    controller: [{ event: 'Select cell', target: 'local' }],
    try: 'Select an input cell. Run Collect and inspect a cell in the result.',
    evidence: 'Cell selection is local. Collect sends the edited program to the Kernel.',
    related: ['dataframe.collect'],
  },
  {
    id: 'path', owner: 'baseframe', name: 'Path editor',
    question: 'Which Nodes and Links does this pattern match?',
    query: 'component=path',
    model: { mode: 'Studio', input: 'The graph and Path in the current BaseFrame script.' },
    view: { file: 'components', component: 'BaseFrameComponents' },
    controller: [
      { event: 'Apply to script', target: 'local' },
      { event: 'Undo last edit', target: 'local' },
    ],
    try: 'Edit the Path GQL, apply it to the script and choose Collect.',
    evidence: 'The editor changes the local script. Collect sends the program to the Kernel and returns the matching paths.',
    related: ['baseframe.collect'],
  },
  {
    id: 'directory', owner: 'catalog', name: 'Query',
    question: 'Which methods belong to each Plugin?',
    query: 'view=gql&query=counts',
    model: { mode: 'Kernel', input: 'Plugin and method entries in the Catalog.' },
    view: { file: 'directory', component: 'Directory' },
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
    view: { file: 'sml-designer', component: 'HolExport' },
    controller: [
      { event: 'Edit SML', target: 'local' },
      { event: 'Change perspective', target: 'local' },
      { event: 'Change HOL plan', target: 'local' },
      { event: 'Copy command', target: 'local' },
    ],
    try: 'Switch between Goal command and Proof command. Check that both commands state the same claim.',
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
  {
    id: 'widget-browser', owner: 'catalog', name: 'Widget Browser',
    question: 'Which Plugin owns a Widget and where can I inspect its design?',
    query: 'view=studio&section=widgets&widget=tokens&design=1',
    model: { mode: 'Studio', input: 'Widget declarations and their installed Plugin routes.' },
    view: { file: 'widgets', component: 'WidgetCatalog' },
    controller: [
      { event: 'Filter by Plugin', target: 'local' },
      { event: 'Widget design', target: 'local' },
    ],
    try: 'Inspect the Token inspector design, then filter by another Plugin.',
    evidence: 'The selected Widget links to its own Plugin and TSX source.',
    related: [],
  },
  {
    id: 'plugin-inspector', owner: 'model', name: 'Plugin inspector',
    question: 'How does the SDK install a Plugin in Studio?',
    query: 'plugin=baseframe',
    model: { mode: 'Studio', input: 'The installed Application and source locations of its MVC classes.' },
    view: { file: 'index', component: 'ModelInspector' },
    controller: [{ event: 'Select Plugin', target: 'local' }],
    try: 'Inspect the BaseFrame MVC classes, then select Logic.',
    evidence: 'The inspector distinguishes generated files from application source.',
    related: [],
  },
  {
    id: 'claim-review', owner: 'agent', name: 'Claim review',
    question: 'What warrants this reading of a Kośa claim?',
    query: 'verse=1.01#claim-review',
    model: { mode: 'Studio', input: 'A selected Workbook claim and its evidence.' },
    view: { file: 'reading', component: 'Review' },
    controller: [
      { event: 'Edit review', target: 'local' },
      { event: 'Download review', target: 'local' },
    ],
    try: 'Open Review this claim, enter a proposed judgment and download the review.',
    evidence: 'The draft belongs to this claim in this browser. The download includes its evidence references.',
    related: [],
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
