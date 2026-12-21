chrome.runtime.onConnect.addListener(p=>{
 if(p.name!=='studio'||p.sender?.origin!=='https://web.telegram.org'||p.sender.frameId!==0)return p.disconnect()
 const host=chrome.runtime.connectNative('local.voicelens')
 p.onMessage.addListener(m=>host.postMessage(m))
 host.onMessage.addListener(m=>p.postMessage(m))
 p.onDisconnect.addListener(()=>host.disconnect())
 host.onDisconnect.addListener(()=>{void chrome.runtime.lastError;p.disconnect()})
})