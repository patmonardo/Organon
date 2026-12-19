'use client';

import type { ButtonShape } from '../../../schema/button';
import type { ButtonShape as ControlShape } from '../../../schema/graphics/button';
import { ButtonRenderer as Control } from './renderer';

type ButtonProps = ControlShape & Partial<Pick<ButtonShape, 'id' | 'name'>>;

export function ButtonRenderer({ shape }: { shape: ButtonProps }) {
  return <Control shape={shape} />;
}
