import './app.css'
import React,{useEffect,useState} from 'react'
import {createRoot} from 'react-dom/client'
const invoke=window.__TAURI__.core.invoke
const act=(op,p=null)=>invoke("action",{op,p})
const fmt=n=>Math.floor(n/60)+':'+String(Math.floor(n%60)).padStart(2,'0')
function Keys({done}){
 const [keys,setKeys]=useState<(number|string)[]>([]),[msg,message]=useState(''),[busy,lock]=useState(false)
 useEffect(()=>{act('keyCount').then(n=>setKeys(n?Array.from({length:n},(_,i)=>i):[''])).catch(e=>message(String(e)))},[])
 async function save(){
  lock(true)
  try{await act('saveKeys',keys);done()}catch(e){message(String(e))}finally{lock(false)}
 }
 return <><aside>VOICE LENS　/　GEMINI</aside><h2>مفاتيح Gemini</h2>
 <p>أضف مفتاح واحد أو أكتر من Google AI Studio. المفاتيح بتتحفظ مشفّرة على حساب ويندوز ده، وبتقدر تعدّلها من الإعدادات.</p>
 <code dir="ltr">aistudio.google.com/apikey</code>
 {keys.map((key,i)=><div className="key" key={i}>
 <span>{i+1}</span><input dir="ltr" type="password" autoComplete="off" spellCheck={false} aria-label={'API key '+(i+1)} placeholder={typeof key==='number'?'••••••••  Saved':'Paste API key'} value={typeof key==='number'?'':key} onChange={e=>setKeys(keys.map((x,j)=>i===j?e.target.value:x))}/>
 <button aria-label="حذف المفتاح" onClick={()=>setKeys(keys.filter((_,j)=>i!==j))}>حذف</button></div>)}
 <button onClick={()=>setKeys([...keys,''])}>＋ إضافة مفتاح</button>
 <p>بعد الحفظ، نسخ فويس من واتساب يرسله إلى Google تلقائيًا. تجنّب التسجيلات الحساسة.</p>
 {msg&&<aside role="alert">{msg}</aside>}<button disabled={busy} className="cta" onClick={save}>حفظ وبدء الاستخدام</button></>
}
function Studio(){
 const [s,set]=useState<any>({view:'home'}),[err,error]=useState(''),[q,search]=useState(''),[list,rows]=useState([]),[cfg,prefs]=useState<any>({}),[raw,toggle]=useState(false)
 const open=async t=>{error('');toggle(false);search('');set(t)
 if(t.view==='history')rows(await act('list'))
 if(t.view==='prefs')prefs(await act('prefs'))}
 const hide=()=>act('hide')
 useEffect(()=>{let pending=false
 const interval=setInterval(async()=>{if(pending)return;pending=true;try{let x=await invoke('poll');if(x)await open(x)}finally{pending=false}},110)
 window.onunhandledrejection=e=>error(String(e.reason))
 window.onkeydown=e=>{if(e.key==='Escape')hide()}
 return ()=>clearInterval(interval)},[])
 const {view:v,note:n}=s
 const run=(force=false,yes=false,agy=false)=>{set({view:'loading'});act('run',{force,yes,agy,id:s.id})}
 const copy=async t=>{await act('copy',t);await hide()}
 const btn=(label,fn,primary=false)=><button className={primary?'cta':''} onClick={fn}>{label}</button>
 return <main>{["North","South","East","West","NorthWest","NorthEast","SouthWest","SouthEast"].map(edge=><div key={edge} className={"edge "+edge} onMouseDown={e=>{if(e.button===0){e.preventDefault();act("resize",edge)}}}/>)}<header onMouseDown={e=>{if(e.target.tagName!=='BUTTON')act('drag')}}><b dir="ltr">VOICE LENS</b>{btn('×',hide)}</header>
 <section className={v==='loading'?'busy':v==='result'?'result':''}>
 {v==='keys'&&<Keys done={()=>open({view:'home'})}/>}
 {err&&<aside>{err}</aside>}
 {v==='home'&&<><h2>جاهز لأول فويس</h2><p>انسخ رسالة صوتية من واتساب أو اختار ملف. عند التعرف على واتساب يُرسل الصوت تلقائيًا لـ Google. تجنّب التسجيلات الحساسة على الخطة المجانية.</p><aside>السجل مشفّر على الجهاز · الإيقاف من أيقونة الساعة</aside>{btn('اختار ملف',()=>act('pick'),true)}{btn('إخفاء',hide)}</>}
 {v==='loading'&&<><h2>{s.msg||'جاري التجهيز…'}</h2>{btn('إلغاء',hide)}</>}
 {v==='result'&&<><aside>{n.source}　·　<bdi>{fmt(n.seconds)}</bdi>　·　{n.cached?'من السجل':n.saved===false?'تعذّر الحفظ المشفّر':'تم التفريغ'}</aside>
 <p className="transcript" dir="auto">{raw?n.raw:n.text}</p>
 <div className="actions">{btn('نسخ النص',()=>copy(raw?n.raw:n.text),true)}{btn(raw?'بالقاموس':'الأصلي',()=>toggle(!raw))}{btn('إعادة',()=>run(true))}</div></>}
 {['unknown','long'].includes(v)&&<><h2>{v==='long'?'الفويس أطول من ١٥ دقيقة':'مصدر الصوت مش مؤكد'}</h2><p>المدة <bdi>{fmt(s.seconds)}</bdi> · نبدأ التفريغ باستخدام {s.agy?'Antigravity':'Gemini'}؟</p>{btn('فرّغ',()=>run(v==='long',v==='long',s.agy),true)}{btn('إلغاء',hide)}</>}
 {['fail','error'].includes(v)&&<><h2>{s.msg}</h2>{v==='error'&&<>{btn('إعادة المحاولة',()=>run(true),true)}{btn('Antigravity',()=>run(true,false,true))}</>}{btn('اختيار ملف',()=>act('pick'))}</>}
 {v==='history'&&<><input value={q} onChange={e=>search(e.target.value)} placeholder="بحث في سجل التفريغات…"/>{!list.length&&<p>السجل فاضي</p>}{list.filter(n=>n.text.toLowerCase().includes(q.toLowerCase())).map(n=><article key={n.id}><aside>{n.source} · {new Date(n.ts*1000).toLocaleString('ar-EG')} · <bdi>{fmt(n.seconds)}</bdi></aside><p dir="auto">{n.text}</p>{btn('نسخ',()=>copy(n.text))}{btn('إعادة',()=>error('انسخ الفويس الأصلي تاني واضغط إعادة من النتيجة. السجل بيحتفظ بالنص بس.'))}{btn('حذف',async()=>rows(await act('delete',n.id)))}</article>)}{list.length>0&&btn('مسح الكل',()=>set({view:'clear'}))}</>}
 {v==='clear'&&<><h2>مسح السجل بالكامل؟</h2>{btn('مسح',async()=>{await act('clear');open({view:'history'})})}{btn('تراجع',()=>open({view:'history'}))}</>}
 {v==='prefs'&&<>{btn('إدارة مفاتيح Gemini',()=>open({view:'keys'}))}<br/><label>الاحتفاظ بالسجل　<select value={cfg.days||0} onChange={e=>prefs({...cfg,days:+e.target.value})}><option value="0">دائم</option><option value="30">٣٠ يوم</option><option value="90">٩٠ يوم</option></select></label><p>القاموس · كل سطر كلمة وبديلها، للتفريغات الجديدة</p><textarea dir="ltr" value={cfg.dict||''} onChange={e=>prefs({...cfg,dict:e.target.value})}/>{btn('حفظ',async()=>{await act('save',cfg);open({view:'home'})},true)}</>}
 </section>{v!=='keys'&&<footer>{btn('ملف',()=>act('pick'))}{btn('السجل',()=>open({view:'history'}))}{btn('القاموس والإعدادات',()=>open({view:'prefs'}))}</footer>}</main>}
createRoot(document.getElementById('root')).render(<Studio/>)


