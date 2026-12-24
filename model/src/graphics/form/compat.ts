// Older SDK callers use these functions directly. All rendering lives in the components.
import { FieldRenderer } from './field';
import { FormButton, FormRenderer } from './renderer';
import type { FormAction, FormField, FormHandler, FormMatter, FormShape } from '../../schema/form';

const fieldOf = (type: string) => (field: FormField, data: FormMatter, errorId?: string) =>
  FieldRenderer({ field: { ...field, type }, data, errorId });

export const ShapeToJSXAdapter = {
  toJSX: (shape: FormShape, data: FormMatter, handler: FormHandler) => FormRenderer({ shape, data, handler }),
  renderField: (field: FormField, data: FormMatter, errorId?: string) => FieldRenderer({ field, data, errorId }),
  renderButton: (action: FormAction, handler: FormHandler) => FormButton({ action, handler }),
  renderText: fieldOf('text'), renderEmail: fieldOf('email'), renderNumber: fieldOf('number'),
  renderSelect: fieldOf('select'), renderDate: fieldOf('date'), renderUrl: fieldOf('url'),
  renderTextarea: fieldOf('textarea'), renderRadio: fieldOf('radio'), renderCheckbox: fieldOf('checkbox'),
  renderColor: fieldOf('color'), renderFile: fieldOf('file'),
};
