import type { FormMatter, FormShape } from '@graphics/schema/form';
import { ShapeToJSONAdapter } from './json';
import { ShapeToHTMLAdapter } from './html';
import { ShapeToXMLAdapter } from './xml';

export class FormShapeAdapter {
  static toJSON(shape: FormShape, data: FormMatter): string {
    return ShapeToJSONAdapter.toJSON(shape, data);
  }

  static toHTML(shape: FormShape, data: FormMatter): string {
    return ShapeToHTMLAdapter.toHTML(shape, data);
  }

  static toXML(shape: FormShape, data: FormMatter): string {
    return ShapeToXMLAdapter.toXML(shape, data);
  }
}
