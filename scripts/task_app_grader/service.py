"""Live task-app protocol adapter with owned process lifetime and bounded logs."""
import os
import queue
import subprocess
import threading
from urllib.parse import urlsplit
from .evidence import new_json
from .owned_process import OwnedProcess
from .protocol import Failure, endpoint, require

ENVIRONMENT = {'PATH', 'SystemRoot', 'SYSTEMROOT', 'WINDIR', 'COMSPEC', 'PATHEXT',
               'SYSTEMDRIVE', 'TEMP', 'TMP', 'TMPDIR', 'USERPROFILE', 'HOME'}


class Server:
    def __init__(self, app, python, db, output, *, port=0, endpoint_parser=endpoint):
        if type(port) is not int or not 0 <= port <= 65535 or not callable(endpoint_parser):
            raise Failure('service-configuration', 'integer port 0..65535 and callable endpoint parser required',
                          'infrastructure_failure')
        self.app, self.python, self.db, self.output = app, python, db, output
        self.port, self.endpoint_parser = port, endpoint_parser
        self.owner = None
        self.threads = []
        self.first = queue.Queue(maxsize=1)
        self.overflow = threading.Event()
        self.reader_errors = []

    def drain(self, pipe, name, first=False):
        try:
            with (self.output / (name + '.bin')).open('xb') as log:
                used = 0
                if first:
                    line = pipe.readline(1025)
                    self.first.put(line)
                    log.write(line)
                    used += len(line)
                while True:
                    data = pipe.read1(4096)
                    if not data:
                        break
                    remaining = max(0, 262144 - used)
                    log.write(data[:remaining])
                    used += len(data)
                    if used > 262144:
                        self.overflow.set()
                log.flush()
                os.fsync(log.fileno())
        except Exception as error:
            self.reader_errors.append(type(error).__name__)
            if first and self.first.empty():
                self.first.put(b'')

    def __enter__(self):
        self.output.mkdir(exist_ok=False)
        command = [str(self.python), '-S', '-E', '-B', str(self.app / 'server.py'), '--port', str(self.port), '--db', str(self.db)]
        new_json(self.output / 'intent.json', {'command': command, 'scope': 'owned-process-lifetime-not-hostile-code-isolation'})
        try:
            self.owner = OwnedProcess(command, cwd=self.app, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                      env={key: value for key, value in os.environ.items() if key in ENVIRONMENT})
            for pipe, name, first in [(self.owner.process.stdout, 'stdout', True), (self.owner.process.stderr, 'stderr', False)]:
                thread = threading.Thread(target=self.drain, args=(pipe, name, first), daemon=True)
                thread.start()
                self.threads.append(thread)
            try:
                line = self.first.get(timeout=12)
            except queue.Empty as error:
                raise Failure('startup-timeout', 'no bound-port announcement', 'infrastructure_failure') from error
            require(line.endswith(b'\n') and len(line) <= 1024, 'startup-protocol', 'bounded complete startup line required')
            base_url = self.endpoint_parser(line)
            require(not self.port or urlsplit(base_url).port == self.port,
                    'startup-protocol', 'announced port differs from requested port')
            return base_url
        except BaseException:
            self.__exit__(None, None, None)
            raise

    def __exit__(self, *unused):
        result = None
        try:
            if self.owner:
                result = self.owner.stop(timeout=8)
        except Exception as error:
            raise Failure('process-cleanup', type(error).__name__, 'unknown') from error
        finally:
            for thread in self.threads:
                thread.join(timeout=3)
        if any(thread.is_alive() for thread in self.threads):
            raise Failure('process-cleanup', 'server log pipes did not close', 'unknown')
        if self.owner:
            self.owner.process.stdout.close()
            self.owner.process.stderr.close()
        new_json(self.output / 'lifecycle.json', {'owned_process_result': result,
                 'log_pipes_complete': True, 'output_limit_exceeded': self.overflow.is_set(), 'reader_errors': self.reader_errors})
        if self.overflow.is_set() or self.reader_errors:
            raise Failure('process-output', 'bounded server output failed', 'infrastructure_failure')
