// Telegram K keeps its media element on the voice component.
document.addEventListener('vl:source',event=>{
 const node=event.target
 if(!(node instanceof HTMLElement))return
 const audio=node.audio || node.querySelector('audio')
 const src=audio?.currentSrc||audio?.src
 if(src)node.dispatchEvent(new CustomEvent('vl:media',{detail:src}))
},true)

// Web A uses a detached Audio. Bind it only during the requested row's play transition.
let pending=false
const loaded=new WeakMap()
document.addEventListener('vl:source',e=>{
 const src=loaded.get(e.target)
 if(src && src.stamp===location.href && src.message===e.target.closest('.Message')?.id)e.target.dispatchEvent(new CustomEvent('vl:media',{detail:src.url}))
},true)
document.addEventListener('vl:load',e=>{
 const row=e.target
 if(!navigator.userActivation.isActive||pending||!row.isConnected)return
 if(location.pathname.startsWith('/k/')){
  if(!row.audio?.src)row.querySelector('.audio-toggle')?.click()
  return
 }
 const button=row.querySelector('.toggle-play')
 if(!button||!row.matches('.Audio')||!row.closest('.Message'))return
 const label=button.getAttribute('aria-label')
 const proto=HTMLMediaElement.prototype,play=proto.play
 pending=true
 function restore(){if(proto.play===onPlay)proto.play=play;pending=false}
 function onPlay(...args){
  const result=play.apply(this,args)
  if(this instanceof HTMLAudioElement)Promise.resolve(result).then(()=>{
   setTimeout(()=>{
    if(proto.play!==onPlay||!row.isConnected||label===button.getAttribute('aria-label')||this.paused)return
    loaded.set(row,{url:this.currentSrc,stamp:location.href,message:row.closest('.Message')?.id})
    this.pause();restore()
   },100)
  }).catch(()=>{})
  return result
 }
 proto.play=onPlay
 setTimeout(restore,3400)
 button.click()
},true)