import { BusinessFormSchema, type BusinessFormInput } from '../../sdsl/idea';
import type { RecordDeclaration } from '../../sdsl/record-model';
import { recordContext } from '../../sdsl/record-context';
import { recordDesign } from '../../sdsl/record-design';
import { recordModel, type RecordStore } from '../../data/record-model';
import { recordView } from '../component/record-view';
import { recordController } from '../../execution/record-controller';

// A Component can be previewed with a local store without opening its declared provider.
export function bindRecord({ route, record, view }: BusinessFormInput, store: RecordStore) {
  const form = BusinessFormSchema.parse({ route, record, view });
  const design = recordDesign(form);
  const model = recordModel(form.record, store);
  const View = recordView(design, store.label);
  const controller = recordController(model, View);
  return {
    route: design.route, design, model, View, controller,
    bindings: design.controller.bindings,
    context: () => recordContext(form.record),
  };
}

// Single-Form entry point for existing SDSL callers.
export function scaffoldRecord(input: RecordDeclaration<string>, route: string, store: RecordStore) {
  return bindRecord({ record: input, route }, store);
}
