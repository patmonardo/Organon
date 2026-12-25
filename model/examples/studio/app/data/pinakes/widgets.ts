import type { application } from '../../components';
import type { StudioApi } from '../../api.generated';

type Frame = Extract<typeof application.components[number], { section: 'Design' }>;
type Method = { [P in keyof StudioApi]: `${P}.${keyof StudioApi[P] & string}` }[keyof StudioApi];
type Widget = {
  id: string;
  owner: Frame['id'];
  name: string;
  query: string;
  file: string;
  component: string;
  mode: 'Recording' | 'Kernel' | 'Studio' | 'Maxima' | 'Export';
  input: string;
  try: string;
  evidence: string;
  related: Method[];
};

// A curated index of working examples. Related methods are links to Pinakes,
// not a claim that opening a view invokes those operations.
export const widgets: Widget[] = [
  {
    id: 'concordance', owner: 'baseframe', name: 'BIBFRAME concordance',
    query: 'study=bibframe&view=corpus&word=Hegel', file: 'hub-corpus', component: 'Concordance',
    mode: 'Kernel', input: 'A word and selected fields from the Library of Congress Hubs recording.',
    try: 'Turn off MARC headings. Open a Hub, switch to Graph and return to the same concordance.',
    evidence: 'Hegel has three mentions on two Hubs. Excluding headings removes one mention and keeps both Hubs.',
    related: ['logicframe.wordIndex'],
  },
  {
    id: 'frequencies', owner: 'baseframe', name: 'BIBFRAME word frequencies',
    query: 'study=bibframe&view=corpus&word=Mathematics', file: 'hub-corpus', component: 'Frequencies',
    mode: 'Kernel', input: 'The same Corpus word index as the concordance, grouped by spelling.',
    try: 'Choose a bar to see the word in context. Narrow the selection to Hubs tagged English.',
    evidence: 'The bars rank words of at least four letters. Each count is a number of occurrences in the selection.',
    related: ['logicframe.wordIndex'],
  },
  {
    id: 'hubs', owner: 'baseframe', name: 'Hub record and graph',
    query: 'study=bibframe', file: 'hubs', component: 'RecordView',
    mode: 'Recording', input: 'One bibliographic Hub, its titles, Agents and relationships.',
    try: 'Select a record and switch from Record to Graph. Follow a related work and come back.',
    evidence: 'Both perspectives use the same Hub ID. Studio labels its English readings separately.',
    related: [],
  },
  {
    id: 'image', owner: 'baseframe', name: 'Path witnesses',
    query: 'study=studies&topic=hubs', file: 'image-study', component: 'ImageStudy',
    mode: 'Recording', input: 'Contribution paths for a selected BIBFRAME Agent.',
    try: 'Compare hub[P] and path[P]. Inspect a Hub reached by several paths.',
    evidence: 'The list keeps the individual inputs behind each distinct output. A shared endpoint can have several witnesses.',
    related: [],
  },
  {
    id: 'directory', owner: 'baseframe', name: 'Directory GQL',
    query: 'study=directory&query=counts', file: 'gql', component: 'Query',
    mode: 'Kernel', input: 'Plugin and method entries in the Pinakes Directory.',
    try: 'Collect the method counts and select a row to inspect its contributing paths.',
    evidence: 'The study compares the returned counts with the installed Directory entries.',
    related: ['baseframe.collect'],
  },
  {
    id: 'questions', owner: 'logicframe', name: 'Supplier questions',
    query: 'study=suppliers', file: 'supplier-questions', component: 'SupplierQuestions',
    mode: 'Kernel', input: 'A short English question, a feature grammar and sample offers.',
    try: 'Read “Who supplies paper?” and inspect the parse tree. Then run in Oculus. Try “Who supplies Alder?”',
    evidence: 'The language parser must find one reading. Studio checks the tool signature and compares the returned IDs with the offers.',
    related: ['logicframe.tokenize', 'logicframe.parse', 'metaframe.collect', 'analytics.query'],
  },
  {
    id: 'walks', owner: 'logicframe', name: 'Token and Lemma',
    query: 'study=walks&row=0', file: 'graph', component: 'Walks',
    mode: 'Recording', input: 'NLP token walks from Doctrine 034.',
    try: 'Select a matching path, then inspect its row in the GQL and Polars perspectives.',
    evidence: 'The two Link IDs distinguish walks that pass through the same Lemma.',
    related: ['baseframe.walks'],
  },
  {
    id: 'surprisal', owner: 'logicframe', name: 'Unigram surprisal',
    query: 'study=surprisal&row=1', file: 'graph', component: 'Surprisal',
    mode: 'Recording', input: 'Eight recorded Tokens grouped by word.',
    try: 'Choose a word and compare its source Tokens with its probability and surprisal.',
    evidence: 'The selected group retains its original Token IDs and its information content in bits.',
    related: ['baseframe.surprisal'],
  },
  {
    id: 'algebra', owner: 'metaframe', name: 'SML algebra',
    query: 'study=sml&perspective=algebra', file: 'sml-designer', component: 'Algebra',
    mode: 'Studio', input: 'A polynomial expression from an SML schema.',
    try: 'Move the sample input. Compare a derivative with a forward difference.',
    evidence: 'Studio computes the polynomial expressions locally using exact rational coefficients.',
    related: [],
  },
  {
    id: 'cases', owner: 'metaframe', name: 'SML cases',
    query: 'study=sml&perspective=cases', file: 'sml-designer', component: 'Cases',
    mode: 'Studio', input: 'The assumptions and equality in an SML claim.',
    try: 'Change one side of the claim. Compare the two values on each admissible integer.',
    evidence: 'One failed case refutes the claim. Agreement on a finite sample leaves a general proof open.',
    related: [],
  },
  {
    id: 'pure-rsx', owner: 'metaframe', name: 'Pure RSX reading',
    query: 'study=sml&perspective=rsx', file: 'sml-designer', component: 'Output',
    mode: 'Studio', input: 'One SML schema, including its definitions and assumptions.',
    try: 'Edit a function and follow the change into the nested lambda and claim.',
    evidence: 'This is a local expression tree. The Rust Kernel does not execute it here.',
    related: [],
  },
  {
    id: 'hol', owner: 'metaframe', name: 'HOL Light export',
    query: 'study=sml&perspective=hol', file: 'sml-designer', component: 'Output',
    mode: 'Export', input: 'A typed SML equality and its assumptions.',
    try: 'Compare the claim with the exported goal. Inspect the variables and copy the HOL Light command.',
    evidence: 'Studio emits a goal or a proof command. Only a successful prover run could establish a theorem.',
    related: [],
  },
  {
    id: 'maxima', owner: 'metaframe', name: 'Maxima transformations',
    query: 'study=sml&perspective=maxima', file: 'sml-designer', component: 'MaximaStudy',
    mode: 'Maxima', input: 'A polynomial and a selected symbolic operation.',
    try: 'Enter n^2 - 1, select factor and run Maxima locally.',
    evidence: 'Compare the returned expression with its operator tree. This requires the local Maxima executable.',
    related: [],
  },
  {
    id: 'rsx', owner: 'metaframe', name: 'RSX function designer',
    query: 'study=rsx&example=functions', file: 'rsx-designer', component: 'RsxDesigner',
    mode: 'Studio', input: 'A function study and a finite set of observations.',
    try: 'Edit the function definition and compare its two applications.',
    evidence: 'Studio evaluates this study in TypeScript. The result depends on the supplied observations.',
    related: [],
  },
  {
    id: 'coverage', owner: 'metaframe', name: 'Supplier coverage',
    query: 'study=relations', file: 'supplier-coverage', component: 'SupplierCoverage',
    mode: 'Kernel', input: 'Available suppliers and the sample offers relation.',
    try: 'Add a supplier to fill a gap, then check coverage with the Kernel.',
    evidence: 'The preview is local. Two MetaFrame Plans check the covered products and the candidates for the remaining gaps.',
    related: ['metaframe.collect'],
  },
  {
    id: 'table', owner: 'dataframe', name: 'Frame table and cell selection',
    query: 'lesson=arithmetic', file: 'frame', component: 'FrameTable',
    mode: 'Recording', input: 'Two columns of daily bakery counts and an arithmetic operation.',
    try: 'Choose Two tables, then select a cell. Follow the selected day and column through the calculation.',
    evidence: 'The selected position ties both input values to the recorded result for that cell.',
    related: ['dataframe.arithmetic'],
  },
  {
    id: 'filter', owner: 'dataframe', name: 'Filter and summarize',
    query: 'lesson=selection', file: 'selection', component: 'SelectionLesson',
    mode: 'Recording', input: 'Six batches and a comparison threshold.',
    try: 'Compare Keep matches with Remove matches. Select a row with a missing value.',
    evidence: 'The Boolean mask, selected rows and summary explain how null values affect the result.',
    related: ['dataframe.selection'],
  },
  {
    id: 'labels', owner: 'dataframe', name: 'Normalize labels',
    query: 'lesson=labels', file: 'labels', component: 'LabelLesson',
    mode: 'Recording', input: 'Labels with mixed case, spaces and accented characters.',
    try: 'Compare Lowercase and Normalize. Follow the two café spellings into the grouped counts.',
    evidence: 'Character counts, UTF-8 bytes and distinct groups show what changed at each step.',
    related: ['dataframe.labels'],
  },
  {
    id: 'nested', owner: 'dataframe', name: 'Nested order details',
    query: 'lesson=nested', file: 'nested', component: 'NestedLesson',
    mode: 'Recording', input: 'Orders represented as List, Array and Struct columns.',
    try: 'Open a receipt with Unnest and follow one order through the table.',
    evidence: 'The row identifies the same order as its nested values become separate columns.',
    related: ['dataframe.nested'],
  },
  {
    id: 'topology', owner: 'graphframe', name: 'Directed topology',
    query: '', file: 'topology', component: 'Topology',
    mode: 'Studio', input: 'The nodes and directed edges of a GraphFrame snapshot.',
    try: 'Choose a relationship type in the legend, then inspect the input edges.',
    evidence: 'Highlighting changes the view. Collect runs the separate GraphFrame program.',
    related: ['graphframe.collect'],
  },
];

export function widgetLinks(method: string) {
  return widgets.filter(widget => widget.related.some(id => id === method))
    .map(({ id, name }) => ({ id, name }));
}
