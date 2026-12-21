# Voice Lens Studio
Build for Windows x64 with Node, Rust MSVC, NSIS 3 and Python 3.13. From the source directory run the following in PowerShell.

```powershell
npm.cmd ci
npm.cmd run build
cargo test --release
cargo build --release
python -m venv target/packenv
target/packenv/Scripts/python.exe -m pip install pyinstaller==6.22.3 pywin32==312 av==19.1.0 psutil==7.2.2
target/packenv/Scripts/python.exe -m PyInstaller --noconfirm --clean --onedir --name audio-helper --collect-all av --exclude-module dictate --distpath target/helpers --workpath target/pywork --specpath target src/helper.py
makensis setup.nsi
```

The installer is target/Voice-Lens-Setup.exe. The extension manifest contains a public identifier key for Native Messaging. Do not put Gemini credentials in the source or bundle. The app stores encrypted credentials separately from preferences under the current user's Local AppData. Run smoke.py without arguments for the long-recording confirmation test.
For offline extension fixtures, install Playwright locally with `npm install --no-save --package-lock=false playwright` and run `node test-extension.cjs` with Chrome installed. The test intercepts page requests and mocks native messaging.
