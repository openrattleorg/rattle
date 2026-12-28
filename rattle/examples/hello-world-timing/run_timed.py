"""Runs a command and writes "wall user sys max_rss_kb" to the file named first, with microsecond clocks.

`/usr/bin/time` shows only hundredths of a second, which is too coarse for a program that builds in
milliseconds. Usage: run_timed.py OUTFILE COMMAND [ARGUMENT]...
"""
import os
import resource
import subprocess
import sys
import time

out, command = sys.argv[1], sys.argv[2:]
start = time.perf_counter()
status = subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
wall = time.perf_counter() - start
if status.returncode:
    sys.stderr.buffer.write(status.stderr)
    sys.exit(status.returncode)
usage = resource.getrusage(resource.RUSAGE_CHILDREN)
with open(out, "w") as file:
    file.write("%.4f\t%.4f\t%.4f\t%d\n" % (wall, usage.ru_utime, usage.ru_stime, usage.ru_maxrss))
