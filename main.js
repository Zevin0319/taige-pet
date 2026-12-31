const { app, BrowserWindow, Menu, ipcMain, screen, dialog, shell } = require('electron');
app.setName('太歌桌面宠物'); // 任务管理器/通知里显示中文名，而不是 Electron
const path = require('path');
const fs = require('fs');

const SIZES = { small: 160, medium: 220, large: 300 };
const DEFAULTS = { size: 'medium', alwaysOnTop: true, followTyping: true, selfActive: true, sedentaryReminder: true, x: null, y: null, updateFeedUrl: '', newYearSkin: 'auto' }; // auto=跨年期间自动开 / on / off

let win = null;
let settings = { ...DEFAULTS };
let settingsPath = null;
let saveTimer = null;

function loadSettings() {
  settingsPath = path.join(app.getPath('userData'), 'settings.json');
  try {
    const raw = fs.readFileSync(settingsPath, 'utf8');
    settings = { ...DEFAULTS, ...JSON.parse(raw) };
  } catch (_) {
    settings = { ...DEFAULTS };
  }
  if (!SIZES[settings.size]) settings.size = 'medium';
}

function saveSettings() {
  if (!settingsPath) return;
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    try {
      fs.mkdirSync(path.dirname(settingsPath), { recursive: true });
      fs.writeFileSync(settingsPath, JSON.stringify(settings, null, 2), 'utf8');
    } catch (_) { /* 桌面宠物不因保存失败打扰用户 */ }
  }, 250);
}

// —— 新年皮肤：12月31日~1月3日自动启用，菜单可手动开/关 ——
function isNewYearSeason(d) {
  d = d || new Date();
  const m = d.getMonth(), day = d.getDate();
  return (m === 11 && day === 31) || (m === 0 && day <= 3);
}
let newYearOn = false;
let newYearGreeted = false;
function effectiveNewYear() {
  if (settings.newYearSkin === 'on') return true;
  if (settings.newYearSkin === 'off') return false;
  return isNewYearSeason();
}
function applyNewYear(greet) {
  const next = effectiveNewYear();
  const changed = next !== newYearOn;
  newYearOn = next;
  sendToPet('pet:newyear', newYearOn);
  if (newYearOn && greet && !newYearGreeted) {
    newYearGreeted = true;
    setTimeout(() => sendToPet('pet:bubble', '新年快乐！🎆'), 800);
  }
  return changed;
}

function clampToWorkArea(x, y, size) {
  const display = screen.getDisplayNearestPoint({ x, y });
  const wa = display.workArea;
  return {
    x: Math.min(Math.max(x, wa.x - size + 60), wa.x + wa.width - 60),
    y: Math.min(Math.max(y, wa.y - size + 60), wa.y + wa.height - 60),
  };
}

function createWindow() {
  const size = SIZES[settings.size];
  const wa = screen.getPrimaryDisplay().workArea;
  let x = settings.x;
  let y = settings.y;
  if (typeof x !== 'number' || typeof y !== 'number') {
    x = wa.x + wa.width - size - 24;
    y = wa.y + wa.height - size - 24;
  }
  ({ x, y } = clampToWorkArea(x, y, size));

  win = new BrowserWindow({
    width: size,
    height: size,
    x,
    y,
    frame: false,
    transparent: true,
    backgroundColor: '#00000000',
    alwaysOnTop: settings.alwaysOnTop,
    skipTaskbar: true,
    resizable: false,
    maximizable: false,
    minimizable: false,
    fullscreenable: false,
    hasShadow: false,
    icon: path.join(__dirname, 'assets', 'icon.ico'),
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  win.setAlwaysOnTop(settings.alwaysOnTop, 'floating');
  win.loadFile(path.join(__dirname, 'index.html'));
  win.webContents.on('did-finish-load', () => applyNewYear(true));

  win.on('moved', () => {
    if (!win || wanderAnim) return;
    const [wx, wy] = win.getPosition();
    settings.x = wx;
    settings.y = wy;
    saveSettings();
  });

  win.on('closed', () => { win = null; });
}

function setSize(key) {
  if (!win || !SIZES[key]) return;
  const size = SIZES[key];
  const [x, y] = win.getPosition();
  const [oldW, oldH] = win.getSize();
  // 以右下角为锚点缩放，宠物不乱跳
  const nx = x + oldW - size;
  const ny = y + oldH - size;
  const pos = clampToWorkArea(nx, ny, size);
  win.setBounds({ x: pos.x, y: pos.y, width: size, height: size });
  settings.size = key;
  settings.x = pos.x;
  settings.y = pos.y;
  saveSettings();
}

// —— 跟随打字 ——
// 隐私说明：全局键盘钩子只用来判断「正在打字」这个状态。
// 处理函数完全忽略事件参数，不读取、不存储、不上传任何具体按键内容，
// 内存里只有最近几次按键的时间戳，超过 2.5 秒自动丢弃。
const TYPING_WINDOW_MS = 2500;
const TYPING_MIN_KEYS = 3;
let uIOhook = null;
let hookRunning = false;
let keyTimes = [];
let isTyping = false;
let typingTimer = null;
let typingBurstStartAt = null;
const COFFEE_AFTER_TYPING_MS = 3 * 60 * 1000; // 连续打字超过 3 分钟后停手，陪喝一口咖啡

function setTyping(next) {
  if (isTyping === next) return;
  isTyping = next;
  if (next) {
    typingBurstStartAt = Date.now();
    noteActivity(); // 开始打字立刻唤醒休息
  } else if (typingBurstStartAt && Date.now() - typingBurstStartAt >= COFFEE_AFTER_TYPING_MS && !resting) {
    // 长时间敲键盘后停手：先切回待机，再陪喝一口
    setTimeout(() => {
      if (!isTyping && !resting) {
        sendToPet('pet:action', 'coffee');
        sendToPet('pet:bubble', '陪你喝一口 ☕');
      }
    }, 600);
  }
  if (!next) typingBurstStartAt = null;
  if (win && !win.isDestroyed()) win.webContents.send('pet:typing', isTyping);
}

function onKeyActivity() {
  // 注意：这里不接收按键事件参数，只记录时间戳
  const now = Date.now();
  lastActivityAt = now;
  keyTimes.push(now);
  keyTimes = keyTimes.filter((t) => now - t <= TYPING_WINDOW_MS);
  if (keyTimes.length >= TYPING_MIN_KEYS) setTyping(true);
}

function startTypingHook() {
  if (hookRunning) return;
  try {
    if (!uIOhook) uIOhook = require('uiohook-napi').uIOhook;
    uIOhook.on('keydown', onKeyActivity);
    uIOhook.start();
    hookRunning = true;
    typingTimer = setInterval(() => {
      const now = Date.now();
      keyTimes = keyTimes.filter((t) => now - t <= TYPING_WINDOW_MS);
      if (isTyping && keyTimes.length === 0) setTyping(false);
    }, 500);
  } catch (_) {
    // 钩子不可用时静默降级：宠物照常待机/点击互动
    hookRunning = false;
  }
}

function stopTypingHook() {
  if (typingTimer) { clearInterval(typingTimer); typingTimer = null; }
  keyTimes = [];
  setTyping(false);
  if (hookRunning && uIOhook) {
    try {
      uIOhook.off('keydown', onKeyActivity);
      uIOhook.stop();
    } catch (_) { /* ignore */ }
  }
  hookRunning = false;
}


// —— 活动状态机：休息 / 玩耍 / 久坐提醒 ——
// 优先级：打字 > 手动玩耍/休息 > 自动休息 > 自主活动
const REST_AFTER_MS = 10 * 60 * 1000;      // 10 分钟无打字无互动 → 自动休息
const SEDENTARY_MS = 50 * 60 * 1000;       // 累计打字 50 分钟 → 久坐提醒
let lastActivityAt = Date.now();
let resting = false;
let manualRest = false;
let typingAccumMs = 0;
let lastTypingTickAt = null;
let wanderTimer = null;
let wanderAnim = null;
let playTimer = null;

function sendToPet(channel, arg) {
  if (win && !win.isDestroyed()) win.webContents.send(channel, arg);
}

function setResting(next, manual) {
  manualRest = !!manual && next;
  if (resting === next) return;
  resting = next;
  sendToPet('pet:rest', resting);
}

function noteActivity() {
  lastActivityAt = Date.now();
  if (resting && !manualRest) setResting(false); // 自动休息被活动唤醒
  cancelWander();
}

function randomPlay() {
  const actions = ['waking', 'making', 'celebrate', 'coffee'];
  const action = actions[Math.floor(Math.random() * actions.length)];
  sendToPet('pet:action', action);
}

function cancelWander() {
  if (wanderAnim) { clearInterval(wanderAnim); wanderAnim = null; }
}

// 散步：沿水平方向平滑挪一小段再回来，不越出工作区，结束后停回原位
function wander() {
  if (!win || win.isDestroyed() || wanderAnim) return;
  const size = SIZES[settings.size];
  const [startX, startY] = win.getPosition();
  const wa = screen.getDisplayNearestPoint({ x: startX, y: startY }).workArea;
  const roomLeft = startX - wa.x;
  const roomRight = wa.x + wa.width - size - startX;
  const dir = roomRight >= roomLeft ? 1 : -1;
  const dist = Math.min(80 + Math.random() * 40, Math.max(roomLeft, roomRight));
  if (dist < 30) return;
  const targetX = Math.round(startX + dir * dist);
  const duration = 2600; // 去程
  const t0 = Date.now();
  wanderAnim = setInterval(() => {
    if (!win || win.isDestroyed()) { cancelWander(); return; }
    const t = (Date.now() - t0) / (duration * 2);
    if (t >= 1) {
      win.setPosition(startX, startY);
      cancelWander();
      return;
    }
    // 三角波 + 缓动：去程慢出、回程慢入
    const phase = t < 0.5 ? t * 2 : (1 - t) * 2;
    const eased = phase * phase * (3 - 2 * phase);
    win.setPosition(Math.round(startX + (targetX - startX) * eased), startY);
  }, 16);
}

function scheduleAutonomousPlay() {
  clearTimeout(playTimer);
  const delay = (2 + Math.random() * 3) * 60 * 1000; // 2~5 分钟
  playTimer = setTimeout(() => {
    scheduleAutonomousPlay();
    setupAutoUpdate();
    if (!settings.selfActive || isTyping || resting) return;
    const roll = Math.random();
    if (roll < 0.25) wander();
    else randomPlay();
  }, delay);
}

// 每 20 秒检查：自动休息、久坐累计
function activityTick() {
  const now = Date.now();
  if (effectiveNewYear() !== newYearOn) applyNewYear(true); // 跨过午夜自动换装
  if (isTyping) {
    if (lastTypingTickAt) typingAccumMs += now - lastTypingTickAt;
    lastTypingTickAt = now;
    if (settings.sedentaryReminder && typingAccumMs >= SEDENTARY_MS) {
      typingAccumMs = 0;
      sendToPet('pet:action', 'waking');
      sendToPet('pet:bubble', '起来活动一下吧 🐾');
    }
  } else {
    lastTypingTickAt = null;
    // 长时间不打字视为已休息，久坐累计清零
    if (now - lastActivityAt > REST_AFTER_MS) typingAccumMs = 0;
  }
  if (!resting && !isTyping && now - lastActivityAt > REST_AFTER_MS) {
    setResting(true, false);
  }
}

function showContextMenu() {
  if (!win) return;
  const login = app.getLoginItemSettings();
  const menu = Menu.buildFromTemplate([
    {
      label: '大小',
      submenu: [
        { label: '小', type: 'radio', checked: settings.size === 'small', click: () => setSize('small') },
        { label: '中', type: 'radio', checked: settings.size === 'medium', click: () => setSize('medium') },
        { label: '大', type: 'radio', checked: settings.size === 'large', click: () => setSize('large') },
      ],
    },
    { label: '陪它玩', click: () => { noteActivity(); if (resting) setResting(false); randomPlay(); } },
    { label: '喝咖啡', click: () => { noteActivity(); if (resting) setResting(false); sendToPet('pet:action', 'coffee'); } },
    {
      label: '休息一会儿',
      type: 'checkbox',
      checked: resting,
      click: (item) => setResting(item.checked, true),
    },
    {
      label: '自己活动',
      type: 'checkbox',
      checked: settings.selfActive,
      click: (item) => { settings.selfActive = item.checked; saveSettings(); },
    },
    {
      label: '久坐提醒',
      type: 'checkbox',
      checked: settings.sedentaryReminder,
      click: (item) => { settings.sedentaryReminder = item.checked; saveSettings(); },
    },
    { type: 'separator' },
    {
      label: '始终置顶',
      type: 'checkbox',
      checked: settings.alwaysOnTop,
      click: (item) => {
        settings.alwaysOnTop = item.checked;
        if (win) win.setAlwaysOnTop(item.checked, 'floating');
        saveSettings();
      },
    },
    {
      label: '跟随打字（只检测节奏，不记录内容）',
      type: 'checkbox',
      checked: settings.followTyping,
      click: (item) => {
        settings.followTyping = item.checked;
        saveSettings();
        if (item.checked) startTypingHook();
        else stopTypingHook();
      },
    },
    {
      label: '开机自启',
      type: 'checkbox',
      checked: login.openAtLogin,
      click: (item) => {
        app.setLoginItemSettings({ openAtLogin: item.checked, path: process.execPath });
      },
    },
    {
      label: '新年皮肤',
      submenu: [
        { label: '自动（12月31日~1月3日）', type: 'radio', checked: settings.newYearSkin === 'auto', click: () => { settings.newYearSkin = 'auto'; saveSettings(); applyNewYear(true); } },
        { label: '开', type: 'radio', checked: settings.newYearSkin === 'on', click: () => { settings.newYearSkin = 'on'; saveSettings(); applyNewYear(true); } },
        { label: '关', type: 'radio', checked: settings.newYearSkin === 'off', click: () => { settings.newYearSkin = 'off'; saveSettings(); applyNewYear(false); } },
      ],
    },
    { type: 'separator' },
    { label: '检查更新', click: () => checkForUpdatesManual() },
    {
      label: '更新源',
      submenu: [
        {
          label: 'GitHub（默认）',
          type: 'radio',
          checked: !settings.updateFeedUrl,
          click: () => { settings.updateFeedUrl = ''; saveSettings(); sendToPet('pet:bubble', '更新源已切回 GitHub，重启后生效'); },
        },
        {
          label: '自定义镜像地址…',
          click: () => {
            // 打开设置文件，在 updateFeedUrl 里填镜像地址（指向含 latest.yml 的目录），保存后重启生效
            if (settingsPath) shell.openPath(settingsPath);
            sendToPet('pet:bubble', '在打开的文件里填 updateFeedUrl，保存后重启太歌');
          },
        },
      ],
    },
    { label: '退出太歌', click: () => app.quit() },
  ]);
  menu.popup({ window: win });
}


// —— 自动更新（GitHub Releases）——
// 启动 10 秒后检查一次，之后每 6 小时检查；发现新版自动下载，
// 下载完成后弹窗问是否立即重启安装（选稍后则退出时自动安装）。
// 离线或检查失败时静默，不打扰用户。
let autoUpdater = null;
let updateCheckManual = false;
function setupAutoUpdate() {
  if (!app.isPackaged) return; // 开发模式不检查更新
  try {
    ({ autoUpdater } = require('electron-updater'));
  } catch (_) { return; }
  // 更新源可配置：settings.json 里填 updateFeedUrl（generic feed 地址，
  // 需能访问到 latest.yml 和安装包）则走镜像源；留空走默认 GitHub Releases。
  // 公司网络若访问不了 GitHub，检查会静默失败，不打扰用户。
  if (settings.updateFeedUrl) {
    try { autoUpdater.setFeedURL({ provider: 'generic', url: settings.updateFeedUrl }); } catch (_) { /* 地址无效则保持默认源 */ }
  }
  autoUpdater.autoDownload = true;
  autoUpdater.autoInstallOnAppQuit = true;
  autoUpdater.on('update-available', (info) => {
    sendToPet('pet:bubble', '发现新版 v' + info.version + '，正在下载…');
  });
  autoUpdater.on('update-not-available', () => {
    if (updateCheckManual) sendToPet('pet:bubble', '已经是最新版啦 🐾');
    updateCheckManual = false;
  });
  autoUpdater.on('download-progress', (p) => {
    if (Math.round(p.percent) % 25 === 0) {
      sendToPet('pet:bubble', '新版下载中 ' + Math.round(p.percent) + '%');
    }
  });
  autoUpdater.on('update-downloaded', (info) => {
    const choice = dialog.showMessageBoxSync({
      type: 'info',
      title: '太歌桌面宠物',
      message: '新版 v' + info.version + ' 已下载好',
      detail: '现在重启太歌完成更新吗？选「稍后」的话，下次退出时会自动安装。',
      buttons: ['立即重启更新', '稍后'],
      defaultId: 0,
      cancelId: 1,
    });
    if (choice === 0) autoUpdater.quitAndInstall();
    else sendToPet('pet:bubble', '好，下次退出时自动更新 🐾');
  });
  autoUpdater.on('error', () => {
    if (updateCheckManual) sendToPet('pet:bubble', '检查更新失败，稍后再试');
    updateCheckManual = false;
  });
  const check = () => { try { autoUpdater.checkForUpdates(); } catch (_) { /* 静默 */ } };
  setTimeout(check, 10000);
  setInterval(check, 6 * 60 * 60 * 1000);
}
function checkForUpdatesManual() {
  if (!autoUpdater) { sendToPet('pet:bubble', '当前版本不支持自动更新'); return; }
  updateCheckManual = true;
  sendToPet('pet:bubble', '正在检查更新…');
  try { autoUpdater.checkForUpdates(); } catch (_) { updateCheckManual = false; }
}

// 单实例：重复打开时把已有宠物带到前面
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (win) {
      if (win.isMinimized()) win.restore();
      win.show();
      win.focus();
    }
  });

  ipcMain.on('pet:drag', (_e, dx, dy) => {
    if (!win) return;
    cancelWander();
    const [x, y] = win.getPosition();
    win.setPosition(Math.round(x + dx), Math.round(y + dy));
  });

  ipcMain.on('pet:drag-end', () => {
    if (!win) return;
    const [x, y] = win.getPosition();
    const size = SIZES[settings.size];
    const pos = clampToWorkArea(x, y, size);
    if (pos.x !== x || pos.y !== y) win.setPosition(pos.x, pos.y);
    settings.x = pos.x;
    settings.y = pos.y;
    saveSettings();
  });

  ipcMain.on('pet:context-menu', () => showContextMenu());
  ipcMain.on('pet:activity', () => noteActivity());

  app.whenReady().then(() => {
    loadSettings();
    createWindow();
    if (settings.followTyping) startTypingHook();
    setInterval(activityTick, 20000);
    scheduleAutonomousPlay();
    setupAutoUpdate();
    app.on('activate', () => {
      if (BrowserWindow.getAllWindows().length === 0) createWindow();
    });
  });

  app.on('before-quit', () => stopTypingHook());
  app.on('window-all-closed', () => app.quit());
}
