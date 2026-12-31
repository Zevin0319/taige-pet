#!/usr/bin/env node
// 生成 Tauri 版自动更新清单 latest.json
// 用法: node scripts/make-latest-json.mjs <version> <setup 文件名> <sig 文件路径> [输出路径=release/latest.json]
// 下载地址默认指向 GitHub Releases latest；走镜像源的用户由 settings.updateFeedUrl
// 指向同一目录，目录里同时放 exe / latest.json / latest.yml 即可双通道兼容。
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname } from 'node:path';

const [version, setupName, sigPath, outPath = 'release/latest.json'] = process.argv.slice(2);
if (!version || !setupName) {
  console.error('用法: node make-latest-json.mjs <version> <setupName> <sigPath> [out]');
  process.exit(1);
}
const signature = sigPath && existsSync(sigPath) ? readFileSync(sigPath, 'utf8').trim() : '';
if (!signature) console.warn('警告: 未找到 .sig 签名文件，latest.json 的 signature 为空，Tauri 更新将校验失败');
const manifest = {
  version,
  notes: `太歌桌面宠物 v${version}`,
  pub_date: new Date().toISOString(),
  platforms: {
    'windows-x86_64': {
      signature,
      url: `https://github.com/Zevin0319/taige-pet/releases/latest/download/${setupName}`,
    },
  },
};
mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, JSON.stringify(manifest, null, 2));
console.log(`wrote ${outPath} (version=${version})`);
