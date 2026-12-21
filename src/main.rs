#![windows_subsystem = "windows"]
use serde_json::{json, Value as V};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{menu::MenuBuilder, tray::TrayIconBuilder, AppHandle, Manager};
use voice_lens::*;
use windows_sys::Win32::{
    System::DataExchange::GetClipboardSequenceNumber,
    UI::WindowsAndMessaging::{ShowWindowAsync, SW_HIDE, SW_SHOWNOACTIVATE},
};
struct Job {
    data: Arc<Vec<u8>>,
    seconds: f64,
    src: String,
    stop: Arc<AtomicBool>,
    id: String,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
static UI: Mutex<Option<V>> = Mutex::new(None);
static PAUSE: AtomicBool = AtomicBool::new(false);
fn show(a: &AppHandle, p: V) {
    let w = a.get_webview_window("main").unwrap();
    *UI.lock().unwrap() = Some(p);
    if let Ok(h) = w.hwnd() {
        unsafe {
            // SAFETY: hwnd belongs to the live main Tauri window and is not retained.
            ShowWindowAsync(h.0 as _, SW_SHOWNOACTIVATE);
        }
    }
}
fn dismiss(app: &AppHandle) {
    drop_job();
    UI.lock().unwrap().take();
    if let Some(w) = app.get_webview_window("main") {
        if let Ok(h) = w.hwnd() {
            // SAFETY: use the current window handle without retaining it.
            unsafe {
                ShowWindowAsync(h.0 as _, SW_HIDE);
            }
        }
    }
}
fn drop_job() {
    if let Some(j) = JOB.lock().unwrap().take() {
        j.stop.store(true, SeqCst)
    }
}
fn stage(a: &AppHandle, data: Vec<u8>, src: &str, unknown: bool) {
    let stop = Arc::new(AtomicBool::new(false));
    let id = hash(&data);
    let data = Arc::new(data);
    let mut active = JOB.lock().unwrap();
    if let Some(previous) = active.take() {
        previous.stop.store(true, SeqCst);
    }
    *active = Some(Job {
        data: data.clone(),
        seconds: 0.,
        src: src.into(),
        stop: stop.clone(),
        id: id.clone(),
    });
    // Reuse only an exact, previously decoded recording. Keep the job for retry.
    if !unknown {
        if let Some(note) = cached(&id) {
            if let Some(seconds) = note["seconds"].as_f64().filter(|s| *s > 0.) {
                active.as_mut().unwrap().seconds = seconds;
                show(a, json!({"view":"result","id":id,"note":note}));
                return;
            }
        }
    }
    show(a, json!({"view":"loading","msg":"بنفحص مدة الفويس…"}));
    drop(active);
    let duration = probe(&data);
    let mut guard = JOB.lock().unwrap();
    if stop.load(SeqCst) {
        return;
    }
    let Ok(seconds) = duration else {
        show(
            a,
            json!({"view":"fail","msg":"الصوت غير مدعوم أو الملف تالف"}),
        );
        return;
    };
    guard.as_mut().unwrap().seconds = seconds;
    if unknown {
        show(a, json!({"view":"unknown","id":id,"seconds":seconds}));
        return;
    }
    drop(guard);
    run(a, &id, false, false, false);
}
fn run(a: &AppHandle, id: &str, approved: bool, force: bool, agy: bool) {
    let guard = JOB.lock().unwrap();
    let Some(j) = guard.as_ref() else { return };
    if j.id != id || j.seconds <= 0. {
        return;
    }
    let (data, seconds, source, stop) = (j.data.clone(), j.seconds, j.src.clone(), j.stop.clone());
    if !force {
        if let Some(note) = cached(id) {
            show(a, json!({"view":"result","id":id,"note":note}));
            return;
        }
    }
    if seconds > 900. && !approved {
        show(
            a,
            json!({"view":"long","id":id,"seconds":seconds,"agy":agy}),
        );
        return;
    }
    show(
        a,
        json!({"view":"loading","msg":if agy{"Antigravity · جاري التفريغ"}else{"جاري تفريغ الرسالة…"}}),
    );
    drop(guard);
    let res = transcribe(&data, seconds, &source, approved, agy, &|| {
        stop.load(SeqCst)
    });
    let _lock = JOB.lock().unwrap();
    if !stop.load(SeqCst) {
        match res {
            Ok(note) => show(a, json!({"view":"result","id":id,"note":note})),
            Err(msg) => show(a, json!({"view":"error","id":id,"msg":msg})),
        }
    }
}
const AUDIO: &[&str] = &[
    "ogg", "oga", "opus", "wav", "mp3", "m4a", "aac", "flac", "webm", "wma", "aiff", "aif", "aifc",
    "amr", "mka", "mp2", "ac3", "caf", "weba", "wv", "ape", "m4b",
];
fn open_file(a: AppHandle, path: std::path::PathBuf) {
    std::thread::spawn(move || {
        let ext = path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !path.is_absolute() || !AUDIO.contains(&ext.as_str()) || !path.is_file() {
            show(&a, json!({"view":"fail","msg":"اختار ملف صوت مدعوم"}));
            return;
        }
        if path
            .metadata()
            .map(|m| m.len() > LIMIT as u64)
            .unwrap_or(true)
        {
            show(&a, json!({"view":"fail","msg":"حد الملف 64 MB"}));
            return;
        }
        match std::fs::read(path) {
            Ok(d) => stage(&a, d, "ملف", false),
            Err(_) => show(&a, json!({"view":"fail","msg":"تعذر فتح الملف"})),
        }
    });
}
fn launch(a: &AppHandle, args: &[String], second: bool) {
    if !configured() {
        show(a, json!({"view":"keys"}));
        return;
    }
    match args.get(1).map(String::as_str) {
        Some("--transcribe") => {
            if let Some(path) = args.get(2) {
                open_file(a.clone(), path.into())
            }
        }
        Some("--startup") => {}
        _ if second => show(a, json!({"view":"history"})),
        _ => {}
    }
}
fn pick(a: AppHandle) {
    if !configured() {
        show(&a, json!({"view":"keys"}));
        return;
    }
    std::thread::spawn(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", AUDIO)
            .pick_file()
        {
            open_file(a, path)
        }
    });
}
#[tauri::command]
fn poll() -> Option<V> {
    UI.lock().unwrap().take()
}
#[tauri::command]
async fn action(win: tauri::Window, app: AppHandle, op: String, p: V) -> R<V> {
    tauri::async_runtime::spawn_blocking(move || {
        match op.as_str() {
            "hide" => dismiss(&app),
            "pick" => pick(app),
            "copy" => {
                helper("copy", "", p.as_str().unwrap_or("").as_bytes())?;
            }
            "run" => {
                let id = p["id"].as_str().ok_or("انسخ الفويس مرة تانية")?;
                run(
                    &app,
                    id,
                    p["yes"] == true,
                    p["force"] == true,
                    p["agy"] == true,
                )
            }
            "resize" => {
                let edge: tauri_runtime::ResizeDirection =
                    serde_json::from_value(p).map_err(|_| "Invalid edge")?;
                win.start_resize_dragging(edge).map_err(|e| e.to_string())?;
            }
            "drag" => {
                let _ = app.get_webview_window("main").unwrap().start_dragging();
            }
            _ => return manage(&op, &p),
        }
        Ok(V::Null)
    })
    .await
    .map_err(|_| "تعذر إتمام العملية")?
}
fn audio_formats() -> bool {
    use windows_sys::Win32::System::DataExchange::{
        IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };
    // SAFETY: all names are NUL-terminated and valid for the synchronous calls.
    unsafe {
        if IsClipboardFormatAvailable(15) != 0 || IsClipboardFormatAvailable(12) != 0 {
            return true;
        }
        ["FileGroupDescriptorW", "audio/ogg", "audio/opus"]
            .iter()
            .any(|name| {
                let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
                IsClipboardFormatAvailable(RegisterClipboardFormatW(wide.as_ptr())) != 0
            })
    }
}
fn main() {
    tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|a,args,_|launch(a,&args,true)))
 .invoke_handler(tauri::generate_handler![poll,action]).setup(|app|{
 let menu=MenuBuilder::new(app).text("keys","مفاتيح Gemini").text("hide","إخفاء النافذة").text("file","تفريغ ملف…").text("history","سجل التفريغات").text("prefs","القاموس والإعدادات").text("pause","إيقاف المراقبة / استئناف").separator().text("quit","خروج").build()?;
 TrayIconBuilder::new().icon(app.default_window_icon().unwrap().clone()).tooltip("Voice Lens · Studio").menu(&menu).on_menu_event(|a,event|match event.id().as_ref(){
 "hide"=>dismiss(a),"quit"=>a.exit(0),"file"=>pick(a.clone()),"pause"=>{let old=PAUSE.fetch_xor(true,SeqCst);show(a,json!({"view":"fail","msg":if old{"المراقبة شغالة"}else{"المراقبة متوقفة"} }))},
 id=>show(a,json!({"view":id}))
 }).build(app)?;
 let w=app.get_webview_window("main").unwrap();
 if let Some(m)=w.current_monitor()?{let size=w.outer_size()?;let area=m.work_area();let _=w.set_position(tauri::PhysicalPosition::new(area.position.x+area.size.width as i32-size.width as i32-18,area.position.y+area.size.height as i32-size.height as i32-18));}
 let a=app.handle().clone();
 launch(&a,&std::env::args().collect::<Vec<_>>(),false);

 std::thread::spawn(move||{
 let mut prev=unsafe{GetClipboardSequenceNumber()};
 loop{std::thread::sleep(Duration::from_millis(75));let seq=unsafe{GetClipboardSequenceNumber()};if seq==prev{continue}prev=seq;
 if PAUSE.load(SeqCst)||!audio_formats()||!configured(){continue}
 if let Ok(b)=helper("clip",&seq.to_string(),&[]){if b.len()>1&&seq==unsafe{GetClipboardSequenceNumber()}&&!PAUSE.load(SeqCst){
 let app=a.clone();std::thread::spawn(move||stage(&app,b[1..].to_vec(),if b[0]==1{"WhatsApp"}else{"ملف"},b[0]!=1));
 }}
 }
 });Ok(())
 }).run(tauri::generate_context!()).expect("Voice Lens");
}
