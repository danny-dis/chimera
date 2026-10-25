"""Import-only reproduction: no agent construction or model request."""
from pathlib import Path
import json
import os
import sys
import traceback
sys.path.insert(0,'C:/Users/pc/AppData/Local/hermes/hermes-agent')
os.environ.update(HERMES_SAFE_MODE='1',HERMES_IGNORE_USER_CONFIG='1')
result={'stage':'import-only','model_requests':0}
try:
    from run_agent import AIAgent
    from agent.inline_tool_executors import INLINE_TOOL_EXECUTORS
    result['imported']=True
except BaseException as e:
    result.update(imported=False,error_type=type(e).__name__,module=getattr(e,'name',None),
        frames=[{'file':x.filename,'line':x.lineno,'function':x.name} for x in traceback.extract_tb(e.__traceback__)])
Path(sys.argv[1]).write_text(json.dumps(result,indent=2))
print(json.dumps(result))
