import ctypes as C
import os, select, signal, subprocess, time, sys
from pathlib import Path

STARTER='start.sh'
image=Path(sys.argv[1]).resolve()
base=Path(os.environ.get('RUNNER_TEMP', str(image.parent.parent)))/'zoom-startup-smoke'
base.mkdir(exist_ok=True)
x=C.CDLL('libX11.so.6')
x.XOpenDisplay.argtypes=[C.c_char_p]; x.XOpenDisplay.restype=C.c_void_p
x.XDefaultRootWindow.argtypes=[C.c_void_p]; x.XDefaultRootWindow.restype=C.c_ulong
x.XSelectInput.argtypes=[C.c_void_p,C.c_ulong,C.c_long]
x.XConnectionNumber.argtypes=[C.c_void_p]; x.XConnectionNumber.restype=C.c_int
x.XPending.argtypes=[C.c_void_p]
x.XFetchName.argtypes=[C.c_void_p,C.c_ulong,C.POINTER(C.c_char_p)]
x.XFree.argtypes=[C.c_void_p]
class Map(C.Structure):
    _fields_=[('type',C.c_int),('serial',C.c_ulong),('send_event',C.c_int),('display',C.c_void_p),('event',C.c_ulong),('window',C.c_ulong),('override_redirect',C.c_int)]
class Event(C.Union):
    _fields_=[('type',C.c_int),('mapped',Map),('padding',C.c_long*24)]
x.XNextEvent.argtypes=[C.c_void_p,C.POINTER(Event)]
display=x.XOpenDisplay(None)
assert display, 'Missing test display'
x.XSelectInput(display,x.XDefaultRootWindow(display),1<<19)
x.XFlush.argtypes=[C.c_void_p]; x.XFlush(display)
env=os.environ.copy()
for key in ['DATA','CONFIG','CACHE','STATE']:
    folder=base/key.lower(); folder.mkdir(exist_ok=True)
    env['XDG_'+key+'_HOME']=str(folder)
env['LIBGL_ALWAYS_SOFTWARE']='true'
with (base/'app.log').open('w') as log:
    process=subprocess.Popen([str(image.parent/STARTER)],cwd=base,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    deadline=time.monotonic()+40
    try:
        ready=False
        while not ready:
            assert process.poll() is None, 'AppImage exited before its window mapped'
            if not x.XPending(display):
                remaining=deadline-time.monotonic()
                assert remaining>0 and select.select([x.XConnectionNumber(display)],[],[],remaining)[0], 'No native window before timeout'
            while x.XPending(display):
                event=Event(); x.XNextEvent(display,C.byref(event))
                if event.type != 19: continue
                title=C.c_char_p()
                if x.XFetchName(display,event.mapped.window,C.byref(title)) and title.value:
                    text=title.value.decode(errors='replace'); x.XFree(title)
                    if text=='VIOFO Zoom Test '+os.environ['SOURCE_SHA'][:7]: ready=True
        assert not (base/'config/com.tripviewer.app').exists()
        assert not (base/'data/com.tripviewer.app').exists()
        assert (image.parent/'squashfs-root/AppRun').is_file()
        for entry in Path('/proc').iterdir():
            if not entry.name.isdecimal(): continue
            try:
                if os.getpgid(int(entry.name)) != process.pid: continue
                if Path(os.readlink(entry/'exe')).name != 'tripviewer': continue
                values=dict(tuple(os.fsdecode(part) for part in item.split(b'=',1)) for item in (entry/'environ').read_bytes().split(b'\0') if b'=' in item)
                break
            except (OSError, ProcessLookupError): continue
        else: raise AssertionError('No native process environment')
        command=['/usr/bin/ffmpeg','-version']
        result=subprocess.run(command,env=values,capture_output=True,text=True,timeout=15)
        print('FFmpeg from actual native environment:', result.returncode, flush=True)
        print((result.stderr or result.stdout).splitlines()[0], flush=True)
        assert values.get('APPIMAGE') == str(image)
        assert values.get('TRIPVIEWER_SYSTEM_LIBVA_REEXEC') == '1'
        assert values.get('GDK_BACKEND') == 'x11'
        print('AppImage marker:', bool(values.get('APPIMAGE')), 'libva reexec:', values.get('TRIPVIEWER_SYSTEM_LIBVA_REEXEC','absent'), flush=True)
        if STARTER == 'start.sh':
            assert result.returncode == 0
            for args in [['-encoders'], ['-v','error','-f','lavfi','-i','color=c=black:s=64x64:r=2','-frames:v','2','-c:v','libx264','-f','null','-']]:
                result=subprocess.run(['/usr/bin/ffmpeg',*args],env=values,capture_output=True,text=True,timeout=20)
                assert result.returncode == 0, result.stderr
            print('PASS: ffmpeg version, encoder listing and real synthetic CPU encode', flush=True)
        print('PASS: exact downloaded start.sh mapped the VIOFO zoom test window with isolated settings',flush=True)
    finally:
        try: os.killpg(process.pid,signal.SIGTERM)
        except ProcessLookupError: pass
        try: process.wait(timeout=10)
        except subprocess.TimeoutExpired: os.killpg(process.pid,signal.SIGKILL); process.wait()
