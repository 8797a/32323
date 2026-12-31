'use strict';
// 桌面客户端（Tauri，或旧版的 WebView2）里接真实功能：客户端发来状态，这里画出来；点击发回客户端。
// 浏览器里打开时没有宿主，这个文件什么都不做，页面仍用演示数据。
(()=>{
// Tauri 在 Windows 上也带 chrome.webview，所以要先认 __TAURI__。
const tauri=window.__TAURI__, webview=window.chrome?.webview;
if(!tauri&&!webview)return;
document.documentElement.classList.add('hosted');
// 安卓没有可拖动、缩放的窗口
const mobile=/Android/i.test(navigator.userAgent);
if(mobile)document.documentElement.classList.add('mobile');
// 缺少国旗图片时不显示破图
addEventListener('error',e=>{if(e.target.matches?.('img[src^="flags/"]'))e.target.style.visibility='hidden'},true);

// 客户端里不该出现网页的右键菜单和快捷键（刷新、打印、另存为、查找、后退、开发者工具）；输入框里也不保留右键（粘贴用 Ctrl+V）
addEventListener('contextmenu',e=>e.preventDefault(),true);
addEventListener('keydown',e=>{
 const ctrl=e.ctrlKey||e.metaKey;
 if(e.key==='F5'||e.key==='F3'||e.key==='F12'||(ctrl&&(e.shiftKey||e.altKey)&&['KeyI','KeyJ','KeyC'].includes(e.code))||(ctrl&&['KeyR','KeyP','KeyS','KeyF','KeyG','KeyU'].includes(e.code))||(e.altKey&&['ArrowLeft','ArrowRight'].includes(e.key)))e.preventDefault();
},true);
S.hosted=true;S.user=null;S.fixedExit=true;S.gate=null;S.region='';S.enabled=false;S.names={};
Object.assign(DIRECTORY,{loading:true,regions:{},gate:{},gateCounts:{}});
const post=tauri?message=>tauri.core.invoke('page',{message}):message=>webview.postMessage(message);
const send=m=>post(JSON.stringify(m));
const win=cmd=>post('window:'+cmd);

// 重绘整页时保住正在输入的内容和光标
const draw_=render;
render=function(){
 const active=document.activeElement, key=i=>i.id||i.name;
 const saved=[...document.querySelectorAll('#app input')].map(i=>({k:key(i),value:i.value,checked:i.checked,type:i.type}));
 const focus=active?.matches('#app input')?[key(active),active.selectionStart,active.selectionEnd]:null;
 draw_();
 for(const s of saved){
  const i=[...document.querySelectorAll('#app input')].find(i=>key(i)===s.k);
  if(!i)continue;
  i.type=s.type;i.value=s.value;i.checked=s.checked;
  if(focus?.[0]===s.k){i.focus();try{i.setSelectionRange(focus[1],focus[2])}catch{}}
 }
 const power=$('.power');if(power&&!S.enabled)power.disabled=true;
 // 开机自动连接只是保存设置，连接中也可以改
 document.querySelectorAll('.switch:not([data-auto])').forEach(b=>b.disabled=S.locked);
 const login=$('#login');
 if(login){
  login.querySelector('.btn.primary').disabled=!!S.loginBusy;
  if(S.unreachable)login.insertAdjacentHTML('afterbegin',`<p role="alert">${t('无法连接')}</p>`);
 }
};
// 流量由客户端每秒发来，这里只刷新时间和曲线
sample=function(){
 if(!connected()||!$('#chart'))return;
 for(const [id,v] of [['#rd',S.down.at(-1)],['#ru',S.up.at(-1)]]){$(id).textContent=rate(v);$(id).classList.toggle('muted',v==null)}
 $('#clock').textContent=elapsed();$('#note').textContent=trafficNote();$('#empty').hidden=!hasSamples();draw();
};
const go_=go;
go=function(page){go_(page);if(page==='exit')send({type:'exit-page'})};
confirmSignOut=function(){
 const box=document.createElement('dialog');box.className='card dialog';box.setAttribute('aria-labelledby','dlg-title');
 box.innerHTML=`<h2 id="dlg-title">${t('退出登录？')}</h2><p>${t('当前连接会断开。')}</p><form method="dialog"><button class="btn" value="cancel" autofocus>${t('取消')}</button><button class="btn primary" value="ok">${t('退出登录')}</button></form>`;
 box.addEventListener('close',()=>{box.remove();if(box.returnValue==='ok'){S.page='home';send({type:'logout'})}});
 document.body.append(box);box.showModal();
};

// 新版客户端不发国家名称，由浏览器按界面语言翻译。
function countryNames(m){
 const locale={zh:'zh-Hans',tw:'zh-Hant',en:'en'}[m.lang]||navigator.language;
 const region=new Intl.DisplayNames([locale],{type:'region'}), names={};
 const codes=[...Object.keys(m.directory?.regions||{}),...Object.keys(m.directory?.gateCounts||{}),m.region,m.gate?.country,m.exitInfo?.code];
 for(const code of codes)if(/^[a-z]{2}$/i.test(code||''))names[code]=region.of(code.toUpperCase());
 return names;
}
let savedEmail=null, lastLogin=null;
engine.unbind=platform=>send({type:'unbind',platform});
function apply(m){
 if(m.lang!==S.lang){S.lang=m.lang;setLang(S.lang)}
 if(m.theme!==S.theme){S.theme=m.theme;applyTheme()}
 if(tauri&&m.names)m.names=countryNames(m);
 if(m.account)account=m.account;
 if(m.directory)Object.assign(DIRECTORY,m.directory);
 const {type,lang:_l,theme,account:_a,directory,since,failure,...patch}=m;
 // 关掉过的同一条错误不再弹出
 patch.failure=failure&&{...failure,dismissed:S.failure?.message===failure.message&&S.failure.dismissed};
 patch.setup=m.setup||'loading';
 patch.phase=m.phase||'off';
 if(!m.user){S.page='home'}
 update(patch);
 // 登录框可能先于第一份状态画出来，已记住的账号到了再填上
 if(m.savedEmail!==savedEmail){
  savedEmail=m.savedEmail;
  const f=$('#login');
  if(f&&savedEmail&&!f.email.value){f.email.value=savedEmail}
 }
 if(since){S.since=since;sample()}
}
// 公告：qds 启动时弹，khd 点连接时弹（由中转标好 trigger）。
// 重复间隔大于 0 的，弹过一次时机后在运行期间按间隔再提醒；上次提醒时间记下来，重启不会马上重弹。
const armed=new Map(), noticeQueue=[];
let openNotice=null;
const noticeKey=id=>'notice.'+id;
const noticeDue=(id,every)=>Date.now()-store.get(noticeKey(id),0)>=every;
function showNotices(items,reason){
 // 已经停用或过期的不再重复提醒
 for(const id of armed.keys())if(!items.some(i=>i.id===id))armed.delete(id);
 for(const item of items){
  const every=(item.repeatIntervalMinutes||0)*6e4;
  if(reason==='repeat'?!armed.has(item.id):item.trigger!==reason)continue;
  if(every)armed.set(item.id,every);else armed.delete(item.id);
  if(reason==='repeat'&&!every)continue;
  if(every&&!noticeDue(item.id,every))continue;
  if(openNotice!==item.id&&!noticeQueue.some(i=>i.id===item.id))noticeQueue.push(item);
 }
 nextNotice();
 planNotices();
}
// 安卓：切到后台后页面会被系统暂停，定时提醒交给原生层发系统通知
let sentPlan='';
function planNotices(){
 if(!mobile)return;
 const items=[...armed].map(([id,every])=>({id,every,last:store.get(noticeKey(id),0)}));
 const plan=JSON.stringify(items);
 if(plan!==sentPlan){sentPlan=plan;send({type:'notice-plan',items})}
}
// 看完一条再显示下一条
function nextNotice(){
 if(openNotice!==null)return;
 const item=noticeQueue.shift();
 if(!item)return;
 openNotice=item.id;
 store.set(noticeKey(item.id),Date.now());
 planNotices();
 let left=item.autoCloseSeconds||0, timer;
 const box=document.createElement('dialog');box.className='card dialog legal notice';box.setAttribute('aria-labelledby','dlg-title');
 box.innerHTML=`<h2 id="dlg-title">${esc(item.title)}</h2><div class="doc" tabindex="0">${item.summary?`<p><b>${esc(item.summary)}</b></p>`:''}<p>${esc(item.content)}</p></div>${left?'<small></small>':`<form method="dialog"><button class="btn primary" autofocus>${t('知道了')}</button></form>`}`;
 box.addEventListener('close',()=>{clearInterval(timer);box.remove();openNotice=null;nextNotice()});
 document.body.append(box);box.showModal();
 if(left){
  const show=()=>box.querySelector('small').textContent=t('{0} 秒后自动关闭',left);
  box.addEventListener('cancel',e=>e.preventDefault());
  show();timer=setInterval(()=>{if(--left>0)show();else box.close()},1000);
 }
}
// 到点了才向中转重新取一次，拿最新内容。手机在后台时由系统通知提醒，页面不弹
const checkNotices=()=>{
 if(mobile&&document.hidden)return;
 if([...armed].some(([id,every])=>id!==openNotice&&noticeDue(id,every)))send({type:'notices'});
};
setInterval(checkNotices,30000);
document.addEventListener('visibilitychange',checkNotices);
function receive(m){

 if(m.type==='state')apply(m);
 else if(m.type==='rate'){
  if(!connected())return;
  S.down.shift();S.down.push(m.down);S.up.shift();S.up.push(m.up);sample();
 }else if(m.type==='device-limit'){
  if(lastLogin)confirmDialog(t('该平台已绑定另一台设备'),t('旧设备会退出登录。解绑有时间间隔限制，并可能扣除套餐时长或流量。'),t('解绑旧设备并登录'),()=>send({...lastLogin,replace:true}));
 }else if(m.type==='notices')showNotices(m.items,m.reason);
 else if(m.type==='open-page'){if(S.user)go(m.page)}
 else if(m.type==='toast')toast(m.text,10000);
}

// 在页面自己的处理之前接管（捕获阶段）
addEventListener('click',e=>{
 const b=e.target.closest('button');if(!b||b.disabled)return;const d=b.dataset;
 const take=m=>{e.stopImmediatePropagation();if(m)send(m)};
 if(d.win){e.stopImmediatePropagation();win(d.win)}
 else if(d.setTheme)send({type:'theme',value:d.setTheme});
 else if(d.setLang)send({type:'lang',value:d.setLang});
 else if('country' in d)send({type:'country',code:S.open===d.country?'':d.country});
 else if(d.gate){
  take({type:'gate',country:d.gate,node:d.node||''});
  if(d.node)toast(t('由于固定出口没有优化不保证稳定性，您可以自己测试挑一个稳定的出口。'),10000);
 }
 else if('region' in d)take({type:'region',code:d.region});
 else if('auto' in d)take({type:'auto-connect',value:!S.autoConnect});
 else if(d.toggle)take({type:'toggle',key:d.toggle});
 else if(d.act==='default-retry'){take({type:'region',code:''});send({type:'retry'})}
 else if(d.act==='dismiss'){take({type:'dismiss'});if(S.failure)S.failure.dismissed=true;S.notice=null;render()}
 else if(['power','retry','disconnect','refresh','refresh-list','boot-retry','setup-retry','get-update'].includes(d.act))take({type:d.act});
},true);
addEventListener('submit',e=>{
 const f=e.target;if(f.method==='dialog')return;
 e.preventDefault();e.stopImmediatePropagation();
 if(f.id==='login')send(lastLogin={type:'login',email:f.email.value,password:f.pw.value,agreed:true,remember:true});
},true);

// 页面盖住了整个窗口，拖动和缩放要告诉客户端
if(!mobile){
const EDGE=5;
const edgeAt=e=>{
 const v=e.clientY<EDGE?'top':e.clientY>=innerHeight-EDGE?'bottom':'';
 const h=e.clientX<EDGE?'left':e.clientX>=innerWidth-EDGE?'right':'';
 return [v,h].filter(Boolean).join('-');
};
const CURSOR={top:'ns-resize',bottom:'ns-resize',left:'ew-resize',right:'ew-resize','top-left':'nwse-resize','bottom-right':'nwse-resize','top-right':'nesw-resize','bottom-left':'nesw-resize'};
addEventListener('mousemove',e=>{document.documentElement.style.cursor=CURSOR[edgeAt(e)]||''});
addEventListener('mousedown',e=>{
 if(e.button!==0)return;
 const edge=edgeAt(e);
 if(edge){e.preventDefault();win(edge);return}
 if(e.target.closest('.titlebar')&&!e.target.closest('button')){e.preventDefault();win(e.detail===2?'maximize':'drag')}
},true);
}

render();
if(tauri)tauri.event.listen('wd',e=>receive(e.payload)).then(()=>send({type:'ready'}));
else{webview.addEventListener('message',e=>receive(e.data));send({type:'ready'})}
})();
