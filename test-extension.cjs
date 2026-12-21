const {chromium}=require('playwright')
const assert=require('node:assert/strict')
;(async()=>{
const browser=await chromium.launch({channel:'chrome',headless:true})
try{
const p=await browser.newPage()
p.on('pageerror',e=>console.log(e.message))
await p.route('**/*',r=>r.fulfill({contentType:'text/html',body:'<div id="main"><div data-id="A"><button id="play"><span data-icon="audio-play"></span></button></div><div data-id="B"><audio></audio></div><div data-id="C"><audio></audio><i data-icon="view-once"></i></div><div data-id="D">text</div></div>'}))
await p.goto('https://web.whatsapp.com/')
await p.evaluate(()=>{
 const shadow=Element.prototype.attachShadow
 Element.prototype.attachShadow=function(){return shadow.call(this,{mode:'open'})}
 window.sent=[]
 chrome.runtime={connect(){let reply;return {disconnect(){},onDisconnect:{addListener(){}},onMessage:{addListener(f){reply=f}},postMessage(m){if(m.chunk)sent.push(atob(m.chunk));else reply({note:{text:'OK'}})}}}}
 const url=x=>URL.createObjectURL(new Blob([x],{type:'audio/ogg'}))
 document.querySelector('audio').src=url('B')
 const a=new Audio()
 Object.defineProperties(a,{paused:{value:false},src:{value:url('A')}})
 HTMLMediaElement.prototype.play=async()=>{}
 document.querySelector('#play').onclick=()=>{document.querySelector('span').dataset.icon='audio-pause';a.play()}
})
for(const path of ['extension/whatsapp.js','extension/button.js'])await p.addScriptTag({content:'(()=>{'+require('node:fs').readFileSync(path,'utf8')+'\n})()'} )
assert.equal(await p.locator('.vlStudio').count(),2)
for(const id of ['A','B']){
 const locator=p.locator('[data-id="'+id+'"] .vlStudio')
 await locator.locator('button').click({timeout:3000})
 await locator.getByText('OK').waitFor({timeout:4000})
}
assert.deepEqual(await p.evaluate(()=>sent),['A','B'])
console.log('PASS detached and inline audio, protected and text excluded')
await p.goto('https://web.telegram.org/k/')
await p.evaluate(()=>{
 document.body.innerHTML='<div class="bubble"><div class="Audio voice"><audio></audio></div></div>'
 document.querySelector('audio').src=URL.createObjectURL(new Blob(['Telegram']))
 window.sent=[]
 const shadow=Element.prototype.attachShadow
 Element.prototype.attachShadow=function(){return shadow.call(this,{mode:'open'})}
 chrome.runtime={connect(){return {disconnect(){},onDisconnect:{addListener(){}},onMessage:{addListener(){}},postMessage(m){if(m.chunk)sent.push(atob(m.chunk))}}}}
})
for(const path of ['extension/voice.js','extension/button.js'])await p.addScriptTag({content:'(()=>{'+require('node:fs').readFileSync(path,'utf8')+'\n})()'} )
await p.locator('.vlStudio button').click({timeout:3000})
await p.waitForFunction(()=>sent.length===1,null,{timeout:3000})
assert.deepEqual(await p.evaluate(()=>sent),['Telegram'])
console.log('PASS Telegram inline audio')
}finally{await browser.close()}
})()
