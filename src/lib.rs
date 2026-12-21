use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rusqlite::{params, Connection};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
pub type R<T> = Result<T, String>;
pub const LIMIT: usize = 64 * 1024 * 1024;
pub fn helper(mode: &str, arg: &str, data: &[u8]) -> R<Vec<u8>> {
    let exe = std::env::current_exe().map_err(|_| "مسار البرنامج غير متاح")?;
    let bundled = exe.with_file_name("audio-helper").join("audio-helper.exe");
    let mut command = if bundled.is_file() && mode != "agy" {
        Command::new(bundled)
    } else {
        let mut python = Command::new("python.exe");
        python.args(["-E", "-P", "-B", "-c", include_str!("helper.py")]);
        python
    };
    let mut child = command
        .args([mode, arg])
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "تعذر فتح Python")?;
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    let bytes = data.to_vec();
    std::thread::spawn(move || {
        let _ = input.write_all(&bytes);
    });
    let handle = std::thread::spawn(move || {
        let mut buf = vec![];
        output.read_to_end(&mut buf).map(|_| buf)
    });
    let deadline = std::time::Instant::now()
        + Duration::from_secs(match mode {
            "clip" => 6,
            "agy" => 7200,
            _ => 150,
        });
    loop {
        if let Ok(Some(s)) = child.try_wait() {
            if !s.success() {
                return Err("تعذر معالجة الصوت أو تنفيذ الإجراء".into());
            }
            break;
        }
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("انتهت مهلة القراءة".into());
        }
        std::thread::sleep(Duration::from_millis(20))
    }
    handle.join().unwrap().map_err(|_| "تعذرت القراءة".into())
}
fn crypt(data: &[u8], protect: bool) -> R<Vec<u8>> {
    // SAFETY: DPAPI only reads our input. The output is copied and freed once with LocalFree.
    unsafe {
        let b = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as _,
        };
        let mut out = std::mem::zeroed();
        let ok = if protect {
            CryptProtectData(
                &b,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                1,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &b,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                1,
                &mut out,
            )
        };
        if ok == 0 {
            return Err("تعذر فتح السجل المشفر".into());
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(v)
    }
}
pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("VoiceLens")
}
fn db() -> R<Connection> {
    std::fs::create_dir_all(folder()).map_err(|_| "مجلد السجل غير متاح")?;
    let c = Connection::open(folder().join("voice.db")).map_err(|_| "تعذر فتح السجل")?;
    c.execute_batch("PRAGMA secure_delete=ON;CREATE TABLE IF NOT EXISTS notes(id TEXT PRIMARY KEY,ts INTEGER,data BLOB);CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY,data BLOB);").map_err(|_|"تعذر تجهيز السجل")?;
    let days = settings(&c)?["days"].as_i64().unwrap_or(0);
    if [30, 90].contains(&days) {
        c.execute("DELETE FROM notes WHERE ts < unixepoch()-?1*86400", [days])
            .map_err(|_| "فشل تنظيف السجل")?;
    }
    Ok(c)
}
fn decode(blob: Vec<u8>) -> R<V> {
    serde_json::from_slice(&crypt(&blob, false)?).map_err(|_| "بيانات تالفة".into())
}
fn settings(c: &Connection) -> R<V> {
    match c.query_row("SELECT data FROM settings WHERE id=1", [], |r| r.get(0)) {
        Ok(b) => decode(b),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(
            json!({"days":0,"dict":"جيميناي=Gemini\nالداشبورد=Dashboard\nالفيريفيكيشن=verification\nالواتساب=WhatsApp"}),
        ),
        _ => Err("تعذر تحميل الإعدادات".into()),
    }
}
pub fn manage(action: &str, p: &V) -> R<V> {
    let c = db()?;
    let err = |_| "فشل تحديث السجل";
    match action {
        "keyCount" => return Ok(json!(load_keys(&c)?.len())),
        "saveKeys" => {
            update_keys(&c, p)?;
            return Ok(V::Null);
        }
        "prefs" => return settings(&c),
        "save" => {
            c.execute(
                "REPLACE INTO settings VALUES(1,?)",
                [crypt(p.to_string().as_bytes(), true)?],
            )
            .map_err(err)?;
            db()?;
        }
        "delete" => {
            c.execute("DELETE FROM notes WHERE id=?", [p.as_str().unwrap_or("")])
                .map_err(err)?;
        }
        "clear" => {
            c.execute("DELETE FROM notes", []).map_err(err)?;
        }
        _ => {}
    }
    let mut q = c
        .prepare("SELECT data,ts FROM notes ORDER BY ts DESC")
        .map_err(err)?;
    let rows = q
        .query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, i64>(1)?)))
        .map_err(err)?;
    let mut list = vec![];
    for row in rows {
        let (b, t) = row.map_err(err)?;
        let mut v = decode(b)?;
        v["ts"] = json!(t);
        list.push(v)
    }
    Ok(V::Array(list))
}
pub fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn probe(data: &[u8]) -> R<f64> {
    if data.is_empty() || data.len() > LIMIT {
        return Err("حد حجم الملف 64 MB".into());
    }
    let seconds = String::from_utf8_lossy(&helper("probe", "", data)?)
        .trim()
        .parse::<f64>()
        .unwrap_or(0.);
    if seconds <= 0. || !seconds.is_finite() {
        Err("تعذر تحديد مدة الصوت".into())
    } else {
        Ok(seconds)
    }
}
fn load_keys(c: &Connection) -> R<Vec<String>> {
    match c.query_row("SELECT data FROM settings WHERE id=2", [], |r| r.get(0)) {
        Ok(b) => serde_json::from_value(decode(b)?).map_err(|_| "تعذر قراءة المفاتيح".into()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(Vec::new()),
        Err(_) => Err("تعذر فتح المفاتيح".into()),
    }
}
pub fn configured() -> bool {
    db().and_then(|c| load_keys(&c))
        .is_ok_and(|v| !v.is_empty())
}
fn keys() -> R<Vec<String>> {
    let keys = load_keys(&db()?)?;
    if keys.is_empty() {
        return Err("افتح Voice Lens وأضف مفتاح Gemini أولًا".into());
    }
    Ok(keys)
}
fn update_keys(c: &Connection, p: &V) -> R<()> {
    let mut result = Vec::<String>::new();
    let old = load_keys(c)?;
    for item in p.as_array().ok_or("قائمة غير صالحة")? {
        let key = if let Some(i) = item.as_u64() {
            old.get(i as usize).ok_or("أعد فتح الإعدادات")?.clone()
        } else {
            item.as_str().unwrap_or("").trim().to_owned()
        };
        if key.is_empty() {
            continue;
        }
        if !(20..=512).contains(&key.len())
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err("راجع صيغة المفتاح. الصق القيمة وحدها بدون مسافات".into());
        }
        if result.contains(&key) {
            return Err("المفتاح مكرر".into());
        }
        result.push(key)
    }
    if result.is_empty() {
        return Err("أدخل مفتاح Gemini واحد على الأقل".into());
    }
    let secret = crypt(json!(result).to_string().as_bytes(), true)?;
    c.execute("REPLACE INTO settings VALUES(2,?)", [secret])
        .map_err(|_| "تعذر حفظ المفاتيح")?;
    Ok(())
}
fn request(audio: String, mime: &str) -> R<String> {
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(75))
        .build()
        .map_err(|_| "خطأ اتصال")?;
    let body = json!({"contents":[{"parts":[{"inlineData":{"mimeType":mime,"data":audio}}]}],"generationConfig":{"audioTranscriptionConfig":{"languageCodes":["ar-EG","en-US"]}}});
    'keys: for key in keys()? {
        for attempt in 0..2 {
            let response=client.post("https://generativelanguage.googleapis.com/v1beta/models/gemini-transcribe-1:generateContent").header("x-goog-api-key",&key).json(&body).send();
            if let Ok(r) = response {
                let status = r.status().as_u16();
                let retry = r
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("لاحقًا")
                    .to_string();
                let j: V = r.json().unwrap_or(V::Null);
                match status {
                    200 => {
                        if j["candidates"][0]["finishReason"] != "STOP" {
                            return Err("النتيجة غير مكتملة".into());
                        }
                        let s = j["candidates"][0]["content"]["parts"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|p| p["text"].as_str())
                            .collect::<String>();
                        if s.trim().is_empty() {
                            return Err("لم يتم التعرف على كلام".into());
                        }
                        return Ok(s);
                    }
                    401 | 403 => continue 'keys,
                    400 if j["error"].to_string().to_lowercase().contains("api_key") => {
                        continue 'keys
                    }
                    429 => return Err(format!("تم بلوغ حد المشروع. إعادة المحاولة بعد: {retry}")),
                    500..=599 => {}
                    _ => return Err(format!("رفضت Google الطلب ({status})")),
                }
            }
            if attempt == 0 {
                std::thread::sleep(Duration::from_millis(650))
            }
        }
        return Err("الخدمة مشغولة أو الشبكة غير متاحة".into());
    }
    Err("المفاتيح المتاحة غير صالحة أو بلا صلاحية".into())
}
pub fn replace(raw: &str, dict: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for ch in raw.chars().chain([' ']) {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
            continue;
        }
        if !word.is_empty() {
            let found = dict
                .lines()
                .filter_map(|l| l.split_once('='))
                .find(|(k, v)| {
                    k.trim() == word
                        && !v.trim().is_empty()
                        && !word.chars().any(char::is_numeric)
                        && !["ما", "مش", "لا", "لم", "لن"].contains(&word.as_str())
                });
            out.push_str(found.map(|(_, v)| v.trim()).unwrap_or(&word));
            word.clear()
        }
        out.push(ch)
    }
    out.pop();
    out
}
pub fn cached(id: &str) -> Option<V> {
    let b = db()
        .ok()?
        .query_row("SELECT data FROM notes WHERE id=?", [id], |r| r.get(0))
        .ok()?;
    let mut v = decode(b).ok()?;
    v["cached"] = json!(true);
    Some(v)
}
fn needs_confirmation(seconds: f64) -> bool {
    seconds > 900.0
}
pub fn transcribe(
    data: &[u8],
    seconds: f64,
    source: &str,
    approved: bool,
    agy: bool,
    stop: &dyn Fn() -> bool,
) -> R<V> {
    if needs_confirmation(seconds) && !approved {
        return Err("مطلوب تأكيد المدة".into());
    }
    let id = hash(data);
    let raw = if agy {
        String::from_utf8_lossy(&helper("agy", "", data)?).to_string()
    } else if data.starts_with(b"OggS") && data.len() < 12_000_000 && seconds <= 900. {
        request(B64.encode(data), "audio/ogg")?
    } else {
        let parts = helper("split", "", data)?;
        let mut words = vec![];
        for part in String::from_utf8_lossy(&parts).lines() {
            if stop() {
                return Err("ملغي".into());
            }
            words.push(request(part.to_owned(), "audio/wav")?)
        }
        words.join("\n")
    };
    if stop() {
        return Err("ملغي".into());
    }
    let dict = db().and_then(|c| settings(&c)).unwrap_or_default();
    let text = replace(&raw, dict["dict"].as_str().unwrap_or(""));
    let mut v = json!({"id":id,"source":source,"seconds":seconds,"raw":raw,"text":text});
    let saved = db().and_then(|c| {
        c.execute(
            "REPLACE INTO notes VALUES(?,unixepoch(),?)",
            params![id, crypt(v.to_string().as_bytes(), true)?],
        )
        .map_err(|_| "فشل الحفظ".to_string())
    });
    v["saved"] = json!(saved.is_ok());
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundary() {
        assert!(!needs_confirmation(899.9));
        assert!(!needs_confirmation(900.));
        assert!(needs_confirmation(900.1));
    }
    #[test]
    fn deny_long_before_network() {
        assert!(transcribe(b"", 901., "test", false, false, &|| false)
            .unwrap_err()
            .contains("تأكيد"))
    }
    #[test]
    fn terms() {
        assert_eq!(
            replace("مش 180 جيميناي، جيمينايز", "جيميناي=Gemini\nمش=نعم\n180=99"),
            "مش 180 Gemini، جيمينايز"
        )
    }
    #[test]
    fn protected() {
        let x = crypt(b"hello", true).unwrap();
        assert_ne!(x, b"hello");
        assert_eq!(crypt(&x, false).unwrap(), b"hello")
    }
    #[test]
    fn onboarding_and_rotation() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE settings(id INTEGER PRIMARY KEY,data BLOB)")
            .unwrap();
        assert!(load_keys(&c).unwrap().is_empty());
        assert!(update_keys(&c, &json!([" "])).is_err());
        let first = "demo-test-not-real-key-001";
        let second = "demo-test-not-real-key-002";
        update_keys(&c, &json!([first])).unwrap();
        assert_eq!(load_keys(&c).unwrap(), [first]);
        assert!(update_keys(&c, &json!([0, first])).is_err());
        update_keys(&c, &json!([0, second])).unwrap();
        assert_eq!(load_keys(&c).unwrap(), [first, second]);
        let blob: Vec<u8> = c
            .query_row("SELECT data FROM settings WHERE id=2", [], |row| row.get(0))
            .unwrap();
        assert!(!blob.windows(first.len()).any(|x| x == first.as_bytes()));
        update_keys(&c, &json!([1])).unwrap();
        assert_eq!(load_keys(&c).unwrap(), [second]);
    }
    #[test]
    fn invalid_audio() {
        assert!(probe(b"not a recording").is_err())
    }
}
