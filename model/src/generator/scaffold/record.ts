import { BusinessFormSchema, type BusinessForm } from '../../sdsl/idea';
import type { RecordDeclaration } from '../../sdsl/record-model';
import { recordContext } from '../../sdsl/record-context';
import { recordDesign } from '../template/record';
import { recordModel, type RecordStore } from '../component/record-model';
import { recordView } from '../component/record-view';
import { recordController } from '../component/record-controller';

// The Controller receives the Model and View of this Form only.
export function bindRecord(form: BusinessForm, store: RecordStore) {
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
  return bindRecord(BusinessFormSchema.parse({ record: input, route }), store);
}
