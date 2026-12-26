import { resolve } from 'node:path';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { readKosa } from '../../../../../reality/src/logos/kosa-logic/workbooks/graph';
import { readProjection } from '../../../../../reality/src/logos/kosa-logic/workbooks/loka-3.27/projection';
import { inquiry, type Inquiry } from '../../../../../reality/src/logos/kosa-logic/workbooks/loka-3.27/inquiry';
import { transitionEvidence, workbook, type Workbook } from '../data/agent/kosa';
import { localHost } from '../server/monitor';

const checkout = () => resolve(/* turbopackIgnore: true */ process.cwd(), '../../..');

export type AgentBook = Workbook & {
  inquiry?: Inquiry & { citations: ReturnType<typeof transitionEvidence> };
  startInquiry?: boolean;
  inquiryError?: string;
};
export type AgentData = AgentBook | { error: string };

export class AgentModel {
  static async claim(host: string | null, id: string) {
    if (!localHost(host)) return null;
    const { graph } = await readKosa(checkout());
    const node = graph.nodes.find(n => n.id === id);
    return node?.type === 'claim' ? node : null;
  }

  static async load({ host, query }: PluginRequest): Promise<AgentData> {
    if (!localHost(host)) return { error: 'Open Agent from the local Studio checkout.' };
    const selection = query.claim ?? query.topic ?? query.verse ?? '1.01';
    try {
      const book = workbook(await readKosa(checkout()), typeof selection === 'string' ? selection : '',
        typeof query.passage === 'string' ? query.passage : '');
      if (!book.reading || book.reading.verse !== '3.27') return book;
      try {
        const study = inquiry(readProjection(checkout()));
        return {
          ...book, inquiry: { ...study, citations: transitionEvidence(book.reading) },
          startInquiry: query.study === 'inquiry',
        };
      } catch (error) {
        console.error('Loka 3.27 inquiry validation failed', error);
        return { ...book, inquiryError: 'Could not verify the inquiry. The Workbook is still available.' };
      }
    } catch (error) {
      console.error('Kośa Workbook validation failed', error);
      return { error: 'Could not verify the Kośa readings. Check the Workbook and study citations in the server log.' };
    }
  }
}
