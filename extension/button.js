const whatsapp=location.origin==='https://web.whatsapp.com'
const waVoice='[data-icon^="audio-play"],[data-icon^="audio-pause"],[data-icon^="ptt-"],[data-icon="audio-download"],[data-testid^="ptt-"],[data-icon="ptt"],[data-icon="audio-waveform"],[aria-label*="voice message" i][role="button"],[data-testid="audio-play"],[data-testid="audio-pause"],[data-testid="audio-waveform"],[data-testid="voice-message"],audio'
const attached=new WeakMap()
const selector='.Audio,.voice-message,.VoiceMessage,.voice,audio-element,.audio,.media-inner,.Audio,.audio-message,[data-mid]'
function identity(row){
 if(whatsapp)return row.getAttribute('data-id')
 const msg=row.closest('[data-message-id],.Message,.bubble')||row
 return [location.href,msg.id,msg.dataset.mid,msg.dataset.messageId,row.dataset.peerId,row.dataset.mid].join('|')
}
async function obtain(row,container,valid){
 for(let n=0;n<(whatsapp?160:40);n++){
  if(!valid())throw Error()
  let src
  for(const node of whatsapp?[row]:[row,container,...container.querySelectorAll('audio-element,.audio,audio,[data-mid]')]){
   const f=e=>{if(typeof e.detail==='string')src=e.detail}
   node.addEventListener('vl:media',f)
   node.dispatchEvent(new Event('vl:source'))
   node.removeEventListener('vl:media',f)
   if(src)break
  }
  if(src){
   if(location.pathname.startsWith('/k/')&&n>0&&row.querySelector('.audio-toggle')&&row.classList.contains('is-playing'))row.querySelector('.audio-toggle').click()
   const url=new URL(src,location.href)
   if(url.origin!==location.origin||!(url.protocol==='blob:'||!whatsapp&&/^\/(a|k)\/(stream|download|file|progressive|audio)\//.test(url.pathname)))throw Error('مصدر الصوت غير مدعوم')
   const res=await fetch(url,{signal:AbortSignal.timeout(30000),redirect:'error'})
   if(!res.ok||Number(res.headers.get('content-length'))>67108864)throw Error('تعذر قراءة الملف')
   const file=await res.blob()
   if(!file.size||file.size>67108864)throw Error('حجم غير مدعوم')
   return new Uint8Array(await file.arrayBuffer())
  }
  if(n===0)row.dispatchEvent(new Event('vl:load'))
  await new Promise(done=>setTimeout(done,100))
 }
 throw Error('شغّل الفويس لحظة عشان تليجرام يحمّله، وبعدين اضغط تاني')
}
function add(row){
 const box=whatsapp?row:row.closest('.bubble,.Message,[data-message-id]')||row.parentElement
 if(whatsapp&&box.querySelector('[data-icon*="view-once"],[data-icon*="once-view"],[data-icon*="viewonce"]'))return
 if(!box||box.querySelector('.vlStudio')||box.closest('.no-forwards,.is-protected,.protected-content'))return
 const stamp=identity(row)
 const host=document.createElement('div')
 host.className='vlStudio'
 const root=host.attachShadow({mode:'closed'})
 const style=document.createElement('style')
 style.textContent=':host{display:block;position:relative;z-index:2;max-width:360px;direction:rtl}button{cursor:pointer;border:none;border-radius:14px;background:#292623;color:#ffba73;font:600 13px Segoe UI;padding:5px 11px;margin:3px}p{white-space:pre-wrap;font:15px/1.65 Segoe UI;color:#fff7ed;background:#252422;border-right:3px solid #ffae60;padding:10px;border-radius:8px;overflow-wrap:anywhere;user-select:text;margin:3px}'
 const area=document.createElement('div')
 root.append(style,area)
 const valid=()=>row.isConnected&&host.isConnected&&stamp===identity(row)&&box.contains(row)
 let port
 function write(s){area.replaceChildren();const p=document.createElement('p');p.dir='auto';p.textContent=s;area.append(p)}
 function action(label,fn){
  const b=document.createElement('button');b.textContent=label;b.title='Voice Lens · تفريغ الرسالة'
  b.onclick=e=>{e.stopPropagation();e.preventDefault();if(e.isTrusted&&valid())fn()};area.append(b)
 }
 function fail(s){write(s);action('إعادة',start)}
 function start(){
  port?.disconnect();port=null
  write('جاري قراءة الصوت…')
  obtain(row,box,valid).then(bytes=>{
   if(!valid())return
   write('جاري التفريغ…')
   const conn=chrome.runtime.connect({name:'studio'});port=conn
   let waiting=true
   const send=op=>{waiting=true;write('جاري التفريغ…');conn.postMessage({op})}
   conn.onDisconnect.addListener(()=>{void chrome.runtime.lastError;if(valid()&&waiting&&conn===port)fail('تعذر الاتصال بمساعد Voice Lens')})
   conn.onMessage.addListener(m=>{
    if(!valid()||conn!==port)return conn.disconnect()
    waiting=false
    if(m.confirm){write('الفويس أطول من ١٥ دقيقة ('+Math.ceil(m.confirm/60)+' دقيقة). نبدأ؟');action('فرّغ',()=>send('approve'));action('إلغاء',()=>{conn.disconnect();reset()})}
    else if(m.note){write((m.note.saved===false?'تعذر الحفظ · ':'')+m.note.text)
     action('نسخ',async()=>{try{await navigator.clipboard.writeText(m.note.text)}catch{write(m.note.text+'\nحدّد النص للنسخ')}})
     if(m.note.cached)action('إعادة التفريغ',()=>send('retry'))
     action('إغلاق',()=>{conn.disconnect();reset()})
    }else if(m.failed){write(m.failed);action('إعادة',()=>send('retry'));action('Antigravity',()=>send('agy'))}
    else fail(m.error)
   })
   for(let i=0;i<bytes.length;i+=49152)conn.postMessage({chunk:btoa(String.fromCharCode(...bytes.subarray(i,i+49152)))})
   conn.postMessage({op:'end'})
  }).catch(e=>{if(valid())fail('تعذّر قراءة التسجيل. جرّب تشغيله لحظة ثم إعادة المحاولة أو اختياره من برنامج ويندوز.')})
 }
 function reset(){area.replaceChildren();action('▥  فرّغ',start)}
 reset()
 const parent=whatsapp?box:box.querySelector('.message-content,.bubble-content,.content-inner')||box
 parent.append(host)
 attached.set(host,()=>{if(!valid()){port?.disconnect();host.remove()}})
}
let pending=false
function scan(){
 pending=false
 document.querySelectorAll('.vlStudio').forEach(h=>attached.get(h)?.())
 if(whatsapp){
  document.querySelectorAll('#main [data-id]').forEach(row=>{
   if(row.querySelector(waVoice)&&!row.querySelector('video')&&!row.closest('[data-testid="quoted-message"]'))add(row)
  })
  return
 }
 document.querySelectorAll('.Audio .voice-duration,.audio-waveform,.voice-message,.VoiceMessage,.voice-message-waveform,.Audio .waveform,.voice .waveform,.audio-message .waveform,.Audio.voice,.media-inner audio').forEach(x=>{
 const r=x.closest(selector);if(r)add(r)
 })
}
new MutationObserver(()=>{if(!pending){pending=true;setTimeout(scan,220)}}).observe(document.body,{childList:true,subtree:true,attributes:whatsapp,attributeFilter:whatsapp?["data-id","data-icon"]:undefined})
window.addEventListener('hashchange',scan);scan()
