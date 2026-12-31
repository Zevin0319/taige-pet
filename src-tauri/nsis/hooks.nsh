; 太歌桌面宠物 Tauri 版 NSIS 安装钩子
; 目标：从 Electron v1.4 平滑迁移
;  - 静默卸载 Electron 旧版（electron-builder 默认装在 %LOCALAPPDATA%\Programs\太歌桌面宠物，
;    卸载器名为 "Uninstall 太歌桌面宠物.exe"）
;  - 旧版开过开机自启的话，迁移后自动指向新版 exe
;  - 不动 %APPDATA%\太歌桌面宠物\settings.json，新版直接继承全部设置（含镜像更新源）
; 本安装包是标准 NSIS 包，Electron 版 electron-updater 可把它当普通安装包下载并 /S 运行完成升级。

Var TaigeHadAutostart

!macro NSIS_HOOK_PREINSTALL
  ; 记录旧版是否开过开机自启（Run 项存在即视为开过）
  ReadRegStr $2 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物"
  StrCmp $2 "" 0 autostart_yes
    StrCpy $TaigeHadAutostart "0"
    Goto autostart_done
  autostart_yes:
    StrCpy $TaigeHadAutostart "1"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物"
  autostart_done:

  ; 静默卸载 Electron 旧版（electron-updater 升级时旧版进程已退出；
  ; 手动安装且旧版在运行时，其卸载器 /S 会先结束进程）
  StrCpy $0 "$LOCALAPPDATA\Programs\太歌桌面宠物"
  IfFileExists "$0\Uninstall 太歌桌面宠物.exe" 0 old_uninstaller_done
    DetailPrint "正在迁移：卸载旧版太歌桌面宠物（Electron）…"
    ExecWait '"$0\Uninstall 太歌桌面宠物.exe" /S _?=$0'
    RMDir /r "$0"
  old_uninstaller_done:

  ; 早期手动 NSIS 安装版（注册表项 TaigePet）残留清理
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "InstallLocation"
  StrCmp $1 "" taigepet_done
    IfFileExists "$1\Uninstall.exe" 0 taigepet_reg
      ExecWait '"$1\Uninstall.exe" /S _?=$1'
    taigepet_reg:
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet"
  taigepet_done:
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; 旧版开过自启 → 指向新版
  StrCmp $TaigeHadAutostart "1" 0 post_done
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物" '"$INSTDIR\太歌桌面宠物.exe"'
  post_done:
  DetailPrint "太歌桌面宠物已更新，设置已保留。"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; 卸载时不删除 %APPDATA%\太歌桌面宠物\settings.json，重装可恢复设置（与 Electron 版一致）
!macroend
