import { pluginMethodId } from '@sdk/sdsl/plugin-api';
import { application } from '../../components';
import { operations } from '../../../plugin-api';

type Plugin = typeof application.components[number];
type Step = { file: string; anchor: string; note: string };
type Section = { title: string; steps: Step[] };
export type Topic = {
  id: string; name: string; group: string; summary: string; sections: Section[];
  href?: string; methods?: string[];
};

const studio = 'model/examples/studio/';
const app = studio + 'app/';
const sdk = 'model/src/';
const direct = 'gds/src/applications/collections/direct/';
const step = (file: string, anchor: string, note: string): Step => ({ file, anchor, note });
const section = (title: string, ...steps: Step[]): Section => ({ title, steps });
const registry = step(studio + 'plugin-api.ts', 'const operations =', 'Register each Plugin’s methods, schemas, examples and permitted inspector reads.');
const bindings = step(app + 'api.generated.ts', 'function createStudioApi', 'Bind the declared contracts to the handlers supplied by Studio.');
const handlers = step(app + 'server/plugin-api.ts', 'function studioApi', 'Choose the handler and execution port for each method.');
const agent = step(sdk + 'sdsl/agent.generated.ts', 'function createAgentApi', 'Bind Form and Collections methods to a Kernel port.');
const router = step(direct + 'mod.rs', 'fn dispatch', 'Select the Rust collector by the operation name declared in Logic.');
const action = step(app + 'server/with-api.ts', 'function withApi', 'Recover the current Monitor session and create the server API.');
const graph = step(studio + 'operation-graph.ts', 'function selectedGraph', 'Filter relationship types while retaining every node and parallel edge.');
const port = step(app + 'server/operation-port.ts', 'function operationPort', 'Studio batches graph installation and the operation in a fresh local CLI process.');
const form = step('logic/src/absolute/form/service.ts', 'function createFormService', 'Construct the Form calls sent to the Kernel.');
const dispatch = step('gds/src/applications/services/form_dispatch.rs', 'fn handle_form_eval', 'Handle Form operations in the Kernel.');

export const bootstrap = {
  idea: { name: 'Application Idea', ...step('model/examples/studio.ts', 'const installed', 'Select the Plugins and their navigation order.') },
  installer: { name: 'Installer', ...step(sdk + 'generator/application/idea.ts', 'function installComponents', 'Check the Runtime and required Plugin sources before writing generated files.') },
  catalog: { name: 'Plugin catalog', ...step(app + 'components.ts', 'const application', 'The Dashboard and navigation share this list of installed Plugins.') },
  bindings: { name: 'API bindings', ...bindings },
};

const system: Topic[] = [
  {
    id: 'workspace', name: 'Repository', group: 'Codebase',
    summary: 'Start with Studio as a client of Organon. Follow the Agent’s decisions, the contracts in Logic and the work performed by the Kernel.',
    sections: [
      section('From Studio to the Kernel',
        bootstrap.catalog,
        registry, handlers,
        step('logic/src/schema/collections.ts', 'const GdsCollectionsOperations', 'Logic pairs each Frame request with its result schema.'),
        step('gds/src/lib.rs', 'pub mod collections', 'The Rust library exposes Collections, algorithms, Form and the other Kernel modules.'),
        router),
      section('Related projects',
        step('agent/src/index.ts', "export * from './repository/task'", 'The Agent package exports Task and Workflow repositories. Studio’s degree check composes Plugin calls directly.'),
        step('reality/src/lib.rs', 'use proc_macro::TokenStream', 'Reality supplies Rust procedural macros for the Projection System.'),
        step('model/workbench/app/view/automation.tsx', 'function ProgramEditor', 'Workbench has its own editor for composing algorithm steps.')),
    ],
  },
  {
    id: 'generation', name: 'Generation', group: 'Concerns',
    summary: 'Studio owns its Controllers. The installer connects Next pages to those Controllers and generates Views for the selected Plugins.',
    sections: [
      section('Application and Runtime',
        bootstrap.idea, bootstrap.installer,
        step(sdk + 'generator/application/idea.ts', 'function componentSources', 'Match installed Plugin IDs to the API registry and plan the files.'),
        bootstrap.catalog,
        step(sdk + 'generator/template/typescript.ts', 'function specializedSources', 'Generate a Next page that calls the declared Controller and a View that renders the Plugin graphics.'),
        step(sdk + 'generator/template/typescript.ts', 'function recordSources', 'The record template also generates a Model and actions.'),
        step(sdk + 'generator/template/runtime.ts', 'function runtimeSources', 'A separate pass supplies the runtime modules listed in Runtime.'),
        step(sdk + 'generator/application/files.ts', 'function installSources', 'Check the installed sources or write the generated files.')),
      section('Plugin API', registry,
        step(sdk + 'generator/plugin-api.ts', 'function pluginApiSource', 'Emit named methods and the approved inspector reads.'),
        bindings,
        step(sdk + 'sdsl/plugin-api.ts', 'function bindOperation', 'Validate requests and responses at the method boundary.'),
        handlers),
    ],
  },
  {
    id: 'collections', name: 'Collections dispatch', group: 'Concerns',
    summary: 'A second generator reads Logic’s contracts. It produces both sides of the bridge between a TypeScript collect method and Rust dispatch.',
    sections: [
      section('One declaration, two outputs',
        step('logic/src/schema/collections.ts', 'const GdsCollectionsOperations', 'Declare the operations and their result types.'),
        step('logic/src/schema/collections.ts', 'const GdsComponentOperations', 'Group Component methods under the Frame that exposes them.'),
        step('model/generate-agent.ts', 'const outputs', 'Write or check the TypeScript library and the Rust router together.'),
        step(sdk + 'generator/agent.ts', 'function agentLibrarySource', 'Generate the typed Agent methods.'),
        agent,
        step(sdk + 'generator/agent.ts', 'function collectionsRouterSource', 'Generate a match arm for each Collections operation.'),
        router),
      section('A live collection', action,
        step(app + 'server/frame-port.ts', 'function framePort', 'Use the Application Server when a token is configured. Otherwise invoke the local CLI.'),
        step(sdk + 'execution/application-rest.ts', 'function connectApplicationServer', 'Send the facade and operation in the URL and remaining input fields as the body.'),
        step(app + 'server/cli.ts', 'function runCli', 'Pass the request as JSON on standard input to tsjson_cli.'),
        step(direct + 'collect.rs', 'fn run', 'Decode the program and wrap the collector’s result.'),
        step(sdk + 'execution/direct-collect.ts', 'function directCollect', 'Parse the reply against Logic’s schema and run the Frame-specific checks.')),
    ],
  },
];

export const summaries: Record<Plugin['id'], string> = {
  dataframe: 'Design typed columns, filter and project them. Recorded lessons and live collection use separate paths.',
  baseframe: 'Bind Nodes and Links along a Path. Studies compare Pinakes methods, BIBFRAME Hubs and finite images. Collect submits the authored walk.',
  metaframe: 'Propose Features and a Plan. Collection returns admissions, refusals and a table. The browser studies reuse BaseFrame evidence.',
  logicframe: 'Evaluate claims over documents or use the Language Component to read a supplier question.',
  graphframe: 'Stream selected relationships from an inline graph. The result preserves directed edges, original IDs and multiplicity.',
  algorithms: 'Run PageRank, degree centrality or weakly connected components over the selected GraphFrame.',
  analytics: 'Preview a Form, then evaluate GQL with an optional SML measurement. The Agent checks the linked Form and reads the job receipts.',
  automation: 'Generate a degree check, compare two observations of a graph and compile the comparison into a new DataFrame.',
  logic: 'Read the Science of Logic, examine a proposed inference and withdraw a claim to trace its effects.',
  model: 'Study Kant’s Workbooks on judgment, categories and experience, or inspect the MVC classes of an installed Plugin.',
  agent: 'Read Kośa Workbooks, examine the evidence for a claim and follow the relations that a proposed revision would affect.',
  monitor: 'Follow Widget activity in the browser and inspect linked Kernel calls. Replay returns recorded evidence without running the Kernel again.',
  catalog: 'Directory lists Plugin methods. Studio catalogs Frames, Widgets and their server actions. FormServer supplies live or saved entries, with a recorded Shell inventory for offline use.',
  shell: 'Explore the operations exposed by Catalog and compare their modes with the examples from Doctrine.',
  suppliers: 'Follow a generated record application from a route to PostgreSQL through Prisma.',
};

const checks = {
  dataframe: 'Check projected names, types and the upper bound on row count.',
  baseframe: 'Check each returned binding, direction, link reuse and projection against the source tables.',
  metaframe: 'Account for each Feature and reject plans using refused Features. Check row count when no selection applies.',
  logicframe: 'Reconstruct the complete domain and check each claim against its witnesses.',
  graphframe: 'Compare the entire selected edge multiset and node count, independent of stream order.',
};

function verifier(id: keyof typeof checks) {
  return step(sdk + 'execution/' + id + '.ts', 'function verify', checks[id]);
}

const concerns: Topic[] = [
  {
    id: 'form', name: 'Form API', group: 'Concerns',
    summary: 'Catalog and Analytics share Form operations. Monitor can also simulate and replay them. Check the selected request’s port and mode to identify its source.',
    sections: [
      section('Form dispatch', agent, form,
        step(app + 'server/monitor.ts', 'class StudioMonitor', 'Wrap the live port or prepare the mock preview.'),
        dispatch,
        step(sdk + 'sdsl/agent-operation.ts', 'const formResults', 'Interpret the response for the corresponding Form operation.')),
    ],
  },
  {
    id: 'verification', name: 'Result validation', group: 'Concerns',
    summary: 'What does a successful collection establish? Logic defines the shape of a reply. The Agent checks the reply against the program that produced it.',
    sections: [
      section('Shared contract',
        step('logic/src/schema/collections.ts', 'const GdsCollectionsOperations', 'Pair each operation with a result schema.'),
        step(direct + 'collect.rs', 'fn run', 'Wrap the collector’s value or error in the Kernel response.'),
        step(sdk + 'execution/direct-collect.ts', 'function directCollect', 'Parse and verify a successful response before returning it.')),
      section('Compare the five Frames', ...Object.keys(checks).map(id => verifier(id as keyof typeof checks))),
      section('Operations',
        step(app + 'model/algorithms.ts', 'if (result.nodeCount', 'Check vector length against the input graph. Position carries the node identity.'),
        step(app + 'model/analytics.ts', 'if (report.linkedFormId', 'Match preview and evaluation, then check the job and its component receipts.'),
        step(app + 'model/automation.ts', 'const agrees =', 'Compare each degree with an independently counted endpoint total.')),
    ],
  },
  {
    id: 'evidence', name: 'Evidence sources', group: 'Concerns',
    summary: 'Where did a value come from? The same Studio page can present recordings, local calculations and live Kernel results.',
    sections: [
      section('Recorded and local',
        step(app + 'data/dataframe/index.ts', 'const recordings', 'Load reviewed fixture data for the DataFrame lessons.'),
        step(app + 'data/baseframe/index.ts', 'const studies', 'Read the recorded Token walks and surprisal study.'),
        step(app + 'data/metaframe/design.ts', 'function countWalks', 'Apply browser study rules to the recorded walks.')),
      section('Run a local design',
        step(app + 'data/metaframe/index.ts', 'function functionExample', 'Write the SML function and compare its two applications.'),
        step(app + 'model/metaframe.ts', 'const exampleSource', 'Choose the requested example for the Designer.'),
        step(app + 'graphics/metaframe/rsx-designer.tsx', 'function RsxDesigner', 'Edit the source or change the observations.'),
        step(app + 'data/metaframe/rsx.ts', 'function evaluateStudy', 'Type-check the study and evaluate both definitions locally.')),
      section('Dispatched and observed',
        step(app + 'server/frame-port.ts', 'function framePort', 'Select the live Collections transport.'), port,
        step(sdk + 'sdsl/agent-operation.ts', 'const source', 'Capture the port name and mode on the Agent result.'),
        step(app + 'server/monitor.ts', 'detail(key:', 'Inspect one session exchange and its trace after completion.'),
        step('logic/src/absolute/core/kernel-session.ts', 'function replayKernel', 'Reuse the recorded response with its original provenance.')),
    ],
  },
];

function frame(id: keyof typeof checks): Section {
  const parser = id === 'graphframe' || id === 'logicframe' ? id : id + '/script';
  const schema = id === 'graphframe' ? 'graphframe-collect' : id;
  return section('Compile, collect and verify',
    step(sdk + 'sdsl/' + parser + '.ts', 'function parseScript', 'Translate the editor script into a typed program in TypeScript.'),
    step('logic/src/schema/' + schema + '.ts', 'const Program', 'Logic defines the program and result accepted on the wire.'),
    action, agent,
    step(app + 'server/frame-port.ts', 'function framePort', 'Choose the Application Server or local CLI for collection.'),
    step(direct + 'mod.rs', '"' + id + '.collect"', 'Dispatch the named operation.'),
    step(direct + id + '.rs', 'fn collect(', 'Execute the program in the Rust Kernel.'),
    verifier(id));
}

function trace(id: Plugin['id']): Section {
  switch (id) {
    case 'monitor': return section('Observe a session',
      step(app + 'graphics/monitor/widgets.tsx', 'function useWidgetMonitor', 'Record a local event or follow one server action across its Kernel calls.'),
      step(app + 'data/monitor/widget-activity.ts', 'function widgetActivity', 'Keep a bounded history in this tab and match completions by action ID.'),
      step(app + 'data/monitor/widget-activity.ts', 'function activitySelection', 'Match the selected Widget action to its Kernel calls. Local events have none.'),
      step(app + 'data/pinakes/methods.ts', 'function frameExample', 'Resolve a Frame example from the installed declarations.'),
      step(app + 'data/monitor/frame-observation.ts', 'function observeCall', 'Read a selected request and distinguish its submitted program from the returned evidence.'),
      step(app + 'graphics/monitor/panel.tsx', 'function MonitorPanel', 'Keep the session available while navigating between tools.'),
      step(app + 'controller/monitor.ts', 'static stream', 'Stream events to the browser and receive controls by POST.'),
      step(app + 'server/monitor.ts', 'class StudioMonitor', 'Hold the session’s exchanges and apply controls to connected ports.'),
      step('logic/src/absolute/core/kernel-monitor.ts', 'class KernelMonitor', 'Record the lifecycle of each Kernel request.'),
      step(app + 'data/pinakes/runtime-contract.ts', 'function runtimeContract', 'Resolve the observed model ID to a Browser topic and related Plugin methods.'));
    case 'catalog': return section('Resolve the source',
      step(app + 'data/pinakes/entries.ts', 'function directoryEntries', 'Follow a Plugin to its local Components and methods.'),
      step(app + 'data/pinakes/grammar.ts', 'function parseName', 'Unify the Plugin and member owners in the parse chart.'),
      step(app + 'graphics/catalog/grammar.tsx', 'function SpanChart', 'Inspect the chart edges that contribute to a complete reading.'),
      step(app + 'controller/catalog.ts', 'static checkName', 'Send the same grammar to Language for an independent reading.'),
      step(app + 'data/pinakes/methods.ts', 'function methodCatalog', 'Read example inputs from the declarations without contacting the Kernel.'),
      step(app + 'model/catalog.ts', 'function inspect', 'Select the saved, live or recorded source and report availability.'),
      agent, form, dispatch);
    case 'shell': return section('Build the manual',
      step(app + 'model/catalog.ts', 'function inspect', 'Read the Catalog and retain its source.'),
      step(app + 'model/shell.ts', 'const operations =', 'Select operation entries and match examples to supported modes.'),
      step('gds/Doctrine/DATASET/shell.json', '"calls"', 'Read the curated workflow examples.'));
    case 'algorithms': return section('Run an algorithm', action, graph, port,
      step(app + 'model/algorithms.ts', 'static compute', 'Submit a stream operation and check the number of node results.'),
      step('gds/src/applications/algorithms/service.rs', 'fn handle_algorithms', 'Resolve the algorithm and execute against the catalog graph.'));
    case 'analytics': return section('Follow the Form', action, graph, port,
      step(sdk + 'sdsl/analytics-gql.ts', 'function gqlForm', 'Compose the GQL call and optional SML stage.'),
      step(app + 'model/analytics.ts', 'static async prepare', 'Preview the graph and ordered component dependencies.'),
      form, dispatch,
      step('gds/src/collections/graphframe/plugins/gql.rs', 'const WORKFLOW_SPEC', 'Bind the GQL workflow to the graph.'),
      step('gds/src/shell/sml.rs', 'enum Model', 'Prepare the optional MetaFrame model over the GQL projection.'),
      step(app + 'model/analytics.ts', 'static async analyze', 'Check the evaluation against the preview and decode both receipts.'));
    case 'logic': return section('From a passage to an inference',
      step('reality/src/logos/hegel-logic/inference.ts', 'function readStudy', 'Keep Organon readings separate from cited claims.'),
      step('logic/src/relative/inference.ts', 'function inspectInference', 'Find direct dependencies and passages outside the remaining citations.'),
      step(app + 'model/logic.ts', 'static async inference', 'Select an entry from the local Workbooks.'));
    case 'model': return section('Inspect an installed Plugin',
      step(app + 'data/pinakes/index.ts', 'const registry', 'Join installed Plugins to their local Components and registered methods.'),
      step(app + 'model/model.ts', 'static async inspect', 'Resolve each MVC class in the local checkout.'),
      step(app + 'server/source.ts', 'function locate', 'Read the line number and generator marker from the source.'));
    case 'agent': return section('From a Workbook to a judgment',
      step('reality/src/logos/kosa-logic/workbooks/graph.ts', 'function readKosa', 'Project the Kośa readings while preserving modality and the direction of each relation.'),
      step('agent/src/schema/graph.ts', 'const KnowledgeGraphSchema', 'Check the projection against the Agent graph schema.'),
      step(app + 'model/agent.ts', 'static async claim', 'Look up a single claim by its stable ID.'),
      step('reality/src/logos/kosa-logic/workbooks/loka-3.27/inquiry.ts', 'function examine', 'Distinguish a transition permitted by the rule from a named example.'),
      step(app + 'graphics/agent/inquiry.tsx', 'function TransitionStudy', 'Review the source and record a judgment.'));
    case 'automation': return section('From Task to DataFrame',
      step(studio + 'automation.ts', 'function generateAutomation', 'Select the endpoint and evidence method. A full stream handles selections above the GQL limit.'),
      step(studio + 'automation.ts', 'const Plan', 'Re-derive the steps to validate a submitted plan.'),
      step(app + 'model/automation.ts', 'const degree =', 'Ask Algorithms for the degree in the chosen direction.'),
      step(app + 'model/automation.ts', 'if (observation.method', 'Read endpoint IDs through Analytics or GraphFrame. Monitor sees these Kernel calls.'),
      step(app + 'model/automation.ts', 'const counts =', 'Count endpoints in node order and compare with the score vector.'),
      step(app + 'model/automation.ts', 'const frame =', 'Compile the comparison locally. Collecting this new DataFrame is a separate action.'));
    case 'suppliers': return section('Read and write records',
      step(sdk + 'graphics/record/page.tsx', 'function RecordPage', 'Render the list or edit screen with the supplied handlers.'),
      step(app + '(controller)/suppliers/actions.ts', 'function save', 'Send changes through the record controller.'),
      step(studio + 'prisma/schema.prisma', 'model Supplier', 'Define the PostgreSQL record and unique fields.'),
      step(app + 'controller/suppliers.ts', 'static async dashboard', 'Open a local Component through the Suppliers Controller.'),
      step(studio + 'plugin-api.ts', 'overview: operation', 'Validate the grouping, directory and pair counts.'),
      step(app + 'data/suppliers/dashboard.ts', 'function overview', 'Read addresses and the selected records in one Prisma transaction.'),
      step(app + 'data/suppliers/locations.ts', 'function summarize', 'Group recognized locations and select the directory page.'),
      step(app + 'data/suppliers/locations.ts', 'function comparePairs', 'Compare same-location pairs with all possible pairs, then repeat without the selected group.'),
      step(app + 'data/suppliers/experiment.ts', 'function checkPartners', 'Ask SML for the partners Feature and use it to check the TypeScript pair counts.'),
      step(app + 'server/sml.ts', 'function smlApi', 'Preview and evaluate a count Model through the handwritten Studio API.'));
    default: return frame(id);
  }
}

export function mvcSources(id: Plugin['id']) {
  return (['Model', 'View', 'Controller'] as const).map(role => ({
    role, file: app + role.toLowerCase() + '/' + id + '.ts',
  }));
}

function pluginTopic(plugin: Plugin): Topic {
  const { id, href, name } = plugin;
  const record = plugin.kind === 'record';
  const [model, view, controller] = mvcSources(id);
  const route = app + '(controller)' + href + '/page.ts';
  const page = section('How the page opens',
    step(studio + id + '.ts', 'export const ', 'Name the Plugin, its route and its Controller class.'),
    step(route, 'function Page', 'Receive the page request and pass it to the controller.'),
    step(controller.file, record ? 'static async list' : 'static ', 'The Studio Controller selects the Model and View and handles actions.'),
    step(model.file, 'export class ', 'Supply data and operations for this Plugin.'),
    step(view.file, 'export class ', 'Render the selected graphics with the data supplied by the Controller.'));
  if (!record) page.steps.push(step(app + 'graphics/' + id + '/index.tsx', 'export default', 'Render the specialized Studio tool.'));
  return {
    id, href, name, group: 'section' in plugin ? plugin.section : 'Examples',
    summary: summaries[id], methods: Object.keys(operations[id]).map(method => pluginMethodId(id, method)),
    sections: [trace(id), ...(id === 'model' ? [section('Read a Kant Workbook',
      step('reality/src/logos/kant-logic/workbooks.ts', 'function readKant', 'Read General Logic, Transcendental Logic and Logogenesis from the checkout.'),
      step(app + 'model/model.ts', 'static async load', 'Choose a Workbook study or the Plugin inspector.'),
      step(app + 'data/model/kant.ts', 'function kantStudy', 'Select a claim and follow the four branches of the judged object.'),
      step(app + 'graphics/model/reader.tsx', 'function Evidence', 'Show the cited passages and mark out-of-range references.'),
    )] : []), ...(id === 'logicframe' ? [section('Read a supplier question',
      step(app + 'data/metaframe/supplier-questions.ts', 'function interpretSupplier', 'Normalize the tokens and require one interpretation.'),
      step('logic/src/schema/collections.ts', 'const GdsLanguageOperations', 'Declare the two Language calls and their results.'),
      step(direct + 'mod.rs', '"language.tokenize"', 'Dispatch language.tokenize and return its name with the result.'),
      step(app + 'data/pinakes/runtime-contract.ts', 'function requestContract', 'Find the Studio method from the recorded Kernel model.'),
      step(sdk + 'execution/language.ts', 'const tokenize', 'Check UTF-8 byte ranges and the start category.'),
      step('gds/src/collections/dataset/language/feature_parser.rs', 'impl Language', 'Read the feature grammar and unify the features of complete readings.'),
      step(app + 'data/metaframe/supplier-questions.ts', 'function bindSupplier', 'Check the entity type before binding the MetaFrame filter and GQL projection.'),
    )] : []), page],
  };
}

export const topics = [...system, ...concerns, ...application.components.map(pluginTopic)];
