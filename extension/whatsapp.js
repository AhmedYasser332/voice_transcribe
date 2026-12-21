// WhatsApp can play a voice note through an Audio object outside the message.
;(() => {
  const playIcon = '[data-icon^="audio-play"],[data-testid="audio-play"],[data-icon="play"],[data-icon="play-circle"],[data-icon="play-refreshed"],[aria-label="Play voice message" i]'
  const pauseIcon = '[data-icon^="audio-pause"],[data-testid="audio-pause"],[data-icon="pause"],[data-icon="pause-circle"],[data-icon="pause-refreshed"],[aria-label="Pause voice message" i]'
  const clips = new WeakMap()
  let cancel
  const local = url => url?.startsWith('blob:https://web.whatsapp.com/')
  function requested(event) {
    const row = event.target
    if (!(row instanceof HTMLElement) || !row.matches('#main [data-id]') || !row.isConnected) return
    if (row.querySelector('[data-icon*="view-once"],[data-icon*="once-view"],[data-icon*="viewonce"],video')) return
    return row
  }
  document.addEventListener('vl:source', event => {
    const row = requested(event)
    if (!row) return
    const audio = row.querySelector('audio')
    const clip = clips.get(row)
    const url = audio?.currentSrc || audio?.src || (clip?.id === row.dataset.id && clip?.url)
    if (typeof url === 'string' && local(url)) {
      row.dispatchEvent(new CustomEvent('vl:media', {detail:url}))
    }
  }, true)

  document.addEventListener('vl:load', event => {
    const row = requested(event)
    if (!row || !navigator.userActivation.isActive) return
    cancel?.()
    const id = row.dataset.id
    clips.delete(row)
    const proto = HTMLMediaElement.prototype
    const play = proto.play
    let clicked = false, downloaded = false, candidate
    const valid = () => row.isConnected && row.dataset.id === id && cancel === stop
    function stop() {
      clearInterval(timer)
      clearTimeout(limit)
      if (proto.play === observePlay) proto.play = play
      if (cancel === stop) cancel = undefined
    }
    function observePlay(...args) {
      const result = play.apply(this, args)
      if (clicked && this instanceof HTMLAudioElement) {
        if (this.isConnected && !row.contains(this) && this.closest("[data-id]")) return result
        Promise.resolve(result).then(() => {
          if (!valid() || this.paused) return
          if (candidate && candidate !== this) return stop()
          candidate = this
        }).catch(() => {})
      }
      return result
    }
    function tick() {
      if (!valid()) return stop()
      if (!clicked) {
        const icon = row.querySelector(playIcon)
        if (icon) {
          clicked = true
          proto.play = observePlay
          ;(icon.closest('button,[role="button"]') || icon).click()
        } else if (!downloaded) {
          const download = row.querySelector('[data-icon="audio-download"],[data-icon="download"]')
          if (download) {
            downloaded = true
            ;(download.closest('button,[role="button"]') || download).click()
          }
        }
        return
      }
      if (!candidate || candidate.paused || !row.querySelector(pauseIcon)) return
      const url = candidate.currentSrc || candidate.src
      if (!local(url)) return
      clips.set(row, {id, url})
      stop()
      candidate.pause()
    }
    cancel = stop
    const timer = setInterval(tick, 50)
    const limit = setTimeout(stop, 15000)
    tick()
  }, true)
})()
