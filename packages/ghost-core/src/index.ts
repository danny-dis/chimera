// Ghost Factory — Shared domain types (TypeScript)

// === IDs ===
export type JobId = string & { readonly __brand: 'JobId' };
export type TaskId = string & { readonly __brand: 'TaskId' };
export type EventId = string & { readonly __brand: 'EventId' };

export const newId = <T>(prefix = ''): T => 
  `${prefix}${crypto.randomUUID()}` as T;

// === Job Types ===
export type JobType = 
  | 'analyze' 
  | 'generate' 
  | 'modify' 
  | 'verify' 
  | 'repair' 
  | 'transform' 
  | 'maintain';

// === Job Status ===
export type JobStatus = 'pending' | 'running' | 'succeeded' | 'failed' | 'cancelled';

export const isTerminal = (s: JobStatus): boolean => 
  s === 'succeeded' || s === 'failed' || s === 'cancelled';

export const isActive = (s: JobStatus): boolean => 
  s === 'pending' || s === 'running';

// === Task Type ===
export type TaskType =
  | 'repository_setup'
  | 'analysis'
  | 'code_generation'
  | 'testing'
  | 'static_analysis'
  | 'build'
  | 'patching'
  | 'review'
  | 'deploy';

// === Governance Gates ===
export type GateName = 
  | 'G0_spec_validation'
  | 'G1_budget_check'
  | 'G2_scope_check'
  | 'G3_security_scan'
  | 'G4_quality_bar'
  | 'G5_human_approval'
  | 'G6_deployment';

export type GateStatus = 'passed' | 'failed' | 'pending';

export interface GateResult {
  gate: GateName;
  status: GateStatus;
  reason?: string;
}

// === RBAC ===
export type Role = 'operator' | 'admin' | 'viewer';

// === Budget ===
export interface Budget {
  maxTokens: number;
  consumedTokens: number;
  maxCostCents: number;
  incurredCostCents: number;
}

export const budgetCanAfford = (
  b: Budget, 
  tokens: number, 
  costCents: number
): boolean =>
  b.consumedTokens + tokens <= b.maxTokens &&
  b.incurredCostCents + costCents <= b.maxCostCents;

export const budgetRecord = (b: Budget, tokens: number, costCents: number): Budget => ({
  ...b,
  consumedTokens: b.consumedTokens + tokens,
  incurredCostCents: b.incurredCostCents + costCents,
});

export const budgetRemaining = (b: Budget): number => {
  const tokenFrac = 1 - b.consumedTokens / b.maxTokens;
  const costFrac = 1 - b.incurredCostCents / b.maxCostCents;
  return Math.max(0, Math.min(tokenFrac, costFrac));
};

// === Spec Layer ===
export interface NLSpec {
  description: string;
  targetLanguage?: string;
  targetPlatform?: string;
  constraints: string[];
  acceptanceCriteria: string[];
  references: string[];
}

export interface GherkinScenario {
  name: string;
  given: string[];
  when: string[];
  then: string[];
}

export interface PRD {
  name: string;
  problem: string;
  solution: string;
  targetUsers: string[];
  successMetrics: string[];
  nonGoals: string[];
  scenarios: GherkinScenario[];
}

// === Workflow ===
export interface WorkflowTask {
  id: string;
  taskType: TaskType;
  description?: string;
  dependsOn: string[];
  maxRetries: number;
  timeoutSeconds?: number;
}

export interface Workflow {
  name: string;
  description?: string;
  tasks: WorkflowTask[];
}

export const executionOrder = (wf: Workflow): string[] => {
  const visited = new Set<string>();
  const order: string[] = [];

  const visit = (id: string): void => {
    if (visited.has(id)) return;
    visited.add(id);
    const task = wf.tasks.find(t => t.id === id);
    if (!task) return;
    for (const dep of task.dependsOn) visit(dep);
    order.push(id);
  };

  for (const t of wf.tasks) visit(t.id);
  return order;
};

// === Validation ===
export type ValidationStrategy = 'holdout' | 'digital_twin' | 'mutation' | 'external_review';

export interface ValidationResult {
  strategy: ValidationStrategy;
  passed: boolean;
  findings: string[];
  confidence: number;
}

// === Execution Ports ===
export interface Command {
  program: string;
  args: string[];
  workingDir?: string;
  env: Record<string, string>;
  timeoutSeconds?: number;
}

export interface ExecutionResult {
  stdout: string;
  stderr: string;
  exitCode: number;
  durationMs: number;
}

export interface Executor {
  execute(cmd: Command): Promise<ExecutionResult>;
}

export interface WorkspaceManager {
  create(jobId: JobId): Promise<string>;
  path(jobId: JobId): Promise<string>;
  exists(jobId: JobId): Promise<boolean>;
  delete(jobId: JobId): Promise<void>;
  list(): Promise<JobId[]>;
}

export interface EventBus {
  publish(event: unknown): Promise<void>;
  subscribe(): AsyncIterable<unknown>;
}

export interface ModelRequest {
  messages: { role: string; content: string }[];
  model?: string;
  maxTokens?: number;
  temperature?: number;
}

export interface ModelResponse {
  content: string;
  tokensUsed?: number;
  model: string;
}

export interface ModelProvider {
  generate(request: ModelRequest): Promise<ModelResponse>;
  listModels(): Promise<string[]>;
  health(): Promise<boolean>;
}
