# Spec: runnable Go file-action worker CLI

## Goal
Create ONLY cmd/mote-worker/main.go using existing mote/internal/agent APIs. Go standard library, below200lines, no other edits. A single complete write_file is the coding response and ends generation. No read/list coding tools; all dependency signatures are supplied below.

## Context
- Module import path mote/internal/agent. Existing agent.LoadManifest(string)(agent.Manifest,error); Manifest has Models []ModelConfig. agent.NewOpenAIProvider(ModelConfig,*http.Client,func(string)(string,bool))(*OpenAIProvider,error); it validates setup without reading credential until actual completion. agent.Run(context.Context,Manifest,string,CompletionProvider,func(Event)error)error. agent.Event carries JSON type/data tags; Run handles real HTTP decisions/actions/events, bounds and errors. Do not redefine any of these or delegate to original MOTE. No original source/SDK, new dependencies, shell/process capabilities, other edits or candidate-authored tests.
- CLI exactly mote-worker [--jsonl] MANIFEST TASK. Optional --jsonl only first, then exactly2args; task must be nonblank. --help/-h and --version alone return0 with bounded honest text identifying a JSON-manifest/file-only bounded Go worker, NOT full MOTE parity. Invalid args/unsupported flags/config return2 BEFORE any JSON event or provider call, stderr constant generic <=200bytes. No echo of manifest/task/raw errors/credentials. Non-jsonl mode may emit the same JSONL event stream; document behavior in help.
- Implement package main with main() calling a small run(args []string, stdout,stderr io.Writer) int helper then os.Exit. run performs LoadManifest and provider construction with nil injected client/lookup, so host AuthEnv is looked up only inside real HTTP provider calls. Never print or copy credentials. Use signal.NotifyContext(context.Background(),os.Interrupt) for cooperative process cancellation and defer cancellation. Do not chdir or change environment.
- Sink encodes exactly one complete JSON object per line with json.Encoder to stdout. Call agent.Run with real provider and sink. Return0 ONLY for nil Run result,1 for runtime/provider/action/context/sink failure. Run already emits bounded Error on ordinary runtime failure; optional stderr summary must be generic, never raw err.Error(). Invalid setup has ZERO stdout events. Missing runtime credential is a runtime failure, not fabricated success.
- Existing supported subset rejects active shell/decision/output_file configs, YAML, fallback and unknown capabilities; do not silently accept unsupported work. No processes launched by Go worker tools. This CLI exposes the actual newly implemented runtime, separate from the preserved legacy offline CLI. All baseline source/evidence/tests must remain unchanged.

## Acceptance Criteria
- [ ] Built Go worker passes independent actual loopback read/write/complete, UTF8/nested bytes, grant/path/budget/provider/config negative controls with honest JSONL/exit states; cumulative Go tests/vet/build and29 legacy exact CLI comparisons remain passing.

## Out of Scope
Full YAML/CLI prose/event equivalence, shell/git/custom/decision, original binary wrapping, test changes, external inference in tests, deployment and publication.
