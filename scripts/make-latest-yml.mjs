#!/usr/bin/env node
// 生成 Electron 版 electron-updater 兼容的 latest.yml
// 用法: node scripts/make-latest-yml.mjs <version> <setup.exe 路径> [输出路径=release/latest.yml]
// sha512 为安装包文件内容的 SHA-512，base64 编码（electron-updater 校验格式）。
// Electron 1.4 用户检查更新时读到此文件，下载 Tauri 版 NSIS 安装包并 /S 运行，
// 安装包内的迁移钩子负责静默卸载旧版、保留设置 —— 实现 1.4 → 2.0 平滑升级。
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync, statSync, mkdirSync } from 'node:fs';
import { basename, dirname } from 'node:path';

const [version, exePath, outPath = 'release/latest.yml'] = process.argv.slice(2);
if (!version || !exePath) {
  console.error('用法: node make-latest-yml.mjs <version> <setup.exe> [out]');
  process.exit(1);
}
const buf = readFileSync(exePath);
const sha512 = createHash('sha512').update(buf).digest('base64');
const size = statSync(exePath).size;
const name = basename(exePath);
const yml = [
  `version: ${version}`,
  `files:`,
  `  - url: ${name}`,
  `    sha512: ${sha512}`,
  `    size: ${size}`,
  `path: ${name}`,
  `sha512: ${sha512}`,
  `releaseDate: '${new Date().toISOString()}'`,
  '',
].join('\n');
mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, yml);
console.log(`wrote ${outPath} (version=${version}, size=${size})`);
