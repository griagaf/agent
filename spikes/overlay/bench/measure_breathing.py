import argparse
import json
import os
from pathlib import Path
import shutil
import statistics
import sys
import tempfile
import time

from windows_job import Job, one_cpu

MODES = ("static", "transform", "redraw")
MIB = 1024 ** 2


def await_ready(marker, mode):
    deadline = time.perf_counter() + 25
    while time.perf_counter() < deadline:
        if marker.is_file() and marker.read_text(encoding="ascii") == mode:
            return
        time.sleep(0.1)
    raise TimeoutError(f"{mode}: the overlay did not report its first frame")


def sample(executable, mode, round_number, directory, seconds, warmup, mask):
    directory.mkdir()
    marker = directory / "ready"
    os.environ["OVERLAY_BREATH_READY"] = str(marker)
    os.environ["OVERLAY_BREATH_PROFILE"] = str(directory / "webview")
    job = Job(mask)
    try:
        job.start(executable, "--breathing", mode)
        await_ready(marker, mode)
        time.sleep(warmup)
        working_sets, process_counts = [], []
        start_cpu = job.cpu_seconds()
        start = time.perf_counter()
        for offset in range(1, seconds + 1):
            time.sleep(max(0, start + offset - time.perf_counter()))
            memory, count = job.working_set()
            working_sets.append(memory)
            process_counts.append(count)
        elapsed = time.perf_counter() - start
        cpu = job.cpu_seconds() - start_cpu
        return {
            "round": round_number, "mode": mode, "cpu_mask": hex(mask),
            "wall_s": round(elapsed, 3), "cpu_s": round(cpu, 4),
            "cpu_percent_of_one_cpu": round(100 * cpu / elapsed, 3),
            "working_set_median_mib": round(statistics.median(working_sets) / MIB, 2),
            "peak_job_commit_mib": round(job.peak_commit() / MIB, 2),
            "processes_min": min(process_counts), "processes_max": max(process_counts),
        }
    finally:
        job.close()


def main():
    parser = argparse.ArgumentParser(description="Measure the transparent breathing overlay on one logical CPU.")
    parser.add_argument("executable", type=Path)
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--seconds", type=int, default=26)
    parser.add_argument("--warmup", type=int, default=5)
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    if args.rounds < 1 or args.seconds < 1 or args.warmup < 0 or args.seconds + args.warmup > 90:
        parser.error("use positive rounds and seconds, with a warmup and measurement of at most 90 seconds")
    mask = one_cpu()
    parent = Path(tempfile.gettempdir()).resolve(strict=True)
    directory = Path(tempfile.mkdtemp(dir=parent, prefix="overlay-breathing-")).resolve(strict=True)
    if directory.parent != parent:
        raise RuntimeError(f"Unexpected temporary directory: {directory}")
    try:
        for round_index in range(args.rounds):
            offset = round_index % len(MODES)
            for mode in MODES[offset:] + MODES[:offset]:
                row = sample(executable, mode, round_index + 1, directory / f"{round_index}-{mode}",
                             args.seconds, args.warmup, mask)
                print(json.dumps(row), flush=True)
    finally:
        if directory.resolve() == directory and directory.parent == parent:
            for attempt in range(5):
                try:
                    shutil.rmtree(directory)
                    break
                except OSError as error:
                    if attempt == 4:
                        print(f"Could not remove temporary profiles: {error}", file=sys.stderr)
                    time.sleep(0.2)


if __name__ == "__main__":
    main()
