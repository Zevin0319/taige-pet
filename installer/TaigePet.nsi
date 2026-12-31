; 太歌桌面宠物 NSIS 安装脚本（per-user 安装，无需管理员权限）
Unicode True
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"

Name "太歌桌面宠物"
OutFile "..\..\your_files\TaigePet-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\TaigePet"
InstallDirRegKey HKCU "Software\TaigePet" "InstallDir"
BrandingText "太歌桌面宠物"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\TaigePet.exe"
!define MUI_FINISHPAGE_RUN_TEXT "立即启动太歌"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"

VIProductVersion "1.3.0.0"
VIAddVersionKey "ProductName" "太歌桌面宠物"
VIAddVersionKey "CompanyName" "谈志伟"
VIAddVersionKey "FileDescription" "太歌桌面宠物安装程序"
VIAddVersionKey "FileVersion" "1.3.0.0"
VIAddVersionKey "LegalCopyright" "谈志伟"

Section "太歌桌面宠物" SecMain
  SetOutPath "$INSTDIR"
  File /r "..\dist\win-unpacked\*.*"

  ; 开始菜单 + 桌面快捷方式
  CreateDirectory "$SMPROGRAMS\太歌桌面宠物"
  CreateShortcut "$SMPROGRAMS\太歌桌面宠物\太歌桌面宠物.lnk" "$INSTDIR\TaigePet.exe" "" "$INSTDIR\TaigePet.exe"
  CreateShortcut "$SMPROGRAMS\太歌桌面宠物\卸载太歌桌面宠物.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\太歌桌面宠物.lnk" "$INSTDIR\TaigePet.exe" "" "$INSTDIR\TaigePet.exe"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; 注册表：安装位置 + 添加/删除程序
  WriteRegStr HKCU "Software\TaigePet" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "DisplayName" "太歌桌面宠物"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "Publisher" "谈志伟"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "DisplayVersion" "1.3.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "DisplayIcon" "$INSTDIR\TaigePet.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ; 先尝试结束正在运行的太歌
  ExecWait 'taskkill /IM TaigePet.exe /F'

  RMDir /r "$INSTDIR"
  Delete "$DESKTOP\太歌桌面宠物.lnk"
  RMDir /r "$SMPROGRAMS\太歌桌面宠物"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TaigePet"
  DeleteRegKey HKCU "Software\TaigePet"
  ; 开机自启项（如果用户开过）
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "TaigePet"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "electron.app.TaigePet"
SectionEnd
