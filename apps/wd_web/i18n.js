'use strict';
// 界面语言：简体是原文，繁体和英文按原文查表。新增界面文字时在这里补一行。
const LANGS = [['zh','简体中文','zh-CN'],['tw','繁體中文','zh-TW'],['en','English','en']];
const TEXT = {
 // 导航和设置
 '首页':['首頁','Home'], '出口':['出口','Exit'], '设置':['設定','Settings'], '账号':['帳號','Account'],
 '主题颜色':['主題顏色','Theme'], '自动':['自動','System'], '浅色':['淺色','Light'], '深色':['深色','Dark'], '语言':['語言','Language'],
 // 窗口
 '最小化':['最小化','Minimize'], '最大化':['最大化','Maximize'], '关闭':['關閉','Close'],
 // 连接状态
 '未连接':['未連線','Disconnected'], '连接':['連線','Connect'], '正在准备出口…':['正在準備出口…','Preparing exit…'], '取消':['取消','Cancel'],
 '正在连接…':['正在連線…','Connecting…'], '已连接':['已連線','Connected'], '断开':['中斷連線','Disconnect'],
 '已连接，部分网络受限':['已連線，部分網路受限','Connected, some networks limited'], '正在重新连接…':['正在重新連線…','Reconnecting…'],
 '正在断开…':['正在中斷連線…','Disconnecting…'], '连接错误':['連線錯誤','Connection error'], '重试':['重試','Retry'],
 '启动失败。':['啟動失敗。','Could not start.'], '账号设置失败。':['帳號設定失敗。','Could not set up your account.'],
 '正在连接出口':['正在連線出口','Connecting to exit'], '正在连接 WD':['正在連線 WD','Connecting to WD'], '正在重连出口':['正在重連出口','Reconnecting to exit'],
 '正在重连 WD':['正在重連 WD','Reconnecting to WD'], '正在断开':['正在中斷連線','Disconnecting'], '出口连接失败':['出口連線失敗','Exit connection failed'],
 'WD 连接失败':['WD 連線失敗','WD connection failed'], '连接失败':['連線失敗','Connection failed'], '重试断开连接':['重試中斷連線','Retry disconnect'],
 // 错误
 '无法连接，请检查网络后重试。':['無法連線，請檢查網路後重試。','Could not connect. Check your network and try again.'],
 '所选地区没有可用的 WD 出口，已停止连接。':['所選地區沒有可用的 WD 出口，已停止連線。','No WD exit is available in the selected region. Connection stopped.'],
 '本次 WD 连接成功，但未能连接出口。请更换出口。':['本次 WD 連線成功，但未能連上出口。請更換出口。','WD connected, but the exit could not be reached. Choose another exit.'],
 'WD 连接失败。':['WD 連線失敗。','WD connection failed.'], '断开连接未完成。':['中斷連線未完成。','Disconnecting did not finish.'],
 '更换出口':['更換出口','Change exit'], '改用默认出口并重连':['改用預設出口並重新連線','Use default exit and reconnect'],
 // 首页
 '第 {0}/{1} 个节点':['第 {0}/{1} 個節點','Node {0} of {1}'],
 '加密剩余 {0}/{1} · 预估完成 {2}':['加密剩餘 {0}/{1} · 預估完成 {2}','Encrypting {0}/{1} · about {2} left'],
 '出口位置未确认':['出口位置未確認','Exit location unconfirmed'], '正在进行端到端加密':['正在進行端對端加密','Setting up end-to-end encryption'],
 '自动优化':['自動最佳化','Automatic'], '直连 WD':['直連 WD','Direct to WD'],
 '代理模式不适用':['代理模式不適用','Not used in proxy mode'], '已生效':['已生效','Active'], '正在启用':['正在啟用','Turning on'], '错误':['錯誤','Error'],
 '未生效':['未生效','Not active'], '连接后生效':['連線後生效','Active once connected'], '断网保护':['斷網保護','Kill switch'],
 '连接后显示流量':['連線後顯示流量','Traffic appears once connected'], '最近 60 秒':['最近 60 秒','Last 60 seconds'], '等待流量数据':['等待流量資料','Waiting for traffic data'],
 '协议':['協定','Protocol'], 'IP 类型':['IP 類型','IP type'], '持续时间':['持續時間','Duration'], '传输加密':['傳輸加密','Encrypted transport'],
 '连接详情':['連線詳情','Connection details'], '出口 IP： ':['出口 IP： ','Exit IP: '], '已启用：':['已啟用：','Enabled: '], '、':['、',', '],
 '虚拟网卡':['虛擬網卡','Virtual adapter'], '接管本机应用的流量':['接管本機應用程式的流量','Routes traffic from apps on this device'],
 '系统出口':['系統出口','System exit'], '让遵循系统代理的应用使用 HTTP 代理':['讓遵循系統代理的應用程式使用 HTTP 代理','Apps that follow the system proxy use the HTTP proxy'],
 '本地代理':['本機代理','Local proxy'], '实时流量':['即時流量','Live traffic'], '下载':['下載','Download'], '上传':['上傳','Upload'], '实时流量曲线':['即時流量曲線','Live traffic chart'],
 // 出口页
 '选择固定出口':['選擇固定出口','Fixed exit'],
 '请等待当前连接变化完成，或先断开连接。':['請等待目前的連線變化完成，或先中斷連線。','Wait for the connection to settle, or disconnect first.'],
 '由于固定出口没有优化不保证稳定性，您可以自己测试挑一个稳定的出口。':['固定出口未經最佳化，不保證穩定性，您可以自行測試挑選一個穩定的出口。','Fixed exits are not optimized and stability is not guaranteed. Test them and pick a stable one.'],
 '选择后立即保存，连接时使用。':['選擇後立即儲存，連線時使用。','Saved right away and used the next time you connect.'],
 '选择后会立即重新连接。':['選擇後會立即重新連線。','Choosing reconnects right away.'],
 '开机自动连接':['開機自動連線','Connect at startup'], '电脑开机登录后启动 WD 并自动连接':['電腦開機登入後啟動 WD 並自動連線','Start WD and connect when you sign in to Windows'],
 '暂无可用节点':['暫無可用節點','No nodes available'], '无法刷新服务器列表':['無法重新整理伺服器清單','Could not refresh the server list'],
 '当前筛选下没有兼容服务器':['目前的篩選條件下沒有相容伺服器','No compatible servers match'], '该地区当前没有可用的出口。':['該地區目前沒有可用的出口。','No exits are available in this region.'],
 '最近使用':['最近使用','Recent'], '全部地区':['全部地區','All regions'], 'WD 按你的网络位置分配出口，速度稳定。':['WD 依你的網路位置分配出口，速度穩定。','WD assigns an exit based on your network location for steady speed.'],
 '选择地区':['選擇地區','Choose a region'], '刷新列表':['重新整理清單','Refresh list'], '正在刷新':['正在重新整理','Refreshing'], '搜索地区':['搜尋地區','Search regions'], '加载中':['載入中','Loading'],
 '自动选择':['自動選擇','Automatic'], '正在下载并校验配置…':['正在下載並驗證設定…','Downloading and checking the profile…'], '{0} 个 IP':['{0} 個 IP','{0} IPs'],
 '指定节点':['指定節點','Pinned node'],
 '出口已设为 {0}':['出口已設為 {0}','Exit set to {0}'],
 // 账号和登录
 '专业版':['專業版','Pro'], '刷新':['重新整理','Refresh'], '剩余时间':['剩餘時間','Time left'], '剩余流量':['剩餘流量','Data left'],
 '今日已用':['今日已用','Used today'], '绑定设备':['綁定裝置','Devices'], '本机':['本機','This device'], '退出登录':['登出','Sign out'],
 // 版本更新
 '需要更新后才能使用':['需要更新後才能使用','Update required'], '请先更新到最新版本':['請先更新到最新版本','Update to the latest version first'],
 '发现新版本 {0}':['發現新版本 {0}','New version {0} is available'], '前往下载':['前往下載','Download'], '请到官网下载最新版本':['請到官網下載最新版本','Get the latest version from our website'], '当前版本 {0}':['目前版本 {0}','Version {0}'],
 '已是最新':['已是最新','Up to date'],
 '退出登录？':['要登出嗎？','Sign out?'], '当前连接会断开。':['目前的連線會中斷。','The connection will be closed.'],
 '无套餐':['無方案','No plan'], ' 天':[' 天',' days'], ' 小时':[' 小時',' h'], ' 分钟':[' 分鐘',' min'], '已到期':['已到期','Expired'], '解绑':['解除綁定','Unlink'], '解绑这台设备？':['解除這台裝置的綁定？','Unlink this device?'], '该设备会退出登录。解绑有时间间隔限制，并可能扣除套餐时长或流量。':['該裝置會登出。解除綁定有時間間隔限制，並可能扣除方案時長或流量。','That device will be signed out. Unlinking is rate-limited and may cost plan time or data.'], '该平台已绑定另一台设备':['此平台已綁定另一台裝置','Another device of this kind is linked'], '旧设备会退出登录。解绑有时间间隔限制，并可能扣除套餐时长或流量。':['舊裝置會登出。解除綁定有時間間隔限制，並可能扣除方案時長或流量。','The old device will be signed out. Unlinking is rate-limited and may cost plan time or data.'], '解绑旧设备并登录':['解除舊裝置綁定並登入','Unlink old device and sign in'], '{0} 到期':['{0} 到期','Until {0}'], '知道了':['知道了','OK'], '{0} 秒后自动关闭':['{0} 秒後自動關閉','Closes in {0}s'], '长期':['長期','No expiry'], '不限':['不限','Unlimited'],
 '账号已被封禁':['帳號已被封鎖','This account is banned'], '此设备已解绑，请重新登录':['此裝置已解除綁定，請重新登入','This device was removed. Sign in again'],
 '没有可用套餐或套餐已到期':['沒有可用方案或方案已到期','No active plan'], '套餐流量已用完':['方案流量已用完','The plan has no data left'],
 '今日流量已用完':['今日流量已用完',"Today's data is used up"], '当前账号无法连接':['目前帳號無法連線','This account cannot connect'],
 '还没有登录':['尚未登入','Not signed in'], '使用账号邮箱和密码登录':['使用帳號電子郵件和密碼登入','Sign in with your account email and password'],
 '邮箱':['電子郵件','Email'], '密码':['密碼','Password'], '显示密码':['顯示密碼','Show password'], '登录':['登入','Sign in'], '已保存密码':['已儲存密碼','Password saved'],
 '登录即表示同意服务条款和隐私政策':['登入即表示同意服務條款和隱私權政策','By signing in you agree to the Terms and Privacy Policy'],
 '服务条款':['服務條款','Terms of Service'], '隐私政策':['隱私權政策','Privacy Policy'], '条款页面在下一版接入':['條款頁面在下一版接入','Terms pages are coming in the next version'],
 '请输入邮箱和密码':['請輸入電子郵件和密碼','Enter your email and password'],
 '无法连接':['無法連線','Unable to connect'], '今天开通次数已达上限':['今天開通次數已達上限','No more accounts can be opened today'], '暂时无法开通，请稍后重试':['暫時無法開通，請稍後重試','Setup is unavailable. Try again later'],
 // 地区
 '美国':['美國','United States'], '日本':['日本','Japan'], '韩国':['韓國','South Korea'], '泰国':['泰國','Thailand'], '德国':['德國','Germany'], '芬兰':['芬蘭','Finland'],
 '英国':['英國','United Kingdom'], '荷兰':['荷蘭','Netherlands'], '马来西亚':['馬來西亞','Malaysia'], '新加坡':['新加坡','Singapore'], '香港':['香港','Hong Kong'],
 '台湾':['台灣','Taiwan'], '法国':['法國','France'], '加拿大':['加拿大','Canada'], '澳大利亚':['澳洲','Australia'],
};
// 没有选过语言时跟随浏览器
const systemLang = () => { const l=(navigator.language||'').toLowerCase(); return /^zh-(tw|hk|mo|hant)/.test(l)?'tw':l.startsWith('zh')?'zh':'en' };
let lang;
const setLang = v => { lang=LANGS.some(l=>l[0]===v)?v:systemLang(); document.documentElement.lang=LANGS.find(l=>l[0]===lang)[2] };
// t('第 {0}/{1} 个节点', 1, 5)
const t = (s,...args) => (lang==='zh'?s:TEXT[s]?.[lang==='tw'?0:1]??s).replace(/\{(\d)\}/g,(m,i)=>args[i]??m);
