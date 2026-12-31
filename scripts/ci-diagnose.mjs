// CI 自诊断：把编译错误打成 GitHub annotation（日志需登录才能看，annotation 公开可读）
import { spawnSync } from 'child_process';
import { existsSync } from 'fs';
const esc = s => s.replace(/%/g, '%25').replace(/\r/g, '%0D').replace(/\n/g, '%0A');
const key = process.env.TAURI_SIGNING_PRIVATE_KEY || '';
console.log(`::notice::signing key present=${key.length > 0} len=${key.length} b64ok=${/^[A-Za-z0-9+/=\s]+$/.test(key)}`);
for (const f of ['src-tauri/icons/icon.ico','src-tauri/icons/32x32.png','src/index.html','src-tauri/nsis/hooks.nsh'])
  console.log(`::notice::exists ${f}=${existsSync(f)}`);
const r = spawnSync('cargo', ['check', '--manifest-path', 'src-tauri/Cargo.toml'], { encoding: 'utf8', maxBuffer: 64*1024*1024 });
const out = (r.stdout || '') + (r.stderr || '');
console.log(`::notice::cargo check exit=${r.status}`);
if (r.status !== 0) {
  const lines = out.split('\n').filter(l => /^(error|warning: unused)/.test(l) || l.includes('-->')).slice(0, 30);
  for (const l of lines) console.log(`::error::${esc(l)}`);
  if (!lines.length) console.log(`::error::${esc(out.slice(-1500))}`);
}
process.exit(0);
