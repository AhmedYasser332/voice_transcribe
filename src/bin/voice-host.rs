use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value as V};
use std::io::{self, Read, Write};
use voice_lens::*;
fn send(v: V) -> R<()> {
    let bytes = serde_json::to_vec(&v).unwrap();
    if bytes.len() > 1_000_000 {
        return Err("افتح النص من السجل".into());
    }
    let mut out = io::stdout().lock();
    out.write_all(&(bytes.len() as u32).to_le_bytes())
        .and_then(|_| out.write_all(&bytes))
        .and_then(|_| out.flush())
        .map_err(|_| "انقطع الاتصال".into())
}
fn receive() -> R<V> {
    let mut len = [0; 4];
    let mut input = io::stdin().lock();
    input.read_exact(&mut len).map_err(|_| "انتهى الاتصال")?;
    let n = u32::from_le_bytes(len) as usize;
    if n > 600000 {
        return Err("حجم جزء غير صالح".into());
    }
    let mut buf = vec![0; n];
    input.read_exact(&mut buf).map_err(|_| "جزء ناقص")?;
    serde_json::from_slice(&buf).map_err(|_| "رسالة غير صالحة".into())
}
fn run() -> R<()> {
    let mut data = vec![];
    let mut chunks = 0;
    let source = loop {
        let v = receive()?;
        if v["op"] == "end" {
            break if v["source"] == "WhatsApp Web" {
                "WhatsApp Web"
            } else {
                "Telegram"
            };
        }
        chunks += 1;
        if chunks > 1400 {
            return Err("تسجيل أطول من الحد المسموح".into());
        }
        let chunk = B64
            .decode(v["chunk"].as_str().ok_or("بيانات ناقصة")?)
            .map_err(|_| "صيغة خاطئة")?;
        if data.len() + chunk.len() > LIMIT {
            return Err("أكبر من 64 MB".into());
        }
        data.extend(chunk);
    };
    if let Some(v) = cached(&hash(&data)) {
        send(json!({"note":v}))?;
        if receive()?["op"] != "retry" {
            return Ok(());
        }
    }
    let seconds = probe(&data)?;
    if seconds > 900. {
        send(json!({"confirm":seconds}))?;
        if receive()?["op"] != "approve" {
            return Ok(());
        }
    }
    let mut agy = false;
    loop {
        match transcribe(&data, seconds, source, true, agy, &|| false) {
            Ok(note) => return send(json!({"note":note})),
            Err(msg) => {
                send(json!({"failed":msg}))?;
                match receive()?["op"].as_str() {
                    Some("retry") => agy = false,
                    Some("agy") => agy = true,
                    _ => return Ok(()),
                }
            }
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref()
        != Some("chrome-extension://hckdeenfhkmecllfeefhkchhhehkljpj/")
    {
        return;
    }
    if let Err(msg) = run() {
        let _ = send(json!({"error":msg}));
    }
}
