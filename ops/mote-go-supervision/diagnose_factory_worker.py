"""Deterministic Factory startup diagnostic; never constructs a model agent."""
from pathlib import Path
import json
import os
import sys
import traceback
if '--early-sdk' in sys.argv:
    sys.path.insert(0,'C:/Users/pc/AppData/Local/hermes/hermes-agent')
    os.environ.update(HERMES_SAFE_MODE='1',HERMES_IGNORE_USER_CONFIG='1')
    import run_agent
report=Path(sys.argv[1])
record={'diagnostic_only':True,'model_requests':0,'stage':'stdin'}
try:
    request=json.load(sys.stdin)
    record.update(stage='sdk-import',request_received=True,python=sys.executable,
        profile_home=os.environ.get('HERMES_HOME'),pythonpath_present=bool(os.environ.get('PYTHONPATH')))
    report.write_text(json.dumps(record,indent=2))
    print(json.dumps({'type':'started','worker_id':'diagnostic-no-model','model':'none'}),flush=True)
    sys.path.insert(0,'C:/Users/pc/AppData/Local/hermes/hermes-agent')
    os.environ.update(HERMES_SAFE_MODE='1',HERMES_IGNORE_USER_CONFIG='1')
    from run_agent import AIAgent
    from agent.inline_tool_executors import INLINE_TOOL_EXECUTORS
    record.update(stage='complete',imported=True)
    (Path(request['workspace'])/'.operator-import.txt').write_text('SDK import complete; zero model requests\n')
except BaseException as e:
    record.update(imported=False,error_type=type(e).__name__,module=getattr(e,'name',None),
        frames=[{'file':x.filename,'line':x.lineno,'function':x.name} for x in traceback.extract_tb(e.__traceback__)])
finally:
    report.write_text(json.dumps(record,indent=2))
    print(json.dumps({'type':'finished','exit_code':0 if record.get('imported') else 1}),flush=True)
