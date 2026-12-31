# 太歌桌面宠物 · Tauri 版（v2.0.0）

从 Electron v1.4.0 重写为 Tauri v2 + 系统 WebView2，目标安装包 ≤15MB（预计 5~8MB：
动画素材已从 17.8MB 瘦身到 2.4MB，Tauri 运行时约 3~5MB，NSIS LZMA 压缩后更小）。

**当前状态：本地工程已完成，未推送 GitHub、未发 Release，等用户验证后再上线。**

## 功能对照（与 Electron 1.4 一一对应）

| 功能 | Electron 1.4 | Tauri 2.0 |
|---|---|---|
| 透明无边框置顶窗口、拖动 | BrowserWindow | WebviewWindow（transparent/decorations:false） |
| 点击庆祝 / 双击工作 / 新年点击彩纸 | 前端状态机 | 同一前端逻辑原样复用 |
| 右键菜单（大小/陪它玩/喝咖啡/休息/自己活动/久坐提醒/置顶/跟随打字/开机自启/新年皮肤/检查更新/更新源/退出） | Electron Menu | Tauri 原生 Menu + CheckMenuItem |
| 跟随打字（只测节奏不记内容） | uiohook-napi | Rust `SetWindowsHookEx(WH_KEYBOARD_LL)`，回调不读键值 |
| 久坐提醒 50 分钟 / 打字爆发 3 分钟停后喝咖啡 | 主进程状态机 | Rust 后台线程状态机 |
| 自动休息（10 分钟）/ 自主活动 / 散步 | 主进程 | Rust 后台线程 |
| 新年皮肤 12.31–1.3 自动、跨午夜切换、首次气泡 | 主进程 | Rust（GetLocalTime 本地日期） |
| 设置持久化 | `%APPDATA%\太歌桌面宠物\settings.json` | **同一路径同一字段**（含 updateFeedUrl） |
| 单实例 | requestSingleInstanceLock | tauri-plugin-single-instance |
| 开机自启 | loginItemSettings | tauri-plugin-autostart |
| 自动更新 | electron-updater + latest.yml | tauri-plugin-updater + latest.json（签名校验） |
| 更新源镜像 | settings.updateFeedUrl 目录 | 同一设置，目录里找 latest.json |
| 进程名 | 太歌桌面宠物.exe | 太歌桌面宠物.exe（productName） |
| 新年动画 | 旧版（挥爪无肉垫） | **肉垫版**（深蓝底逐帧抠图转透明 webm） |

## 从 1.4 平滑升级方案

1. Release 里同时放四件套：`TaigePet-Setup-2.0.0.exe`、`.exe.sig`、`latest.json`、`latest.yml`。
2. Electron 1.4 的 electron-updater 读 `latest.yml`（含 exe 的 sha512，base64；
   由 `scripts/make-latest-yml.mjs` 生成），把 Tauri 版 NSIS 安装包当普通安装包下载后 `/S` 运行。
3. 安装包预装钩子（`src-tauri/nsis/hooks.nsh`）：
   - 记录旧版是否开过开机自启；
   - 静默卸载 `%LOCALAPPDATA%\Programs\太歌桌面宠物` 的 Electron 旧版并清理残留目录；
   - 清理早期手动安装版注册表残留；
   - 装完后若旧版开过自启，把 Run 项指向新版 exe；
   - **不碰** `%APPDATA%\太歌桌面宠物\settings.json`，设置（含镜像更新源）无缝继承。
4. 之后更新走 Tauri 自己的 updater（latest.json + minisign 签名校验）。
5. 镜像源用户：镜像目录需同时同步 exe / latest.json / latest.yml 三个文件，
   1.4 读 latest.yml、2.0 读 latest.json，互不干扰。

## 上线步骤（用户手动完成的部分）

1. 把本工程推到 GitHub 仓库（可沿用 `Zevin0319/taige-pet`，注意先备份 Electron 版代码；
   或新建仓库）。**不要**提交 `TAURI_SIGNING_PRIVATE_KEY.txt`（已在 .gitignore）。
2. 把 `.github/workflows/release-tauri.yml` 放进仓库（Muse GitHub App 写不了该路径，需手动）。
3. 仓库 Settings → Secrets and variables → Actions 新增：
   - `TAURI_SIGNING_PRIVATE_KEY`：`TAURI_SIGNING_PRIVATE_KEY.txt` 的全部内容
     （与 tauri.conf.json 里已写入的公钥配对；私钥文件交付后请妥善保管并从本地删除副本）
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`：留空（本密钥无密码）
4. 推送 `v2.0.0` 标签或手动 Run workflow → windows-latest 构建 → 生成 **draft** Release，
   检查产物后手动 Publish。
5. 先在自己电脑上验证：1.4 检查更新 → 自动升级到 2.0 → 设置/镜像源/自启都在、无双份残留；
   公司网络镜像源再测一遍。

## 本地开发

```bash
npm install
npm run dev     # 需要 Windows + WebView2（Win10 1803+/Win11 自带或自动下载 bootstrapper）
npm run build   # 产出 NSIS 安装包
```

## 已知风险 / 待真机验证

- Windows 真机未验证：透明窗口、WebView2 播放 alpha webm、键盘钩子、右键菜单勾选状态、
  NSIS 迁移钩子、electron-updater 拉起安装包、Tauri updater 签名校验。
- 设置里 x/y 在 Electron 版是 DIP 坐标、Tauri 版按物理像素存；高 DPI 下首次启动位置可能偏移，
  已做工作区钳制，拖一次即修正。
- WebView2 采用 downloadBootstrapper：极少数没装 WebView2 的机器安装时需联网下载运行时。
- 更新弹窗行为与 Electron 版略有不同：下载完成后弹窗确认，选「稍后」则下次检查再提示
  （Electron 版是退出时自动装）。

## 皮肤系统（2.0 新增，用户定稿三款独立不混搭）

1. **牛马上班**（默认）：耳机 + 键盘 + 咖啡，全部原有动作。
2. **限定新年**：红围巾 + 小红帽 + 福袋 + 挥爪肉垫（肉垫版动画，无羊元素），
   12月31日–1月3日自动启用（菜单「限定新年」可 auto/on/off），点击撒红金彩纸。
3. **春节羊**：绵羊装 + 小白角，情景动作吃草/跳栅栏/草地睡觉/挥爪（动画待补，
   清单见 `src/assets/sheep/README.md`，占位期静态图 + 呼吸浮动）；
   **放烟花动画归春节羊**，点击春节羊触发（深蓝夜空圆角卡片式呈现，
   色键会伤烟花细丝故不抠图）。

右键菜单「皮肤」三选一：牛马上班 / 春节羊 / 限定新年；选前两者自动关限定新年叠加。
设置存 settings.json：`skin`（default/sheep，2.0 新字段）+ `newYearSkin`（auto/on/off，沿用旧字段）。

## 姿势规范（2026-12-31 用户定稿）
默认猫咪蹲坐（后腿蹲坐、前爪着地），不要直立站立。现有 idle/idle-rich/working/celebrate/coffee/making/waking/newyear 动画抽帧均为蹲坐；春节羊占位图已改为蹲坐。色调写死牛马上班灰蓝色，禁止加深偏蓝；左前腿一块灰蓝、背部大块灰蓝、尾巴灰蓝、下巴小块贴下唇、粉肉垫、咖啡单根吸管。

## 游戏区（桌宠内置，非独立 Space）

右键菜单「游戏区 🎮」→ 独立游戏窗口（520×640，`src/games.html`），宠物本体不动，关窗（或点「✕ 回宠物」）即回到宠物；窗口已开时再选游戏直接切换。capabilities 已含 `game` 窗口与 `core:window:allow-close`。

| 游戏 | 皮肤 | 玩法 |
|---|---|---|
| ☕ 接咖啡 | 牛马上班（蹲坐） | 鼠标/←→ 移动接咖啡豆(+1)/咖啡杯(+5)，躲键盘帽，3 条命，速度递增 |
| 🐑 跳栅栏 | 春节羊（蹲坐小白角，不露蓝毛） | 空格/↑/点击跳栅栏，越跳越快，每过 5 栏放烟花，撞栏结束 |
| ⌨️ 打字大作战 | 牛马上班（蹲坐） | 敲键盘打出下落单词(+10/词)，漏掉扣命，速度递增 |

通用：计分 + 本局最高分（关窗重置）、⏸ 暂停（P/Esc）、↻ 重开、游戏结束结算。太歌一律蹲坐原图，色调锁定牛马上班灰蓝，不重新着色。

### 游戏区品质（精致版，非预览粗糙版）
- 真实素材：太歌蹲坐原图（牛马上班/春节羊），带地面影子、呼吸浮动、挤压拉伸（接物/落地）、移动倾斜、跳跃姿态倾斜；色调锁定灰蓝不重绘。
- 场景：接咖啡=咖啡馆（窗/吊灯光晕/货架/吧台），道具为矢量绘制咖啡豆/金豆/冒热气咖啡杯/带字母键盘帽；跳栅栏=草原（太阳/云/双层视差远山/草叶摇摆/小花/木纹栅栏）；打字=办公室（白板/城市窗/盆栽/桌面 + 全键盘高亮当前键）。
- 系统：连击倍率 x1~x5（连击条衰减）、关卡递进（横幅+速度/生成率提升、关卡进度条）、3 条命、粒子（接物火花/烟花/结算）、飘分、受击震屏+红晕、开始/暂停/结算覆盖层（最高连击/关卡/打字准确率/新纪录徽章）。
- 音效：WebAudio 合成（接物音高随连击升高、金豆琶音、跳跃/落地、打字咔哒、升级/结算），🔊 开关持久化。
- 持久化：最高分与音效开关存 settings.json（`gameBestCoffee/Fence/Typing`、`gameSound`，Rust 命令 game_get_scores/game_save_score/game_set_sound）；浏览器预览回退 localStorage。
- 操作：鼠标平滑跟随 + ←→/AD 按住移动；跳栅栏空格/↑/W/点击且按住跳更高；打字物理键盘；P/Esc 暂停，失焦自动暂停；DPR 高清渲染。
- 演示截图参数：`games.html?game=coffee|fence|typing&demo=1` 直接开局预置画面。
