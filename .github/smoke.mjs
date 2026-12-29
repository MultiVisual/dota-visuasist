import { spawn,execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {setTimeout as delay} from 'node:timers/promises';
const root = path.resolve('test game', 'dota 2 beta');
const dir = path.join(root,'game','dota');
fs.mkdirSync(path.join(dir,'cfg'),{recursive:true});
fs.writeFileSync(path.join(dir,'gameinfo.gi'),'');
const app = spawn(path.resolve('DotaVisuAsist.exe'),[],{
  env:{...process.env, WEBVIEW2_USER_DATA_FOLDER:path.resolve("test-wv"), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port=9333'},
  stdio:'inherit'
});
let socket;
let attempt=0;
async function until(fn,label) {
  for(let n=0;n<38;n++) {
    if(app.exitCode!==null) throw Error('App exited '+app.exitCode);
    const v=await fn();
    if(v) return v;
    await delay(500);
  }
  console.log(execFileSync('powershell.exe',['-NoProfile','-Command','Get-Process DotaVisuAsist,msedgewebview2 -ErrorAction SilentlyContinue | Select-Object Id,MainWindowTitle,Responding; exit 0']).toString());
  throw Error('Timeout: '+label);
}
let seq=0;
async function ui(expression) {
  return new Promise((resolve,reject)=>{
    const id=++seq;
    socket.onmessage=({data})=>{
      const r=JSON.parse(data);
      if(r.id!==id)return;
      if(r.error||r.result.exceptionDetails) reject(Error(data));
      else resolve(r.result.result.value);
    };
    socket.send(JSON.stringify({id,method:'Runtime.evaluate',params:{expression,returnByValue:true}}));
  });
}
try {
  await until(async()=>{
    attempt++;const pages=await fetch('http://127.0.0.1:9333/json').then(r=>r.json()).catch(e=>{if(attempt%10===0)console.log(e.message,e.cause?.message);return []});
    if(attempt===10)console.log(app.pid,app.signalCode,execFileSync('powershell.exe',['-NoProfile','-Command',`Get-Process -Id ${app.pid} | Format-List Name,MainWindowTitle,Responding,Path; Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Select-Object -First 1 -ExpandProperty CommandLine; netstat -ano | Select-String '3000|9333'`]).toString());
    for(const page of pages.filter(p=>p.type==='page')) {
      socket=new WebSocket(page.webSocketDebuggerUrl);
      await new Promise((ok,fail)=>{socket.onopen=ok;socket.onerror=fail});
      if(attempt%10===0)console.log('Body',await ui("document.body?.innerText.slice(0,250)"));
      if(await ui("document.querySelectorAll('nav .tab').length===5")) return true;
      socket.close();
    }
  },'main WebView tabs');
  await until(()=>ui("!document.querySelector('main .soon') || !!document.querySelector('main [role=alert]')"),'startup');
  const start=await ui("document.querySelector('main').innerText.slice(0,400)");
  console.log('Startup:',start);
  assert(!start.includes('Неизвестная ошибка'));
  assert(!await ui("!!document.querySelector('main .soon')"),'Heroes failed to load');
  await ui("document.querySelectorAll('nav .tab')[4].click()");
  await until(()=>ui("!!document.querySelector('input[placeholder*=SteamLibrary]')"),'settings');
  async function connect(folder) {
    await ui(`(()=>{const el=document.querySelector('input[placeholder*=SteamLibrary]');el.value=${JSON.stringify(folder)};el.dispatchEvent(new Event('input',{bubbles:true}));})()`);
    await ui("Array.from(document.querySelectorAll('button')).find(b=>b.innerText.includes('Подключить Dota 2')).click()");
    return until(()=>ui("document.querySelector('p.gsi')?.innerText"),'config result');
  }
  assert.match(await connect(root+'-missing'),/gameinfo/);
  assert.match(await connect(root),/gamestateintegration/);
  const cfg=fs.readFileSync(path.join(dir,'cfg/gamestate_integration/gamestate_integration_draftassistant.cfg'),'utf8');
  assert(cfg.includes('http://127.0.0.1:3000/'));
  const r=await fetch('http://127.0.0.1:3000/',{method:'POST',body:JSON.stringify({auth:{token:'draft-assistant'},map:{matchid:'42'}})});
  assert.equal(r.status,200);
  await until(()=>ui("document.body.innerText.includes('Dota 2 передаёт данные')"),'live GSI indicator');
  console.log('Startup, invalid path, config and simulated GSI passed');
} finally {socket?.close();app.kill();}
