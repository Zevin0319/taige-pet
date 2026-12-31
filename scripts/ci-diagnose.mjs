// CI 自诊断 v2：annotation 公开可读（日志需登录）
import { spawnSync } from 'child_process';
import { existsSync, writeFileSync, readFileSync, statSync } from 'fs';
const esc = s => String(s).replace(/%/g, '%25').replace(/\r/g, '%0D').replace(/\n/g, '%0A');
const note = s => console.log(`::notice::${esc(s)}`);
const err = s => console.log(`::error::${esc(s)}`);
const key = process.env.TAURI_SIGNING_PRIVATE_KEY || '';
const pw = process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD;
note(`signing key present=${key.length > 0} len=${key.length} b64ok=${/^[A-Za-z0-9+/=\s]+$/.test(key)} passwordEnv=${pw === undefined ? 'unset' : 'set'} passwordLen=${pw ? pw.length : 0}`);
for (const f of ['src-tauri/icons/icon.ico','src-tauri/icons/32x32.png','src/index.html','src/games.html','src-tauri/nsis/hooks.nsh','src-tauri/Cargo.lock'])
  note(`exists ${f}=${existsSync(f)}${existsSync(f) ? ' size=' + statSync(f).size : ''}`);
// icon.ico header check
try { const b = readFileSync('src-tauri/icons/icon.ico'); note(`ico header=${b.slice(0,4).toString('hex')} count=${b.readUInt16LE(4)}`); } catch(e){ err('ico read '+e.message); }
// signer test on dummy file, exactly as tauri build would (env key+password)
try {
  writeFileSync('ci-dummy.txt', 'taige-ci-test');
  const s = spawnSync('tauri', ['signer', 'sign', 'ci-dummy.txt'], { encoding: 'utf8', shell: true, timeout: 120000 });
  note(`signer test exit=${s.status} sigExists=${existsSync('ci-dummy.txt.sig')}`);
  const so = ((s.stdout||'') + (s.stderr||'')).trim().slice(-800);
  if (s.status !== 0) err('signer: ' + so); else note('signer out: ' + so.slice(-200));
} catch(e){ err('signer spawn '+e.message); }
// NSIS makensis availability
const m = spawnSync('makensis', ['/VERSION'], { encoding: 'utf8', shell: true, timeout: 30000 });
note(`makensis exit=${m.status} out=${((m.stdout||'')+(m.stderr||'')).trim().slice(0,100)}`);
const r = spawnSync('cargo', ['check', '--manifest-path', 'src-tauri/Cargo.toml'], { encoding: 'utf8', maxBuffer: 64*1024*1024 });
const out = (r.stdout || '') + (r.stderr || '');
note(`cargo check exit=${r.status}`);
if (r.status !== 0) {
  const lines = out.split('\n').filter(l => /^error/.test(l) || l.includes('-->')).slice(0, 30);
  for (const l of lines) err(l);
  if (!lines.length) err(out.slice(-1500));
}
process.exit(0);
