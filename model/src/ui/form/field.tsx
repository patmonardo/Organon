import type { ChangeEvent, ReactElement } from 'react';
import type { FormField, FormMatter } from '@graphics/schema/form';

type Control = FormField & { disabled?: boolean; placeholder?: string; rows?: number };
type FieldProps = {
  field: Control;
  data?: FormMatter;
  errorId?: string;
  onValue?: (value: unknown) => void;
};

// RecordForm and DisplayDocument share input semantics, including failed drafts.
export function FieldRenderer({ field, data, errorId, onValue }: FieldProps): ReactElement {
  const { id, label, type, required, disabled, placeholder } = field;
  const raw = data?.[id] ?? field.defaultValue ?? '';
  const value = type === 'date' && raw instanceof Date ? raw.toISOString().slice(0, 10) : String(raw);
  const props = {
    id, name: id, required, disabled, placeholder,
    'aria-invalid': errorId ? true : undefined, 'aria-describedby': errorId,
    className: 'w-full rounded-md border border-gray-200 py-2 px-3 text-sm',
    onChange: onValue && ((event: ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) => {
      const input = event.currentTarget;
      if (type === 'checkbox') onValue((input as HTMLInputElement).checked);
      else onValue(type === 'number' ? Number(input.value) : input.value);
    }),
  };

  let control: ReactElement;
  switch (type) {
    case 'select':
      control = <select key={value} {...props} defaultValue={value}>
        {required && !value && <option value="" disabled>-- Select {label} --</option>}
        {field.options?.map(option => <option key={option.value} value={option.value}>{option.label}</option>)}
      </select>;
      break;
    case 'textarea':
      control = <textarea {...props} rows={field.rows ?? 3} maxLength={field.maxLength} defaultValue={value} />;
      break;
    case 'checkbox':
      control = <input {...props} type="checkbox" className="size-4" defaultChecked={raw === true || value === 'true' || value === 'on'} />;
      break;
    case 'radio':
      return <fieldset className="mb-4" aria-describedby={errorId}>
        <legend className="mb-1 text-sm font-medium">{label}</legend>
        {field.options?.map(option => <label key={option.value} className="mr-4 inline-flex items-center gap-2">
          <input {...props} type="radio" className="size-4" id={id + '-' + option.value}
            value={option.value} defaultChecked={option.value === value} />{option.label}
        </label>)}
      </fieldset>;
    case 'file':
      control = <input {...props} type="file" />;
      break;
    case 'number':
      control = <input {...props} type="number" min={field.min} step={field.step} defaultValue={value} />;
      break;
    case 'text': case 'email': case 'date': case 'url': case 'color':
      control = <input {...props} type={type} maxLength={field.maxLength} defaultValue={value} />;
      break;
    default:
      return <p role="alert">Unsupported control for {label} ({type})</p>;
  }
  return <div className="mb-4">
    <label htmlFor={id} className="mb-1 block text-sm font-medium">{label}</label>
    {control}
  </div>;
}
