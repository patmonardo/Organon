'use server';

import { headers } from 'next/headers';
import type { Draft, GrammarInput } from '@/data/logicframe/dhatu';
import type { Program } from '@sdk/sdsl/logicframe';
import { LogicFrameController } from '@/controller/logicframe';

export async function collect(program: Program) {
  return LogicFrameController.collect(program);
}

export async function frameComponents() {
  return LogicFrameController.frameComponents((await headers()).get('host'));
}

export async function tokenize(text: string, activityId?: string) {
  return LogicFrameController.tokenize(text, activityId);
}

export async function askSupplier(question: string, execute: boolean, activityId?: string) {
  return LogicFrameController.askSupplier(question, execute, activityId);
}

export async function checkDhatu(draft: Draft) {
  return LogicFrameController.checkDhatu((await headers()).get('host'), draft);
}

export async function parseDhatu(input: GrammarInput) {
  return LogicFrameController.parseDhatu((await headers()).get('host'), input);
}
