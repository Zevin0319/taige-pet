// 把全部二进制素材打包成少数几个 assets-bundle-N.b64 单文件（推送通道只支持 UTF-8 文本，
// 且单次推送有体积上限；按素材边界分包，改哪个素材只重推它所在的包）。
// 用法：在仓库根目录运行 `node scripts/pack-assets.mjs`
// 产物：assets-bundle-*.b64 + 重写 scripts/decode-assets.mjs（内嵌清单，CI 只跑 decode）。
import { readFileSync, writeFileSync, readdirSync, unlinkSync } from 'fs';

const MAX_BUNDLE_CHARS = 3500000; // 单个包 base64 字符上限（约 3.4MB）

const files = [
  "src/assets/celebrate.webm",
  "src/assets/coffee.webm",
  "src/assets/coffee-refill.webm",
  "src/assets/stretch.webm",
  "src/assets/yawn.webm",
  "src/assets/idle-rich.webm",
  "src/assets/idle.webm",
  "src/assets/making.webm",
  "src/assets/newyear.webm",
  "src/assets/sheep/sheep-graze.webm",
  "src/assets/sheep/sheep-jump.webm",
  "src/assets/sheep/sheep-sleep.webm",
  "src/assets/sheep/sheep-wave.webm",
  "src/assets/sheep/sheep-working.webm",
  "src/assets/sheep/sheep-making.webm",
  "src/assets/sheep/sheep.png",
  "src/assets/sheep-newyear-fireworks.webm",
  "src/assets/sleep.webm",
  "src/assets/taige.png",
  "src/assets/waking.webm",
  "src/assets/working.webm",
  "src/assets/florist.png",
  "src/assets/florist-pick.webm",
  "src/assets/newyear-festive.webm",
  "src/assets/cursor-peek.webm",
  "src/assets/cursor-wiggle.webm",
  "src/assets/cursor-reach.webm",
  "src/assets/flowers/flower-tulip.png",
  "src/assets/flowers/flower-tulip-b.png",
  "src/assets/flowers/flower-daisy.png",
  "src/assets/flowers/flower-daisy-b.png",
  "src/assets/flowers/flower-rose.png",
  "src/assets/flowers/flower-rose-b.png",
  "src/assets/flowers/flower-sunflower.png",
  "src/assets/flowers/flower-sunflower-b.png",
  "src/assets/flowers/flower-lavender.png",
  "src/assets/flowers/flower-lavender-b.png",
  "src/assets/flowers/flower-peony.png",
  "src/assets/flowers/flower-peony-b.png",
  "src/assets/flowers/flower-hydrangea.png",
  "src/assets/flowers/flower-hydrangea-b.png",
  "src/assets/flowers/flower-orchid.png",
  "src/assets/flowers/flower-orchid-b.png",
  "src/assets/flowers/flower-blacktulip.png",
  "src/assets/flowers/flower-blacktulip-b.png",
  "src/assets/flowers/flower-bluerose.png",
  "src/assets/flowers/flower-bluerose-b.png",
  "src/assets/flowers/flower-himpoppy.png",
  "src/assets/flowers/flower-himpoppy-b.png",
  "src/assets/flowers/flower-juliet.png",
  "src/assets/flowers/flower-juliet-b.png",
  "src/assets/flowers/flower-peonyking.png",
  "src/assets/flowers/flower-peonyking-b.png",
  "src-tauri/icons/128x128.png",
  "src-tauri/icons/256x256.png",
  "src-tauri/icons/32x32.png",
  "src-tauri/icons/icon.ico",
  "src-tauri/icons/icon.png",
];

// 分包：按清单顺序贪心装箱，单个素材不跨包
const bundles = []; // [{chunks: [b64...], size}]
const manifest = []; // [path, bundleIdx, offset, length]
for (const rel of files) {
  const b64 = readFileSync(rel).toString('base64');
  let cur = bundles[bundles.length - 1];
  if (!cur || cur.size + b64.length > MAX_BUNDLE_CHARS) {
    cur = { chunks: [], size: 0 };
    bundles.push(cur);
  }
  manifest.push([rel, bundles.length - 1, cur.size, b64.length]);
  cur.chunks.push(b64);
  cur.size += b64.length;
}

// 清掉旧包文件，写新包
for (const f of readdirSync('.')) {
  if (/^assets-bundle-\d+\.b64$/.test(f)) unlinkSync(f);
}
bundles.forEach((b, i) => {
  writeFileSync(`assets-bundle-${i}.b64`, b.chunks.join(''));
  console.log(`assets-bundle-${i}.b64`, b.size, 'chars');
});

// 生成 decode-assets.mjs（CI 入口保持不变）
const decode = `// 从 assets-bundle-N.b64 素材包还原二进制素材（由 scripts/pack-assets.mjs 生成，勿手改清单）
// 素材改动后在本地重跑 pack-assets.mjs，再把变动的包文件和本文件一起推送即可。
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { dirname } from 'path';
const manifest = ${JSON.stringify(manifest)};
const cache = {};
for (const [rel, idx, off, len] of manifest) {
  if (!cache[idx]) cache[idx] = readFileSync('assets-bundle-' + idx + '.b64', 'utf8');
  mkdirSync(dirname(rel), { recursive: true });
  writeFileSync(rel, Buffer.from(cache[idx].slice(off, off + len), 'base64'));
  console.log('decoded', rel);
}
`;
writeFileSync('scripts/decode-assets.mjs', decode);
console.log('bundles:', bundles.length, '| assets:', manifest.length, '| decode-assets.mjs regenerated');
