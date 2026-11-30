@echo off
echo Installing Phoenix to C:\phoenix...
if not exist "C:\phoenix" mkdir "C:\phoenix"
if not exist "C:\phoenix\www" mkdir "C:\phoenix\www"
if not exist "C:\phoenix\data" mkdir "C:\phoenix\data"
if not exist "C:\phoenix\etc" mkdir "C:\phoenix\etc"
if not exist "C:\phoenix\bin" mkdir "C:\phoenix\bin"

copy /Y "%~dp0phoenix.exe" "C:\phoenix\phoenix.exe" >nul
copy /Y "%~dp0phoenix.ico" "C:\phoenix\phoenix.ico" >nul

powershell -NoProfile -Command "$ws = New-Object -ComObject WScript.Shell; $s1 = $ws.CreateShortcut([Environment]::GetFolderPath('Desktop') + '\Phoenix.lnk'); $s1.TargetPath = 'C:\phoenix\phoenix.exe'; $s1.IconLocation = 'C:\phoenix\phoenix.ico'; $s1.WorkingDirectory = 'C:\phoenix'; $s1.Save(); $s2 = $ws.CreateShortcut([Environment]::GetFolderPath('Programs') + '\Phoenix.lnk'); $s2.TargetPath = 'C:\phoenix\phoenix.exe'; $s2.IconLocation = 'C:\phoenix\phoenix.ico'; $s2.WorkingDirectory = 'C:\phoenix'; $s2.Save()"

echo Phoenix installed successfully! You can launch it from your Desktop or Start Menu.
pause
