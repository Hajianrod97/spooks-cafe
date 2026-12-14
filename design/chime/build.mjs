// The phone's phase-end chime: a soft bell made from a few decaying sine partials, written as a
// 16-bit mono WAV that Android's notification channel plays (res/raw/chime.wav). Synthesized here
// so it's ours outright, with no download or licence to track. (`Glass.aiff` is a macOS file.)
// Run: node design/chime/build.mjs
import { mkdirSync, writeFileSync } from "node:fs";

const RATE = 44100;
const SECONDS = 1.3;
const FUNDAMENTAL = 880; // A5
// A struck bell's partials sit at inharmonic ratios; the higher ones die away faster.
const PARTIALS = [
  { ratio: 1, gain: 1, decay: 0.55 },
  { ratio: 2.0, gain: 0.5, decay: 0.4 },
  { ratio: 2.76, gain: 0.3, decay: 0.28 },
  { ratio: 5.4, gain: 0.12, decay: 0.16 },
];
const ATTACK = 0.004; // avoids a click at the start
const RELEASE = 0.08; // fades the tail to exact silence
const PEAK = 0.6; // of full scale: audible but not startling

const n = Math.round(RATE * SECONDS);
const samples = new Float64Array(n);
for (let i = 0; i < n; i++) {
  const t = i / RATE;
  let v = 0;
  for (const { ratio, gain, decay } of PARTIALS) {
    v += gain * Math.exp(-t / decay) * Math.sin(2 * Math.PI * FUNDAMENTAL * ratio * t);
  }
  const fadeIn = Math.min(1, t / ATTACK);
  const fadeOut = Math.min(1, (SECONDS - t) / RELEASE);
  samples[i] = v * fadeIn * fadeOut;
}
const top = Math.max(...samples.map(Math.abs));

const data = Buffer.alloc(n * 2);
for (let i = 0; i < n; i++) data.writeInt16LE(Math.round((samples[i] / top) * PEAK * 32767), i * 2);

const header = Buffer.alloc(44);
header.write("RIFF", 0);
header.writeUInt32LE(36 + data.length, 4);
header.write("WAVEfmt ", 8);
header.writeUInt32LE(16, 16); // PCM header size
header.writeUInt16LE(1, 20); // PCM
header.writeUInt16LE(1, 22); // mono
header.writeUInt32LE(RATE, 24);
header.writeUInt32LE(RATE * 2, 28); // bytes per second
header.writeUInt16LE(2, 32); // bytes per frame
header.writeUInt16LE(16, 34);
header.write("data", 36);
header.writeUInt32LE(data.length, 40);

const out = "src-tauri/gen/android/app/src/main/res/raw";
mkdirSync(out, { recursive: true });
writeFileSync(`${out}/chime.wav`, Buffer.concat([header, data]));
console.log(`wrote ${out}/chime.wav (${header.length + data.length} bytes)`);
