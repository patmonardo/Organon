'use server';

import type { CorpusQuery } from '@/data/pinakes/hub-corpus';
import type { HubQuery } from '@/data/pinakes/hubs';
import type { Program } from '@sdk/sdsl/baseframe';
import { BaseFrameController } from '@/controller/baseframe';

export async function collect(program: Program) {
  return BaseFrameController.collect(program);
}

export async function findAgents(search: string, page: number) {
  return BaseFrameController.findAgents(search, page);
}

export async function previewFormDB(input?: unknown) {
  return BaseFrameController.previewFormDB(input);
}

export async function checkHubs() {
  return BaseFrameController.checkHubs();
}

export async function findHubs(query: HubQuery) {
  return BaseFrameController.findHubs(query);
}

export async function findMentions(query: CorpusQuery) {
  return BaseFrameController.findMentions(query);
}
