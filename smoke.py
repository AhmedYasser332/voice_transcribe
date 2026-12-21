import base64,json,struct,subprocess,os,time,tempfile,sys,io,wave
def call(file,cache,expect):
    env=dict(os.environ,LOCALAPPDATA=cache)
    p=subprocess.Popen(['target/release/voice-host.exe','chrome-extension://hckdeenfhkmecllfeefhkchhhehkljpj/'],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    def frame(v):
        b=json.dumps(v).encode()
        return struct.pack('<I',len(b))+b
    t=time.monotonic()
    msg=b''.join(frame({'chunk':base64.b64encode(file[i:i+49152]).decode()}) for i in range(0,len(file),49152))
    out=p.communicate(msg+frame({'op':'end'})+frame({'op':'close'}),timeout=90)[0]
    res=json.loads(out[4:4+int.from_bytes(out[:4],'little')])
    note=res.get('note',{})
    print(expect,round(time.monotonic()-t,2),res.keys(),note.get('seconds'),note.get('cached'),note.get('saved'),len(note.get('text','')),res.get('failed'),res.get('error'),flush=True)
    if expect=='long':assert res['confirm']>900
    else:
        assert note['text'] and (note.get('cached') if expect=='cached' else note.get('saved'))
        assert note['text'].encode() not in open(os.path.join(cache,'VoiceLens','voice.db'),'rb').read()
with tempfile.TemporaryDirectory() as cache:
    if len(sys.argv)>1:
        audio=open(sys.argv[1],'rb').read()
        call(audio,cache,'first')
        call(audio,cache,'cached')
    wav=io.BytesIO()
    with wave.open(wav,'wb') as w:
        w.setparams((1,2,8000,0,'NONE',''))
        w.writeframes(bytes(16000*901))
    call(wav.getvalue(),cache,'long')