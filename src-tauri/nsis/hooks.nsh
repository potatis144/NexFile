!include "LogicLib.nsh"

!macro NSIS_HOOK_POSTINSTALL
  nsExec::ExecToLog '"$INSTDIR\NexFile.exe" --install-integration'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  IfFileExists "$INSTDIR\NexFile.exe" NexFile_have_exe NexFile_no_exe

  NexFile_no_exe:
    DeleteRegKey HKCU "Software\Classes\Folder\shell\open"
    DeleteRegKey HKCU "Software\Classes\Directory\shell\open"
    DeleteRegKey HKCU "Software\Classes\Drive\shell\open"
    Goto NexFile_open_done

  NexFile_have_exe:
    nsExec::ExecToLog '"$INSTDIR\NexFile.exe" --uninstall-cleanup'
    Pop $0
    StrCmp $0 "0" NexFile_open_done
    DeleteRegKey HKCU "Software\Classes\Folder\shell\open"
    DeleteRegKey HKCU "Software\Classes\Directory\shell\open"
    DeleteRegKey HKCU "Software\Classes\Drive\shell\open"

  NexFile_open_done:
    DeleteRegKey HKCU "Software\Classes\Directory\shell\NexFile"
    DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\NexFile"
    DeleteRegKey HKCU "Software\Classes\Drive\shell\NexFile"
    DeleteRegKey HKCU "Software\Classes\Folder\shell\NexFileOpen"
    DeleteRegKey HKCU "Software\Classes\Directory\shell\NexFileOpen"
    DeleteRegKey HKCU "Software\Classes\Drive\shell\NexFileOpen"

    ReadRegStr $0 HKCU "Software\Classes\Folder\shell" ""
    StrCmp $0 "NexFileOpen" 0 NexFile_folder_default_done
    DeleteRegValue HKCU "Software\Classes\Folder\shell" ""
  NexFile_folder_default_done:

    ReadRegStr $0 HKCU "Software\Classes\Directory\shell" ""
    StrCmp $0 "NexFileOpen" 0 NexFile_directory_default_done
    DeleteRegValue HKCU "Software\Classes\Directory\shell" ""
  NexFile_directory_default_done:

    ReadRegStr $0 HKCU "Software\Classes\Drive\shell" ""
    StrCmp $0 "NexFileOpen" 0 NexFile_drive_default_done
    DeleteRegValue HKCU "Software\Classes\Drive\shell" ""
  NexFile_drive_default_done:

    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "NexFile"
    Delete "$LOCALAPPDATA\NexFileData\integration-backup.json"
    Delete "$LOCALAPPDATA\NexFile\integration-backup.json"
!macroend
