"""Factory's configured Codex OAuth coder; no new service or account."""
from pathlib import Path
import argparse
import json
import os
import sys
import time
sys.path.insert(0, str(Path(__file__).resolve().parent))
from hermes_scope import FileScope


def completion_ok(result, records):
    return (result.get('completed') is True and
        not any(result.get(k) for k in ['failed','interrupted','partial']) and
        any(x['outcome'] == 'written' for x in records))


def run_coder(workspace, owned, prompt, output, seconds=240, extra_reads=()):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    record = {'harness': 'Hermes AIAgent SDK', 'provider': 'openai-codex',
              'model': 'gpt-6.1-sol', 'passed': False, 'tokens': None,
              'state': 'initializing', 'started_at_unix': time.time()}
    (output/'receipt.json').write_text(json.dumps(record, indent=2))
    os.environ.update(HERMES_SAFE_MODE='1', HERMES_IGNORE_USER_CONFIG='1')
    sys.path.insert(0, 'C:/Users/pc/AppData/Local/hermes/hermes-agent')
    from run_agent import AIAgent
    import model_tools
    import run_agent
    from agent.inline_tool_executors import INLINE_TOOL_EXECUTORS
    scope = FileScope(workspace, owned, extra_reads)
    model_tools.get_tool_definitions = lambda *a, **kw: scope.schemas()
    model_tools.handle_function_call = scope.execute
    run_agent.handle_function_call = scope.execute
    INLINE_TOOL_EXECUTORS.clear()
    agent = None
    try:
        agent = AIAgent(provider='openai-codex', model='gpt-6.1-sol',
            enabled_toolsets=['file'], quiet_mode=True, max_iterations=10,
            max_tokens=12288, reasoning_config={'enabled': True, 'effort': 'low'},
            skip_context_files=True, skip_memory=True, skip_background_review=True,
            load_soul_identity=False, fallback_model={}, run_budget_seconds=seconds,
            cwd=str(workspace), save_trajectories=False)
        agent.tools = scope.schemas()
        agent.valid_tool_names = {'read_file', 'write_file'}
        agent._memory_manager = None
        if agent.provider != 'openai-codex' or agent.model != 'gpt-6.1-sol' or agent._fallback_chain:
            raise RuntimeError('Unapproved configured route')
        record['api_mode'] = agent.api_mode
        if 'app_server' in str(agent.api_mode) or 'acp' in str(agent.api_mode):
            raise RuntimeError('Unapproved native tool runtime')
        system = ('You are the actual coding worker dispatched by Ghost Factory. '
            'Implement the provided contract using real read_file/write_file FUNCTION CALLS. '
            'You may write ONLY '+owned+'. You may read only relative Go source files or go.mod '
            'inside this workspace. No external/original MOTE or SDK source, credentials, '
            'shell, Git, network tools, evaluators or project-rule changes. '
            'Never return JSON action text or a prose-only implementation. '
            'Do not claim tests: an independent controller tests after exact-source review. '
            'Write complete source, then finish with a brief factual response.')
        result = agent.run_conversation(user_message=prompt, system_message=system)
        record['result_keys'] = sorted(result)
        record['final_response'] = str(result.get('final_response', ''))[:2000]
        record['completion'] = {k: result.get(k) for k in ['completed','failed','interrupted','partial','turn_exit_reason','provider','model','served_model']}
        record['passed'] = (completion_ok(result, scope.records) and
            agent.provider == 'openai-codex' and agent.model == 'gpt-6.1-sol' and not agent._fallback_chain)
    except Exception as error:
        record.update(error_type=type(error).__name__)
    finally:
        record['tool_calls'] = scope.records
        if agent is not None:
            record.update(tokens=agent.session_total_tokens,
                requests=agent.session_api_calls,
                prompt_tokens=agent.session_prompt_tokens,
                completion_tokens=agent.session_completion_tokens,
                effective_provider=agent.provider, effective_model=agent.model)
            agent.close()
            record['sdk_closed'] = True
        record['state'] = 'completed' if record['passed'] else 'failed'
        record['finished_at_unix'] = time.time()
        (output/'receipt.json').write_text(json.dumps(record, indent=2))
    return record


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--workspace', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    workspace = args.workspace.resolve()
    workspace.mkdir(parents=True, exist_ok=False)
    source = b'Factory configured-worker read/write qualification\n'
    (workspace/'input.txt').write_bytes(source)
    result = run_coder(workspace, 'output.txt',
        'Read input.txt with read_file, then write output.txt with EXACTLY the same bytes, '
        'including the newline. This is a read/write qualification, not a Go task. '
        'You are explicitly permitted to read input.txt for this probe.', args.output,
        seconds=90, extra_reads=['input.txt'])
    result['exact_output'] = (workspace/'output.txt').is_file() and (workspace/'output.txt').read_bytes() == source
    result['qualified'] = result['passed'] and result['exact_output'] and any(x['outcome']=='read' for x in result['tool_calls'])
    (args.output/'qualification.json').write_text(json.dumps(result, indent=2))
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result['qualified'] else 1)
