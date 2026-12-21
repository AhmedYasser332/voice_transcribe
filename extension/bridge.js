chrome.runtime.onConnect.addListener(p=>{
 if(p.name!=='studio'||!['https://web.telegram.org','https://web.whatsapp.com'].includes(p.sender?.origin)||p.sender.frameId!==0)return p.disconnect()
 const host=chrome.runtime.connectNative('local.voicelens')
 p.onMessage.addListener(m=>host.postMessage(m.op==='end'?{op:'end',source:p.sender.origin==='https://web.whatsapp.com'?'WhatsApp Web':'Telegram'}:m))
 host.onMessage.addListener(m=>p.postMessage(m))
 p.onDisconnect.addListener(()=>host.disconnect())
 host.onDisconnect.addListener(()=>{void chrome.runtime.lastError;p.disconnect()})
})