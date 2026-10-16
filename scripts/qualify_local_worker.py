"""Qualify explicitly ordered local Ollama candidates through real Factory checks.

The selected recipe is a bounded coding baseline, not universal worker readiness.
No receipt cache is trusted and no model is downloaded or started by this command.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
WORKERS = ROOT / 'examples/workers'
sys.path.insert(0, str(WORKERS))
from ollama_local import LocalOllama, endpoint_url
from verify_model_run import acceptance_pass


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def inputs_match(frozen):
    try:
        return all(sha(path) == digest for path, digest in frozen.items())
    except OSError:
        return False


def qualify(cli, output, endpoint, models, allow_execution, inference_source='unverified-local-service'):
    if not allow_execution:
        raise ValueError('Explicit --allow-execution is required for host-trusted generated code')
    if inference_source not in ('unverified-local-service', 'scripted-fixture'):
        raise ValueError('Unsupported inference provenance declaration')
    endpoint = endpoint_url(endpoint)
    if (not models or len(models) > 8 or len(set(models)) != len(models)
            or any(not isinstance(model, str) or not model or len(model) > 256 for model in models)):
        raise ValueError('Supply 1..8 unique explicit model IDs in preference order')
    cli = Path(cli).resolve(strict=True)
    if not cli.is_file():
        raise ValueError('Factory CLI must be an existing native executable')
    if sys.platform == 'win32' and cli.suffix.lower() != '.exe':
        raise ValueError('Select a native Factory .exe, not a shell launcher')
    root = Path(output).resolve()
    root.mkdir(parents=True, exist_ok=False)
    harness = ROOT / 'scripts/verify_model_run.py'
    sources = [cli, Path(sys.executable), Path(__file__), harness,
               ROOT / 'scripts/verify_local_api.py',
               WORKERS / 'ollama_local.py', WORKERS / 'ollama_worker.py']
    frozen = {str(path): sha(path) for path in sources}
    receipt = {'schema_version': 1, 'scope': 'trusted_local_slug_coding_v1',
               'endpoint': endpoint, 'candidate_order': models,
               'status': 'running', 'selected': None, 'attempts': [],
               'source_before': frozen, 'offline_attested': False}
    receipt.update(inference_source=inference_source, inference_attested=False)
    receipt_path = root / 'qualification.json'
    receipt_path.write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    client = LocalOllama(endpoint, timeout=5)
    for index, model in enumerate(models):
        if not inputs_match(frozen):
            break
        attempt = {'model': model, 'status': 'failed'}
        receipt['attempts'].append(attempt)
        try:
            identity = client.identity(model)
            attempt.update(identity)
            command = [sys.executable, str(harness), '--cli', str(cli),
                       '--output', str(root / f'candidate-{index + 1}'),
                       '--model', model, '--adapter', 'ollama', '--endpoint', endpoint,
                       '--expected-digest', identity['digest'], '--inference-source', inference_source]
            with (root / f'candidate-{index + 1}.log').open('xb') as log:
                result = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT,
                                        cwd=ROOT, timeout=1100)
            report_path = root / f'candidate-{index + 1}/report.json'
            attempt['report'] = str(report_path)
            if result.returncode == 75:
                raise subprocess.TimeoutExpired(command, 1000)
            if result.returncode != 0 or not report_path.is_file():
                raise ValueError('Independent Factory coding acceptance failed')
            report = json.loads(report_path.read_text(encoding='utf-8'))
            if (report.get('model') != model or report.get('adapter') != 'ollama'
                    or report.get('inference_source') != inference_source
                    or report.get('inference_attested') is not False
                    or not acceptance_pass(report)):
                raise ValueError('Independent acceptance receipt is invalid')
            client.identity(model, identity['digest'])
            if not inputs_match(frozen):
                raise ValueError('Qualification inputs changed')
            attempt.update(status='passed', report_sha256=sha(report_path))
            receipt['selected'] = {
                **identity, 'worker_program': sys.executable,
                'worker_args': [str(WORKERS / 'ollama_worker.py'),
                                '--endpoint', endpoint, '--model', model,
                                '--expected-digest', identity['digest'], '--file', 'slug.py'],
                'qualification_scope': receipt['scope']}
            receipt['selected'].update(inference_source=inference_source, inference_attested=False)
        except subprocess.TimeoutExpired:
            attempt.update(status='uncertain', failure='TimeoutExpired')
            receipt['requires_inspection'] = True
            receipt_path.write_text(json.dumps(receipt, indent=2), encoding='utf-8')
            break
        except Exception as error:
            # Never print provider bodies, prompts, model code or credentials.
            attempt['failure'] = type(error).__name__
        receipt_path.write_text(json.dumps(receipt, indent=2), encoding='utf-8')
        if receipt['selected'] is not None:
            break
    receipt['source_unchanged'] = inputs_match(frozen)
    if not receipt['source_unchanged']:
        receipt['selected'] = None
    receipt['status'] = 'qualified' if receipt['selected'] is not None else 'blocked'
    receipt_path.write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--endpoint', required=True)
    parser.add_argument('--model', required=True, action='append', dest='models')
    parser.add_argument('--allow-execution', action='store_true')
    parser.add_argument('--inference-source', choices=['unverified-local-service', 'scripted-fixture'],
                        default='unverified-local-service', help='Operator-declared provenance, not attestation')
    args = parser.parse_args()
    receipt = qualify(args.cli, args.output, args.endpoint, args.models, args.allow_execution,
                      args.inference_source)
    print(json.dumps(receipt, indent=2))
    return 0 if receipt['status'] == 'qualified' else 1


if __name__ == '__main__':
    raise SystemExit(main())
