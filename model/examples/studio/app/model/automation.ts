import type { PluginRequest } from '@sdk/sdsl/idea';
import type { StudioApi } from '../api.generated';
import { automationGenerator, type Plan, type Task } from '../../automation';
import { selectedGraph } from '../../operation-graph';
import { studioAction } from './frame-action';

type Components = Pick<StudioApi, 'algorithms' | 'analytics' | 'graphframe' | 'dataframe'>;

export async function execute(api: Components, { task, steps }: Plan) {
  const { graph } = task;
  const [algorithm, observation, design] = steps;
  let method: string = algorithm.method;
  const fail = (error: unknown) => ({
    ok: false as const, method, error: {
      message: error && typeof error === 'object' && 'message' in error ? String(error.message) : String(error),
    },
  });
  try {
    const degree = await api.algorithms.degreeCentrality({ graph, orientation: algorithm.orientation });
    if (!degree.ok) return fail(degree.error);

    method = observation.method;
    let ids: string[];
    let evidenceSource: typeof degree.source;
    let jobId: string | undefined;
    if (observation.method === 'analytics.query') {
      const answer = await api.analytics.query({ graph, query: observation.query });
      if (!answer.ok) return fail(answer.error);
      const result = answer.output.receipt.result;
      if (result.truncated || result.column !== (task.direction === 'incoming' ? 'b.id' : 'a.id')) {
        throw new Error('Expected the complete projection of the selected endpoint.');
      }
      ids = result.values;
      evidenceSource = answer.source;
      jobId = answer.output.jobId;
    } else {
      const answer = await api.graphframe.collect(graph);
      if (!answer.ok) return fail(answer.error);
      ids = answer.output.rows.map(row => String(row[observation.field]));
      evidenceSource = answer.source;
    }

    const { nodes, relationships } = selectedGraph(graph);
    if (ids.length !== relationships.length) throw new Error('Expected one endpoint for every selected edge.');
    const counts = new Map(nodes.map(id => [String(id), 0]));
    for (const id of ids) {
      const count = counts.get(id);
      if (count === undefined) throw new Error('Unknown node ID in the observation.');
      counts.set(id, count + 1);
    }

    method = design.method;
    const scores = degree.output.result.centralities;
    const observed = Array.from(counts.values());
    const agrees = scores.map((score, i) => score === observed[i]);
    const script = [
      'const result = tbl_def({',
      '  node: i64(' + JSON.stringify(nodes) + '),',
      '  degree: f64(' + JSON.stringify(scores) + '),',
      '  observed: i64(' + JSON.stringify(observed) + '),',
      '  agrees: bool(' + JSON.stringify(agrees) + '),',
      '});',
    ].join('\n');
    const frame = await api.dataframe.compile({ script });
    return {
      ok: true as const, degreeSource: degree.source, evidenceSource, ...(jobId && { jobId }),
      differences: agrees.filter(value => !value).length, script, frame,
    };
  } catch (error) { return fail(error); }
}

export async function load(_request: PluginRequest) {
  const { studioApi } = await import('./plugin-api');
  const initial = await studioApi().generator.automation(automationGenerator.example);
  return { initial, generate, run };
}
export type AutomationModel = Awaited<ReturnType<typeof load>>;

async function generate(task: Task) {
  'use server';
  return studioAction(async api => ({ ok: true as const, plan: await api.generator.automation(task) }));
}
async function run(plan: Plan) {
  'use server';
  return studioAction(api => api.automation.run(plan));
}
