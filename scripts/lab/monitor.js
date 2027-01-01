// Only send source indices back to the report. Never send URLs or image data.
const paths = arguments[0];
if (!window.__lab) {
  const events = [], frames = new WeakMap();
  const id = v => paths.findIndex(p => decodeURIComponent((v.currentSrc || v.src).split("?")[0]).endsWith("/" + p));
  for (const event of ["seeking","seeked","waiting","stalled","pause","playing","loadstart","ended","error"]) {
    document.addEventListener(event, e => {
      if (e.target.tagName === "VIDEO" && events.length < 200)
        events.push([performance.now(), id(e.target), event]);
    }, true);
  }
  const clock = () => {
    const readout = Array.from(document.querySelectorAll("div.tabular-nums"))
      .find(node => /^\d+:\d\d \/ \d+:\d\d$/.test(node.textContent.trim()));
    if (!readout) return null;
    const [m,s] = readout.textContent.trim().split(" / ")[0].split(":");
    return Number(m)*60 + Number(s);
  };
  window.__lab = () => ({
    displaySeconds:clock(), hidden:document.hidden,
    ms: performance.now(), events: events.splice(0),
    videos: Array.from(document.querySelectorAll("video")).filter(v => v.offsetWidth).map(v => {
      if (!frames.has(v) && v.requestVideoFrameCallback) {
        frames.set(v, 0);
        const tick = (_, info) => {
          frames.set(v, info.presentedFrames);
          if (v.isConnected) v.requestVideoFrameCallback(tick);
        };
        v.requestVideoFrameCallback(tick);
      }
      const q = v.getVideoPlaybackQuality?.();
      return {source:id(v), time:v.currentTime, paused:v.paused, seeking:v.seeking,
        ended:v.ended, ready:v.readyState, rate:v.playbackRate, frames:frames.get(v) ?? null,
        total:q?.totalVideoFrames ?? null, dropped:q?.droppedVideoFrames ?? null,
        buffered:Array.from({length:v.buffered.length},(_,i)=>[v.buffered.start(i),v.buffered.end(i)])};
    })
  });
}
return window.__lab();
