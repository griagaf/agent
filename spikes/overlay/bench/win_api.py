import ctypes as c
from ctypes import wintypes as w

from win_types import ProcessInfo, StartupInfo

kernel = c.WinDLL("kernel32", use_last_error=True)
pointer = c.c_void_p
size_pointer = c.POINTER(c.c_size_t)


def bind(name, result, *arguments):
    function = getattr(kernel, name)
    function.restype = result
    function.argtypes = arguments
    return function


create_job = bind("CreateJobObjectW", w.HANDLE, pointer, w.LPCWSTR)
set_job = bind("SetInformationJobObject", w.BOOL, w.HANDLE, c.c_int, pointer, w.DWORD)
query_job = bind("QueryInformationJobObject", w.BOOL, w.HANDLE, c.c_int, pointer, w.DWORD, pointer)
current_process = bind("GetCurrentProcess", w.HANDLE)
affinity_mask = bind("GetProcessAffinityMask", w.BOOL, w.HANDLE, size_pointer, size_pointer)
create_process = bind(
    "CreateProcessW", w.BOOL, w.LPCWSTR, w.LPWSTR, pointer, pointer, w.BOOL,
    w.DWORD, pointer, w.LPCWSTR, c.POINTER(StartupInfo), c.POINTER(ProcessInfo),
)
assign_process = bind("AssignProcessToJobObject", w.BOOL, w.HANDLE, w.HANDLE)
resume_thread = bind("ResumeThread", w.DWORD, w.HANDLE)
terminate_process = bind("TerminateProcess", w.BOOL, w.HANDLE, w.UINT)
terminate_job = bind("TerminateJobObject", w.BOOL, w.HANDLE, w.UINT)
wait = bind("WaitForSingleObject", w.DWORD, w.HANDLE, w.DWORD)
open_process = bind("OpenProcess", w.HANDLE, w.DWORD, w.BOOL, w.DWORD)
memory_info = bind("K32GetProcessMemoryInfo", w.BOOL, w.HANDLE, pointer, w.DWORD)
close_handle = bind("CloseHandle", w.BOOL, w.HANDLE)


def checked(result):
    if not result:
        raise c.WinError(c.get_last_error())
    return result
