"""Own the complete publication controller and its preflight descendants."""
from pathlib import Path
import os
import sys

O=Path('C:/Users/pc/Documents/projects/ghost-autonomy')
sys.path.insert(0,str(O/'scripts'))
from task_app_grader.owned_process import OwnedProcess

allowed={'PATH','PATHEXT','SYSTEMROOT','WINDIR','COMSPEC','HOME','USERPROFILE','APPDATA','LOCALAPPDATA','PROCESSOR_ARCHITECTURE','NUMBER_OF_PROCESSORS'}
env={k:v for k,v in os.environ.items() if k.upper() in allowed}
scratch='C:/Users/pc/AppData/Local/hermes/profiles/charlie/cache/scratch'
env.update(TEMP=scratch,TMP=scratch,TMPDIR=scratch,PYTHONDONTWRITEBYTECODE='1')
command=[sys.executable,'-B',str(Path(__file__).parent/'run_publication.py'),*sys.argv[1:]]
owner=OwnedProcess(command,Path(__file__).parent,stdout=sys.stdout.buffer,stderr=sys.stderr.buffer,env=env)
try:code=owner.process.wait(timeout=2400)
finally:cleanup=owner.stop()
if cleanup['owned_tree_stopped'] is not True:raise RuntimeError('Publication controller lifetime uncertain; no retry')
raise SystemExit(code)
