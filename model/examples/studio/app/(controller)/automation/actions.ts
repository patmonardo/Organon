'use server';

import type { Task, Plan } from '../../../automation';
import { AutomationController } from '@/controller/automation';

export async function generate(task: Task) {
  return AutomationController.generate(task);
}

export async function run(plan: Plan) {
  return AutomationController.run(plan);
}
