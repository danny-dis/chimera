"""No-model reproduction of late SDK bootstrap after consuming worker stdin."""
import json
import sys
sys.path.insert(0,'C:/Users/pc/AppData/Local/hermes/hermes-agent')
request=json.load(sys.stdin)
print('REQUEST_CONSUMED',flush=True)
from run_agent import AIAgent
print('SDK_IMPORTED_WITH_REQUEST',flush=True)
