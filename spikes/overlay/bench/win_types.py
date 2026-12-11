import ctypes as c
from ctypes import wintypes as w


class StartupInfo(c.Structure):
    _fields_ = [
        ("cb", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR),
        ("x", w.DWORD), ("y", w.DWORD), ("width", w.DWORD), ("height", w.DWORD),
        ("chars_x", w.DWORD), ("chars_y", w.DWORD), ("fill", w.DWORD), ("flags", w.DWORD),
        ("show_window", w.WORD), ("reserved_size", w.WORD), ("reserved_data", c.c_void_p),
        ("stdin", w.HANDLE), ("stdout", w.HANDLE), ("stderr", w.HANDLE),
    ]


class ProcessInfo(c.Structure):
    _fields_ = [
        ("process", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD),
    ]


class IoCounters(c.Structure):
    _fields_ = [(name, c.c_uint64) for name in (
        "read_operations", "write_operations", "other_operations",
        "read_bytes", "write_bytes", "other_bytes",
    )]


class BasicLimits(c.Structure):
    _fields_ = [
        ("process_time", c.c_int64), ("job_time", c.c_int64), ("flags", w.DWORD),
        ("min_working_set", c.c_size_t), ("max_working_set", c.c_size_t),
        ("process_limit", w.DWORD), ("affinity", c.c_size_t),
        ("priority", w.DWORD), ("scheduling", w.DWORD),
    ]


class ExtendedLimits(c.Structure):
    _fields_ = [
        ("basic", BasicLimits), ("io", IoCounters),
        ("process_memory_limit", c.c_size_t), ("job_memory_limit", c.c_size_t),
        ("peak_process_memory", c.c_size_t), ("peak_job_memory", c.c_size_t),
    ]


class Accounting(c.Structure):
    _fields_ = [
        ("user_time", c.c_int64), ("kernel_time", c.c_int64),
        ("period_user_time", c.c_int64), ("period_kernel_time", c.c_int64),
        ("page_faults", w.DWORD), ("total_processes", w.DWORD),
        ("active_processes", w.DWORD), ("terminated_processes", w.DWORD),
    ]


class ProcessIds(c.Structure):
    _fields_ = [
        ("assigned", w.DWORD), ("count", w.DWORD), ("ids", c.c_size_t * 128),
    ]


class MemoryCounters(c.Structure):
    _fields_ = [
        ("cb", w.DWORD), ("faults", w.DWORD),
        ("peak_working_set", c.c_size_t), ("working_set", c.c_size_t),
        ("peak_paged_pool", c.c_size_t), ("paged_pool", c.c_size_t),
        ("peak_nonpaged_pool", c.c_size_t), ("nonpaged_pool", c.c_size_t),
        ("pagefile", c.c_size_t), ("peak_pagefile", c.c_size_t),
    ]
