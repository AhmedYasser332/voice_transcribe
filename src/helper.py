import io,sys,os,time,ctypes,json,base64
from pathlib import Path

def verified_owner(exe):
    package=exe.parent.name
    return (exe.name.lower() in {'whatsapp.exe','whatsapp.root.exe'}
            and package.startswith('5319275A.WhatsAppDesktop_')
            and package.endswith('__cv1g1gvanyjgm')
            and exe.parent.parent==Path(os.environ['ProgramFiles'])/'WindowsApps')

def clipboard(seq):
    import win32clipboard as cb,win32process,pythoncom,psutil
    pythoncom.OleInitialize()
    if cb.GetClipboardSequenceNumber()!=seq:return
    verified=False
    try:
        pid=win32process.GetWindowThreadProcessId(cb.GetClipboardOwner())[1]
        exe=Path(psutil.Process(pid).exe())
        verified=verified_owner(exe)
    except Exception:pass
    fmt=cb.RegisterClipboardFormat('FileGroupDescriptorW')
    data=None
    if cb.IsClipboardFormatAvailable(15):
        cb.OpenClipboard()
        try: paths=cb.GetClipboardData(15)
        finally:cb.CloseClipboard()
        if len(paths)!=1:return
        p=Path(paths[0])
        if not p.is_absolute() or p.suffix.lower() not in ['.ogg','.opus','.mp3','.wav','.m4a','.webm','.aac','.flac','.oga']:return
        if ctypes.windll.kernel32.GetDriveTypeW(p.anchor)!=3 or not p.is_file() or ctypes.windll.kernel32.GetDriveTypeW(p.resolve().anchor)!=3:return
        if p.stat().st_size>64*1024**2:return
        data=p.read_bytes()
    elif cb.IsClipboardFormatAvailable(fmt):
        obj=pythoncom.OleGetClipboard()
        info=obj.GetData((fmt,None,1,-1,1)).data
        if int.from_bytes(info[:4],'little')!=1:return
        name=info[76:596].decode('utf-16le').split('\0')[0]
        if Path(name).suffix.lower() not in ['.ogg','.opus','.mp3','.wav','.m4a','.webm','.aac','.flac','.oga']:return
        content=cb.RegisterClipboardFormat('FileContents')
        try:data=obj.GetData((content,None,1,0,4)).data.Read(64*1024**2+1)
        except Exception:data=obj.GetData((content,None,1,0,1)).data
    else:
        for f in [12,cb.RegisterClipboardFormat('audio/ogg'),cb.RegisterClipboardFormat('audio/opus')]:
            if cb.IsClipboardFormatAvailable(f):
                cb.OpenClipboard()
                try:data=cb.GetClipboardData(f)
                finally:cb.CloseClipboard()
                break
    if data and len(data)<=64*1024**2 and seq==cb.GetClipboardSequenceNumber():
        sys.stdout.buffer.write(bytes([verified])+data)

def audio(data):
    import av
    with av.open(io.BytesIO(data),options={'protocol_whitelist':'none','format_whitelist':'ogg,wav,mp3,flac,aac,mov,matroska,webm,asf,aiff,amr,ac3,caf,wv,ape'}) as c:
        if len(c.streams.audio)!=1 or c.streams.video:raise ValueError()
        r=av.AudioResampler(format='s16',layout='mono',rate=16000)
        n=0
        for frame in c.decode(audio=0):
            for f in r.resample(frame):
                n+=f.samples
                if n>16000*3600*2:raise ValueError()
                yield bytes(f.planes[0])[:2*f.samples]
        for f in r.resample(None):yield bytes(f.planes[0])[:2*f.samples]

def fallback(data):
    sys.path.insert(0,str(Path(os.environ['LOCALAPPDATA'])/'AgyDictation'))
    import dictate as d
    out=[]
    for piece in chunks(data,30):
        job=d.Recording()
        mic=job.mic
        try:
            mic.server.bind(('127.0.0.1',0));mic.server.listen(1);mic.server.setblocking(False)
            mic.address='127.0.0.1:'+str(mic.server.getsockname()[1])
            for i in range(0,len(piece),640):mic.pending.put(piece[i:i+640])
            job.transcribe()
            if not job.text:raise ValueError()
            out.append(job.transcript.restore(job.text))
        finally:mic.close()
    sys.stdout.buffer.write('\n'.join(out).encode())

def chunks(data,secs):
    buf=bytearray()
    for b in audio(data):
        buf.extend(b)
        if len(buf)>=32000*secs:
            yield bytes(buf)
            buf.clear()
    if buf:yield bytes(buf)

if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='clip':clipboard(int(sys.argv[2]))
    elif mode=='copy':
        import win32clipboard as cb
        text=sys.stdin.buffer.read().decode()
        cb.OpenClipboard()
        try:cb.EmptyClipboard();cb.SetClipboardText(text,13)
        finally:cb.CloseClipboard()
    else:
        data=sys.stdin.buffer.read()
        if mode=='probe':print(sum(map(len,audio(data)))/32000)
        elif mode=='agy':fallback(data)
        elif mode=='split':
            import wave
            for b in chunks(data,300):
                f=io.BytesIO()
                with wave.open(f,'wb') as w:
                    w.setparams((1,2,16000,0,'NONE',''));w.writeframes(b)
                print(base64.b64encode(f.getvalue()).decode(),flush=True)

