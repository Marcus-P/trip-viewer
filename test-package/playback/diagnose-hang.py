"""Read-only process/driver snapshot; no recording paths or raw environments printed."""
import collections
import glob
import http.client
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import time


def text(path):
    try:
        return Path(path).read_text(errors='replace').strip()
    except OSError:
        return ''


def processes():
    result = {}
    for folder in Path('/proc').iterdir():
        if not folder.name.isdecimal():
            continue
        try:
            if folder.stat().st_uid != os.getuid():
                continue
            fields = (folder/'stat').read_text().rsplit(')', 1)[1].split()
            is_app = text(folder/'comm') == 'tripviewer'
            try:
                is_app = is_app or os.path.basename(os.readlink(folder/'exe')).removesuffix(' (deleted)') == 'tripviewer'
            except OSError:
                pass
            result[int(folder.name)] = {
                'name': 'TripViewer' if is_app else text(folder/'comm'), 'state': fields[0],
                'is_app': is_app,
                'ppid': int(fields[1]), 'group': int(fields[2]),
                'ticks': int(fields[11]) + int(fields[12]),
                'threads': int(fields[17]), 'rss': int(fields[21])
            }
        except (OSError, ValueError, IndexError):
            pass
    return result


first = processes()
roots = {pid for pid, row in first.items() if row['is_app']}
selected = set(roots)
while True:
    children = {pid for pid, row in first.items() if row['ppid'] in selected}
    if children <= selected:
        break
    selected.update(children)
started = time.monotonic()
time.sleep(2)
second = processes()
elapsed = time.monotonic() - started
report = {'kernel': platform.release(), 'session': os.environ.get('XDG_SESSION_TYPE', 'unknown'), 'processes': []}
for pid in sorted(selected):
    row = second.get(pid)
    if row is None:
        continue
    waits = collections.Counter()
    states = collections.Counter()
    for path in glob.glob(f'/proc/{pid}/task/*'):
        waits[text(Path(path)/'wchan') or 'unreadable'] += 1
        value = text(Path(path)/'stat')
        if ')' in value:
            states[value[value.rfind(')') + 2:].split()[0]] += 1
    report['processes'].append({
        'pid': pid, 'role': row['name'], 'state': row['state'],
        'cpu_percent_one_core_100': round(max(0, row['ticks']-first[pid]['ticks']) / os.sysconf('SC_CLK_TCK') / elapsed * 100, 1),
        'rss_mib': round(row['rss'] * os.sysconf('SC_PAGE_SIZE') / 1048576),
        'threads': row['threads'], 'thread_states': dict(states),
        'top_thread_waits': dict(waits.most_common(6))
    })
for pid in sorted(roots):
    try:
        env = dict(item.split(b'=', 1) for item in Path(f'/proc/{pid}/environ').read_bytes().split(b'\0') if b'=' in item)
        report.setdefault('runtime', []).append({
            'pid': pid, 'appimage_marker': bool(env.get(b'APPIMAGE')),
            'system_libva_reexec': env.get(b'TRIPVIEWER_SYSTEM_LIBVA_REEXEC', b'absent').decode(errors='replace'),
            'dmabuf_sink_disabled': env.get(b'WEBKIT_GST_DMABUF_SINK_DISABLED', b'unset').decode(errors='replace')
        })
        inodes = set()
        for entry in Path(f'/proc/{pid}/fd').iterdir():
            target = os.readlink(entry)
            if target.startswith('socket:['):
                inodes.add(target[8:-1])
        for line in text('/proc/net/tcp').splitlines()[1:]:
            fields = line.split()
            if fields[3] != '0A' or fields[9] not in inodes or not fields[1].startswith('0100007F:'):
                continue
            connection = http.client.HTTPConnection('127.0.0.1', int(fields[1].split(':')[1], 16), timeout=2)
            try:
                connection.request('HEAD', '/')
                report.setdefault('local_server', []).append({'pid': pid, 'http_status': connection.getresponse().status})
            except OSError as error:
                report.setdefault('local_server', []).append({'pid': pid, 'error_type': type(error).__name__})
            finally:
                connection.close()
    except (OSError, ValueError, IndexError):
        pass
report['memory_kib'] = {line.split(':')[0]: int(line.split()[1]) for line in text('/proc/meminfo').splitlines() if line.split(':')[0] in ['MemTotal','MemAvailable','SwapTotal','SwapFree']}
report['pressure'] = {name: text('/proc/pressure/'+name).splitlines() for name in ['cpu','io','memory']}
report['gpu'] = []
for card in glob.glob('/sys/class/drm/card[0-9]*'):
    device = Path(card)/'device'
    if not (device/'vendor').exists():
        continue
    report['gpu'].append({'vendor': text(device/'vendor'), 'device': text(device/'device'), 'driver': (device/'driver').resolve().name if (device/'driver').exists() else 'unbound'})
report['nvidia_driver_version'] = re.findall(r'\b\d{3,4}\.\d+(?:\.\d+)?\b', text('/proc/driver/nvidia/version').split('\n')[0])
try:
    journal = subprocess.run(['journalctl','-k','-b','--since','-30min','-n','1000','--no-pager','-o','cat'], capture_output=True, text=True, timeout=4)
    report['kernel_events'] = {
        'read_exit': journal.returncode,
        'nvidia_xid_codes': re.findall(r'\bXid\s*(?:\([^)]*\))?\s*:\s*(\d+)', journal.stdout),
        'gpu_hang_reset_mentions': len(re.findall(r'GPU HANG|GPU reset|fallen off the bus|amdgpu[^\n]*(?:timeout|fault|reset)|i915[^\n]*(?:hang|reset)|nouveau[^\n]*(?:fault|timeout|fifo|stall|reset)', journal.stdout, re.I)),
        'oom_mentions': len(re.findall(r'oom-kill|Out of memory|Killed process', journal.stdout, re.I))
    }
except (OSError, subprocess.TimeoutExpired):
    report['kernel_events'] = {'available': False}
print(json.dumps(report, indent=2))
if not roots:
    print('Keine laufende Trip-Viewer-Instanz gefunden; bitte keinen neuen Test nur dafür starten.')
print('Bitte diese Ausgabe hier einfügen. Aufnahmen wurden nicht gelesen; Trip Viewer wurde nicht beendet.')
