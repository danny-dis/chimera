import { EventStream } from '../event-stream.js';
import type { ModelRegistry, ModelEntry } from '@chimera/providers';
import { withRetry } from '@chimera/providers';
import { zodToJsonSchema } from '../zod-json.js';
import type { CostTracker } from '../cost-tracker.js';
import type { ToolExecutorInterface, ToolRegistryInterface } from '../session-orchestrator.js';
import { ResponseSynthesizer, type SynthesisInput } from './response-synthesizer.js';
import { sanitizeWriterOutput, sanitizeReviewerOutput } from './output-sanitizer.js';
import { TaskRouter } from '../task-router.js';
import { runToolCalls, runAgentToolLoop, countSourceFiles } from './tool-execution-helper.js';
import { taskWantsFiles } from './path-from-task.js';
import { existsSync, readFileSync } from 'fs';
import { join } from 'path';
import { executeProseActions } from './file-write-fallback.js';
import { PLAN_RESPONSE_GUIDANCE } from './planning-guidance.js';
import type {
  SoloConfig,
  SoloContext,
  SoloResult,
  SoloProviderFactory,
  SoloAnalysis,
} from './solo-types.js';

export type {
  SoloConfig,
  SoloContext,
  SoloResult,
  SoloProviderFactory,
  SoloAnalysis,
} from './solo-types.js';

/**
 * System prompt injected for `code` / tool-driven tasks. Small instruction-
 * following models (e.g. 8B) will otherwise narrate what files they "would"
 * create instead of actually calling write_file. This forces action.
 */
const CODE_MODE_PROMPT = `You are an autonomous coding agent operating inside a real workspace.

CRITICAL EXECUTION RULES:
- You MUST accomplish the task by CALLING TOOLS (write_file, read_file, run_shell_command, websearch, webfetch). Do NOT describe files in prose or claim you created them without actually calling write_file.
- NEVER end your turn with a summary like "I created file X" unless you have actually called write_file for X in this conversation.
- Use relative paths. The current working directory IS the workspace root.
- When the task lists multiple files, call write_file once per file, across as many turns as needed.
- After every tool result, continue calling tools until the task is fully complete. Only produce a final closing message once ALL files are written.
- If a tool call fails, read the error and retry with corrected arguments.

RESEARCH BEFORE WRITING:
- If the task involves unfamiliar libraries, current APIs, or best practices, call websearch FIRST to gather facts, then write code from what you learned. Do not rely on memory alone for anything you are unsure about.
- If you have a known documentation URL, use webfetch to pull its contents.`;

interface SoloExecutorDeps {
  readOnly?: boolean;
  eventStream: EventStream;
  /** Model registry — used for cost lookups. */
  registry: ModelRegistry;
  /** Optional cost tracker. */
  costTracker?: CostTracker;
  /** Optional workspace root — required to execute edit tools. */
  workspaceRoot?: string;
  /** Optional tool executor — when present the writer becomes tool-capable. */
  toolExecutor?: ToolExecutorInterface;
  /** Optional tool registry — supplies tool definitions to the LLM. */
  toolRegistry?: ToolRegistryInterface;
  /** Per-run abort signal, forwarded to the writer's tool loop. */
  signal?: AbortSignal;
}

/**
 * The simplest executor: one model answers one prompt.
 *
 * It supports two sub-modes:
 *   1. Direct (selfVerify=false): One LLM call.
 *   2. Self-Correction (selfVerify=true): Two sequential LLM calls
 *      (Writer -> Reviewer) using the same model.
 *
 * Single-model execution with degraded-fallback semantics — never throws,
 * returns degraded:true on failure. Safety nets: recursion guard, defensive
 * emit, cost tracking, and defensive usage access.
 */

/**
 * Best-effort extraction of a single target filename from a task string, so a
 * bare fenced code block can be written to the file the user asked for.
 */
function expectedPathFromTask(task: string): string | undefined {
  const m = task.match(/\b([A-Za-z0-9_\-./]+\.(?:rs|ts|js|jsx|tsx|py|toml|json|md|ya?ml|go|java|cpp|c|rb|php|txt|html|css|sh))\b/);
  return m ? m[1] : undefined;
}

export class SoloExecutor {
  private readOnly: boolean;
  private eventStream: EventStream;
  private registry: ModelRegistry;
  private costTracker: CostTracker | undefined;
  private workspaceRoot?: string;
  private toolExecutor?: ToolExecutorInterface;
  private toolRegistry?: ToolRegistryInterface;
  private signal?: AbortSignal;

  constructor(deps: SoloExecutorDeps) {
    this.readOnly = deps.readOnly ?? false;
    this.eventStream = deps.eventStream;
    this.registry = deps.registry;
    this.costTracker = deps.costTracker;
    this.workspaceRoot = deps.workspaceRoot;
    this.toolExecutor = deps.toolExecutor;
    this.toolRegistry = deps.toolRegistry;
    this.signal = deps.signal;
  }

  /**
   * Run a solo execution and return the final response as a string.
   * For structured access to the analysis, use {@link executeWithAnalysis}.
   */
  async execute(
    task: string,
    config: SoloConfig,
    providerFactory: SoloProviderFactory,
    context: SoloContext = { depth: 0 }
  ): Promise<string> {
    const result = await this.executeWithAnalysis(task, config, providerFactory, context);
    return result.output;
  }

  /**
   * Run a solo execution and return the full structured result.
   */
  async executeWithAnalysis(
    task: string,
    config: SoloConfig,
    providerFactory: SoloProviderFactory,
    context: SoloContext = { depth: 0 }
  ): Promise<SoloResult> {
    const startTime = Date.now();
    let totalTokens = 0;
    let totalCostUsd = 0;
    let wroteFileCount = 0;
    const selfVerify = config.selfVerify ?? true;
    // Whether the task wants files created on disk (used for the completion gate).
    const wantsFiles = !this.readOnly && taskWantsFiles(task);
    // Capture the pre-existing target file content (if any) so the prose
    // fallback can detect "the model only NARRATED the fix" — a write tool may
    // have been *called* yet failed to land, leaving the file at its seed/old
    // content. Counting tool calls is not enough; we compare on-disk bytes.
    const targetPath = expectedPathFromTask(task);
    const seedContent = targetPath && existsSync(join(this.workspaceRoot, targetPath))
      ? readFileSync(join(this.workspaceRoot, targetPath), 'utf-8')
      : null;

    // ── Recursion guard ───────────────────────────────────────────────
    const maxDepth = config.maxDepth ?? 1;
    if (context.depth >= maxDepth) {
      return this.degraded('recursion limit reached at depth ' + context.depth, totalTokens, totalCostUsd, startTime);
    }

    // ── Config validation ─────────────────────────────────────────────
    if (!config.model) {
      return this.degraded('model is required', totalTokens, totalCostUsd, startTime);
    }

    // ── Stage 1: Draft ────────────────────────────────────────────────
    let draftContent: string;
    let thought: string = '';

    // Eternal CoT: Explicit thinking turn
    if (config.eternalCoT) {
      try {
        const res = await this.callPeer('thinker', config.model, task, config, providerFactory);
        thought = res.content;
        totalTokens += res.inputTokens + res.outputTokens;
        const cost = this.computeCost(config.model, res.inputTokens, res.outputTokens);
        totalCostUsd += cost;
        this.recordSpend(config.model, cost);

        // Budget check after thought
        if (this.isOverBudget(config, totalCostUsd)) {
          return this.degraded(`thought cost $${totalCostUsd.toFixed(4)} exceeded budget`, totalTokens, totalCostUsd, startTime);
        }
      } catch (err) {
        return this.degraded(`thought call failed: ${String(err)}`, totalTokens, totalCostUsd, startTime);
      }
    }

    try {
      // For tool-driven (code) tasks, force an agentic system prompt so the
      // model actually invokes tools instead of narrating a plan in prose.
      const writerConfig: SoloConfig = this.toolRegistry && !this.readOnly
        ? { ...config, systemPrompt: [CODE_MODE_PROMPT, config.systemPrompt].filter(Boolean).join('\n\n') }
        : config;
      const res = await this.callPeer(
        'writer',
        config.model,
        task,
        writerConfig,
        providerFactory,
        undefined,
        thought,
        this.toolRegistry ? this.listToolDefs() : undefined,
      );
      draftContent = sanitizeWriterOutput(res.content);
      totalTokens += res.inputTokens + res.outputTokens;
      const cost = this.computeCost(config.model, res.inputTokens, res.outputTokens);
      totalCostUsd += cost;
      this.recordSpend(config.model, cost);

      // ── Multi-round tool execution loop ──────────────────────────
      // Small models often stop after one tool batch (e.g. they research with
      // websearch then emit a summary instead of writing). Loop up to maxDepth
      // turns so the writer can read→write→continue until the task is done.
      let currentToolCalls = res.toolCalls;
      let lastContent = res.content;
      let draftContentForLoop = draftContent;
      const MAX_TOOL_ROUNDS = Math.max(1, config.maxToolRounds ?? config.maxDepth ?? 4);
      let round = 0;

      // Shared bounded LLM→tool→feedback loop (single source of truth).
      const loop = await runAgentToolLoop({
        provider: providerFactory(config.model),
        messages: res.messages,
        options: { temperature: config.temperature, maxTokens: config.maxCompletionTokens },
        toolExecutor: this.toolExecutor,
        toolRegistry: this.toolRegistry,
        eventStream: this.eventStream,
        workspaceRoot: this.workspaceRoot,
        sessionId: `solo-${config.model}`,
        initialContent: res.content,
        initialToolCalls: currentToolCalls,
        maxRounds: MAX_TOOL_ROUNDS,
        mode: 'solo',
        forceMinFiles: 1,
        wantsFiles,
        task,
        systemPrompt: config.systemPrompt,
        toolDefs: this.toolRegistry ? this.listToolDefs() : undefined,
        sanitize: sanitizeWriterOutput,
        signal: this.signal,
      });
      round = loop.round;
      wroteFileCount += loop.wroteFileCount;
      lastContent = loop.content;
      totalTokens += loop.inputTokens + loop.outputTokens;
      if (draftContentForLoop.trim().length === 0 && loop.round > 0) {
        draftContent = loop.content || 'Task executed via tools.';
      } else if (loop.round > 0) {
        draftContent = loop.content || draftContent;
      }
      // Fallback: the model sometimes NARRATES file ops instead of emitting
      // native tool calls (common on small/free models). Parse that prose and
      // execute it for real so the task actually lands on disk.
      // Gate on the TARGET FILE having actually changed on disk — not on
      // whether a source file merely exists (a seeded/buggy file satisfies
      // that) and not on wroteFileCount (a write tool may have been *called*
      // yet failed to land, leaving the file at its seed/old content).
      const targetNow = targetPath && existsSync(join(this.workspaceRoot, targetPath))
        ? readFileSync(join(this.workspaceRoot, targetPath), 'utf-8')
        : null;
      const targetUnchanged = targetPath ? (targetNow === seedContent) : (wroteFileCount < 1);
      if (wantsFiles && targetUnchanged && this.toolExecutor && this.workspaceRoot) {
        try {
          const proseFiles = await executeProseActions(draftContent || lastContent, {
            eventStream: this.eventStream,
            toolExecutor: this.toolExecutor,
            toolRegistry: this.toolRegistry,
            workspaceRoot: this.workspaceRoot,
            sessionId: `solo-${config.model}`,
            expectedPath: expectedPathFromTask(task),
          });
          if (proseFiles > 0) {
            wroteFileCount += proseFiles;
          }
        } catch {
          /* best-effort */
        }
      }
      // If the model never produced a usable closing message but tools ran,
      // synthesize a summary so the run still completes as `done`.
      if ((!draftContent || draftContent.trim().length === 0) && round > 0) {
        draftContent = lastContent || 'Task executed via tools.';
      } else if (round > 0) {
        draftContent = lastContent || draftContent;
      }

      // Post-loop completion fallback (runs for ALL file-writing tasks, even
      // when the model emitted zero tool calls). Small/free writers often
      // NARRATE file ops ("### ACTION: WRITE greeter.js" + code block) instead
      // of calling write_file. Parse that prose and execute it so the task
      // actually lands on disk; then gate the result on real files.
      if (wantsFiles && this.toolExecutor && this.workspaceRoot) {
        const proseSource = draftContent || lastContent;
        let realFiles = countSourceFiles(this.workspaceRoot);
        if (realFiles < 1 && proseSource) {
          try {
            const proseFiles = await executeProseActions(proseSource, {
              eventStream: this.eventStream,
              toolExecutor: this.toolExecutor,
              toolRegistry: this.toolRegistry,
              workspaceRoot: this.workspaceRoot,
              sessionId: `solo-${config.model}`,
              expectedPath: expectedPathFromTask(task),
            });
            for (let i = 0; i < proseFiles; i++) wroteFileCount++;
            realFiles = countSourceFiles(this.workspaceRoot);
          } catch {
            /* best-effort */
          }
        }
      }
    } catch (err) {
      return this.degraded(`draft call failed: ${String(err)}`, totalTokens, totalCostUsd, startTime);
    }

    if (!selfVerify) {
      return this.finalizeSolo(draftContent, totalTokens, totalCostUsd, startTime, 1, thought, wroteFileCount, wantsFiles);
    }

    // Budget check after draft
    if (this.isOverBudget(config, totalCostUsd)) {
      return this.degraded(`draft cost $${totalCostUsd.toFixed(4)} exceeded budget`, totalTokens, totalCostUsd, startTime, draftContent);
    }

    // ── Stage 2: Self-Verification ────────────────────────────────────
    let reviewContent: string;
    try {
      const res = await this.callPeer('reviewer', config.model, task, config, providerFactory, draftContent);
      reviewContent = sanitizeReviewerOutput(res.content);
      totalTokens += res.inputTokens + res.outputTokens;
      const cost = this.computeCost(config.model, res.inputTokens, res.outputTokens);
      totalCostUsd += cost;
      this.recordSpend(config.model, cost);
    } catch (err) {
      // If verification fails, return the draft as degraded
      return this.degraded(`verification call failed: ${String(err)}`, totalTokens, totalCostUsd, startTime, draftContent);
    }

    // ── Synthesis ─────────────────────────────────────────────────────
    // The reviewer may produce meta-analysis (verdict/findings) rather
    // than a user-facing answer. Pick whichever response is actually
    // useful to the user.
    const finalResponse = this.chooseBestResponse(draftContent, reviewContent);

    // Completion gate (also applied on the self-verify path): a task that
    // wanted files on disk must have actually written one. A model can
    // narrate success ("File written successfully") without ever calling
    // write_file, so we assert ground truth via wroteFileCount.
    const missingFiles = wantsFiles && wroteFileCount === 0;

    const analysis: Partial<SoloAnalysis> = {
      thought,
      finalResponse,
      consensus: [draftContent],
      conflicts: [],
      uniqueInsights: [reviewContent],
      blindSpots: [],
      confidence: missingFiles ? 0.1 : 0.9, // Higher confidence after self-correction
    };

    this.safeEmit({
      type: 'final_response',
      status: missingFiles ? 'needs_user' : 'done',
      cost: totalCostUsd,
      agentCount: config.eternalCoT ? 3 : 2,
      output: finalResponse,
    });

    return {
      output: finalResponse,
      analysis,
      totalTokens,
      totalCostUsd,
      durationMs: Date.now() - startTime,
      // Missing-file is a needs_user signal, not a degraded engine error.
      degraded: false,
      ...(missingFiles ? { degradationReason: 'task wanted files but none were written to disk' } : {}),
    };
  }

  // ── private helpers ───────────────────────────────────────────────

  private async callPeer(
    role: 'writer' | 'reviewer' | 'thinker',
    modelId: string,
    task: string,
    config: SoloConfig,
    providerFactory: SoloProviderFactory,
    draft?: string,
    thought?: string,
    tools?: Array<{ name: string; description: string; parameters: Record<string, unknown> }>,
  ): Promise<{ content: string; inputTokens: number; outputTokens: number; durationMs: number; toolCalls?: import('../types/agent.js').ToolCall[]; messages: Array<{ role: 'system' | 'user'; content: string }> }> {
    const start = Date.now();
    const provider = providerFactory(modelId);
    let prompt: string;

    switch (role) {
      case 'thinker':
        prompt = this.buildThinkPrompt(task, config.context);
        break;
      case 'writer':
        prompt = this.buildDraftPrompt(task, thought, config.isConversational, config.context);
        break;
      case 'reviewer':
        prompt = this.buildReviewPrompt(task, draft!, config.isConversational, config.context);
        break;
    }

    const messages: Array<{ role: 'system' | 'user'; content: string }> = [];
    if (config.systemPrompt) {
      messages.push({ role: 'system', content: config.systemPrompt });
    }
    messages.push({ role: 'user', content: prompt });

    const r = await withRetry(() => provider.complete(
      messages,
      { temperature: config.temperature, maxTokens: config.maxCompletionTokens, ...(tools ? { tools, toolChoice: 'auto' } : {}), ...(config.reasoning !== undefined ? { reasoning: config.reasoning } : {}) }
    ), { maxRetries: 2, baseDelayMs: 3000, maxDelayMs: 20000 });
    return {
      content: r.content,
      inputTokens: r.usage?.inputTokens ?? 0,
      outputTokens: r.usage?.outputTokens ?? 0,
      durationMs: Date.now() - start,
      toolCalls: r.toolCalls,
      messages,
    };
  }

  /**
   * Resolve tool definitions from the registry into the shape `provider.complete`
   * expects. Returns `[]` when no registry is available.
   */
  private listToolDefs(): Array<{ name: string; description: string; parameters: Record<string, unknown> }> {
    if (!this.toolRegistry) return [];
    const out: Array<{ name: string; description: string; parameters: Record<string, unknown> }> = [];
    for (const t of this.toolRegistry.getAll()) {
      let parameters: Record<string, unknown> = { type: 'object', properties: {} };
      try {
        parameters = zodToJsonSchema(t.parameters as any);
      } catch {
        // A malformed tool schema must not break the entire run; fall back
        // to an empty object schema so the model can still attempt the call.
      }
      out.push({ name: t.name, description: t.description, parameters });
    }
    return out;
  }

  /**
   * Feed tool results back to the writer for one follow-up turn. Mirrors the
   * orchestrator's `buildToolResultMessages` contract: an assistant message
   * carrying the tool_calls, followed by one `tool` message per call.
   */
  private async followUpWithToolResults(
    provider: import('../session-orchestrator.js').LLMProvider,
    config: SoloConfig,
    assistantContent: string,
    toolCalls: import('../types/agent.js').ToolCall[],
    toolResults: Array<{ toolName: string; args: Record<string, unknown>; result: import('../types/agent.js').ToolCallResult }>,
    wroteFileCount = 0,
  ): Promise<{ content: string; inputTokens: number; outputTokens: number; toolCalls?: import('../types/agent.js').ToolCall[] }> {
    const messages: Array<{
      role: 'system' | 'user' | 'assistant' | 'tool';
      content: string;
      toolCalls?: Array<{ id: string; name: string; arguments: string }>;
      toolResultId?: string;
    }> = [];
    if (config.systemPrompt) {
      messages.push({ role: 'system', content: config.systemPrompt });
    }
    messages.push({
      role: 'assistant',
      content: assistantContent,
      toolCalls: toolCalls.map((tc) => ({
        id: tc.id,
        name: tc.name,
        arguments: typeof tc.arguments === 'string' ? tc.arguments : JSON.stringify(tc.arguments),
      })),
    });
    for (const tr of toolResults) {
      messages.push({
        role: 'tool',
        content: JSON.stringify(tr.result.result),
        toolResultId: tr.result.toolCallId,
      });
    }
    // If the model has researched/read but not yet created any files, escalate
    // the instruction so small models actually transition to writing.
    const nudge = wroteFileCount === 0
      ? 'You have NOT created any files yet. The task requires you to CREATE files. Call write_file NOW for each file the task lists — do not summarize or explain, just write the files.'
      : 'Continue. Incorporate the tool results and finish the task.';
    messages.push({ role: 'user', content: nudge });

    const r = await provider.complete(messages, {
      temperature: config.temperature,
      maxTokens: config.maxCompletionTokens,
      ...(config.reasoning !== undefined ? { reasoning: config.reasoning } : {}),
    });
    return {
      content: r.content,
      inputTokens: r.usage?.inputTokens ?? 0,
      outputTokens: r.usage?.outputTokens ?? 0,
      toolCalls: r.toolCalls,
    };
  }

  /**
   * Last-resort harness nudge: when the model researched/summarized but never
   * wrote a single file on a task that clearly wants files, send one explicit
   * turn that demands write_file calls, then execute whatever it emits.
   */
  private async forceWriteTurn(
    provider: import('../session-orchestrator.js').LLMProvider,
    config: SoloConfig,
    lastContent: string,
    task: string,
  ): Promise<{ content: string; inputTokens: number; outputTokens: number; toolCalls?: import('../types/agent.js').ToolCall[] }> {
    const messages: Array<{ role: 'system' | 'user'; content: string }> = [];
    if (config.systemPrompt) {
      messages.push({ role: 'system', content: config.systemPrompt });
    }
    messages.push({
      role: 'user',
      content:
        `Your previous response did not create any files. The task REQUIRES you to create files on disk. ` +
        `Re-read the task and immediately call write_file for EVERY file it lists, using the exact relative paths. ` +
        `Do not describe or summarize — produce the tool calls now.\n\nTASK: ${task}\n\nPREVIOUS OUTPUT (for reference, do not copy):\n${lastContent.slice(0, 2000)}`,
    });
    const r = await provider.complete(messages, {
      temperature: config.temperature,
      maxTokens: config.maxCompletionTokens,
      tools: this.listToolDefs(),
      ...(config.reasoning !== undefined ? { reasoning: config.reasoning } : {}),
    });
    return {
      content: r.content,
      inputTokens: r.usage?.inputTokens ?? 0,
      outputTokens: r.usage?.outputTokens ?? 0,
      toolCalls: r.toolCalls,
    };
  }

  private buildThinkPrompt(task: string, context?: string): string {
    const contextBlock = context ? `\n\n[!] PROJECT CONTEXT [!]\n${context}` : '';
    return `You are a strategic thinker. Analyze the following task and plan your approach. Identify potential pitfalls and best practices. Do not provide the final answer yet, just your reasoning process.\n\nTASK: ${task}${contextBlock}\n\nTHOUGHT:`;
  }

  private buildDraftPrompt(task: string, thought?: string, isConversational?: boolean, context?: string): string {
    const contextBlock = context ? `\n\n[!] PROJECT CONTEXT [!]\n${context}` : '';
    if (TaskRouter.isConversationalTask(task) || isConversational) {
      return `You are a helpful assistant. Answer the following question directly and thoroughly.\n` +
        `Do NOT produce code, file changes, or technical analysis unless specifically asked.\n` +
        `Provide a clear, concise, factual answer based on what you know or can observe.\n` +
        `If the question asks about a project or codebase, look at the files and describe what you find.\n` +
        `If the message contains typos or is casually written, infer the user's intent and answer accordingly.\n` +
        `Never say "I didn't understand" — give your best answer based on what you can infer.\n\n` +
        `TASK: ${task}${contextBlock}\n\nANSWER:`;
    }
    const thoughtPrefix = thought ? `STRATEGIC PLAN:\n${thought}\n\n` : '';
    return `You are the writer. Provide a complete answer to the following task. ${thought ? 'Follow the strategic plan provided.' : 'Be specific and concrete.'} ${PLAN_RESPONSE_GUIDANCE}\n\nCRITICAL — NO HALLUCINATED FILE PATHS: Claims about existing source files require read_file or directory evidence. Proposed new files need not exist; label them as proposed rather than claiming they were inspected or created. Do NOT invent existing file paths from dependency names or guesses.\n\n${thoughtPrefix}TASK: ${task}${contextBlock}\n\nANSWER:`;
  }

  private buildReviewPrompt(task: string, draft: string, isConversational?: boolean, context?: string): string {
    const contextBlock = context ? `\n\n[!] PROJECT CONTEXT [!]\n${context}` : '';
    if (TaskRouter.isConversationalTask(task) || isConversational) {
      return `[!] CONVERSATIONAL REVIEW [!]\n` +
        `This is a conversational/general question, NOT a code task.\n` +
        `Do NOT apply code-review criteria.\n` +
        `Evaluate ONLY: factual accuracy, completeness, and clarity.\n` +
        `Default to PASS unless the answer is factually incorrect.\n\n` +
        `IMPORTANT: If the draft is accurate and complete, return it as-is or with minor improvements.\n` +
        `Do NOT produce a JSON verdict with findings. Instead, provide an improved version of the answer.\n\n` +
        `TASK: ${task}${contextBlock}\n\nDRAFT:\n${draft}\n\nIMPROVED ANSWER:`;
    }
    return `You are the reviewer. Read the following draft answer to the task and identify any issues, hallucinations, or missing parts. Provide an improved version of the answer. ${PLAN_RESPONSE_GUIDANCE}\n\n` +
      `IMPORTANT: Do NOT produce a JSON verdict with findings. Instead, provide an improved version of the answer.\n` +
      `If the draft is correct, return it with minor improvements. Only flag issues if the answer is factually wrong or incomplete.\n\n` +
      `TASK: ${task}${contextBlock}\n\nDRAFT:\n${draft}\n\nIMPROVED ANSWER:`;
  }

  private finalizeSolo(
    output: string,
    totalTokens: number,
    totalCostUsd: number,
    startTime: number,
    agentCount: number,
    thought: string = '',
    filesWritten = 0,
    wantsFiles = false,
  ): SoloResult {
    // Completion gate: a task that wanted files on disk must actually have
    // written at least one, or we report needs_user instead of a false `done`.
    const missingFiles = wantsFiles && filesWritten === 0;
    const analysis: Partial<SoloAnalysis> = {
      thought,
      finalResponse: output,
      consensus: [],
      conflicts: [],
      uniqueInsights: [],
      blindSpots: [],
      confidence: missingFiles ? 0.1 : 0.8,
    };
    this.safeEmit({
      type: 'final_response',
      status: missingFiles ? 'needs_user' : 'done',
      cost: totalCostUsd,
      agentCount,
      output,
    });
    return {
      output,
      analysis,
      totalTokens,
      totalCostUsd,
      durationMs: Date.now() - startTime,
      // A file-writing task that produced no file is a `needs_user` signal
      // (the model narrated instead of writing), NOT a degraded engine error.
      // We keep confidence low so the orchestrator maps it to `needs_user`
      // rather than the `degraded → error` branch.
      degraded: false,
      ...(missingFiles ? { degradationReason: 'task wanted files but none were written to disk' } : {}),
    };
  }

  private computeCost(modelId: string, inputTokens: number, outputTokens: number): number {
    const entry = this.lookupModel(modelId);
    if (!entry) return 0;
    return (inputTokens / 1_000_000) * entry.pricing.inputPerMillion + (outputTokens / 1_000_000) * entry.pricing.outputPerMillion;
  }

  private lookupModel(modelId: string): ModelEntry | null {
    const reg = this.registry as unknown as { get?: (id: string) => ModelEntry | undefined; models?: ModelEntry[] };
    if (typeof reg.get === 'function') return reg.get(modelId) ?? null;
    if (Array.isArray(reg.models)) return reg.models.find((m) => m.id === modelId) ?? null;
    return null;
  }

  private recordSpend(modelId: string, costUsd: number): void {
    if (this.costTracker && costUsd > 0) this.costTracker.recordSpend(modelId, costUsd);
  }

  private isOverBudget(config: SoloConfig, currentCost: number): boolean {
    return config.budgetUsd !== undefined && config.budgetUsd > 0 && currentCost > config.budgetUsd;
  }

  private safeEmit(event: unknown): void {
    try { this.eventStream.append(event as Parameters<EventStream['append']>[0]); } catch { /* schema mismatch — ignore */ }
  }

  /**
   * Pick the response most useful to the user. The reviewer may produce
   * meta-analysis ("Reviewer verdict: PASS") rather than an actual
   * answer. In that case, fall back to the writer's draft.
   */
  private chooseBestResponse(draft: string, review: string): string {
    if (!review || review.trim().length === 0) return draft;
    if (!draft || draft.trim().length === 0) return review;

    const reviewLower = review.trim().toLowerCase();

    // Check if the reviewer produced meta-analysis instead of an actual answer
    const isMetaAnalysis =
      reviewLower.startsWith('reviewer verdict') ||
      reviewLower.startsWith('verdict:') ||
      reviewLower.startsWith('findings:') ||
      reviewLower.startsWith('review findings:') ||
      reviewLower.startsWith('- [high]') ||
      reviewLower.startsWith('- [med]') ||
      reviewLower.startsWith('- [low]') ||
      reviewLower.startsWith('review:') ||
      reviewLower.startsWith('issues found') ||
      reviewLower.startsWith('the answer') ||
      reviewLower.startsWith('the draft') ||
      reviewLower.startsWith('overall assessment') ||
      reviewLower.startsWith('quality assessment') ||
      // Pattern: starts with a bullet point about severity
      /^[-*]\s*\[?(high|med|low|critical)\]?/i.test(reviewLower) ||
      // Pattern: contains structured findings format
      /severity:\s*(high|med|low)/i.test(review) ||
      // Pattern: starts with a verdict-like statement
      /^(pass|fail|needs?\s*revision)/i.test(reviewLower);

    if (isMetaAnalysis && draft.trim().length > 20) return draft;

    if (isMetaAnalysis && draft.trim().length <= 20) {
      return draft.trim().length > 0 ? draft : '';
    }

    return review;
  }

  /**
   * Build a plain-text summary from tool results when the model's closing
   * turn fails or returns nothing. Keeps a tool-driven run useful even on
   * small/finicky models that can't produce a coherent closing message.
   */
  private summarizeToolResults(
    toolResults: Array<{ toolName: string; args: Record<string, unknown>; result: import('../types/agent.js').ToolCallResult }>,
  ): string {
    const lines: string[] = [];
    for (const tr of toolResults) {
      const inner = tr.result.result;
      const ok = inner.success;
      const detail = ok
        ? JSON.stringify(inner.data ?? {})
        : (inner.error ?? 'failed');
      lines.push(`- ${tr.toolName}: ${ok ? 'ok' : 'failed'} — ${detail}`);
    }
    return `Completed ${toolResults.length} tool call(s):\n${lines.join('\n')}`;
  }

  private degraded(
    reason: string,
    totalTokens: number,
    totalCostUsd: number,
    startTime: number,
    output = ''
  ): SoloResult {
    this.safeEmit({ type: 'final_response', status: 'needs_user', cost: totalCostUsd, agentCount: 1, output });
    return {
      output,
      analysis: { finalResponse: output },
      totalTokens,
      totalCostUsd,
      durationMs: Date.now() - startTime,
      degraded: true,
      degradationReason: reason,
    };
  }
}

