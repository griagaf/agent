import ctypes as c
import subprocess
import time

import win_api as win
from win_types import Accounting, ExtendedLimits, MemoryCounters, ProcessIds, ProcessInfo, StartupInfo

JOB_ACCOUNTING = 1
JOB_PROCESS_IDS = 3
JOB_EXTENDED_LIMITS = 9
JOB_LIMIT_AFFINITY = 0x0010
JOB_LIMIT_KILL_ON_CLOSE = 0x2000
CREATE_SUSPENDED = 0x0004
PROCESS_QUERY_LIMITED_INFORMATION = 0x1000


def one_cpu():
    available, system = c.c_size_t(), c.c_size_t()
    win.checked(win.affinity_mask(win.current_process(), c.byref(available), c.byref(system)))
    return available.value & -available.value


class Job:
    def __init__(self, mask):
        self.mask = mask
        self.handle = win.checked(win.create_job(None, None))
        self.process = None
        limits = ExtendedLimits()
        limits.basic.flags = JOB_LIMIT_AFFINITY | JOB_LIMIT_KILL_ON_CLOSE
        limits.basic.affinity = mask
        try:
            win.checked(win.set_job(self.handle, JOB_EXTENDED_LIMITS, c.byref(limits), c.sizeof(limits)))
        except OSError:
            self.close()
            raise

    def start(self, executable, *arguments):
        startup, process = StartupInfo(), ProcessInfo()
        startup.cb = c.sizeof(startup)
        command = c.create_unicode_buffer(subprocess.list2cmdline([str(executable), *arguments]))
        win.checked(win.create_process(str(executable), command, None, None, False,
                                       CREATE_SUSPENDED, None, None, c.byref(startup), c.byref(process)))
        self.process = process.process
        try:
            win.checked(win.assign_process(self.handle, self.process))
            if win.resume_thread(process.thread) == 0xFFFFFFFF:
                raise c.WinError(c.get_last_error())
        except OSError:
            win.terminate_process(self.process, 1)
            raise
        finally:
            win.close_handle(process.thread)

    def read(self, information, structure):
        result = structure()
        win.checked(win.query_job(self.handle, information, c.byref(result), c.sizeof(result), None))
        return result

    def working_set(self):
        record = self.read(JOB_PROCESS_IDS, ProcessIds)
        total, count = 0, 0
        for pid in record.ids[:record.count]:
            process = win.open_process(PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
            if not process:
                continue
            try:
                memory = MemoryCounters()
                memory.cb = c.sizeof(memory)
                if win.memory_info(process, c.byref(memory), memory.cb):
                    total += memory.working_set
                    count += 1
            finally:
                win.close_handle(process)
        if count < 2:
            raise RuntimeError("The overlay and its WebView process tree must be active")
        return total, count

    def cpu_seconds(self):
        counters = self.read(JOB_ACCOUNTING, Accounting)
        return (counters.user_time + counters.kernel_time) / 10_000_000

    def peak_commit(self):
        return self.read(JOB_EXTENDED_LIMITS, ExtendedLimits).peak_job_memory

    def close(self):
        try:
            if self.process and win.terminate_job(self.handle, 0):
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline and self.read(JOB_ACCOUNTING, Accounting).active_processes:
                    time.sleep(0.05)
        finally:
            win.close_handle(self.handle)
            if self.process:
                win.wait(self.process, 5000)
                win.close_handle(self.process)
