import { RecordForm, type RecordActions } from "@graphics/form/record";
import React from "react";
import type {
  FormMatter,
  FormMode,
  FormContent,
  FormState,
  FormShape,
} from "@graphics/schema/form";
import { FormShapeAdapter } from "@/graphics/adapter";

export abstract class Form<T extends FormShape> {
  protected state: FormState = {
    status: "idle",
  };

  constructor(protected readonly data?: FormMatter) {}

  protected abstract createForm(): Promise<T>;
  protected abstract editForm(): Promise<T>;

  async render(
    mode: FormMode,
    content: FormContent,
    handler: RecordActions
  ): Promise<React.ReactNode | string> {
    const shape = mode === "create" ? await this.createForm() : await this.editForm();
    switch (content) {
      case "jsx": return this.renderJSX(shape, this.data, handler);
      case "json": return this.renderJSON(shape, this.data);
      case "html": return this.renderHTML(shape, this.data);
      case "xml": return this.renderXML(shape, this.data);
    }
  }

  renderJSX(shape: T, data: FormMatter, handler: RecordActions): React.ReactNode {
    const values = Object.fromEntries(shape.fields.map(({ id, defaultValue }) => {
      const value = data?.[id] ?? defaultValue ?? "";
      return [id, value instanceof Date ? value.toISOString().slice(0, 10) : String(value)];
    }));
    return React.createElement(RecordForm, { shape, values, ...handler });
  }

  renderJSON(shape: T, data: FormMatter): string {
    return FormShapeAdapter.toJSON(shape, data);
  }

  renderHTML(shape: T, data: FormMatter): string {
    return FormShapeAdapter.toHTML(shape, data);
  }

  renderXML(shape: T, data: FormMatter): string {
    return FormShapeAdapter.toXML(shape, data);
  }

  setState(state: Partial<FormState>) {
    this.state = {
      ...this.state,
      ...state,
    };
  }
}
