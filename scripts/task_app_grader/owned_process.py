"""Owned OS process lifetime, not a filesystem/egress or hostile-code sandbox.

Callers must drain stdout/stderr pipes. POSIX ownership covers the original
session's process group, not descendants that deliberately escape that group.
"""
import ctypes
import math
import os
from pathlib import Path
import signal
import subprocess
import threading
import time


class _WindowsJob:
    def __init__(self):
        from ctypes import wintypes as w

        class BasicLimits(ctypes.Structure):
            _fields_ = [('ProcessTime', ctypes.c_int64), ('JobTime', ctypes.c_int64),
                        ('LimitFlags', w.DWORD), ('MinWorkingSet', ctypes.c_size_t),
                        ('MaxWorkingSet', ctypes.c_size_t), ('ActiveLimit', w.DWORD),
                        ('Affinity', ctypes.c_size_t), ('Priority', w.DWORD),
                        ('Scheduling', w.DWORD)]

        class IO(ctypes.Structure):
            _fields_ = [(name, ctypes.c_uint64) for name in
                        ('ReadOps', 'WriteOps', 'OtherOps', 'ReadBytes',
                         'WriteBytes', 'OtherBytes')]

        class ExtendedLimits(ctypes.Structure):
            _fields_ = [('Basic', BasicLimits), ('IO', IO),
                        ('ProcessMemory', ctypes.c_size_t),
                        ('JobMemory', ctypes.c_size_t),
                        ('PeakProcessMemory', ctypes.c_size_t),
                        ('PeakJobMemory', ctypes.c_size_t)]

        class Accounting(ctypes.Structure):
            _fields_ = [(name, ctypes.c_int64) for name in
                        ('UserTime', 'KernelTime', 'PeriodUser', 'PeriodKernel')]
            _fields_ += [(name, w.DWORD) for name in
                         ('PageFaults', 'TotalProcesses', 'ActiveProcesses',
                          'TerminatedProcesses')]

        self.accounting_type = Accounting
        self.kernel = ctypes.WinDLL('kernel32', use_last_error=True)
        signatures = {
            'CreateJobObjectW': ([ctypes.c_void_p, w.LPCWSTR], w.HANDLE),
            'SetInformationJobObject': ([w.HANDLE, ctypes.c_int, ctypes.c_void_p, w.DWORD], w.BOOL),
            'AssignProcessToJobObject': ([w.HANDLE, w.HANDLE], w.BOOL),
            'TerminateJobObject': ([w.HANDLE, w.UINT], w.BOOL),
            'QueryInformationJobObject': ([w.HANDLE, ctypes.c_int, ctypes.c_void_p,
                                            w.DWORD, ctypes.c_void_p], w.BOOL),
            'CloseHandle': ([w.HANDLE], w.BOOL),
        }
        for name, (args, result) in signatures.items():
            fn = getattr(self.kernel, name)
            fn.argtypes, fn.restype = args, result
        self.handle = self.kernel.CreateJobObjectW(None, None)
        if not self.handle:
            raise ctypes.WinError(ctypes.get_last_error())
        limits = ExtendedLimits()
        limits.Basic.LimitFlags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        try:
            self._check(self.kernel.SetInformationJobObject(
                self.handle, 9, ctypes.byref(limits), ctypes.sizeof(limits)))
        except BaseException:
            self.close()
            raise

    @staticmethod
    def _check(ok):
        if not ok:
            raise ctypes.WinError(ctypes.get_last_error())

    def assign(self, process):
        self._check(self.kernel.AssignProcessToJobObject(self.handle, int(process._handle)))

    def terminate(self):
        self._check(self.kernel.TerminateJobObject(self.handle, 1))

    def wait_empty(self, deadline):
        while True:
            accounting = self.accounting_type()
            self._check(self.kernel.QueryInformationJobObject(
                self.handle, 1, ctypes.byref(accounting), ctypes.sizeof(accounting), None))
            if accounting.ActiveProcesses == 0:
                return
            if time.monotonic() >= deadline:
                raise RuntimeError('Owned job still has active processes')
            time.sleep(min(0.02, max(0, deadline - time.monotonic())))

    def close(self):
        if self.handle:
            self._check(self.kernel.CloseHandle(self.handle))
            self.handle = None


class OwnedProcess:
    """Launch only after reserving ownership; stop verifies owned OS lifetime.

    On Windows the root is suspended until assigned to a kill-on-close job.
    Keep this adapter alive until stop(); callers own pipe draining/closure.
    """

    def __init__(self, command: list[str], cwd: Path,
                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, *, env=None):
        self._lock = threading.Lock()
        self._result = None
        self._failed = False
        self._job = None
        self.process = None
        if not isinstance(command, list) or not command or not all(
                isinstance(arg, str) for arg in command):
            raise RuntimeError('command must be a nonempty list of strings')
        try:
            options = dict(cwd=cwd, stdout=stdout, stderr=stderr, shell=False, env=env)
            if os.name == 'nt':
                self._job = _WindowsJob()  # Reserve ownership before creation.
                options['creationflags'] = 0x00000004  # CREATE_SUSPENDED
            else:
                options['start_new_session'] = True  # Established before exec.
            self.process = subprocess.Popen(command, **options)
            if self._job:
                self._job.assign(self.process)
                # Popen closes the primary thread handle, so resume by process.
                native = ctypes.WinDLL('ntdll')
                native.NtResumeProcess.argtypes = [ctypes.c_void_p]
                native.NtResumeProcess.restype = ctypes.c_int32
                if native.NtResumeProcess(int(self.process._handle)) < 0:
                    raise RuntimeError('NtResumeProcess failed')
        except BaseException as error:
            cleanup_errors = []
            if self.process is not None:
                try:
                    self.process.kill()  # Exact suspended/root handle, never PID-tree lookup.
                    self.process.wait(timeout=8)
                    self._close_reaped_handle()
                except BaseException as cleanup_error:
                    cleanup_errors.append(type(cleanup_error).__name__)
                for stream in (self.process.stdout, self.process.stderr):
                    if stream is not None:
                        stream.close()
            if self._job:
                try:
                    self._job.close()
                except BaseException as cleanup_error:
                    cleanup_errors.append(type(cleanup_error).__name__)
            suffix = '; cleanup unverified' if cleanup_errors else ''
            raise RuntimeError('OwnedProcess creation failed' + suffix) from error

    def _close_reaped_handle(self):
        # poll()/wait() use the cached returncode; do not close a live handle.
        if os.name == 'nt' and self.process.returncode is not None:
            self.process._handle.Close()

    def _group_exists(self):
        self.process.poll()  # Reap the root before checking its process group.
        try:
            os.killpg(self.process.pid, 0)
            return True
        except ProcessLookupError:
            return False

    def _signal_group(self, sig):
        try:
            os.killpg(self.process.pid, sig)
        except ProcessLookupError:
            pass

    def _stop_posix(self, deadline):
        # Do not gate group cleanup on root.poll(): descendants can outlive it.
        self._signal_group(signal.SIGTERM)
        grace = time.monotonic() + max(0, deadline - time.monotonic()) / 2
        while self._group_exists() and time.monotonic() < grace:
            time.sleep(min(0.02, max(0, grace - time.monotonic())))
        if self._group_exists():
            self._signal_group(signal.SIGKILL)
        while self._group_exists():
            if time.monotonic() >= deadline:
                raise RuntimeError('Owned process group disappearance unverified')
            time.sleep(min(0.02, max(0, deadline - time.monotonic())))

    def stop(self, timeout=8) -> dict:
        with self._lock:
            if self._result is not None:
                return self._result
            if self._failed:
                raise RuntimeError('Prior stop failed; owned cleanup remains unverified')
            try:
                seconds = float(timeout)
                if not math.isfinite(seconds) or seconds < 0:
                    raise ValueError('invalid timeout')
            except (TypeError, ValueError, OverflowError) as error:
                raise RuntimeError('timeout must be finite and nonnegative') from error
            deadline = time.monotonic() + seconds
            try:
                if self._job:
                    # Always terminate even if the root has already exited.
                    self._job.terminate()
                    self._job.wait_empty(deadline)
                else:
                    self._stop_posix(deadline)
                code = self.process.wait(timeout=max(0, deadline - time.monotonic()))
                if self._job:
                    self._job.close()
                self._close_reaped_handle()
                self._result = {'owned_tree_stopped': True, 'returncode': int(code)}
                return self._result
            except BaseException as error:
                self._failed = True
                # Kill-on-close is a fallback, not evidence of completed cleanup.
                if self._job:
                    try:
                        self._job.close()
                    except BaseException:
                        pass
                raise RuntimeError('Owned process cleanup unverified') from error
