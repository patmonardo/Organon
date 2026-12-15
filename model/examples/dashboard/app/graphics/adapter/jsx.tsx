import React from "react";

import type {
  FormMatter,
  FormHandler,
  FormField,
  FormAction,
  FormShape,
} from "@graphics/schema/form";

export class ShapeToJSXAdapter {
  static toJSX(
    shape: FormShape,
    data: FormMatter,
    handler: FormHandler
  ): React.ReactNode {
    return (
      <form
        action={handler.submit}
        className="bg-white rounded-md shadow-sm p-4 md:p-6"
      >
        {/* Form header */}
        <div className="mb-6">
          <h1 className="text-xl font-semibold">{shape.layout.title}</h1>
          {shape.state.errors?._form?.map(message => (
            <p key={message} role="alert" className="text-sm text-red-700">{message}</p>
          ))}
        </div>
        <div className="space-y-4">
          {shape.fields.map((field) => {
            const messages = shape.state.errors?.[field.id];
            const errorId = messages?.length ? field.id + "-error" : undefined;
            const fieldElement = (() => {
              switch (field.type) {
                case "text":
                  return ShapeToJSXAdapter.renderText(field, data, errorId);
                case "textarea":
                  return ShapeToJSXAdapter.renderTextarea(field, data, errorId);
                case "email":
                  return ShapeToJSXAdapter.renderEmail(field, data, errorId);
                case "number":
                  return ShapeToJSXAdapter.renderNumber(field, data, errorId);
                case "date":
                  return ShapeToJSXAdapter.renderDate(field, data, errorId);
                case "select":
                  return ShapeToJSXAdapter.renderSelect(field, data, errorId);
                case "url":
                  return ShapeToJSXAdapter.renderUrl(field, data, errorId);
                default:
                  console.warn(`Unhandled field type: ${field.type}`);
                  return null;
              }
            })();

            return (
              <React.Fragment key={field.id}>
                {fieldElement}
                {errorId && (
                  <p id={errorId} role="alert" className="text-sm text-red-700">{messages?.join(" ")}</p>
                )}
              </React.Fragment>
            );
          })}
        </div>

        {/* Render actions */}
        <div className="mt-6 flex justify-end gap-4">
          {shape.layout.actions.map((action) => (
            <React.Fragment key={action.id || action.label}>
              {ShapeToJSXAdapter.renderButton(action, handler)}
            </React.Fragment>
          ))}
        </div>
      </form>
    );
  }

  static renderText(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">
          {field.label}
        </label>
        <input
          type="text"
          maxLength={field.maxLength}
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id]}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
        />
      </div>
    );
  }
  static renderEmail(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">
          {field.label}
        </label>
        <input
          type="email"
          maxLength={field.maxLength}
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id] ?? field.defaultValue}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
        />
      </div>
    );
  }

  static renderNumber(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">
          {field.label}
        </label>
        <input
          type="number"
          step={field.step}
          min={field.min}
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id]}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
        />
      </div>
    );
  }

  static renderDate(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    const date = data?.[field.id] ?? field.defaultValue ?? "";
    const defaultDate = date instanceof Date ? date.toISOString().slice(0, 10) : date;

    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">
          {field.label}
        </label>
        <input
          type="date"
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={defaultDate}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
        />
      </div>
    );
  }
  static renderSelect(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    // Remount on a new server draft so React form reset restores the submitted selection.
    const selectedValue = data?.[field.id] ?? field.defaultValue ?? "";

    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">
          {field.label}
        </label>
        <select
          key={selectedValue}
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={selectedValue}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
        >
          {/* Placeholder option */}
          {field.required && !selectedValue && (
            <option value="" disabled>
              -- Select {field.label} --
            </option>
          )}

          {field.options?.map((option) => (
            <option
              key={option.value}
              value={option.value}
            >
              {option.label}
            </option>
          ))}
        </select>
      </div>
    );
  }

  static renderCheckbox(
    field: FormField,
    data: FormMatter
  ): React.ReactElement {
    return (
      <div className="mb-4">
        <div className="flex items-center">
          <input
            type="checkbox"
            id={field.id}
            name={field.id}
            required={field.required}
            defaultChecked={data?.[field.id] ?? field.defaultValue}
            className="h-4 w-4 text-blue-600 border-gray-300 rounded"
          />
          <label htmlFor={field.id} className="ml-2 block text-sm font-medium">
            {field.label}
          </label>
        </div>
      </div>
    );
  }

  static renderRadio(field: FormField, data: FormMatter): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id}>{field.label}</label>
        {field.options?.map((option) => (
          <div key={option.value}>
            <input
              type="radio"
              id={`${field.id}-${option.value}`}
              name={field.id}
              value={option.value}
              defaultChecked={data?.[field.id] === option.value}
            />
            <label htmlFor={`${field.id}-${option.value}`}>
              {option.label}
            </label>
          </div>
        ))}
      </div>
    );
  }

  static renderTextarea(
    field: FormField,
    data: FormMatter,
    errorId?: string,
  ): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id} className="block text-sm font-medium mb-1">{field.label}</label>
        <textarea
          maxLength={field.maxLength}
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id] ?? field.defaultValue}
          className="w-full rounded-md border border-gray-200 py-2 px-3 text-sm"
          rows={4}
        />
      </div>
    );
  }

  static renderUrl(field: FormField, data: FormMatter, errorId?: string): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id}>{field.label}</label>
        <input
          type="url"
          aria-invalid={errorId ? true : undefined}
          aria-describedby={errorId}
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id] ?? field.defaultValue}
          placeholder="https://..."
        />
      </div>
    );
  }

  static renderColor(field: FormField, data: FormMatter): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id}>{field.label}</label>
        <input
          type="color"
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id] ?? field.defaultValue}
        />
      </div>
    );
  }

  static renderFile(field: FormField, data: FormMatter): React.ReactElement {
    return (
      <div className="mb-4">
        <label htmlFor={field.id}>{field.label}</label>
        <input
          type="file"
          id={field.id}
          name={field.id}
          required={field.required}
          defaultValue={data?.[field.id] ?? field.defaultValue}
        />
      </div>
    );
  }

  static renderButton(
    action: FormAction,
    handler: FormHandler
  ): React.ReactElement {
    // Base button styling
    const baseButtonClasses = "px-4 py-2 text-sm rounded-md font-medium";

    // Different styles based on button type
    const buttonClasses =
      action.id === "cancel"
        ? `${baseButtonClasses} bg-white text-gray-600 border border-gray-300 hover:bg-gray-50`
        : `${baseButtonClasses} bg-blue-500 text-white hover:bg-blue-600`;

    // For cancel buttons, add formNoValidate to bypass validation
    if (action.id === "cancel" && handler.cancel) {
      return (
        <button
          type="submit"
          formAction={handler.cancel}
          className={buttonClasses}
          formNoValidate // This is the key - it bypasses form validation
        >
          {action.label}
        </button>
      );
    }

    // Submit button
    if (action.type === "submit") {
      return (
        <button type="submit" className={buttonClasses}>
          {action.label}
        </button>
      );
    }

    // Regular button
    return (
      <button type="button" className={buttonClasses}>
        {action.label}
      </button>
    );
  }
}
