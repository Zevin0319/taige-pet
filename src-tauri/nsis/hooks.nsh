; 太歌桌面宠物 Tauri 版 NSIS 安装钩子 v2.0.1
; 修复：Electron 旧版是 oneClick:false 向导式安装，路径可被用户改，
; 只查 %LOCALAPPDATA%\Programs\太歌桌面宠物 会漏。改为枚举注册表
; Uninstall 项，按 DisplayName 找旧版并静默卸载（跳过新版自身 $INSTDIR）。
; 不动 %APPDATA%\太歌桌面宠物\settings.json。

Var TaigeHadAutostart
Var TaigeIdx
Var TaigeKey
Var TaigeName
Var TaigeLoc
Var TaigeUninst

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $2 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物"
  StrCmp $2 "" 0 autostart_yes
    StrCpy $TaigeHadAutostart "0"
    Goto autostart_done
  autostart_yes:
    StrCpy $TaigeHadAutostart "1"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物"
  autostart_done:

  ; 先结束可能在跑的旧版进程（同名 exe 在旧路径；新版尚未安装，安全）
  nsExec::Exec 'taskkill /F /IM "太歌桌面宠物.exe" /T'
  Sleep 500

  ; 枚举 HKCU + HKLM 的 Uninstall 项
  StrCpy $TaigeIdx 0
  enum_hkcu:
    EnumRegKey $TaigeKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall" $TaigeIdx
    StrCmp $TaigeKey "" enum_hklm_init
    IntOp $TaigeIdx $TaigeIdx + 1
    ReadRegStr $TaigeName HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "DisplayName"
    StrCmp $TaigeName "太歌桌面宠物" 0 enum_hkcu
    ReadRegStr $TaigeLoc HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "InstallLocation"
    StrCmp $TaigeLoc $INSTDIR enum_hkcu
    ReadRegStr $TaigeUninst HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "UninstallString"
    DetailPrint "正在迁移：卸载旧版太歌桌面宠物…"
    ExecWait '$TaigeUninst /S _?=$TaigeLoc'
    StrCmp $TaigeLoc "" +2
      RMDir /r "$TaigeLoc"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey"
    Goto enum_hkcu
  enum_hklm_init:
    StrCpy $TaigeIdx 0
  enum_hklm:
    EnumRegKey $TaigeKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall" $TaigeIdx
    StrCmp $TaigeKey "" common_paths
    IntOp $TaigeIdx $TaigeIdx + 1
    ReadRegStr $TaigeName HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "DisplayName"
    StrCmp $TaigeName "太歌桌面宠物" 0 enum_hklm
    ReadRegStr $TaigeLoc HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "InstallLocation"
    StrCmp $TaigeLoc $INSTDIR enum_hklm
    ReadRegStr $TaigeUninst HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$TaigeKey" "UninstallString"
    ExecWait '$TaigeUninst /S _?=$TaigeLoc'
    StrCmp $TaigeLoc "" +2
      RMDir /r "$TaigeLoc"
    Goto enum_hklm

  common_paths:
  ; 常见路径兜底
  StrCpy $0 "$LOCALAPPDATA\Programs\太歌桌面宠物"
  StrCmp $0 $INSTDIR +3
    IfFileExists "$0\Uninstall 太歌桌面宠物.exe" 0 +2
      ExecWait '"$0\Uninstall 太歌桌面宠物.exe" /S _?=$0'
      RMDir /r "$0"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  StrCmp $TaigeHadAutostart "1" 0 post_done
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "太歌桌面宠物" '"$INSTDIR\太歌桌面宠物.exe"'
  post_done:
  DetailPrint "太歌桌面宠物已更新，设置已保留。"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
!macroend
