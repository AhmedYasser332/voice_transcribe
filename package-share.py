"""Build a shareable archive from explicit build inputs, never the workspace."""
import sys,zipfile,pathlib,re
P=pathlib.Path
target=P(sys.argv[1])
sources="""Cargo.lock Cargo.toml build.rs tauri.conf.json ui/app.tsx ui/app.css dist/index.html src/lib.rs src/main.rs src/studio.ico src/helper.py src/bin/voice-host.rs extension/button.js extension/bridge.js extension/voice.js extension/whatsapp.js extension/manifest.json native.json package.json package-lock.json setup.nsi smoke.py test-extension.cjs BUILD.md icon.ps1 package-share.py""".split()
with zipfile.ZipFile(target,'x',compression=zipfile.ZIP_DEFLATED) as z:
    z.write('target/Voice-Lens-Setup.exe','Voice-Lens-Setup.exe',compress_type=zipfile.ZIP_STORED)
    z.writestr('Start-Here.txt',P('Start-Here.txt').read_text(encoding='utf8').encode('utf-8-sig'))
    for name in sources:z.write(name,'Source/'+name)
    z.write(P(sys.base_prefix)/'LICENSE.txt','Licenses/Python.txt')
    for name in ['react','react-dom','esbuild']:
        z.write(next((P('node_modules')/name).glob('LICENSE*')),'Licenses/'+name+'.txt')
    base=P('target/packenv/Lib/site-packages')
    for d in base.glob('*.dist-info'):
        for f in d.rglob('*'):
            if f.is_file() and f.name.lower().startswith(('license','copying')):
                z.write(f,'Licenses/'+str(f.relative_to(base)))
with zipfile.ZipFile(target) as z:
    assert z.testzip() is None
    print('verified',len(z.namelist()),target,target.stat().st_size)

