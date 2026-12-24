/**
 * React Adapter Tests
 *
 * Tests the transformation of DisplayDocument → React components
 */

import { isValidElement } from 'react';
import { describe, it, expect, vi } from 'vitest';
import { reactAdapter as packageAdapter } from '../src';
import { renderToStaticMarkup } from 'react-dom/server';
import { defineRecord, recordAgent } from '../src/sdsl';
import { ReactController, reactAdapter as sdslAdapter } from '../src/sdsl/react';
import {
  renderElement,
  renderLayout,
  renderDocument,
  ReactAdapter,
  reactAdapter,
} from '../src/sdsl/react-adapter';
import type { DisplayDocument, DisplayElement, DisplayLayout } from '../src/sdsl/types';
import { ReactShapeView, ReactView, reactAdapter as graphicsAdapter } from '../src/graphics';

describe('React Adapter', () => {
  it('shares one renderer registry across the SDK and Graphics entry points', () => {
    expect(sdslAdapter).toBe(reactAdapter);
    expect(packageAdapter).toBe(reactAdapter);
    expect(graphicsAdapter).toBe(reactAdapter);
  });

  it('shows a record value while the Agent sees its declaration and Plan', () => {
    const { shape, specification } = defineRecord({
      id: 'directory', title: 'Directory',
      classification: { genus: 'record', species: 'contact' },
      models: [{ id: 'contact', label: 'Contact' }],
      features: [{ modelId: 'contact', id: 'email', label: 'Email', kind: 'email', required: true, maxLength: 80 }],
      plans: [{ modelId: 'contact', id: 'edit', label: 'Edit' }],
    });
    const display = new ReactController(shape, 'edit');
    display.model.setField('email', 'pat@example.org');
    const { element, document } = display.reactView.renderReact();
    expect(document.layout.children[0].text).toBe('pat@example.org');
    expect(renderToStaticMarkup(element)).toContain('value="pat@example.org"');

    const agent = recordAgent(specification);
    const trace = agent.trace('sdsl.FeatureSpec:contact.email');
    expect(trace?.fact.value).toEqual(specification.features[0]);
    expect(trace?.dependencies).toEqual([{
      from: 'sdsl.PlanSpec:contact.edit', to: 'sdsl.FeatureSpec:contact.email', type: 'writes',
    }]);
    expect(JSON.stringify(agent.toContext())).not.toContain('pat@example.org');
  });

  it('keeps the Form and React views in the same mode', () => {
    const controller = new ReactController({ id: 'contact', name: 'Contact', fields: [] }, 'edit');
    controller.setMode('view');
    expect(controller.display()).toEqual(controller.reactView.renderReact().document);
  });

  it('dispatches the Form submit action once through the handler or the native form', () => {
    const document = new ReactController({ id: 'contact', name: 'Contact', fields: [] }).display();
    const submit = document.layout.children.at(-1)!.children![0];
    expect(renderToStaticMarkup(renderElement(submit))).toContain('type="submit"');
    const onAction = vi.fn();
    const button = renderElement(submit, 0, { handler: { onAction } });
    if (!isValidElement<{ type: string; onClick: () => void }>(button)) throw new Error('Expected a button');
    expect(button.props.type).toBe('button');
    button.props.onClick();
    expect(onAction).toHaveBeenCalledExactlyOnceWith('submit');
  });

  it('constructs both UI views from a Form Shape', () => {
    const shape = { id: 'contact', name: 'Contact', fields: [] };
    expect(ReactView.fromShape(shape, 'edit').mode).toBe('edit');
    expect(ReactShapeView.fromShape(shape, 'edit').mode).toBe('edit');
  });

  describe('renderElement', () => {
    it('renders text element', () => {
      const element: DisplayElement = {
        type: 'text',
        text: 'Hello World',
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });

    it('renders heading element', () => {
      const element: DisplayElement = {
        type: 'heading',
        text: 'Title',
        props: { level: 1 },
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });

    it('renders container with children', () => {
      const element: DisplayElement = {
        type: 'container',
        children: [
          { type: 'text', text: 'Child 1' },
          { type: 'text', text: 'Child 2' },
        ],
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });

    it('renders card element', () => {
      const element: DisplayElement = {
        type: 'card',
        props: { title: 'Card Title' },
        children: [{ type: 'paragraph', text: 'Card content' }],
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });
  });

  describe('renderLayout', () => {
    it('renders stack layout', () => {
      const layout: DisplayLayout = {
        type: 'stack',
        children: [
          { type: 'text', text: 'Item 1' },
          { type: 'text', text: 'Item 2' },
        ],
      };

      const result = renderLayout(layout);
      expect(result).toBeDefined();
    });

    it('renders grid layout', () => {
      const layout: DisplayLayout = {
        type: 'grid',
        columns: 2,
        gap: 4,
        children: [
          { type: 'text', text: 'Cell 1' },
          { type: 'text', text: 'Cell 2' },
        ],
      };

      const result = renderLayout(layout);
      expect(result).toBeDefined();
    });
  });

  describe('renderDocument', () => {
    it('renders complete document', () => {
      const document: DisplayDocument = {
        title: 'Test Document',
        layout: {
          type: 'stack',
          children: [
            { type: 'heading', text: 'Welcome', props: { level: 1 } },
            { type: 'paragraph', text: 'This is a test document.' },
          ],
        },
      };

      const result = renderDocument(document);
      expect(result).toBeDefined();
    });
  });

  describe('ReactAdapter class', () => {
    it('creates default instance', () => {
      expect(reactAdapter).toBeDefined();
      expect(reactAdapter).toBeInstanceOf(ReactAdapter);
    });

    it('renders document via adapter', () => {
      const document: DisplayDocument = {
        title: 'Adapter Test',
        layout: {
          type: 'card',
          children: [{ type: 'text', text: 'Content' }],
        },
      };

      const result = reactAdapter.render(document);
      expect(result).toBeDefined();
    });

    it('registers custom component', () => {
      const adapter = new ReactAdapter();
      adapter.register('custom', (element, key) => {
        return null; // Custom renderer returns null for testing
      });

      // Custom component should be registered globally
      const element: DisplayElement = { type: 'custom', text: 'Custom' };
      const result = renderElement(element);
      expect(result).toBeNull();
    });
  });

  describe('Form field renderers', () => {
    it('renders text field', () => {
      const element: DisplayElement = {
        type: 'field',
        props: {
          id: 'name',
          type: 'text',
          label: 'Name',
          required: true,
        },
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });

    it('renders select field', () => {
      const element: DisplayElement = {
        type: 'field:select',
        props: {
          id: 'country',
          label: 'Country',
          options: [
            { value: 'us', label: 'United States' },
            { value: 'uk', label: 'United Kingdom' },
          ],
        },
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });
  });

  describe('Action renderers', () => {
    it('renders button', () => {
      const element: DisplayElement = {
        type: 'button',
        props: {
          id: 'submit',
          label: 'Submit',
          variant: 'primary',
        },
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });

    it('renders action group', () => {
      const element: DisplayElement = {
        type: 'actions',
        children: [
          { type: 'button', props: { id: 'cancel', label: 'Cancel', variant: 'secondary' } },
          { type: 'button', props: { id: 'submit', label: 'Save', variant: 'primary' } },
        ],
      };

      const result = renderElement(element);
      expect(result).toBeDefined();
    });
  });
});
