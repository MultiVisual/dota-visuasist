$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$root=Join-Path $PWD 'Game test\dota 2 beta'
$cfg=Join-Path $root 'game\dota\cfg'
New-Item $cfg -ItemType Directory -Force | Out-Null
New-Item "$root\game\dota\gameinfo.gi" -ItemType File -Force | Out-Null
$app=Start-Process .\DotaVisuAsist.exe -PassThru
function Elements {
  $app.Refresh()
  if($app.HasExited){throw "Early exit"}
  if($app.MainWindowHandle -eq [IntPtr]::Zero){return}
  $w=[Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
  $w.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition)
}
function FindControl($pattern,$type='.') {
  for($i=0;$i -lt 35;$i++){
    $all=Elements
    $match=$all | Where-Object { $_.Current.Name -match $pattern -and $_.Current.ControlType.ProgrammaticName -match $type } | Select-Object -First 1
    if($match){return $match}
    Start-Sleep -Milliseconds 600
  }
  $all | Select-Object -First 60 | ForEach-Object {Write-Host $_.Current.ControlType.ProgrammaticName $_.Current.Name}
  throw "Missing $pattern"
}
function ClickButton($pattern){
  $b=FindControl $pattern Button
  $b.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}
try {
  $null=FindControl 'Настройки' Button
  Start-Sleep -Seconds 6
  $names=(Elements) | ForEach-Object {$_.Current.Name}
  Write-Host ($names | Select-Object -First 30)
  if($names -match 'Неизвестная ошибка'){throw 'Unknown error'}
  $null=FindControl 'Поиск героя|Anti-Mage|Abaddon|Выберите героя|Рекомендации|Союзники'
  ClickButton 'Настройки'
  $edit=FindControl 'dota 2 beta|SteamLibrary' Edit
  $v=$edit.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
  $v.SetValue("$root-missing")
  ClickButton 'Подключить Dota 2'
  $null=FindControl 'gameinfo.gi'
  $v.SetValue($root)
  ClickButton 'Подключить Dota 2'
  $null=FindControl 'gamestateintegration'
  $file="$cfg\gamestate_integration\gamestate_integration_draftassistant.cfg"
  if(!((Get-Content $file -Raw).Contains('http://127.0.0.1:3000/'))){throw 'Missing config'}
  Invoke-RestMethod -Uri http://127.0.0.1:3000/ -Method Post -ContentType application/json -Body '{"auth":{"token":"draft-assistant"},"map":{"matchid":"42"}}'
  $null=FindControl 'Dota 2 передаёт данные'
  Write-Host 'Startup, invalid path, config and simulated GSI passed'
} finally {if(!$app.HasExited){$app.Kill()}}
