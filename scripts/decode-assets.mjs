// 还原 assets-b64-parts/ 中的二进制素材（推送通道只支持 UTF-8 文本）
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { dirname } from 'path';
const files = [
  ["src/assets/celebrate.webm", ["src__assets__celebrate.webm.b64.part00"]],
  ["src/assets/coffee.webm", ["src__assets__coffee.webm.b64.part00"]],
  ["src/assets/coffee-refill.webm", ["src__assets__coffee-refill.webm.b64.part00"]],
  ["src/assets/stretch.webm", ["src__assets__stretch.webm.b64.part00"]],
  ["src/assets/yawn.webm", ["src__assets__yawn.webm.b64.part00"]],
  ["src/assets/idle-rich.webm", ["src__assets__idle-rich.webm.b64.part00"]],
  ["src/assets/idle.webm", ["src__assets__idle.webm.b64.part00"]],
  ["src/assets/making.webm", ["src__assets__making.webm.b64.part00"]],
  ["src/assets/newyear.webm", ["src__assets__newyear.webm.b64.part00"]],
  ["src/assets/sheep/sheep-graze.webm", ["src__assets__sheep__sheep-graze.webm.b64.part00"]],
  ["src/assets/sheep/sheep-jump.webm", ["src__assets__sheep__sheep-jump.webm.b64.part00"]],
  ["src/assets/sheep/sheep-sleep.webm", ["src__assets__sheep__sheep-sleep.webm.b64.part00"]],
  ["src/assets/sheep/sheep-wave.webm", ["src__assets__sheep__sheep-wave.webm.b64.part00"]],
  ["src/assets/sheep/sheep-working.webm", ["src__assets__sheep__sheep-working.webm.b64.part00"]],
  ["src/assets/sheep/sheep-making.webm", ["src__assets__sheep__sheep-making.webm.b64.part00"]],
  ["src/assets/sheep/sheep.png", ["src__assets__sheep__sheep.png.b64.part00"]],
  ["src/assets/sheep-newyear-fireworks.webm", ["src__assets__sheep-newyear-fireworks.webm.b64.part00", "src__assets__sheep-newyear-fireworks.webm.b64.part01"]],
  ["src/assets/sleep.webm", ["src__assets__sleep.webm.b64.part00"]],
  ["src/assets/taige.png", ["src__assets__taige.png.b64.part00"]],
  ["src/assets/waking.webm", ["src__assets__waking.webm.b64.part00"]],
  ["src/assets/working.webm", ["src__assets__working.webm.b64.part00"]],
  ["src-tauri/icons/128x128.png", ["src-tauri__icons__128x128.png.b64.part00"]],
  ["src-tauri/icons/256x256.png", ["src-tauri__icons__256x256.png.b64.part00"]],
  ["src-tauri/icons/32x32.png", ["src-tauri__icons__32x32.png.b64.part00"]],
  ["src-tauri/icons/icon.ico", ["src-tauri__icons__icon.ico.b64.part00"]],
  ["src-tauri/icons/icon.png", ["src-tauri__icons__icon.png.b64.part00"]],
];
for (const [rel, parts] of files) {
  const b64 = parts.map(p => readFileSync('assets-b64-parts/' + p, 'utf8')).join('').replace(/\s+/g, '');
  mkdirSync(dirname(rel), { recursive: true });
  writeFileSync(rel, Buffer.from(b64, 'base64'));
  console.log('decoded', rel);
}
