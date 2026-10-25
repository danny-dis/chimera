"""Fresh Factory workflow using the approved configured worker route."""
from pathlib import Path
import json
import sys
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root))
source=(root/'prepare_app.py').read_text()
changes={
    "gen=ROOT/'product10'":"gen=ROOT/'product12'",
    "'workflow_worker.py','worker_budget.py']":"'workflow_worker.py','worker_budget.py','factory_hermes_worker.py','hermes_coder.py','hermes_scope.py']",
    "str(operator/'workflow_worker.py')":"str(operator/'factory_hermes_worker.py')",
    "pins={str(p.relative_to(control))":"shutil.copyfile(ROOT/'codex-diagnostic/evidence/receipt.json',control/'configured-probe.json')\n    pins={str(p.relative_to(control))",
}
for old,new in changes.items():
    assert source.count(old)==1,old
    source=source.replace(old,new)
source=source.replace('from prepare import ROOT, OLD, CLI, PY','from prepare import ROOT, OLD, CLI, PY\nimport sys\nPY=sys.executable')
compile(source,str(root/'prepare_app.py'),'exec')
exec(compile(source,str(root/'prepare_app.py'),'exec'),{'__name__':'__main__','__file__':str(root/'prepare_app.py')})
