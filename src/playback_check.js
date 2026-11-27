(async () => {
  const sampleRate = 8000;
  const samples = 4 * sampleRate;
  const buffer = new ArrayBuffer(44 + samples * 2);
  const view = new DataView(buffer);
  function tag(offset, text) {
    new Uint8Array(buffer, offset, text.length).set(new TextEncoder().encode(text));
  }
  tag(0, 'RIFF'); view.setUint32(4, buffer.byteLength - 8, true);
  tag(8, 'WAVEfmt '); view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true); view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true); view.setUint16(34, 16, true);
  tag(36, 'data'); view.setUint32(40, samples * 2, true);
  for (let i = 0; i < samples; i++) view.setInt16(44 + i * 2, 5000 * Math.sin(i * 2 * Math.PI * 440 / sampleRate), true);
  const files = new DataTransfer();
  files.items.add(new File([buffer], 'tone.wav', {type: 'audio/wav'}));
  const input = document.querySelector('#file');
  input.files = files.files;
  input.dispatchEvent(new Event('change'));
  await player.play();
  await new Promise(resolve => setTimeout(resolve, 250));
  const start = performance.now(), position = player.currentTime;
  await new Promise(resolve => setTimeout(resolve, 1500));
  const rate = (player.currentTime - position) * 1000 / (performance.now() - start);
  await fetch(Math.abs(rate - 0.5) < 0.06 && player.preservesPitch ? '/passed' : '/failed');
})().catch(() => fetch('/failed'));
