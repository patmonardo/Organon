import { defineRecord, type RecordDeclaration } from '../../sdsl/record';
import { recordContext } from '../../sdsl/record-context';
import { recordField } from '../../schema/form';
import { recordModel, type RecordStore } from '../application/record';
import { recordController } from '../component/record-controller';
import { recordComponents } from '../catalog/record';
import { recordView } from '../template/record';

// Compose one MVC application from the SDSL. Only the Model sees storage.
// Building or inspecting a design does not read application records.
export function scaffoldRecord(input: RecordDeclaration<string>, route: string, store: RecordStore) {
  const record = defineRecord(input);
  const { specification, shape } = record;
  const model = recordModel(record, store);
  const controller = recordController(model);
  const bindings = recordComponents(specification);
  const fields = shape.fields.map(recordField);
  const View = recordView({ route, specification, fields, bindings });
  return { route, model, controller, View, bindings, context: () => recordContext(specification) };
}
