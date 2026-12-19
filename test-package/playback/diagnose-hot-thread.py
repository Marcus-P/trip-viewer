"""Bounded native stack snapshot of Trip Viewer's hot WebKit thread.

The debugger temporarily stops the already-running WebKit process, then detaches.
Only function names and library basenames are reported, never arguments or locals.
No recording is opened, process killed, core dumped or security setting changed.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time


def stat(path):
    fields = path.read_text().rsplit(')', 1)[1].split()
    return {'parent': int(fields[1]), 'ticks': int(fields[11]) + int(fields[12]),
            'start': int(fields[19])}


def candidate_threads():
    rows = {}
    roots = set()
    for folder in Path('/proc').iterdir():
        if not folder.name.isdecimal():
            continue
        try:
            if folder.stat().st_uid != os.getuid():
                continue
            pid = int(folder.name)
            row = stat(folder / 'stat')
            row['name'] = (folder / 'comm').read_text().strip()
            rows[pid] = row
            if Path(os.readlink(folder / 'exe')).name.removesuffix(' (deleted)') == 'tripviewer':
                roots.add(pid)
        except (OSError, ValueError, IndexError):
            continue
    selected = set(roots)
    while True:
        children = {pid for pid, row in rows.items() if row['parent'] in selected}
        if children <= selected:
            break
        selected.update(children)
    result = {}
    for pid in selected:
        if not rows[pid]['name'].startswith('WebKitWebProces'):
            continue
        try:
            for task in Path(f'/proc/{pid}/task').iterdir():
                result[(pid, int(task.name))] = stat(task / 'stat')
        except (OSError, ValueError, IndexError):
            continue
    return result


def debugger_script(pid, tid, started):
    return '''set pagination off
set confirm off
set print thread-events off
set debuginfod enabled off
python
import gdb, json, os
report = {'operation': 'bounded_hot_thread_stack', 'pid': PID, 'tid': TID, 'attached': False, 'detached': False}
try:
    fields = open('/proc/PID/stat').read().rsplit(')', 1)[1].split()
    if int(fields[19]) != STARTED:
        raise RuntimeError('process changed')
    gdb.execute('attach PID', to_string=True)
    report['attached'] = True
    threads = gdb.selected_inferior().threads()
    report['stacks'] = []
    for selected_tid in dict.fromkeys([TID, PID]):
        thread = next((t for t in threads if t.ptid[1] == selected_tid), None)
        if thread is None:
            continue
        thread.switch()
        stack = {'tid': selected_tid, 'frames': []}
        report['stacks'].append(stack)
        frame = gdb.newest_frame()
        for _ in range(32):
            if frame is None:
                break
            library = gdb.solib_name(frame.pc())
            stack['frames'].append({'function': frame.name() or '(unknown/JIT)', 'library': os.path.basename(library) if library else '(executable/JIT)'})
            try:
                frame = frame.older()
            except gdb.error:
                stack['unwind_incomplete'] = True
                break
except Exception as error:
    report['error_class'] = type(error).__name__
    if 'Operation not permitted' in str(error):
        report['reason'] = 'ptrace_permission_denied'
finally:
    if gdb.selected_inferior().pid:
        try:
            gdb.execute('detach', to_string=True)
            report['detached'] = True
        except gdb.error:
            report['detach_error'] = True
print('TRIPVIEWER_STACK_JSON:' + json.dumps(report))
end
'''.replace('STARTED', str(started)).replace('PID', str(pid)).replace('TID', str(tid))


def main():
    if not shutil.which('gdb'):
        print(json.dumps({'error': 'gdb_missing', 'next_step': 'sudo apt-get install --no-install-recommends gdb'}))
        return
    first = candidate_threads()
    before = time.monotonic()
    time.sleep(1)
    elapsed = time.monotonic() - before
    second = candidate_threads()
    candidates = [(row['ticks'] - first[key]['ticks'], key, row)
                  for key, row in second.items() if key in first and row['start'] == first[key]['start']]
    if not candidates or max(candidates)[0] / os.sysconf('SC_CLK_TCK') / elapsed < 0.2:
        print(json.dumps({'error': 'no_hot_tripviewer_webkit_thread', 'process_left_running': True}))
        return
    delta, (pid, tid), row = max(candidates)
    process_start = stat(Path(f'/proc/{pid}/stat'))['start']
    with tempfile.TemporaryDirectory(prefix='tripviewer-stack-') as folder:
        script = Path(folder) / 'snapshot.gdb'
        script.write_text(debugger_script(pid, tid, process_start))
        command = ['gdb', '-nx', '-nh', '-q', '--batch', '-iex', 'set auto-load off', '-x', str(script)]
        if os.geteuid() != 0:
            command = ['sudo', '-n', '--'] + command
        result = subprocess.run(['timeout', '--signal=INT', '--kill-after=5s', '30s'] + command,
                                capture_output=True, text=True, env={**os.environ, 'DEBUGINFOD_URLS': ''})
    marker = 'TRIPVIEWER_STACK_JSON:'
    reports = [line.split(marker, 1)[1] for line in result.stdout.splitlines() if marker in line]
    report = json.loads(reports[-1]) if reports else {'error': 'no_debugger_snapshot', 'debugger_exit': result.returncode}
    report['sampled_thread_cpu_percent'] = round(delta / os.sysconf('SC_CLK_TCK') / elapsed * 100, 1)
    print(json.dumps(report, indent=2))
    print('Bitte diese Ausgabe hier einfügen. Der Debugger wurde nur vorübergehend angehängt; keine Neuberechnung wurde gestartet.')


if __name__ == '__main__':
    main()
