import type { FormAction, FormHandler, FormMatter, FormShape } from '@graphics/schema/form';
import { FieldRenderer } from './field';

export function FormButton({ action, handler }: { action: FormAction; handler: FormHandler }) {
  const cancel = action.id === 'cancel' && handler.cancel;
  const styles = {
    primary: 'bg-action text-white hover:bg-action-hover',
    secondary: 'border border-gray-300 bg-white text-gray-600 hover:bg-gray-50',
    ghost: 'text-action hover:bg-slate-100',
  };
  return <button type={cancel ? 'submit' : action.type} formAction={cancel || undefined}
    formNoValidate={!!cancel} className={`rounded-md px-4 py-2 text-sm font-medium ${styles[action.variant]}`}>
    {action.label}
  </button>;
}

export function FormRenderer({ shape, data, handler }: {
  shape: FormShape; data: FormMatter; handler: FormHandler;
}) {
  const { layout, state, fields } = shape;
  return <form action={handler.submit} className="rounded-md bg-surface p-4 shadow-panel md:p-6">
    <div className="mb-6">
      <h1 className="text-xl font-semibold">{layout.title}</h1>
      {state.errors?._form?.map(message =>
        <p key={message} role="alert" className="text-sm text-danger">{message}</p>)}
    </div>
    <div className={layout.columns === 'double' ? 'grid gap-4 md:grid-cols-2' : 'space-y-4'}>
      {fields.map(field => {
        const messages = state.errors?.[field.id];
        const errorId = messages?.length ? field.id + '-error' : undefined;
        return <div key={field.id}>
          <FieldRenderer field={field} data={data} errorId={errorId} />
          {errorId && <p id={errorId} role="alert" className="text-sm text-danger">{messages?.join(' ')}</p>}
        </div>;
      })}
    </div>
    <div className="mt-6 flex justify-end gap-4">
      {layout.actions.map(action => <FormButton key={action.id} action={action} handler={handler} />)}
    </div>
  </form>;
}
