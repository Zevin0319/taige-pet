# 太歌桌面宠物

会陪你敲键盘的桌面猫（Windows）。透明背景常驻桌面，你打字它就跟着敲键盘，
闲着会自己玩、喝咖啡，久了趴下睡觉，还会提醒你起来活动。

## 功能

- 跟随打字：检测到你在打字，自动切换敲键盘动画；停下约 2.5 秒切回待机
- 丰富待机：眨眼、歪头、洗脸、打哈欠轮换
- 休息模式：10 分钟无打字无互动，趴下睡觉飘 Zzz；一打字/点击/拖动立刻醒
- 自己活动：每 2~5 分钟随机伸懒腰、做手工、庆祝、喝咖啡或散步一小段
- 喝咖啡：连续打字超过 3 分钟后停手，陪你喝一口；右键也可手动触发
- 久坐提醒：累计打字满 50 分钟提醒起来活动
- 单击庆祝、双击敲键盘、拖动摆放；右键菜单调大小/置顶/开机自启等
- 新年皮肤：12月31日~1月3日自动换上红围巾新年装，单击放烟花彩纸；
  右键「新年皮肤」可手动开/关
- 自动更新：启动后及每 6 小时检查 GitHub Releases，有新版自动下载，
  下载完弹窗问是否立即重启安装；右键「检查更新」可手动查。
  更新源可配置：设置文件里填 `updateFeedUrl`（generic feed 目录地址，
  需含 latest.yml）即可走镜像源，检查失败静默不打扰

## 更新日志

- v1.4.0：新年皮肤（跨年自动启用、单击烟花彩纸、菜单可开关）；
  进程名显示为「太歌桌面宠物」不再是 Electron
- v1.3.x：自动更新（GitHub Releases，更新源可配置镜像）
- v1.2.0：真趴睡、喝咖啡、丰富待机

## 隐私

跟随打字只检测「打字节奏」：程序只记录最近几次按键的时间戳来判断是否正在打字，
不读取、不存储、不上传任何具体按键内容，代码中不保存 keycode。
右键菜单可随时关闭。除了检查更新外，程序无其他网络访问、无遥测。

## 安装

到 [Releases](https://github.com/Zevin0319/taige-pet/releases) 下载
`TaigePet-Setup-x.y.z.exe` 双击安装（当前用户安装，不需要管理员权限）。
安装包未签名，SmartScreen 可能提示「未知发布者」，点「更多信息 → 仍要运行」。

## 构建与发版

环境：Node.js 20+。二进制动画资源以 base64 分片文本存放在 `assets-b64-parts/`，
构建前先解码回 `assets/`：

```powershell
# Windows PowerShell
New-Item -ItemType Directory -Force assets | Out-Null
Get-ChildItem assets-b64-parts -Filter *.part* | Group-Object { $_.Name -replace '\.b64\.part\d+$','' } | ForEach-Object {
  $b64 = ($_.Group | Sort-Object Name | ForEach-Object { Get-Content $_.FullName -Raw }) -join ''
  [IO.File]::WriteAllBytes("assets/$($_.Name)", [Convert]::FromBase64String($b64))
}
npm install
npm run dist   # 本地打包，产物在 dist/
```

发新版：改 `package.json` 的 `version`，推送到 `main` 分支，
GitHub Actions（`.github/workflows/release.yml`）会自动在 Windows 上构建
并发布到 Releases（同版本已发布则只构建不重复发布）。
已安装的宠物会自动收到更新。

## 文件说明

- `main.js` — Electron 主进程（窗口、菜单、打字检测、自动更新、设置持久化）
- `preload.js` — 渲染进程桥接
- `index.html` — 宠物动画与拖动/点击交互
- `assets-b64-parts/` — 动画（透明 WebM）与图标的 base64 分片文本，CI 拼接解码为 `assets/`

## 许可证

MIT。形象「太歌」为作者家猫的卡通版。
