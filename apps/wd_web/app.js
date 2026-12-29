'use strict';
// 第一版：演示数据。接引擎时只需替换 engine 里的函数。
const P = {
 home:'<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/> <path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
 pin:'<path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0"/> <circle cx="12" cy="10" r="3"/>',
 gear:'<path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915"/> <circle cx="12" cy="12" r="3"/>',
 power:'<path d="M12 2v10"/> <path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>',
 card:'<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10h.01M11 10h.01M15 10h.01M8 14h8"/>',
 screen:'<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>',
 shield:'<path d="M12 3l8 3v6c0 5-3.500 8-8 9-4.500-1-8-4-8-9V6z"/>',
 lock:'<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
 globe:'<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
 link:'<path d="M10 13a4 4 0 0 0 6 .5l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5M14 11a4 4 0 0 0-6-.5l-3 3a4 4 0 0 0 5.7 5.7l1.500-1.500"/>',
 user:'<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>',
 eye:'<path d="M2 12s3.500-7 10-7 10 7 10 7-3.500 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
 moon:'<path d="M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z"/>',
 lang:'<path d="M4 6h10M9 4v2M12 6c-1 5-4 8-8 10M6 10c2 3 4 5 7 6M13 21l4-10 4 10M14.500 17h5"/>',
 down:'<path d="M12 4v16M6 14l6 6 6-6"/>',up:'<path d="M12 20V4M6 10l6-6 6 6"/>',
 out:'<path d="M9 21H5V3h4M16 17l5-5-5-5M21 12H9"/>',
 cal:'<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 10h18M8 3v4M16 3v4"/>',
 gauge:'<path d="M4 18a9 9 0 1 1 16 0M12 14l4-4"/>',
 powerOff:'<path d="M18.36 6.64A9 9 0 0 1 20.77 15"/> <path d="M6.16 6.16a9 9 0 1 0 12.68 12.68"/> <path d="M12 2v4"/> <path d="m2 2 20 20"/>',
 tun:'<path d="M10 8v1"/> <path d="M14 8v1"/> <path d="M18 8v1"/> <path d="M19 17a2 2 0 0 0-1.765 1.059l-.47.882A2 2 0 0 1 15 20H9a2 2 0 0 1-1.765-1.059l-.47-.882A2 2 0 0 0 5 17H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2z"/> <path d="M6 8v1"/>',
 monitor:'<path d="M12 17v4"/> <path d="m14.305 7.53.923-.382"/> <path d="m15.228 4.852-.923-.383"/> <path d="m16.852 3.228-.383-.924"/> <path d="m16.852 8.772-.383.923"/> <path d="m19.148 3.228.383-.924"/> <path d="m19.53 9.696-.382-.924"/> <path d="m20.772 4.852.924-.383"/> <path d="m20.772 7.148.924.383"/> <path d="M22 13v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7"/> <path d="M8 21h8"/> <circle cx="18" cy="6" r="3"/>',
 sliders:'<path d="M10 5H3"/> <path d="M12 19H3"/> <path d="M14 3v4"/> <path d="M16 17v4"/> <path d="M21 12h-9"/> <path d="M21 19h-5"/> <path d="M21 5h-7"/> <path d="M8 10v4"/> <path d="M8 12H3"/>',
 chev:'<path d="m6 9 6 6 6-6"/>',
 lockk:'<circle cx="12" cy="16" r="1"/> <rect x="3" y="10" width="18" height="12" rx="2"/> <path d="M7 10V7a5 5 0 0 1 10 0v3"/>',
 shieldOk:'<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/> <path d="m9 12 2 2 4-4"/>',
 activity:'<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>',
 arrowDown:'<path d="M12 5v14"/> <path d="m19 12-7 7-7-7"/>',
 arrowUp:'<path d="m5 12 7-7 7 7"/> <path d="M12 19V5"/>',
 userRound:'<circle cx="12" cy="8" r="5"/> <path d="M20 21a8 8 0 0 0-16 0"/>',
 crown:'<path d="M11.562 3.266a.5.5 0 0 1 .876 0L15.39 8.87a1 1 0 0 0 1.516.294L21.183 5.5a.5.5 0 0 1 .798.519l-2.834 10.246a1 1 0 0 1-.956.734H5.81a1 1 0 0 1-.957-.734L2.02 6.02a.5.5 0 0 1 .798-.519l4.276 3.664a1 1 0 0 0 1.516-.294z"/><path d="M5 21h14"/>',
 devices:'<path d="M18 8V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h8"/><path d="M10 19v-3.96 3.15"/><path d="M7 19h5"/><rect width="6" height="10" x="16" y="12" rx="2"/>',
 trash:'<path d="M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14"/>',
 check:'<path d="M20 6 9 17l-5-5"/>',
 cloud:'<path d="M17.5 19H9a7 7 0 1 1 6.7-9h1.8a4.5 4.5 0 1 1 0 9Z"/>',
 search:'<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
 server:'<path d="M3 4h18v7H3zM3 13h18v7H3zM7 7.5h.01M7 16.5h.01"/>',
 retry:'<path d="M3 12a9 9 0 0 1 15-6.7L21 8M21 3v5h-5M21 12a9 9 0 0 1-15 6.7L3 16M3 21v-5h5"/>',
 warn:'<path d="M12 3 2 20h20zM12 10v4M12 17h.01"/>',
 x:'<path d="M6 6l12 12M18 6 6 18"/>',
};
const icon = n => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${P[n]}</svg>`;
const esc = s => String(s).replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const $ = s => document.querySelector(s);
const REGIONS = [['us','美国'],['jp','日本'],['kr','韩国'],['th','泰国'],['de','德国'],['fi','芬兰'],['gb','英国'],['nl','荷兰'],['my','马来西亚'],['sg','新加坡'],['hk','香港'],['tw','台湾'],['fr','法国'],['ca','加拿大'],['au','澳大利亚']];
const store = {get:(k,d)=>{try{return JSON.parse(localStorage.getItem('wd.'+k))??d}catch{return d}},set:(k,v)=>localStorage.setItem('wd.'+k,JSON.stringify(v))};
const S = {user:store.get('user',null), page:'home', phase:'off', since:0, region:store.get('region',''), tab:'wd', tun:store.get('tun',true), sys:store.get('sys',false), autoConnect:store.get('autoConnect',false),
 theme:store.get('theme','auto'), lang:store.get('lang',''), fold:{}, ips:store.get('ips',[]), ip:store.get('ip',''), gate:store.get('gate',null), open:'', preparing:'', stage:'warp', failure:null, progress:null, exitInfo:null, query:'', details:false, closing:false, down:Array(60).fill(null), up:Array(60).fill(null)};
// 启动页和首次设置页的状态：'loading' | 'error' | 'done'
S.boot='loading';S.setup=store.get('setup',false)?'done':'loading';
const ready = () => S.boot==='done'&&!!S.user&&S.setup==='done';
setLang(S.lang);
const dark = matchMedia('(prefers-color-scheme: dark)');
const applyTheme = () => document.documentElement.dataset.theme = S.theme==='auto' ? (dark.matches?'dark':'light') : S.theme;
dark.addEventListener('change', applyTheme);
let toastTimer, timers=[];
// 演示用的地区和节点目录：接真实引擎时用引擎返回的列表替换
const node=(ip,protocol,ms,mbps)=>({ip,protocol,ms,mbps});
const DIRECTORY={loading:false,refreshing:false,failed:false,
 regions:{us:24,jp:19,kr:12,de:9,gb:8,sg:7,hk:6,nl:5,fr:4,ca:4,tw:3,au:3,th:2,fi:2,my:1},
 gate:{jp:[node('192.0.2.11','TCP',62,48.2),node('192.0.2.37','UDP',88,31.5),node('192.0.2.54','TCP',131,12.9)],
  kr:[node('198.51.100.23','UDP',74,36.0),node('198.51.100.91','TCP',109,18.4)],
  us:[node('203.0.113.8','TCP',168,22.7),node('203.0.113.66','UDP',192,15.1)],
  th:[node('203.0.113.140','TCP',97,9.8)]},
};
function toast(t,ms=2200){const e=$('#toast');e.textContent=t;e.classList.add('show');clearTimeout(toastTimer);toastTimer=setTimeout(()=>e.classList.remove('show'),ms)}
// 状态表：文案、电源按钮、圆环样式、颜色（同原版）
const PHASE={
 off:{label:'未连接',act:'连接',ring:'idle',tone:'off'},
 preparing:{label:'正在准备出口…',act:'取消',ring:'scan',tone:'brand'},
 connecting:{label:'正在连接…',act:'取消',ring:'scan',tone:'brand'},
 on:{label:'已连接',act:'断开',ring:'steady',tone:'ok'},
 degraded:{label:'已连接，部分网络受限',act:'断开',ring:'steady',tone:'warn'},
 reconnecting:{label:'正在重新连接…',act:'取消',ring:'scan',tone:'warn'},
 disconnecting:{label:'正在断开…',act:'正在断开…',ring:'scan',tone:'muted'},
 error:{label:'连接错误',act:'重试',ring:'fault',tone:'bad'},
};
const FAILURES={
 generic:'无法连接，请检查网络后重试。',
 region:'没有辅助节点能提供所选地区的 WD 出口，已停止连接。',
 node:'本次 WD 连接成功，但未能连接出口。请更换出口。',
 warp:'WD 连接失败。',
 cleanup:'断开连接未完成。',
};
// 账号数据：字段和网站接口返回的一致，接入时用接口结果替换这份演示数据
const GB=1024**3;
const demoAccount=()=>({id:'100086',allowed:true,reason:null,
 plan:{active:true,name:'专业版',expire_at:'2027-12-31T00:00:00',total_bytes:200*GB,remaining_bytes:138*GB,daily_limit_bytes:0,daily_used_bytes:0},
 devices:[{platform:'windows',name:'DEMO-PC',last_seen_at:null,current:true}]});
let account=demoAccount();
const REFUSALS={banned:'账号已被封禁',unbound:'此设备已解绑，请重新登录',no_plan:'没有可用套餐或套餐已到期',total_exhausted:'套餐流量已用完',daily_exhausted:'今日流量已用完'};
function bytes(n){const u=['B','KB','MB','GB','TB'];let v=Math.max(0,n),i=0;while(v>=1024&&i<u.length-1){v/=1024;i++}return v.toFixed(i===0||v>=100?0:1).replace(/\.0$/,'')+' '+u[i]}
const chained = () => !!(S.ip||S.gate);
// 连接正在变化时不能换出口
const locked = () => !!S.locked||building()||S.phase==='disconnecting';
const connected = () => S.phase==='on'||S.phase==='degraded';
const building = () => ['preparing','connecting','reconnecting'].includes(S.phase);
// 界面只通过 update 改连接状态；接真实引擎时把引擎事件传给它即可
// { phase, stage:'warp'|'node', progress:{attempts,max,deadline}, failure:{kind,message,protected}, exitInfo:{code,name,ip} }
function update(patch){
 const was=PHASE[S.phase].ring, wasUp=connected(), wasPhase=S.phase;
 Object.assign(S,patch);
 if(connected()&&!wasUp){
  S.since=Date.now();
 }
 if(!connected()){S.down.fill(null);S.up.fill(null)}
 S.jolt=S.phase==='error'&&wasPhase!=='error';
 S.closing=PHASE[S.phase].ring==='steady'&&was!=='steady';
 S.released=S.phase==='off'&&was!=='idle';
 render();S.closing=S.released=S.jolt=false;sample();
}
const later=(ms,fn)=>timers.push(setTimeout(fn,ms));
const stop=()=>{timers.forEach(clearTimeout);timers=[]};
// 演示引擎：接真实引擎时替换这些函数
const engine = {
 // 初始化引擎并恢复登录状态；失败时 reject
 init(){return new Promise(done=>setTimeout(done,900))},
 // 首次登录后注册账号；失败时 reject
 setup(){return new Promise(done=>setTimeout(done,1500))},
 connect(first='preparing'){
  stop();
  const region=!chained()&&S.region, total=region?4500:1600;
  update({phase:first,failure:null,stage:'warp',exitInfo:null,progress:region?{attempts:1,max:5,deadline:Date.now()+120000}:null});
  if(first==='preparing')later(400,()=>update({phase:'connecting'}));
  if(chained())later(900,()=>update({stage:'node'}));
  if(region)[2,3].forEach((n,i)=>later(1500*(i+1),()=>update({progress:{...S.progress,attempts:n}})));
  later(total,()=>update({phase:'on',progress:null}));
 },
 disconnect(){stop();update({phase:'disconnecting',failure:null,progress:null});later(600,()=>update({phase:'off'}))},
 retry(){this.connect('reconnecting')},
};
// 预览异常状态：地址后加 ?demo=名称，或在控制台调用 wdDemo('名称')
window.wdDemo = name => {
 stop();
 const fail=(kind,extra)=>({phase:'error',progress:null,failure:{kind,...extra}});
 const screen=SCREENS[name];
 if(screen){if(screen.setup)S.user||='demo@example.com';Object.assign(S,{boot:'done'},screen);render();return}
 const states={
  error:fail('generic',{protected:true}), 'region-error':fail('region'), 'node-error':fail('node'), 'warp-error':fail('warp'),
  'cleanup-error':fail('cleanup',{protected:true}), degraded:{phase:'degraded'}, reconnecting:{phase:'reconnecting'},
  disconnecting:{phase:'disconnecting'}, connecting:{phase:'connecting',progress:S.region&&!chained()?{attempts:2,max:5,deadline:Date.now()+86000}:null},
 };
 const plans={
  'no-plan':['no_plan',{active:false,name:'',expire_at:null,total_bytes:0,remaining_bytes:0}],
  exhausted:['total_exhausted',{remaining_bytes:0}],
  'daily-limit':['daily_exhausted',{daily_limit_bytes:5*GB,daily_used_bytes:5*GB}],
  unlimited:[null,{expire_at:null,total_bytes:0,remaining_bytes:null}],
  banned:['banned',{active:false,name:'',expire_at:null,total_bytes:0,remaining_bytes:0}],
 };
 if(plans[name]){const [reason,plan]=plans[name];account=demoAccount();Object.assign(account,{allowed:!reason,reason});Object.assign(account.plan,plan);go('account')}
 if(states[name])update({failure:null,progress:null,...states[name]});
 // 出口页的列表状态
 const list={'exit-loading':{loading:true},'exit-error':{failed:true,regions:{},gate:{}},'exit-empty':{regions:{},gate:{}}}[name];
 if(list){Object.assign(DIRECTORY,list);render()}
};
const regionName = () => t((REGIONS.find(r=>r[0]===S.region)||[0,'自动优化'])[1]);
// 固定 IP：返回来源和主机，不含账号密码
function parseIp(v){
 try{const m=/^(socks5|http):\/\/(.+)$/i.exec(v.trim());if(!m)return null;
  const u=new URL('x://'+m[2]);return u.hostname&&u.port?{source:m[1].toUpperCase(),host:u.hostname,port:u.port}:null}catch{return null}
}
// 固定出口：接上引擎时 v 是配置库里的 ID，说明在 S.meta 里
const ipOf = v => S.meta?.[v]||parseIp(v);
function statusLabel(){
 const p=PHASE[S.phase];
 if(!chained()||S.phase==='off'||S.phase==='preparing'||S.phase==='degraded')return t(p.label);
 const node=S.stage==='node';
 if(S.phase==='connecting')return t(node?'正在连接出口':'正在连接 WD');
 if(S.phase==='reconnecting')return t(node?'正在重连出口':'正在重连 WD');
 if(S.phase==='disconnecting')return t('正在断开');
 if(S.phase==='error')return t({node:'出口连接失败',warp:'WD 连接失败'}[S.failure?.kind]||'连接失败');
 return t(p.label);
}
function progressText(){
 const p=S.progress;if(!p||!p.max)return '';
 const n=Math.min(Math.max(p.attempts,1),p.max);
 if(!p.deadline)return t('第 {0}/{1} 个节点',n,p.max);
 const s=Math.max(0,Math.floor((p.deadline-Date.now())/1000));
 return t('加密剩余 {0}/{1} · 预估完成 {2}',n,p.max,`${Math.floor(s/60)}:${String(s%60).padStart(2,'0')}`);
}
const rate = v => v==null ? '—' : v<1e3 ? Math.round(v)+' B/s' : v<1e6 ? (v/1e3).toFixed(1)+' KB/s' : v<1e9 ? (v/1e6).toFixed(1)+' MB/s' : (v/1e9).toFixed(1)+' GB/s';
const elapsed = () => {if(!connected())return '—';const s=Math.floor((Date.now()-S.since)/1000);return [s/3600,s/60%60,s%60].map(n=>String(Math.floor(n)).padStart(2,'0')).join(':')};
const sw = (k,label) => `<button class="switch" role="switch" aria-label="${label}" aria-checked="${S[k]}" data-toggle="${k}"></button>`;

// 连接按钮：玻璃牛奶瓶。表情由外层 .is-* 类决定，这里把所有表情画出来，样式里只显示当前那一个
const eye=(x,y,r=8.5)=>`<ellipse cx="${x}" cy="${y}" rx="${r*.86}" ry="${r}" fill="#3a2a22"/><circle cx="${x+2.4}" cy="${y-3.2}" r="${r*.34}" fill="#fff"/><circle cx="${x-2.6}" cy="${y+3}" r="${r*.16}" fill="#fff"/>`;
const line=(d,w=3.6)=>`<path d="${d}" fill="none" stroke="#3a2a22" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const FACES={
 // 睡着：闭眼、小嘴
 sleep:line('M66 147q9 8 18 0M116 147q9 8 18 0')+line('M94 164q6 5 12 0',3.2),
 // 悬停时醒来
 wake:`<g class="blink">${eye(75,147)}${eye(125,147)}</g>`+line('M90 162q10 10 20 0'),
 // 连接中：眼睛左右张望，嘟着圆嘴
 busy:`<g class="look">${eye(75,146,9.5)}${eye(125,146,9.5)}</g>`+line('M64 130l19-4M136 130l-19-4',3)+'<ellipse cx="100" cy="166" rx="5.5" ry="6.5" fill="#6b2f2a"/>',
 // 已连接：笑眼、大笑
 happy:line('M64 150q11-15 22 0M114 150q11-15 22 0',4.4)+'<path d="M83 160q17 4 34 0q-2 21-17 21t-17-21z" fill="#7a2e2c" stroke="#3a2a22" stroke-width="2.6" stroke-linejoin="round"/><path d="M90 175q10-8 20 0q-4 5-10 5t-10-5z" fill="#ff8f8f"/>',
 // 部分受限：犯难、冒汗
 unsure:eye(75,148)+eye(125,148)+line('M65 132l18 3M135 132l-18 3',3)+line('M87 168q6-6 13 0t13 0',3.2)+'<path class="sweat" d="M147 122q9 13 0 17q-9-4 0-17z" fill="#8fd3f4" stroke="#4aa8d8" stroke-width="1.2"/>',
 // 出错：大哭
 cry:line('M65 142l17 7-17 6M135 142l-17 7 17 6',4)+'<path d="M84 176q16-22 32 0q-16-7-32 0z" fill="#7a2e2c" stroke="#3a2a22" stroke-width="3" stroke-linejoin="round"/><g fill="#8fd3f4" stroke="#4aa8d8" stroke-width="1"><path class="tear" d="M68 158q8 12 0 15q-8-3 0-15z"/><path class="tear t2" d="M132 158q8 12 0 15q-8-3 0-15z"/></g>',
 // 断开中：嚎啕大哭，两道泪流加飞溅的泪珠
 bawl:'<path d="M68 151C58 160 56 178 58 202" fill="none" stroke="#8fd3f4" stroke-width="11" stroke-linecap="round"/><path class="flow" d="M68 151C58 160 56 178 58 202"/><path d="M132 151C142 160 144 178 142 202" fill="none" stroke="#8fd3f4" stroke-width="11" stroke-linecap="round"/><path class="flow" d="M132 151C142 160 144 178 142 202"/>'+line('M63 138l20 8-20 7M137 138l-20 8 20 7',4.6)+line('M62 129l18-6M138 129l-18-6',3)+'<path class="wail" d="M80 180q2-22 20-22t20 22q-20 10-40 0z" fill="#7a2e2c" stroke="#3a2a22" stroke-width="3" stroke-linejoin="round"/><path d="M89 182q11-11 22 0q-11 5-22 0z" fill="#ff8f8f"/><g fill="#8fd3f4" stroke="#3f9fd6" stroke-width="1.2"><g transform="translate(60 144) scale(1.6)"><path class="gush" style="--dx:-26px;--dy:-20px;--d:0s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(60 144) scale(1.3)"><path class="gush" style="--dx:-40px;--dy:-4px;--d:0.15s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(60 144) scale(1.2)"><path class="gush" style="--dx:-18px;--dy:-30px;--d:0.3s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(60 144) scale(1.45)"><path class="gush" style="--dx:-34px;--dy:14px;--d:0.45s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(140 144) scale(1.6)"><path class="gush" style="--dx:26px;--dy:-20px;--d:0s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(140 144) scale(1.3)"><path class="gush" style="--dx:40px;--dy:-4px;--d:0.15s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(140 144) scale(1.2)"><path class="gush" style="--dx:18px;--dy:-30px;--d:0.3s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g><g transform="translate(140 144) scale(1.45)"><path class="gush" style="--dx:34px;--dy:14px;--d:0.45s" d="M0-8q7 10 0 13q-7-3 0-13z"/></g></g>',
 // 已连接时悬停：舍不得断开
 pout:`${eye(75,148,10.5)}${eye(125,148,10.5)}`+line('M63 134q10-3 20-9M137 134q-10-3-20-9',3)+line('M90 170q10-10 20 0'),
};
const BOTTLE='M74 40C74 58 74 63 68 71C52 90 32 98 32 130V213C32 231 45 240 63 240H137C155 240 168 231 168 213V130C168 98 148 90 132 71C126 63 126 58 126 40Z';
const INNER='M79 40C79 60 78 68 72 75C57 94 38 101 38 130V212C38 225 48 230 63 230H137C152 230 162 225 162 212V130C162 101 143 94 128 75C122 68 121 60 121 40Z';
const wave=y=>`M-80 ${y}q20-7 40 0t40 0t40 0t40 0t40 0t40 0t40 0t40 0t40 0V320H-80Z`;
const drop=(x,y,r)=>`<g transform="translate(${x} ${y})"><ellipse rx="${r}" ry="${r*1.25}" fill="url(#mb-drop)"/><circle cx="${-r*.3}" cy="${-r*.45}" r="${r*.3}" fill="#fff"/></g>`;
// 瓶里的奶量 0~1：连接时灌满，断开时倒空。记住起点和时间，页面重绘后动画接着走
const MILK={from:0,to:0,start:0,dur:1};
const milkNow=()=>{const p=Math.min(1,(Date.now()-MILK.start)/MILK.dur);return MILK.from+(MILK.to-MILK.from)*(1-(1-p)**2)};
function milkStyle(){
 const [to,dur]=connected()?[1,800]:building()?[.85,2400]:[0,1200];
 if(to!==MILK.to)Object.assign(MILK,{from:milkNow(),to,dur,start:Date.now()});
 const y=v=>(150-v*180).toFixed(1)+'px';
 return `--y0:${y(MILK.from)};--y1:${y(MILK.to)};--dur:${MILK.dur}ms;--dl:-${Math.min(Date.now()-MILK.start,MILK.dur)}ms`;
}
// 瓶身标签显示连接/断开等文字；标签宽度随文字变化，太长时压缩字形
function labelTag(text){
 const wide=[...text].filter(c=>c.charCodeAt(0)>255).length, ls=text.length>4?0:3;
 const need=wide*13+(text.length-wide)*7.6+text.length*ls, w=Math.min(124,Math.max(76,need+24)), x=100-w/2;
 return `<g><rect x="${x}" y="190" width="${w}" height="27" rx="13.5" fill="#fff" stroke="#3d7fc4" stroke-width="1.6"/><rect x="${x+3.5}" y="193.5" width="${w-7}" height="20" rx="10" fill="none" stroke="#3d7fc4" stroke-width=".7" stroke-dasharray="2 2"/><text x="${100+ls/2}" y="208.5" text-anchor="middle" font-family="SpaceGrotesk,'Microsoft YaHei UI',sans-serif" font-size="13" font-weight="700" letter-spacing="${ls}" fill="#2f6aa8" ${need>w-16?`textLength="${w-16}" lengthAdjust="spacingAndGlyphs"`:''}>${text}</text></g>`;
}
function bottle(label){
 return `<svg class="bottle" viewBox="0 0 200 252" aria-hidden="true">
 <defs>
  <clipPath id="mb-in"><path d="${INNER}"/></clipPath>
  <linearGradient id="mb-milk" x1="0" x2="1"><stop offset="0" stop-color="#c9b282"/><stop offset=".14" stop-color="#f3e7c8"/><stop offset=".4" stop-color="#fffbee"/><stop offset=".68" stop-color="#fbf1d8"/><stop offset=".9" stop-color="#ead9b0"/><stop offset="1" stop-color="#c4ab78"/></linearGradient>
  <linearGradient id="mb-glass" x1="0" x2="1"><stop offset="0" stop-color="#7fa9bd" stop-opacity=".75"/><stop offset=".09" stop-color="#d9eef6" stop-opacity=".45"/><stop offset=".3" stop-color="#fff" stop-opacity=".12"/><stop offset=".78" stop-color="#e6f5fa" stop-opacity=".14"/><stop offset=".92" stop-color="#c4e2ee" stop-opacity=".5"/><stop offset="1" stop-color="#6f98ad" stop-opacity=".8"/></linearGradient>
  <linearGradient id="mb-cap" x1="0" x2="1"><stop offset="0" style="stop-color:color-mix(in srgb,var(--cap) 55%,#000)"/><stop offset=".3" style="stop-color:color-mix(in srgb,var(--cap) 55%,#fff)"/><stop offset=".55" style="stop-color:var(--cap)"/><stop offset="1" style="stop-color:color-mix(in srgb,var(--cap) 50%,#000)"/></linearGradient>
  <radialGradient id="mb-drop" cx=".55" cy=".65" r=".7"><stop offset="0" stop-color="#fff" stop-opacity=".95"/><stop offset=".6" stop-color="#bfdde9" stop-opacity=".55"/><stop offset="1" stop-color="#5f8ba1" stop-opacity=".65"/></radialGradient>
  <linearGradient id="mb-depth" x1="0" y1="0" x2="0" y2="1"><stop offset=".6" stop-color="#8a6a32" stop-opacity="0"/><stop offset="1" stop-color="#8a6a32" stop-opacity=".22"/></linearGradient>
  <radialGradient id="mb-shadow"><stop offset="0" stop-color="#3b2a1a" stop-opacity=".34"/><stop offset="1" stop-color="#3b2a1a" stop-opacity="0"/></radialGradient>
 </defs>
 <ellipse cx="100" cy="240" rx="84" ry="11" fill="url(#mb-shadow)"/>
 <g class="body">
  <path d="${BOTTLE}" fill="#e3f2f8" fill-opacity=".55"/>
  <g clip-path="url(#mb-in)">
   <g class="pour"><path d="M95 40h10l-2 204h-6z" fill="url(#mb-milk)"/><path class="flow" d="M100 40V244"/></g>
   <g class="level">
   <path class="wave back" d="${wave(89)}" fill="#dcc48f"/>
   <path class="wave" d="${wave(95)}" fill="url(#mb-milk)" stroke="#eddcae" stroke-width="2.6"/>
   <rect x="30" y="100" width="140" height="162" fill="url(#mb-depth)"/>
   <g class="pour splash" fill="#fffbee" stroke="#dcc48f"><circle cx="90" cy="92" r="3.2"/><circle cx="111" cy="90" r="2.6"/><circle cx="83" cy="95" r="2"/></g>
   </g>
   <g class="bubbles" fill="#fff" stroke="#9cc3d6" stroke-width="1"><circle cx="66" cy="214" r="4"/><circle cx="128" cy="220" r="3"/><circle cx="100" cy="208" r="2.5"/><circle cx="142" cy="206" r="3.5"/><circle cx="84" cy="222" r="2"/></g>
  </g>
  <g class="face">
   <g class="blush" fill="#ff8d8d"><ellipse cx="59" cy="164" rx="11" ry="6.5"/><ellipse cx="141" cy="164" rx="11" ry="6.5"/></g>
   ${Object.entries(FACES).map(([k,v])=>`<g class="f f-${k}">${v}</g>`).join('')}
  </g>
  ${labelTag(label)}
  <path d="${BOTTLE}" fill="url(#mb-glass)" stroke="#6d98ae" stroke-width="1.8"/>
  <path d="M42 232q58 9 116 0q-6 7-21 7H63q-15 0-21-7z" fill="#a9cfdf" opacity=".75"/>
  <g fill="none" stroke="#fff" stroke-linecap="round">
   <path d="M47 130V204" stroke-width="7" opacity=".8"/><path d="M47 214v6" stroke-width="7" opacity=".8"/>
   <path d="M48 116q5-14 24-31q8-9 10-20V48" stroke-width="3.6" opacity=".85"/>
   <path d="M156 134v76" stroke-width="2.4" opacity=".65"/><path d="M118 48v12q1 9 8 17" stroke-width="2" opacity=".6"/>
  </g>
  ${drop(151,120,3.4)}${drop(143,184,2.5)}${drop(155,197,3.8)}${drop(55,108,2.4)}${drop(52,188,3)}${drop(148,221,2.2)}
  <g class="pour">
   <path d="M67 11C92 8 105 23 105 40H95C95 28 87 18 69 17Z" fill="url(#mb-milk)" stroke="#e2cd97" stroke-width="1.2"/>
   <path class="flow" d="M70 14C90 13 100 25 100 40"/>
   <g transform="translate(70 14) rotate(36) translate(-36 2)" stroke="#6d98ae" stroke-width="1.8" stroke-linejoin="round">
    <path d="M4 8C-8 8-8 26 5 25" fill="none" stroke-width="3.4" stroke-linecap="round"/>
    <path d="M2 0H30L37-3L33 6L31 29Q30 34 25 34H9Q4 34 3 29Z" fill="#e8f5fa"/>
    <path d="M4 6H32L30 29Q29 32 25 32H9Q6 32 5 29Z" fill="url(#mb-milk)" stroke="none"/>
    <path d="M9 10v17" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/>
   </g>
  </g>
  <rect x="68" y="34" width="64" height="11" rx="5.5" fill="#d5ecf5" fill-opacity=".85" stroke="#6d98ae" stroke-width="1.6"/>
  <path d="M75 37.5h30" stroke="#fff" stroke-width="2.4" stroke-linecap="round"/>
  <g class="cap">
   <path d="M71 17q0-8 9-9q20-4 40 0q9 1 9 9v18q-29 5-58 0z" fill="url(#mb-cap)"/>
   <ellipse cx="100" cy="12" rx="23" ry="4" fill="#fff" opacity=".32"/>
   <path d="M76 22v13M83 23v13.5M90 23.5v14M97 24v14M104 24v14M111 23.5v14M118 23v13.5M124 22v13" stroke="#000" stroke-opacity=".16" stroke-width="1.6"/>
   <path d="M71 21q29 6 58 0" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="1.4"/>
  </g>
 </g>
 <g class="zzz" font-family="SpaceGrotesk,sans-serif" font-weight="700"><text x="156" y="74" font-size="15">z</text><text x="170" y="54" font-size="20">z</text><text x="182" y="30" font-size="25">z</text></g>
 <g class="sparks"><path d="M28 66l3.5 9.5L41 79l-9.500 3.500L28 92l-3.500-9.500L15 79l9.500-3.500z"/><path d="M172 58l3 8 8 3-8 3-3 8-3-8-8-3 8-3z"/><path d="M182 152c-4-7-14-2-9 5l9 8 9-8c5-7-5-12-9-5z"/><path d="M17 168c-3-5-10-1.500-6.500 3.500l6.500 6 6.500-6c3.500-5-3.500-8.500-6.500-3.500z"/></g>
 </svg>`;
}
function ring(){
 const p=PHASE[S.phase];
 const leaving=S.phase==='disconnecting', scan=p.ring==='scan'&&!leaving;
 const cleanup=S.phase==='error'&&S.failure?.kind==='cleanup';
 const label=t(cleanup?'重试断开连接':p.act);
 const state=leaving?'leave':p.ring;
 return `<div class="ring is-${state} ${S.closing?'burst':''} ${S.released?'release':''} ${S.jolt?'jolt':''}" style="${milkStyle()}">
 <i class="halo"></i>
 <button class="power" data-act="power" aria-label="${label}" ${leaving?'disabled':''}>${bottle(label)}</button></div>`;
}
// 首页出口行：未连接时显示已保存的选择，连接后显示实际出口
function exitRow(){
 const ip=S.ip&&ipOf(S.ip);
 let label,flag=S.region,badge='',detail='',muted=false;
 if(ip){
  flag=connected()?S.exitInfo?.code:'';
  label=(connected()&&S.exitInfo?.name)||ip.host;badge=ip.source;
  if(connected())detail=S.exitInfo?.name?S.exitInfo.ip||ip.host:t('出口位置未确认');
  else if(building())detail=progressText();
 }else if(S.gate){
  const {country,node}=S.gate;
  flag=country;label=countryName(country);
  if(connected())detail=S.exitInfo?.name?`${S.exitInfo.name} · ${S.exitInfo.ip}`:t('出口位置未确认');
  else detail=building()&&progressText()||node;
 }else{
  const searching=building()&&!!S.region;
  label=searching?t('正在进行端到端加密'):regionName();
  muted=!S.region&&!connected();
  detail=searching?progressText():connected()&&S.region?t('直连 WD'):'';
 }
 const img=flag?`<img src="flags/${esc(flag)}.png" alt="">`:'';
 return `<button class="exitrow" data-go="exit" title="${t('更换出口')}">${icon('pin')}<span class="${muted?'muted':''}">${img}${esc(label)}${badge?`<em class="tag">${badge}</em>`:''}</span>${icon('chev')}</button>${detail?`<div class="exitsub" id="exitsub">${esc(detail)}</div>`:''}`;
}
function protection(){
 let k;
 if(!S.tun)k=['代理模式不适用','','shield'];
 else if(connected())k=['','ok','shieldOk'];
 else if(building())k=['','brand','shield'];
 else if(S.phase==='error')k=S.failure?.kind==='cleanup'?['错误','bad','warn']:S.failure?.protected?['','ok','shieldOk']:['未生效','','shield'];
 else k=['','','shield'];
 return `<div class="protect ${k[1]}">${icon(k[2])}<span>${t('断网保护')}</span>${k[0]?`<b>${t(k[0])}</b>`:''}</div>`;
}
// 状态下面的补充按钮：降级时重试，出错但隧道仍在时断开
function statusAction(){
 if(S.phase==='degraded')return `<button class="btn small" data-act="retry">${icon('retry')}${t('重试')}</button>`;
 if(S.phase==='error'&&S.failure?.protected&&S.failure.kind!=='cleanup')return `<button class="btn small" data-act="disconnect">${icon('powerOff')}${t('断开')}</button>`;
 return '';
}
function banner(){
 const f=S.phase==='error'?S.failure:S.notice&&{kind:'generic',message:S.notice};if(!f||f.dismissed)return '';
 const region=f.kind==='region'&&!chained()&&!!S.region, exit=region||(f.kind==='node'&&chained());
 return `<div class="banner" role="alert">${icon('warn')}<div class="grow"><p>${esc(f.message||t(FAILURES[f.kind]||FAILURES.generic))}</p>${exit?`<div class="actions"><button data-go="exit">${icon('pin')}${t('更换出口')}</button>${region?`<button data-act="default-retry">${icon('globe')}${t('改用默认出口并重连')}</button>`:''}</div>`:''}</div><button class="close" data-act="dismiss" aria-label="${t('关闭')}" title="${t('关闭')}">${icon('x')}</button></div>`;
}
const hasSamples = () => S.down.some(v=>v!=null);
const trafficNote = () => t(!connected() ? '连接后显示流量' : hasSamples() ? '最近 60 秒' : '等待流量数据');
const listeners = port => port?`<code>127.0.0.1:${port}<em>, [::1]:${port}</em></code>`:'<code>—</code>';
const views = {
 home(){
  const on=connected(), fact=(k,v,id='')=>`<div><small>${t(k)}</small><b class="num ${v==='—'?'muted':''}" ${id?`id="${id}"`:''}>${v}</b></div>`;
  const out=(k,i,name,h)=>`<div class="row"><span class="tile ${S[k]?'hot':''}">${icon(i)}</span><div class="grow"><b>${t(name)}</b><small>${t(h)}</small></div>${sw(k,t(name))}</div>`;
  const ifs=[S.tun&&t('虚拟网卡'),S.sys&&t('系统代理'),'HTTP','SOCKS5'].filter(Boolean).join(t('、'));
  const rd=(id,cls,i,name,v)=>`<div class="stat"><small><span class="${cls}">${icon(i)}</span>${t(name)}</small><b class="num ${v==null?'muted':''}" id="${id}">${rate(v)}</b></div>`;
  return `<div class="page home">${banner()}<div class="grid">
  <section class="card hero tone-${PHASE[S.phase].tone} ${PHASE[S.phase].ring==='steady'?'steady':''} ${on?'connected':''} ${building()?'pending':''}" style="--beat:-${Date.now()%1000}ms;--t:-${Date.now()%12000}ms"><div class="herobody">${ring()}<div class="session">
   <div class="status" role="status"><i class="dot"></i>${statusLabel()}</div>
   ${exitRow()}
   <div class="facts">${fact('协议',on?esc(S.protocol??'HTTP/3'):'—')}${fact('IP 类型',on?esc(S.ipType??'IPv6'):'—')}${fact('持续时间',elapsed(),'clock')}</div>
   ${protection()}
   <div class="secure">${icon('lockk')}${t('传输加密')}</div>${statusAction()}</div></div>
   <details class="details" ${S.details?'open':''}><summary>${icon('sliders')}<span>${t('连接详情')}</span>${icon('chev')}</summary>
    <div><p>${t('出口 IP： ')}${!on?'—':S.hosted?(S.exitInfo?.ip||'').split(' ').filter(Boolean).map(v=>`<code>${esc(v)}</code>`).join(' ')||'—':'<code>203.0.113.24</code> <code>2001:db8::24</code>'}</p><p>${t('已启用：')}${ifs}</p></div></details></section>
  <section class="card side">
   <div class="outputs">${out('tun','tun','虚拟网卡','接管本机应用的流量')}${out('sys','monitor','系统代理','让遵循系统代理的应用使用 HTTP 代理')}</div>
   <div class="proxy"><b>${t('本地代理')}</b><div><span>HTTP</span>${listeners(S.hosted?S.httpPort:8080)}</div><div><span>SOCKS5</span>${listeners(S.hosted?S.socksPort:1080)}</div></div></section></div>
  <section class="card traffic"><div class="thead"><div><h2>${t('实时流量')}</h2><small id="note">${hasSamples()?trafficNote():''}</small></div>
   ${rd('rd','down','arrowDown','下载',S.down.at(-1))}${rd('ru','up','arrowUp','上传',S.up.at(-1))}</div>
   <div class="plot"><canvas id="chart" role="img" aria-label="${t('实时流量曲线')}"></canvas><div class="empty" id="empty" ${hasSamples()?'hidden':''}>${icon('activity')}<span id="emptytext">${trafficNote()}</span></div></div></section></div>`;
 },
 exit(){
 const tabs=`<div class="seg"><button data-tab="wd" class="${S.tab==='wd'?'on':''}">${icon('cloud')}WD</button><button data-tab="ip" class="${S.tab==='ip'?'on':''}">${icon('link')}${t('选择固定出口')}</button></div>`;
 const note=t(locked()?'请等待当前连接变化完成，或先断开连接。':!connected()?'选择后立即保存，连接时使用。':S.tab==='wd'?'':'选择后会立即重新连接。');
 return `<div class="page exit"><h1>${t('出口')}</h1>${tabs}${note?`<p class="note">${note}</p>`:''}${S.tab==='ip'?fixedSide():wdSide()}</div>`;
 },
 settings(){
  const theme=THEMES.find(v=>v[0]===S.theme)||THEMES[0], cur=LANGS.find(v=>v[0]===lang);
  return `<div class="page wide"><h1>${t('设置')}</h1><section class="card list">
   <div class="row"><span class="tile ${S.autoConnect?'hot':''}">${icon('power')}</span><div class="grow"><b>${t('开机自动连接')}</b><small>${t('电脑开机登录后启动 WD 并自动连接')}</small></div><button class="switch" role="switch" aria-label="${t('开机自动连接')}" aria-checked="${!!S.autoConnect}" data-auto></button></div>
   ${fold('theme','moon',t('主题颜色'),t(theme[1]),THEMES.map(([v,n])=>radio(`data-set-theme="${v}"`,t(n),v===theme[0])).join(''))}
   ${fold('lang','lang',t('语言'),cur[1],LANGS.map(([v,n,code])=>radio(`data-set-lang="${v}" lang="${code}"`,n,v===lang)).join(''))}</section></div>`;
 },
 account(){
  const u=account, p=u.plan, name=S.user.split('@')[0];
  const st=(i,label,v,unit='',extra='')=>`<div class="stat"><small>${icon(i)}${t(label)}</small><b class="num">${esc(v)}${unit?`<span>${esc(unit)}</span>`:''}</b>${extra}</div>`;
  const days=p.expire_at&&Math.max(0,Math.ceil((new Date(p.expire_at)-Date.now())/864e5));
  const time=!p.active?['—']:p.expire_at?[days,t(' 天')]:[t('长期')];
  const left=p.remaining_bytes, total=left!=null&&p.total_bytes>0;
  const data=[!p.active?'—':left==null?t('不限'):bytes(left), total?' / '+bytes(p.total_bytes):'',
   p.active&&total?`<div class="bar"><i style="width:${Math.min(100,left/p.total_bytes*100)}%"></i></div>`:''];
  const devices=u.devices.map(d=>`<div class="row"><span class="tile">${icon('devices')}</span><div class="grow"><b>${esc(d.name||d.platform)}</b><small>${esc([d.platform,d.last_seen_at].filter(Boolean).join(' · '))}</small></div>${d.current?`<small>${t('本机')}</small>`:''}</div>`).join('');
  return `<div class="page account"><div class="cover"></div>
   <div class="who"><div class="avatar">${esc(name[0]||'')}</div><div><h2>${esc(name)}<span class="badge">${icon('crown')}${esc(p.name?t(p.name):t('无套餐'))}</span></h2><small>${esc(S.user)} · ID ${esc(u.id)}</small></div>
    <button class="btn" data-act="refresh" ${S.refreshing?'disabled':''}>${S.refreshing?'<i class="spin small"></i>':icon('retry')}${t('刷新')}</button></div>
   <section class="card stats">${st('cal','剩余时间',...time)}${st('gauge','剩余流量',...data)}${st('activity','今日已用',bytes(p.daily_used_bytes),p.daily_limit_bytes>0?' / '+bytes(p.daily_limit_bytes):'')}${st('devices','绑定设备',u.devices.length)}</section>
   ${u.allowed?'':`<p class="refusal" role="alert">${t(REFUSALS[u.reason]||'当前账号无法连接')}</p>`}
   ${devices?`<section class="card list">${devices}</section>`:''}
   <section class="card list"><button class="row danger" data-act="logout"><span class="tile">${icon('out')}</span>${t('退出登录')}</button></section></div>`;
 },
};
const THEMES=[['auto','自动'],['light','浅色'],['dark','深色']];
const radio=(attrs,title,on)=>`<button class="opt" role="radio" aria-checked="${on}" ${attrs}><i class="radio"></i><span class="grow">${title}</span></button>`;
const fold=(key,i,title,current,rows)=>`<details class="fold" data-fold="${key}" ${S.fold[key]?'open':''}><summary class="row"><span class="tile">${icon(i)}</span><span class="grow"><b>${title}</b><small>${current}</small></span>${icon('chev')}</summary><div role="radiogroup" aria-label="${title}">${rows}</div></details>`;
const countryName = c => { if(S.names?.[c])return S.names[c]; const n=REGIONS.find(r=>r[0]===c)?.[1]; return n?t(n):c.toUpperCase() };
const flagImg = c => `<img class="flag" src="flags/${esc(c)}.png" alt="">`;
const bar = () => `<div class="loading" role="progressbar" aria-label="${t('加载中')}"><i></i></div>`;
const hint = t => `<p class="hint">${t}</p>`;
// 单选行：图标、名称、说明、右侧短文字、单选圆点
function option({attrs,lead='',title,sub='',value='',on,off}){
 return `<button class="opt" role="radio" aria-checked="${!!on}" ${attrs} ${off&&!on?'disabled':''}><span class="lead">${lead}</span><span class="grow"><b>${esc(title)}</b>${sub?`<small>${esc(sub)}</small>`:''}</span>${value?`<small class="val">${esc(value)}</small>`:''}<i class="radio"></i></button>`;
}
const refreshButton = () => DIRECTORY.refreshing?`<i class="spin small" aria-label="${t('正在刷新')}"></i>`:`<button class="iconbtn" data-act="refresh-list" title="${t('刷新列表')}" aria-label="${t('刷新列表')}">${icon('retry')}</button>`;
const searchField = () => `<label class="search">${icon('search')}<input class="field" id="search" placeholder="${t('搜索地区')}" aria-label="${t('搜索地区')}" value="${esc(S.query)}"></label>`;
// 节点多的排前面，再按名称；选中项不改变顺序
function listed(counts){
 const q=S.query.trim().toLowerCase();
 const codes=Object.keys(counts).filter(c=>!q||countryName(c).toLowerCase().includes(q)||c.includes(q)).sort((a,b)=>counts[b]-counts[a]||countryName(a).localeCompare(countryName(b),document.documentElement.lang));
 return codes;
}
function regionRows(){
 const counts=DIRECTORY.regions, target=chained()?'':S.region;
 const row=code=>option({attrs:`data-region="${code}"`,lead:flagImg(code),title:countryName(code),value:counts[code]?'':t('暂无可用节点'),on:code===target,off:locked()||!counts[code]});
 const codes=listed(counts);
 if(DIRECTORY.loading)return bar();
 if(codes.length)return `<section class="card opts" role="radiogroup">${codes.map(row).join('')}</section>`;
 return hint(t(DIRECTORY.failed?'无法刷新服务器列表':S.query?'当前筛选下没有兼容服务器':'该地区当前没有可用的辅助节点。'));
}
function wdSide(){
 const auto=!chained()&&!S.region;
 return `<button class="card auto ${auto?'picked':''}" role="radio" aria-checked="${auto}" data-region="" ${locked()&&!auto?'disabled':''}><span class="tile ${auto?'hot':''}">${icon('globe')}</span><span class="grow"><b>${t('自动优化')}</b><small>${t('WD 按你的网络位置分配出口，速度稳定。')}</small></span><i class="radio"></i></button>
  <div class="head"><h2>${t('选择地区')}</h2>${refreshButton()}</div>
  ${Object.keys(DIRECTORY.regions).length>8?searchField():''}<div class="stack" id="regions">${regionRows()}</div>`;
}
function gateRows(){
 const nodes=DIRECTORY.gate, counts=DIRECTORY.gateCounts||Object.fromEntries(Object.entries(nodes).map(([c,l])=>[c,l.length]));
 const codes=listed(counts);
 if(!codes.length)return hint(t(DIRECTORY.failed?'无法刷新服务器列表':S.query?'当前筛选下没有兼容服务器':'该地区当前没有可用的辅助节点。'));
 return `<section class="card opts">${codes.map(code=>{
  const inUse=S.gate?.country===code, open=S.open===code;
  const children=open?`<div class="nodes" role="radiogroup">${option({attrs:`data-gate="${code}"`,title:t('自动选择'),on:inUse&&!S.gate.node,off:locked()||!!S.preparing})}${(nodes[code]||[]).map(n=>{
   const busy=S.preparing===n.ip;
   return option({attrs:`data-gate="${code}" data-node="${n.ip}"`,lead:busy?'<i class="spin small"></i>':icon('server'),title:n.ip,sub:busy?t('正在下载并校验配置…'):'',on:inUse&&S.gate.node===n.ip,off:locked()||!!S.preparing});
  }).join('')}${nodes[code]?'':bar()}</div>`:'';
  return `<button class="opt country" data-country="${code}" aria-expanded="${open}"><span class="lead">${flagImg(code)}</span><span class="grow"><b>${countryName(code)}</b></span><small class="val">${counts[code]?t('{0} 个 IP',counts[code]):t('暂无可用节点')}</small><i class="radio ${inUse&&!open?'on':''}"></i></button>${children}`;
 }).join('')}</section>`;
}
function fixedSide(){
 const mine=S.ips.map((v,i)=>{const ip=ipOf(v),on=S.ip===v;
  return `<div class="optrow">${option({attrs:`data-ip="${i}"`,lead:icon('link'),title:ip?ip.host+':'+ip.port:v.replace(/\/\/[^@]*@/,'//***@'),sub:ip?[ip.source,ip.name!==ip.host&&ip.name].filter(Boolean).join(' · '):t('格式无法识别'),on,off:locked()})}<button class="iconbtn" data-del="${i}" aria-label="${t('删除')}" title="${t('删除')}" ${on&&locked()?'disabled':''}>${icon('trash')}</button></div>`}).join('');
 return `<div class="head" style="justify-content:flex-end">${refreshButton()}</div>
  ${Object.keys(DIRECTORY.gateCounts||DIRECTORY.gate).length>8?searchField():''}<div class="stack" id="gates">${DIRECTORY.loading?bar():(DIRECTORY.failed&&Object.keys(DIRECTORY.gateCounts||DIRECTORY.gate).length?hint(t('无法刷新服务器列表')):'')+gateRows()}</div>
  <div class="head"><h2>${t('我的固定 IP')}</h2></div>
  <form id="ipform"><input class="field" name="v" aria-label="${t('固定 IP 地址')}" placeholder="${t('socks5://用户名:密码@主机:端口')}" required><button class="btn primary">${t('添加')}</button></form>
  <section class="card opts" role="radiogroup">${mine||hint(t('还没有固定 IP，在上面添加一个。'))}</section>`;
}
// 服务条款和隐私政策内置显示，正文在 legal.js
function showLegal(doc){
 const name=doc==='privacy'?'privacy':'terms',box=document.createElement('dialog');box.className='card dialog legal';box.setAttribute('aria-labelledby','dlg-title');
 // 连续的列表项合成一个 <ul>
 const body=LEGAL[name].map(([k,v])=>k==='h'?`<h3>${esc(v)}</h3>`:k==='li'?`<li>${esc(v)}</li>`:`<p>${esc(v)}</p>`).join('').replace(/(<li>.*?<\/li>)+/g,'<ul>$&</ul>');
 box.innerHTML=`<h2 id="dlg-title">${t(name==='privacy'?'隐私政策':'服务条款')}</h2><div class="doc" tabindex="0">${body}</div><form method="dialog"><button class="btn primary" autofocus>${t('关闭')}</button></form>`;
 box.addEventListener('close',()=>box.remove());
 document.body.append(box);box.showModal();
}
// 确认框放在 #app 外面，页面重绘时不会被冲掉
function confirmSignOut(){
 const box=document.createElement('dialog');box.className='card dialog';box.setAttribute('aria-labelledby','dlg-title');
 box.innerHTML=`<h2 id="dlg-title">${t('退出登录？')}</h2><p>${t('当前连接会断开。')}</p><form method="dialog"><button class="btn" value="cancel" autofocus>${t('取消')}</button><button class="btn primary" value="ok">${t('退出登录')}</button></form>`;
 box.addEventListener('close',()=>{box.remove();if(box.returnValue!=='ok')return;stop();update({phase:'off',failure:null,progress:null});account=demoAccount();S.user=null;S.page='home';store.set('user',null);render()});
 document.body.append(box);box.showModal();
}
function login(){
 return `<div class="frame">${titlebar()}<div class="login"><div class="cover"></div><div class="face">${icon('user')}</div>
 <form id="login" novalidate><div><h2 style="font-size:20px">${t('还没有登录')}</h2><p>${t('使用账号邮箱和密码登录')}</p></div>
  <input class="field" name="email" type="email" placeholder="${t('邮箱')}" aria-label="${t('邮箱')}" autofocus>
  <div class="pw"><input class="field" name="pw" type="password" placeholder="${t('密码')}" aria-label="${t('密码')}"><button type="button" data-act="eye" aria-label="${t('显示密码')}">${icon('eye')}</button></div>
  <button class="btn primary">${t('登录')}</button>
  <label class="agree"><input type="checkbox" name="ok">${t('我已阅读并同意服务条款和隐私政策')}</label>
  <div class="links"><button type="button" data-act="terms" data-doc="terms">${t('服务条款')}</button><button type="button" data-act="terms" data-doc="privacy">${t('隐私政策')}</button></div></form></div></div>`;
}
const logo='<img class="light" src="wd-ui-icon.png" alt=""><img class="dark" src="wd-ui-icon-dark.png" alt="">';
// 窗口按钮：浏览器里没有作用，套桌面窗口时由宿主提供 window.wdHost
const winButton=(cmd,label,d)=>`<button class="win ${cmd}" data-win="${cmd}" aria-label="${t(label)}" title="${t(label)}"><svg viewBox="0 0 10 10" aria-hidden="true"><path d="${d}"/></svg></button>`;
function titlebar(){
 return `<header class="titlebar"><span class="brand">${logo}</span><span>WD</span><i class="lamp tone-${S.user?PHASE[S.phase].tone:'off'}"></i><span class="wins">${winButton('minimize','最小化','M0 5.5h10')}${winButton('maximize','最大化','M.5.5h9v9h-9z')}${winButton('close','关闭','M0 0l10 10M10 0 0 10')}</span></header>`;
}
// 启动页和首次设置页的预览：?demo=boot | boot-error | setup | setup-error
const SCREENS={boot:{boot:'loading'},'boot-error':{boot:'error'},setup:{setup:'loading'},'setup-error':{setup:'error'}};
// 居中转圈；出错时换成说明和重试按钮
function waitScreen(failed,message,retry,label=''){
 const body=failed?`<p role="alert">${t(message)}</p><button class="btn primary" data-act="${retry}">${t('重试')}</button>`
  :`<i class="spin" role="progressbar" aria-label="${t('加载中')}"></i>${label?`<p>${t(label)}</p>`:''}`;
 return `<div class="frame">${titlebar()}<div class="wait">${body}</div></div>`;
}
async function setUp(){
 S.setup='loading';render();
 try{await engine.setup();S.setup='done';store.set('setup',true)}catch{S.setup='error'}
 render();
}
// 地址里的 ?demo= 只在打开页面时用一次
let demo=new URLSearchParams(location.search).get('demo');
async function boot(){
 S.boot='loading';render();
 try{await engine.init();S.boot='done'}catch{S.boot='error'}
 render();
 if(S.boot!=='done')return;
 const name=demo;demo=null;
 if(SCREENS[name])return wdDemo(name);
 if(!S.user)return;
 if(S.setup!=='done')await setUp();
 if(S.setup==='done')wdDemo(name);
}
function render(){
 if(S.boot!=='done'){$('#app').innerHTML=waitScreen(S.boot==='error','启动失败。','boot-retry');return}
 if(!S.user){$('#app').innerHTML=login();return}
 if(S.setup!=='done'){$('#app').innerHTML=waitScreen(S.setup==='error','账号设置失败。','setup-retry','加载中');return}
 const nav=(p,i,name)=>`<button class="nav ${S.page===p?'on':''}" data-go="${p}" title="${t(name)}"><span>${icon(i)}</span>${t(name)}</button>`;
 const old=$('main'), top=old&&old.dataset.page===S.page?old.scrollTop:0, same=!!old&&old.dataset.page===S.page;
 $('#app').innerHTML=`<div class="frame">${titlebar()}<div class="shell"><nav class="rail">${nav('home','home','首页')}${nav('exit','pin','出口')}${nav('settings','gear','设置')}
  <button class="avatar ${S.page==='account'?'on':''}" data-go="account" aria-label="${t('账号')}">${esc(S.user[0].toUpperCase())}</button></nav><main data-page="${S.page}">${views[S.page]()}</main></div></div>`;
 if(same){$('.page').style.animation='none';$('main').scrollTop=top}
 draw();
}
// 曲线：单调三次插值，不会画出低于 0 或虚高的尖峰（同原版）
function curve(g,p){
 g.moveTo(...p[0]);
 const n=p.length,d=p.slice(1).map((q,i)=>(q[1]-p[i][1])/(q[0]-p[i][0])),m=p.map((_,i)=>i===0?d[0]:i===n-1?d[n-2]:d[i-1]*d[i]<=0?0:(d[i-1]+d[i])/2);
 for(let i=0;i<n-1;i++){if(!d[i]){m[i]=m[i+1]=0;continue}const a=m[i]/d[i],b=m[i+1]/d[i],q=a*a+b*b;if(q>9){const t=3/Math.sqrt(q);m[i]=t*a*d[i];m[i+1]=t*b*d[i]}}
 for(let i=0;i<n-1;i++){const h=(p[i+1][0]-p[i][0])/3;g.bezierCurveTo(p[i][0]+h,p[i][1]+m[i]*h,p[i+1][0]-h,p[i+1][1]-m[i+1]*h,...p[i+1])}
}
const ceiling = v => {let m=1;while(m*10<=v)m*=10;return [1,2,5,10].find(k=>k*m>=v)*m};
function draw(){
 const c=$('#chart');if(!c)return;
 const r=devicePixelRatio||1,w=c.clientWidth,h=c.clientHeight;c.width=w*r;c.height=h*r;
 const g=c.getContext('2d'),css=getComputedStyle(document.documentElement),col=n=>css.getPropertyValue(n).trim();g.scale(r,r);
 const top=18.5,bottom=Math.round(h-1)+.5,line=(y,dash)=>{g.setLineDash(dash);g.beginPath();g.moveTo(0,y);g.lineTo(w,y);g.stroke();g.setLineDash([])};
 g.strokeStyle=col('--line');g.lineWidth=1;line(bottom,[]);
 if(!hasSamples())return;
 const max=ceiling(Math.max(1,...S.down,...S.up));
 line(top,[3,4]);line(Math.round((top+bottom)/2)+.5,[3,4]);
 g.fillStyle=col('--muted');g.font='600 11px SpaceGrotesk,sans-serif';g.fillText(rate(max).replace('.0 ',' '),0,top-5);
 for(const [data,name] of [[S.down,'--down'],[S.up,'--up']]){
  const p=data.map((v,i)=>v==null?null:[i*(w-5)/59,bottom-v/max*(bottom-top)]).filter(Boolean),color=col(name),last=p.at(-1);
  if(p.length>1){
   const f=g.createLinearGradient(0,top,0,bottom);f.addColorStop(0,color+'33');f.addColorStop(1,color+'00');
   g.beginPath();curve(g,p);g.lineTo(last[0],bottom);g.lineTo(p[0][0],bottom);g.fillStyle=f;g.fill();
   g.beginPath();curve(g,p);g.strokeStyle=color;g.lineWidth=2;g.lineJoin=g.lineCap='round';g.stroke();
  }
  for(const [rad,fill] of [[4.5,col('--card')],[3,color]]){g.beginPath();g.arc(last[0],last[1],rad,0,7);g.fillStyle=fill;g.fill()}
 }
}
function sample(){
 if(!connected())return;
 const t=Date.now()/1000;
 S.down.shift();S.down.push((240+130*Math.sin(t/3)+Math.random()*60)*1000);S.up.shift();S.up.push((28+10*Math.sin(t/2)+Math.random()*8)*1000);
 if(!$('#chart'))return;
 for(const [id,v] of [['#rd',S.down.at(-1)],['#ru',S.up.at(-1)]]){$(id).textContent=rate(v);$(id).classList.remove('muted')}
 $('#clock').textContent=elapsed();$('#note').textContent=trafficNote();$('#empty').hidden=true;draw();
}
setInterval(()=>{sample();const e=$('#exitsub');if(e&&building())e.textContent=progressText()},1000);
// 换出口：已连接或正在连接时立即用新出口重连
function chooseExit(region,ip,gate=null){
 if(region===S.region&&ip===S.ip&&JSON.stringify(gate)===JSON.stringify(S.gate))return render();
 S.region=region;S.ip=ip;S.gate=gate;S.exitInfo=null;store.set('region',region);store.set('ip',ip);store.set('gate',gate);
 if(connected()||building())engine.connect('reconnecting');else render();
}
const SECTIONS=['home','exit','settings'];
let lastSection='home';
function go(page){if(SECTIONS.includes(page))lastSection=page;S.page=page;if(page==='exit'){S.tab=chained()?'ip':'wd';S.query='';S.open=''}render()}
addEventListener('keydown',e=>{
 if(!ready()||$('dialog'))return;
 const mod=(e.ctrlKey||e.metaKey)&&!e.altKey&&!e.shiftKey;
 if(mod&&e.key.toLowerCase()==='l'){e.preventDefault();go('exit')}
 else if(mod&&SECTIONS[e.key-1]){e.preventDefault();go(SECTIONS[e.key-1])}
 else if(S.page==='account'&&(e.key==='Escape'&&!e.target.matches('input,select')||e.altKey&&e.key==='ArrowLeft')){e.preventDefault();go(lastSection)}
});
document.addEventListener('toggle',e=>{if(e.target.matches('.details'))S.details=e.target.open;if(e.target.matches('.fold'))S.fold[e.target.dataset.fold]=e.target.open},true);
document.addEventListener('click',e=>{
 const b=e.target.closest('button');if(!b)return;const d=b.dataset;
 if(d.win) window.wdHost?.[d.win]?.();
 else if(d.go) go(d.go);
 else if(d.setTheme){S.theme=d.setTheme;store.set('theme',S.theme);applyTheme();render();$(`[data-set-theme="${S.theme}"]`).focus()}
 else if(d.setLang){S.lang=d.setLang;store.set('lang',S.lang);setLang(S.lang);render();$(`[data-set-lang="${lang}"]`).focus()}
 else if(d.tab){S.tab=d.tab;S.query='';render()}
 else if('country' in d){S.open=S.open===d.country?'':d.country;render()}
 else if(d.gate){
  const code=d.gate, ip=d.node||'', pick=()=>{chooseExit('','',{country:code,node:ip});ip?toast(t('由于固定出口没有优化不保证稳定性，您可以自己测试挑一个稳定的出口。'),5000):toast(t('出口已设为 {0}',countryName(code)))};
  if(!ip||(S.gate?.node===ip))return pick();
  // 指定节点要先下载并校验配置
  S.preparing=ip;render();setTimeout(()=>{S.preparing='';locked()?render():pick()},900);
 }
 else if(d.act==='refresh-list'){Object.assign(DIRECTORY,{refreshing:true,failed:false});render();setTimeout(()=>{DIRECTORY.refreshing=false;render()},900)}
 else if('region' in d){chooseExit(d.region,'');toast(t('出口已设为 {0}',regionName()))}
 else if(d.ip){const v=S.ips[+d.ip],ip=parseIp(v);if(!ip)return toast(t('这个地址格式无法识别，请删除后重新添加'));chooseExit('',v);toast(t('出口已设为 {0}',ip.host))}
 else if('auto' in d){S.autoConnect=!S.autoConnect;store.set('autoConnect',S.autoConnect);render()}
 else if(d.toggle){S[d.toggle]=!S[d.toggle];store.set(d.toggle,S[d.toggle]);render()}
 else if(d.del){const [v]=S.ips.splice(+d.del,1);store.set('ips',S.ips);v===S.ip?chooseExit(S.region,'',S.gate):render()}
 else if(d.act==='power'){S.phase==='off'||(S.phase==='error'&&S.failure?.kind!=='cleanup')?engine.connect():engine.disconnect()}
 else if(d.act==='retry') engine.retry();
 else if(d.act==='disconnect') engine.disconnect();
 else if(d.act==='dismiss'){S.failure.dismissed=true;render()}
 else if(d.act==='default-retry'){S.region='';store.set('region','');engine.connect()}
 else if(d.act==='eye'){const i=b.previousElementSibling;i.type=i.type==='password'?'text':'password'}
 else if(d.act==='terms') showLegal(d.doc);
 else if(d.act==='refresh'){S.refreshing=true;render();setTimeout(()=>{S.refreshing=false;render();toast(t('已是最新'))},600)}
 else if(d.act==='logout') confirmSignOut();
 else if(d.act==='boot-retry') boot();
 else if(d.act==='setup-retry') setUp();
});
document.addEventListener('submit',e=>{
 const f=e.target;if(f.method==='dialog')return;
 e.preventDefault();
 if(f.id==='login'){
  if(!f.email.value.trim()||!f.pw.value)return toast(t('请输入邮箱和密码'));
  if(!f.ok.checked)return toast(t('请先阅读并同意服务条款'));
  S.user=f.email.value.trim();store.set('user',S.user);S.setup==='done'?render():setUp();
 }else if(f.id==='ipform'){
  const v=f.v.value.trim();
  if(!parseIp(v))return toast(t('格式应为 socks5://用户名:密码@主机:端口'));
  if(!S.ips.includes(v))S.ips.push(v);store.set('ips',S.ips);render()}
});
document.addEventListener('input',e=>{
 if(e.target.id==='search'){S.query=e.target.value;($('#regions')||$('#gates')).innerHTML=S.tab==='wd'?regionRows():gateRows()}
});
addEventListener('resize',draw);
applyTheme();
// 桌面客户端里由 host.js 接引擎；浏览器里打开时仍是演示数据
if(!window.chrome?.webview)boot();
