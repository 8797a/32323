// Region copy uses the same locale identifiers as the country picker.
const kExitRegionCatalogs = <String, Map<String, String>>{
  'en': {
    'region_title': "WD exit region",
    'region_intro':
        "Temporary servers help WD connect, then disconnect. Your routing rules stay in effect.",
    'region_transport':
        "Temporarily use one HTTP/3 CONNECT-IP connection. Your saved settings stay intact.",
    'region_dns': "Resolve through WD",
    'region_choose': "Choose a country or region",
    'region_helper': "Temporary server",
    'region_manual': "Choose server",
    'region_automatic':
        "Tries available built-in IPv6, Proton VPN and VPN Gate servers in parallel and uses the first connection that is ready. Up to 5 servers in 120 seconds.",
    'region_direct': "Connect directly to this server",
    'region_direct_warning':
        "The server can see your network address. Leave this off to connect through MASQUE.",
    'region_socks':
        "SOCKS5 requires UDP. Use localhost for a local proxy. SOCKS5 passwords are sent without encryption.",
    'region_changed': "Settings changed. Reopen this page and try again.",
    'region_no_nodes': "No servers are currently available for this region.",
    'region_failed': "Could not connect through the selected server.",
    'region_wrong_country':
        "No server led to a WD exit in the chosen country. The connection stopped.",
    'region_sources': "Server sources",
    'region_setup':
        "Set up Proton VPN or download the VPN Gate list to continue. Connecting to WD first can help with registration and downloads.",
    'region_get_gate': "Download server list",
    'region_unknown': "Region unknown",
    'region_observed': "Server region at setup",
    'region_mode': "Exit",
    'region_default_hint':
        "WD assigns an exit based on your network location. No temporary servers are used.",
    'region_home_default': "Default exit",
    'region_current': "Current exit",
    'region_via': "Connected through {source}",
    'region_recent': "Recent",
    'region_all': "All countries and regions",
    'region_none_now': "No servers available right now",
    'region_switch_connected':
        "Choosing reconnects right away. For a country, finding an exit takes up to 2 minutes and pauses WD traffic. If no server leads to that country, the connection stops.",
    'region_switch_idle': "Your choice is saved now and used when you connect.",
    'region_more': "More options",
    'region_locked':
        "Wait for the connection change to finish, or disconnect first.",
    'region_searching': "Finding an exit in {country}",
    'region_attempt': "Server {n} of {max}",
    'region_remaining': "{time} left",
    'region_badge_manual': "Manual",
    'region_clear_retry': "Use default exit and reconnect",
    'region_privacy':
        "Choosing a country may contact Proton VPN and volunteer VPN Gate servers at the same time, even when another source is used.",
    'region_direct_warp': "Direct to WD",
    'region_explain_title':
        "Direct to WD, exiting in the country you choose",
    'region_explain_summary':
        "Temporary servers only help set up the connection, then disconnect. They never carry your traffic.",
    'region_explain_more': "How it works",
    'region_step_setup':
        "A temporary server (built-in IPv6, Proton VPN or VPN Gate) opens the WD connection, so Cloudflare assigns an exit in that country.",
    'region_step_migrate':
        "The same WD connection then moves back to your network and talks to Cloudflare's official endpoint directly.",
    'region_step_release':
        "The temporary server is disconnected and WD starts carrying your traffic. WD then checks the exit country and reconnects through another server if it differs.",
    'region_vs_chain': "Compared with a chain proxy",
    'region_vs_speed':
        "Faster, with lower latency: no third-party server relays your traffic.",
    'region_vs_privacy':
        "More private: temporary servers are reached through WD by default, so they never see your real IP or your later traffic.",
    'region_vs_security':
        "Safer: your traffic leaves through WD, not through a third-party server.",
    'region_servers_count': "Temporary servers: {n}",
    'region_ipv6': "Built-in IPv6",
    'region_entry_hint': "Stays on WD and only changes the exit country",
    'region_mode_off': "Default",
    'region_mode_smart': "Country",
    'region_mode_manual': "Server",
    'region_mode_smart_hint':
        "Temporary servers open WD in the chosen country, then WD connects directly. If the exit is in another country, WD tries the next server and stops when none is left. Existing routing rules still apply.",
    'region_mode_manual_hint':
        "Advanced: always use one temporary server to open WD, without choosing a country. Only the server's location at setup is shown; the final WD exit may be elsewhere.",
  },
  'zh_CN': {
    'region_title': "WD 出口地区",
    'region_intro': "辅助节点只在建立 WD 连接时使用，连接迁移后即断开。原有分流规则继续生效。",
    'region_transport': "地区模式临时使用一条 HTTP/3 CONNECT-IP 连接，保留原设置。",
    'region_dns': "通过 WD 解析",
    'region_choose': "选择地区",
    'region_helper': "辅助节点",
    'region_manual': "手动指定",
    'region_automatic':
        "同时尝试可用的内置 IPv6、Proton VPN 和 VPN Gate 辅助节点，使用最先就绪的连接。每轮最多 5 个节点，最长 120 秒。",
    'region_direct': "直连此节点",
    'region_direct_warning': "直连时节点能看到本机网络地址。关闭此项可通过 MASQUE 连接。",
    'region_socks': "SOCKS5 需要支持 UDP。本机代理可填写 localhost。SOCKS5 密码以明文发送。",
    'region_changed': "设置已变化，请重新打开此页再试。",
    'region_no_nodes': "该地区当前没有可用的辅助节点。",
    'region_failed': "无法通过指定的辅助节点连接。",
    'region_wrong_country': "没有辅助节点能提供所选地区的 WD 出口，已停止连接。",
    'region_sources': "辅助节点来源",
    'region_setup':
        "请先设置 Proton VPN 或下载 VPN Gate 服务器列表，完成任一项即可继续。建议先连接普通 WD，方便注册和下载。",
    'region_get_gate': "下载服务器列表",
    'region_unknown': "地区未知",
    'region_observed': "辅助节点地区（建连时）",
    'region_mode': "出口",
    'region_default_hint': "WD 按你的网络位置分配出口，速度稳定。",
    'region_home_default': "自动优化",
    'region_current': "当前出口",
    'region_via': "经 {source} 建立",
    'region_recent': "最近使用",
    'region_all': "全部地区",
    'region_none_now': "暂无可用节点",
    'region_switch_connected':
        "选择后会立即重新连接。指定地区时，寻找出口最长约 2 分钟，期间暂停 WD 流量；没有节点能到达该地区时断开连接。",
    'region_switch_idle': "选择后立即保存，连接时使用。",
    'region_more': "更多选项",
    'region_locked': "请等待当前连接变化完成，或先断开连接。",
    'region_searching': "正在进行端到端加密",
    'region_attempt': "第 {n}/{max} 个节点",
    'region_remaining': "加密剩余 · 预估完成 {time}",
    'region_badge_manual': "手动",
    'region_clear_retry': "改用默认出口并重连",
    'region_privacy': "按地区选择时，可能同时联系 Proton VPN 和 VPN Gate 志愿者节点，即使最终使用的是其他来源。",
    'region_direct_warp': "直连 WD",
    'region_explain_title': "直连 WD，出口位于所选地区",
    'region_explain_summary': "辅助节点仅用于建立连接，随后断开，不转发你的流量。",
    'region_explain_more': "工作原理",
    'region_step_setup':
        "先借助辅助节点（内置 IPv6、Proton VPN 或 VPN Gate）建立 WD 连接，使 Cloudflare 分配该地区的出口。",
    'region_step_migrate': "随后同一条 WD 连接迁回你的网络，直连 Cloudflare 官方端点。",
    'region_step_release': '辅助节点断开，WD 开始承载流量。随后核验出口地区，不符时自动切换到其他辅助节点并重新连接。',
    'region_vs_chain': "与链式代理相比",
    'region_vs_speed': "更快、延迟更低：没有第三方节点转发你的流量。",
    'region_vs_privacy': "更私密：辅助节点默认经 WD 访问，看不到你的真实 IP，也接触不到之后的流量。",
    'region_vs_security': "更安全：流量从 WD 出口离开，而不是第三方节点。",
    'region_servers_count': "{n} 个 IP",
    'region_ipv6': "内置 IPv6",
    'region_entry_hint': "仍走 WD，只更换出口地区",
    'region_mode_off': "自动优化",
    'region_mode_smart': "按地区",
    'region_mode_manual': "指定节点",
    'region_mode_smart_hint':
        '借助辅助节点在所选地区建立 WD 连接，随后直连。出口不在所选地区时自动切换到下一个节点，全部不符则停止连接。现有分流规则继续生效。',
    'region_mode_manual_hint':
        "高级：固定用一个辅助节点建立 WD 连接，不指定地区。只显示建连时节点的实测地区，最终出口可能位于其他地区。",
  },
  'zh_TW': {
    'region_title': "WD 出口地區",
    'region_intro': "輔助節點只在建立 WD 連線時使用，連線遷移後即中斷。原有分流規則繼續生效。",
    'region_transport': "地區模式暫時使用一條 HTTP/3 CONNECT-IP 連線，保留原設定。",
    'region_dns': "透過 WD 解析",
    'region_choose': "選擇地區",
    'region_helper': "輔助節點",
    'region_manual': "手動指定",
    'region_automatic':
        "同時嘗試可用的內建 IPv6、Proton VPN 和 VPN Gate 輔助節點，使用最先就緒的連線。每輪最多 5 個節點，最長 120 秒。",
    'region_direct': "直接連線至此節點",
    'region_direct_warning': '直接連線時，節點能看到你的網路位址。關閉此選項可透過 MASQUE 連線。',
    'region_socks': "SOCKS5 需支援 UDP。本機代理可填寫 localhost。SOCKS5 密碼以明文傳送。",
    'region_changed': "設定已變更，請重新開啟此頁再試。",
    'region_no_nodes': "此地區目前沒有可用的輔助節點。",
    'region_failed': "無法透過指定的輔助節點連線。",
    'region_wrong_country': "沒有輔助節點能提供所選地區的 WD 出口，已停止連線。",
    'region_sources': "輔助節點來源",
    'region_setup':
        "請先設定 Proton VPN 或下載 VPN Gate 伺服器清單，完成其中一項即可繼續。建議先連線至一般 WD，方便註冊和下載。",
    'region_get_gate': "下載伺服器清單",
    'region_unknown': "地區不明",
    'region_observed': "輔助節點地區（連線時）",
    'region_mode': "出口",
    'region_default_hint': "WD 依你的網路位置分配出口，速度穩定。",
    'region_home_default': "自動最佳化",
    'region_current': "目前出口",
    'region_via': "經 {source} 建立",
    'region_recent': "最近使用",
    'region_all': "所有地區",
    'region_none_now': "目前沒有可用節點",
    'region_switch_connected':
        "選擇後會立即重新連線。指定地區時，尋找出口最長約 2 分鐘，期間暫停 WD 流量；沒有節點能到達該地區時中斷連線。",
    'region_switch_idle': "選擇後立即儲存，連線時使用。",
    'region_more': "更多選項",
    'region_locked': "請等待目前的連線變更完成，或先中斷連線。",
    'region_searching': "正在進行端到端加密",
    'region_attempt': "第 {n}/{max} 個節點",
    'region_remaining': "加密剩餘 · 預估完成 {time}",
    'region_badge_manual': "手動",
    'region_clear_retry': "改用預設出口並重新連線",
    'region_privacy': "按地區選擇時，可能同時聯絡 Proton VPN 和 VPN Gate 志願者節點，即使最後使用的是其他來源。",
    'region_direct_warp': "直連 WD",
    'region_explain_title': "直連 WD，出口位於所選地區",
    'region_explain_summary': "輔助節點僅用於建立連線，隨後中斷，不轉送你的流量。",
    'region_explain_more': "運作方式",
    'region_step_setup':
        "先透過輔助節點（內建 IPv6、Proton VPN 或 VPN Gate）建立 WD 連線，讓 Cloudflare 分配該地區的出口。",
    'region_step_migrate': "隨後同一條 WD 連線遷回你的網路，直連 Cloudflare 官方端點。",
    'region_step_release': '輔助節點中斷，WD 開始承載流量。隨後驗證出口地區，不符時自動切換到其他輔助節點並重新連線。',
    'region_vs_chain': "與鏈式代理相比",
    'region_vs_speed': "更快、延遲更低：沒有第三方節點轉送你的流量。",
    'region_vs_privacy': "更私密：輔助節點預設透過 WD 存取，看不到你的真實 IP，也接觸不到之後的流量。",
    'region_vs_security': "更安全：流量從 WD 出口離開，而不是第三方節點。",
    'region_servers_count': "{n} 個 IP",
    'region_ipv6': "內建 IPv6",
    'region_entry_hint': "仍走 WD，只更換出口地區",
    'region_mode_off': "自動最佳化",
    'region_mode_smart': "按地區",
    'region_mode_manual': "指定節點",
    'region_mode_smart_hint':
        '透過輔助節點在所選地區建立 WD 連線，隨後直連。出口不在所選地區時自動切換到下一個節點，全部不符則停止連線。現有分流規則繼續生效。',
    'region_mode_manual_hint':
        "進階：固定使用一個輔助節點建立 WD 連線，不指定地區。只顯示建立連線時節點的實測地區，最終出口可能位於其他地區。",
  },
  'zh_HK': {
    'region_title': "WD 出口地區",
    'region_intro': "輔助節點只在建立 WD 連線時使用，連線轉移後便會中斷。原有分流規則繼續生效。",
    'region_transport': "地區模式暫時使用一條 HTTP/3 CONNECT-IP 連線，保留原有設定。",
    'region_dns': "經 WD 解析",
    'region_choose': "選擇地區",
    'region_helper': "輔助節點",
    'region_manual': "手動指定",
    'region_automatic':
        "同時嘗試可用的內置 IPv6、Proton VPN 和 VPN Gate 輔助節點，使用最先就緒的連線。每輪最多 5 個節點，最長 120 秒。",
    'region_direct': "直接連接此節點",
    'region_direct_warning': '直接連線時節點可看到你的網絡地址。關閉此選項可經 MASQUE 連線。',
    'region_socks': "SOCKS5 須支援 UDP。本機代理可填寫 localhost。SOCKS5 密碼以明文傳送。",
    'region_changed': "設定已更改，請重新開啟此頁再試。",
    'region_no_nodes': "此地區暫時沒有可用的輔助節點。",
    'region_failed': "無法經指定的輔助節點連線。",
    'region_wrong_country': "沒有輔助節點能提供所選地區的 WD 出口，已停止連線。",
    'region_sources': "輔助節點來源",
    'region_setup':
        "請先設定 Proton VPN 或下載 VPN Gate 伺服器清單，完成其中一項即可繼續。建議先連接一般 WD，方便註冊及下載。",
    'region_get_gate': "下載伺服器清單",
    'region_unknown': "地區不明",
    'region_observed': "輔助節點地區（連線時）",
    'region_mode': "出口",
    'region_default_hint': "WD 按你的網絡位置分配出口，速度穩定。",
    'region_home_default': "自動優化",
    'region_current': "目前出口",
    'region_via': "經 {source} 建立",
    'region_recent': "最近使用",
    'region_all': "所有地區",
    'region_none_now': "暫時沒有可用節點",
    'region_switch_connected':
        "選擇後會立即重新連線。指定地區時，尋找出口最長約 2 分鐘，期間暫停 WD 流量；沒有節點能到達該地區時中斷連線。",
    'region_switch_idle': "選擇後立即儲存，連線時使用。",
    'region_more': "更多選項",
    'region_locked': "請等待目前的連線變更完成，或先中斷連線。",
    'region_searching': "正在進行端到端加密",
    'region_attempt': "第 {n}/{max} 個節點",
    'region_remaining': "加密剩餘 · 預估完成 {time}",
    'region_badge_manual': "手動",
    'region_clear_retry': "改用預設出口並重新連線",
    'region_privacy': "按地區選擇時，可能同時聯絡 Proton VPN 及 VPN Gate 義工節點，即使最後使用的是其他來源。",
    'region_direct_warp': "直連 WD",
    'region_explain_title': "直連 WD，出口位於所選地區",
    'region_explain_summary': "輔助節點僅用於建立連線，隨後中斷，不會轉送你的流量。",
    'region_explain_more': "運作方式",
    'region_step_setup':
        "先經輔助節點（內置 IPv6、Proton VPN 或 VPN Gate）建立 WD 連線，令 Cloudflare 分配該地區的出口。",
    'region_step_migrate': "隨後同一條 WD 連線轉回你的網絡，直連 Cloudflare 官方端點。",
    'region_step_release': '輔助節點中斷，WD 開始承載流量。隨後驗證出口地區，不符時自動切換到其他輔助節點並重新連線。',
    'region_vs_chain': "與鏈式代理相比",
    'region_vs_speed': "更快、延遲更低：沒有第三方節點轉送你的流量。",
    'region_vs_privacy': "更私密：輔助節點預設經 WD 連接，看不到你的真實 IP，亦接觸不到之後的流量。",
    'region_vs_security': "更安全：流量經 WD 出口離開，而非第三方節點。",
    'region_servers_count': "{n} 個 IP",
    'region_ipv6': "內置 IPv6",
    'region_entry_hint': "仍經 WD，只更換出口地區",
    'region_mode_off': "自動優化",
    'region_mode_smart': "按地區",
    'region_mode_manual': "指定節點",
    'region_mode_smart_hint':
        '經輔助節點在所選地區建立 WD 連線，隨後直連。出口不在所選地區時自動切換到下一個節點，全部不符則停止連線。現有分流規則繼續生效。',
    'region_mode_manual_hint':
        "進階：固定使用一個輔助節點建立 WD 連線，不指定地區。只顯示建立連線時節點的實測地區，最終出口可能位於其他地區。",
  },
  'ja': {
    'region_title': "WD の出口地域",
    'region_intro': "一時サーバーは WD 接続の確立後に切断されます。既存のルーティング規則は維持されます。",
    'region_transport': "一時的に HTTP/3 CONNECT-IP 接続を 1 本使用します。保存済みの設定は維持されます。",
    'region_dns': "WD 経由で名前解決",
    'region_choose': "国または地域を選択",
    'region_helper': "一時サーバー",
    'region_manual': "手動で選択",
    'region_automatic':
        "利用可能な内蔵 IPv6、Proton VPN、VPN Gate の一時サーバーを同時に試し、最初に準備できた接続を使います。120 秒以内に最大 5 台を試します。",
    'region_direct': "このサーバーに直接接続",
    'region_direct_warning':
        "直接接続するとサーバーにネットワークアドレスが伝わります。オフにすると MASQUE を経由します。",
    'region_socks':
        "SOCKS5 は UDP 対応が必要です。ローカルの場合は localhost を指定します。SOCKS5 のパスワードは平文で送信されます。",
    'region_changed': "設定が変わりました。ページを開き直してください。",
    'region_no_nodes': "この地域で現在利用できるサーバーはありません。",
    'region_failed': "指定のサーバー経由で接続できませんでした。",
    'region_wrong_country': "選んだ国の WD 出口に到達できるサーバーがないため、接続を停止しました。",
    'region_sources': "サーバーの提供元",
    'region_setup':
        "Proton VPN を設定するか、VPN Gate のサーバー一覧をダウンロードしてください。先に WD に接続すると登録やダウンロードが成功しやすくなります。",
    'region_get_gate': "サーバー一覧をダウンロード",
    'region_unknown': "地域不明",
    'region_observed': "接続時のサーバー地域",
    'region_mode': "出口",
    'region_default_hint': "WD がネットワークの場所に応じて出口を割り当てます。一時サーバーは使いません。",
    'region_home_default': "既定の出口",
    'region_current': "現在の出口",
    'region_via': "{source} 経由で接続",
    'region_recent': "最近使用",
    'region_all': "すべての国と地域",
    'region_none_now': "現在利用できるサーバーはありません",
    'region_switch_connected':
        "選ぶとすぐに再接続します。国を指定した場合、出口の検索に最大約 2 分かかり、その間 WD の通信は止まります。その国に出られるサーバーがない場合は接続を停止します。",
    'region_switch_idle': "選択はすぐに保存され、接続時に使われます。",
    'region_more': "その他のオプション",
    'region_locked': "接続の変更が終わるまで待つか、先に切断してください。",
    'region_searching': '{country}の出口を探しています',
    'region_attempt': "サーバー {n}/{max}",
    'region_remaining': "残り {time}",
    'region_badge_manual': "手動",
    'region_clear_retry': "既定の出口で再接続",
    'region_privacy':
        "国で指定すると、最終的に別の提供元が使われる場合でも、Proton VPN と VPN Gate のボランティアサーバーに同時に接続することがあります。",
    'region_direct_warp': "WD に直接接続",
    'region_explain_title': "WD に直接接続、出口は選んだ国に",
    'region_explain_summary': "一時サーバーは接続の確立を手伝うだけで、その後切断されます。通信を中継することはありません。",
    'region_explain_more': "仕組み",
    'region_step_setup':
        "一時サーバー（内蔵 IPv6、Proton VPN、VPN Gate）を経由して WD 接続を開き、Cloudflare にその国の出口を割り当てさせます。",
    'region_step_migrate':
        "続いて同じ WD 接続をお使いのネットワークに戻し、Cloudflare の公式エンドポイントへ直接接続します。",
    'region_step_release':
        "一時サーバーを切断し、WD が通信を開始します。その後に出口の国を確認し、異なる場合は別のサーバーで再接続します。",
    'region_vs_chain': "チェーンプロキシとの違い",
    'region_vs_speed': "高速・低遅延：第三者のサーバーが通信を中継しません。",
    'region_vs_privacy':
        "プライバシー：一時サーバーには既定で WD 経由で接続するため、実際の IP やその後の通信は見えません。",
    'region_vs_security': "安全性：通信は第三者のサーバーではなく WD から出ていきます。",
    'region_servers_count': "一時サーバー {n} 台",
    'region_ipv6': "内蔵 IPv6",
    'region_entry_hint': "WD のまま出口の国だけを変更",
    'region_mode_off': "既定",
    'region_mode_smart': "国で指定",
    'region_mode_manual': "サーバー指定",
    'region_mode_smart_hint':
        "一時サーバーを使って選んだ国で WD 接続を開き、その後は直接接続します。出口が別の国の場合は次のサーバーを試し、残りがなければ接続を停止します。既存のルーティング規則は維持されます。",
    'region_mode_manual_hint':
        "詳細設定：国を選ばず、特定の一時サーバーで WD 接続を開きます。表示されるのは接続時に確認したサーバーの地域のみで、最終的な出口は別の地域になる場合があります。",
  },
  'ko': {
    'region_title': "WD 출구 지역",
    'region_intro': "임시 서버는 WD 연결이 설정되면 해제됩니다. 기존 라우팅 규칙은 유지됩니다.",
    'region_transport': "HTTP/3 CONNECT-IP 연결 하나를 임시로 사용합니다. 저장된 설정은 유지됩니다.",
    'region_dns': "WD를 통해 확인",
    'region_choose': "국가 또는 지역 선택",
    'region_helper': "임시 서버",
    'region_manual': "수동 선택",
    'region_automatic':
        "사용 가능한 내장 IPv6, Proton VPN, VPN Gate 임시 서버를 동시에 시도하고 가장 먼저 준비된 연결을 사용합니다. 120초 이내에 최대 5개 서버를 시도합니다.",
    'region_direct': "이 서버에 직접 연결",
    'region_direct_warning': "직접 연결하면 서버에 네트워크 주소가 노출됩니다. 끄면 MASQUE를 사용합니다.",
    'region_socks':
        "SOCKS5는 UDP를 지원해야 합니다. 로컬 프록시는 localhost를 입력하세요. SOCKS5 암호는 평문으로 전송됩니다.",
    'region_changed': "설정이 변경되었습니다. 페이지를 다시 여세요.",
    'region_no_nodes': "현재 이 지역에 사용 가능한 서버가 없습니다.",
    'region_failed': "지정한 서버를 통해 연결할 수 없습니다.",
    'region_wrong_country': "선택한 국가의 WD 출구로 이어지는 서버가 없어 연결을 중지했습니다.",
    'region_sources': "서버 출처",
    'region_setup':
        "Proton VPN을 설정하거나 VPN Gate 서버 목록을 다운로드하세요. 먼저 WD에 연결하면 가입 및 다운로드에 도움이 됩니다.",
    'region_get_gate': "서버 목록 다운로드",
    'region_unknown': "지역 알 수 없음",
    'region_observed': "연결 시 서버 지역",
    'region_mode': "출구",
    'region_default_hint': "WD가 네트워크 위치에 따라 출구를 할당합니다. 임시 서버는 사용하지 않습니다.",
    'region_home_default': "기본 출구",
    'region_current': "현재 출구",
    'region_via': "연결 경로: {source}",
    'region_recent': "최근 사용",
    'region_all': "모든 국가 및 지역",
    'region_none_now': "현재 사용 가능한 서버 없음",
    'region_switch_connected':
        "선택하면 바로 다시 연결합니다. 국가를 지정하면 출구를 찾는 데 최대 약 2분이 걸리며 그동안 WD 트래픽이 멈춥니다. 해당 국가로 나가는 서버가 없으면 연결이 중지됩니다.",
    'region_switch_idle': "선택은 바로 저장되며 연결할 때 사용됩니다.",
    'region_more': "추가 옵션",
    'region_locked': "연결 변경이 끝날 때까지 기다리거나 먼저 연결을 끊으세요.",
    'region_searching': "{country} 출구 찾는 중",
    'region_attempt': "서버 {n}/{max}",
    'region_remaining': "{time} 남음",
    'region_badge_manual': "수동",
    'region_clear_retry': "기본 출구로 다시 연결",
    'region_privacy':
        "국가를 지정하면 최종적으로 다른 출처가 사용되더라도 Proton VPN과 VPN Gate 자원봉사 서버에 동시에 연결할 수 있습니다.",
    'region_direct_warp': "WD에 직접 연결",
    'region_explain_title': "WD에 직접 연결, 선택한 국가에서 출구",
    'region_explain_summary': "임시 서버는 연결 설정만 돕고 곧 끊어지며 트래픽을 중계하지 않습니다.",
    'region_explain_more': "작동 방식",
    'region_step_setup':
        "임시 서버(내장 IPv6, Proton VPN 또는 VPN Gate)를 통해 WD 연결을 열어 Cloudflare가 해당 국가의 출구를 할당하게 합니다.",
    'region_step_migrate':
        "이어서 같은 WD 연결을 내 네트워크로 옮겨 Cloudflare 공식 엔드포인트에 직접 연결합니다.",
    'region_step_release':
        "임시 서버를 끊고 WD가 트래픽을 전달하기 시작합니다. 그다음 출구 국가를 확인하고, 다르면 다른 서버로 다시 연결합니다.",
    'region_vs_chain': "체인 프록시와 비교",
    'region_vs_speed': "더 빠르고 지연이 낮음: 제3자 서버가 트래픽을 중계하지 않습니다.",
    'region_vs_privacy':
        "개인 정보 보호 강화: 임시 서버에는 기본적으로 WD를 통해 접속하므로 실제 IP와 이후 트래픽을 볼 수 없습니다.",
    'region_vs_security': "더 안전함: 트래픽이 제3자 서버가 아닌 WD에서 나갑니다.",
    'region_servers_count': "임시 서버 {n}개",
    'region_ipv6': "내장 IPv6",
    'region_entry_hint': "WD를 유지한 채 출구 국가만 변경",
    'region_mode_off': "기본",
    'region_mode_smart': "국가 지정",
    'region_mode_manual': "서버 지정",
    'region_mode_smart_hint':
        "임시 서버로 선택한 국가에서 WD 연결을 연 뒤 직접 연결합니다. 출구가 다른 국가이면 다음 서버를 시도하고, 남은 서버가 없으면 연결을 중지합니다. 기존 라우팅 규칙은 유지됩니다.",
    'region_mode_manual_hint':
        "고급: 국가를 지정하지 않고 특정 임시 서버 하나로 WD 연결을 엽니다. 연결 시 측정한 서버 위치만 표시되며 최종 출구는 다를 수 있습니다.",
  },
  'es': {
    'region_title': "Región de salida de WD",
    'region_intro':
        "Los servidores temporales se desconectan tras establecer la conexión WD. Se mantienen las reglas de enrutamiento.",
    'region_transport':
        "Se usa temporalmente una conexión HTTP/3 CONNECT-IP. Se conservan los ajustes guardados.",
    'region_dns': "Resolver a través de WD",
    'region_choose': "Elegir país o región",
    'region_helper': "Servidor temporal",
    'region_manual': "Elegir servidor",
    'region_automatic':
        "Prueba en paralelo los servidores IPv6 integrados, Proton VPN y VPN Gate disponibles y usa la primera conexión lista. Hasta 5 servidores en 120 segundos.",
    'region_direct': "Conectar directamente con este servidor",
    'region_direct_warning':
        "El servidor verá tu dirección de red. Desactiva esta opción para usar MASQUE.",
    'region_socks':
        "SOCKS5 requiere UDP. Usa localhost para el proxy local. Las contraseñas SOCKS5 se envían sin cifrar.",
    'region_changed': "Los ajustes cambiaron. Vuelve a abrir esta página.",
    'region_no_nodes': "No hay servidores disponibles en esta región.",
    'region_failed': "No se pudo conectar a través del servidor elegido.",
    'region_wrong_country':
        "Ningún servidor llevó a una salida de WD en el país elegido. Se detuvo la conexión.",
    'region_sources': "Fuentes de servidores",
    'region_setup':
        "Configura Proton VPN o descarga la lista de VPN Gate. Conectarte primero a WD puede facilitar el registro y la descarga.",
    'region_get_gate': "Descargar lista de servidores",
    'region_unknown': "Región desconocida",
    'region_observed': "Región del servidor al conectar",
    'region_mode': "Salida",
    'region_default_hint':
        "WD asigna una salida según la ubicación de tu red. No se usan servidores temporales.",
    'region_home_default': "Salida predeterminada",
    'region_current': "Salida actual",
    'region_via': "Conectado a través de {source}",
    'region_recent': "Recientes",
    'region_all': "Todos los países y regiones",
    'region_none_now': "No hay servidores disponibles ahora",
    'region_switch_connected':
        "Al elegir se vuelve a conectar de inmediato. Para un país, buscar una salida tarda hasta 2 minutos y pausa el tráfico de WD. Si ningún servidor lleva a ese país, la conexión se detiene.",
    'region_switch_idle': "Tu elección se guarda ahora y se usa al conectarte.",
    'region_more': "Más opciones",
    'region_locked':
        "Espera a que termine el cambio de conexión o desconéctate primero.",
    'region_searching': "Buscando una salida en {country}",
    'region_attempt': "Servidor {n} de {max}",
    'region_remaining': "Quedan {time}",
    'region_badge_manual': "Manual",
    'region_clear_retry': "Usar la salida predeterminada y reconectar",
    'region_privacy':
        "Al elegir un país, se puede contactar a la vez con Proton VPN y con servidores voluntarios de VPN Gate, aunque al final se use otra fuente.",
    'region_direct_warp': "Directo a WD",
    'region_explain_title':
        "Directo a WD, con salida en el país que elijas",
    'region_explain_summary':
        "Los servidores temporales solo ayudan a establecer la conexión y luego se desconectan. Nunca transportan tu tráfico.",
    'region_explain_more': "Cómo funciona",
    'region_step_setup':
        "Un servidor temporal (IPv6 integrado, Proton VPN o VPN Gate) abre la conexión WD para que Cloudflare asigne una salida en ese país.",
    'region_step_migrate':
        "Después, la misma conexión WD vuelve a tu red y se comunica directamente con el endpoint oficial de Cloudflare.",
    'region_step_release':
        "El servidor temporal se desconecta y WD empieza a llevar tu tráfico. Luego WD comprueba el país de salida y, si es otro, se vuelve a conectar con otro servidor.",
    'region_vs_chain': "Frente a un proxy en cadena",
    'region_vs_speed':
        "Más rápido y con menos latencia: ningún servidor de terceros retransmite tu tráfico.",
    'region_vs_privacy':
        "Más privado: a los servidores temporales se accede a través de WD de forma predeterminada, así que no ven tu IP real ni tu tráfico posterior.",
    'region_vs_security':
        "Más seguro: tu tráfico sale por WD, no por un servidor de terceros.",
    'region_servers_count': "Servidores temporales: {n}",
    'region_ipv6': "IPv6 integrado",
    'region_entry_hint': "Sigue en WD y solo cambia el país de salida",
    'region_mode_off': "Predeterminada",
    'region_mode_smart': "País",
    'region_mode_manual': "Servidor",
    'region_mode_smart_hint':
        "Unos servidores temporales abren WD en el país elegido y después WD se conecta directamente. Si la salida está en otro país, WD prueba el siguiente servidor y se detiene cuando no queda ninguno. Las reglas de enrutamiento existentes se mantienen.",
    'region_mode_manual_hint':
        "Avanzado: usa siempre un servidor temporal para abrir WD, sin elegir país. Solo se muestra la ubicación del servidor durante la conexión; la salida final de WD puede estar en otro lugar.",
  },
  'pt': {
    'region_title': "Região de saída do WD",
    'region_intro':
        "Os servidores temporários são desconectados após estabelecer a conexão WD. As regras de roteamento são mantidas.",
    'region_transport':
        "Usa temporariamente uma conexão HTTP/3 CONNECT-IP. As configurações salvas são mantidas.",
    'region_dns': "Resolver pelo WD",
    'region_choose': "Escolher país ou região",
    'region_helper': "Servidor temporário",
    'region_manual': "Escolher servidor",
    'region_automatic':
        "Testa em paralelo os servidores IPv6 integrados, Proton VPN e VPN Gate disponíveis e usa a primeira conexão pronta. Até 5 servidores em 120 segundos.",
    'region_direct': "Conectar diretamente a este servidor",
    'region_direct_warning':
        "O servidor verá seu endereço de rede. Desative para usar MASQUE.",
    'region_socks':
        "SOCKS5 requer UDP. Use localhost para o proxy local. As senhas SOCKS5 são enviadas sem criptografia.",
    'region_changed': "As configurações mudaram. Reabra esta página.",
    'region_no_nodes': "Não há servidores disponíveis nesta região.",
    'region_failed': "Não foi possível conectar pelo servidor escolhido.",
    'region_wrong_country':
        "Nenhum servidor levou a uma saída do WD no país escolhido. A conexão foi interrompida.",
    'region_sources': "Fontes de servidores",
    'region_setup':
        "Configure o Proton VPN ou baixe a lista do VPN Gate para continuar. Conectar-se primeiro ao WD pode facilitar o cadastro e o download.",
    'region_get_gate': "Baixar lista de servidores",
    'region_unknown': "Região desconhecida",
    'region_observed': "Região do servidor ao conectar",
    'region_mode': "Saída",
    'region_default_hint':
        "O WD atribui uma saída conforme a localização da sua rede. Nenhum servidor temporário é usado.",
    'region_home_default': "Saída padrão",
    'region_current': "Saída atual",
    'region_via': "Conectado por {source}",
    'region_recent': "Recentes",
    'region_all': "Todos os países e regiões",
    'region_none_now': "Nenhum servidor disponível agora",
    'region_switch_connected':
        "Ao escolher, a conexão é refeita na hora. Para um país, encontrar uma saída leva até 2 minutos e pausa o tráfego do WD. Se nenhum servidor levar a esse país, a conexão é encerrada.",
    'region_switch_idle':
        "Sua escolha é salva agora e usada quando você se conectar.",
    'region_more': "Mais opções",
    'region_locked':
        "Aguarde a mudança de conexão terminar ou desconecte primeiro.",
    'region_searching': 'Procurando uma saída: {country}',
    'region_attempt': "Servidor {n} de {max}",
    'region_remaining': "Restam {time}",
    'region_badge_manual': "Manual",
    'region_clear_retry': "Usar a saída padrão e reconectar",
    'region_privacy':
        "Ao escolher um país, o app pode contatar ao mesmo tempo o Proton VPN e servidores voluntários do VPN Gate, mesmo que outra fonte seja usada no fim.",
    'region_direct_warp': "Direto ao WD",
    'region_explain_title':
        "Direto ao WD, com saída no país escolhido",
    'region_explain_summary':
        "Os servidores temporários só ajudam a estabelecer a conexão e depois se desconectam. Nunca transportam seu tráfego.",
    'region_explain_more': "Como funciona",
    'region_step_setup':
        "Um servidor temporário (IPv6 integrado, Proton VPN ou VPN Gate) abre a conexão WD para que a Cloudflare atribua uma saída nesse país.",
    'region_step_migrate':
        "Em seguida, a mesma conexão WD volta para sua rede e fala diretamente com o endpoint oficial da Cloudflare.",
    'region_step_release':
        "O servidor temporário é desconectado e o WD começa a transportar seu tráfego. Depois o WD confere o país de saída e, se for outro, reconecta por outro servidor.",
    'region_vs_chain': "Comparado a um proxy em cadeia",
    'region_vs_speed':
        "Mais rápido e com menor latência: nenhum servidor de terceiros retransmite seu tráfego.",
    'region_vs_privacy':
        "Mais privado: os servidores temporários são acessados pelo WD por padrão, então não veem seu IP real nem seu tráfego posterior.",
    'region_vs_security':
        "Mais seguro: seu tráfego sai pelo WD, não por um servidor de terceiros.",
    'region_servers_count': "Servidores temporários: {n}",
    'region_ipv6': "IPv6 integrado",
    'region_entry_hint': "Continua no WD e só muda o país de saída",
    'region_mode_off': "Padrão",
    'region_mode_smart': "País",
    'region_mode_manual': "Servidor",
    'region_mode_smart_hint':
        "Servidores temporários abrem o WD no país escolhido e depois o WD se conecta diretamente. Se a saída for em outro país, o WD tenta o próximo servidor e para quando não houver mais nenhum. As regras de roteamento existentes continuam valendo.",
    'region_mode_manual_hint':
        "Avançado: sempre usa um servidor temporário para abrir o WD, sem escolher país. Só a localização do servidor na conexão é exibida; a saída final do WD pode estar em outro lugar.",
  },
  'fr': {
    'region_title': "Région de sortie WD",
    'region_intro':
        "Les serveurs temporaires se déconnectent une fois la connexion WD établie. Vos règles de routage restent actives.",
    'region_transport':
        "Une seule connexion HTTP/3 CONNECT-IP est utilisée temporairement. Les paramètres enregistrés sont conservés.",
    'region_dns': "Résolution via WD",
    'region_choose': "Choisir un pays ou une région",
    'region_helper': "Serveur temporaire",
    'region_manual': "Choisir un serveur",
    'region_automatic':
        "Essaie en parallèle les serveurs IPv6 intégrés, Proton VPN et VPN Gate disponibles et utilise la première connexion prête. Jusqu’à 5 serveurs en 120 secondes.",
    'region_direct': "Connexion directe à ce serveur",
    'region_direct_warning':
        "Le serveur verra votre adresse réseau. Désactivez cette option pour utiliser MASQUE.",
    'region_socks':
        "SOCKS5 nécessite UDP. Utilisez localhost pour un proxy local. Les mots de passe SOCKS5 sont envoyés en clair.",
    'region_changed': "Les paramètres ont changé. Rouvrez cette page.",
    'region_no_nodes': "Aucun serveur disponible dans cette région.",
    'region_failed': "Connexion impossible via le serveur choisi.",
    'region_wrong_country':
        "Aucun serveur n’a mené à une sortie WD dans le pays choisi. Connexion interrompue.",
    'region_sources': "Sources des serveurs",
    'region_setup':
        "Configurez Proton VPN ou téléchargez la liste VPN Gate pour continuer. Une connexion préalable à WD peut faciliter l’inscription et le téléchargement.",
    'region_get_gate': "Télécharger la liste des serveurs",
    'region_unknown': "Région inconnue",
    'region_observed': "Région du serveur à la connexion",
    'region_mode': "Sortie",
    'region_default_hint':
        "WD attribue une sortie selon l’emplacement de votre réseau. Aucun serveur temporaire n’est utilisé.",
    'region_home_default': "Sortie par défaut",
    'region_current': "Sortie actuelle",
    'region_via': "Connecté via {source}",
    'region_recent': "Récents",
    'region_all': "Tous les pays et régions",
    'region_none_now': "Aucun serveur disponible pour le moment",
    'region_switch_connected':
        "Choisir reconnecte immédiatement. Pour un pays, trouver une sortie prend jusqu’à 2 minutes et suspend le trafic WD. Si aucun serveur ne mène à ce pays, la connexion s’arrête.",
    'region_switch_idle':
        "Votre choix est enregistré maintenant et utilisé à la connexion.",
    'region_more': "Plus d’options",
    'region_locked':
        "Attendez la fin du changement de connexion ou déconnectez-vous d’abord.",
    'region_searching': "Recherche d’une sortie : {country}",
    'region_attempt': "Serveur {n} sur {max}",
    'region_remaining': "{time} restantes",
    'region_badge_manual': "Manuel",
    'region_clear_retry': "Utiliser la sortie par défaut et se reconnecter",
    'region_privacy':
        "Choisir un pays peut contacter simultanément Proton VPN et des serveurs bénévoles VPN Gate, même si une autre source est finalement utilisée.",
    'region_direct_warp': "Directement vers WD",
    'region_explain_title':
        "Directement vers WD, avec une sortie dans le pays choisi",
    'region_explain_summary':
        "Les serveurs temporaires aident seulement à établir la connexion, puis se déconnectent. Ils ne transportent jamais votre trafic.",
    'region_explain_more': "Fonctionnement",
    'region_step_setup':
        "Un serveur temporaire (IPv6 intégré, Proton VPN ou VPN Gate) ouvre la connexion WD pour que Cloudflare attribue une sortie dans ce pays.",
    'region_step_migrate':
        "La même connexion WD revient ensuite sur votre réseau et communique directement avec le point de terminaison officiel de Cloudflare.",
    'region_step_release':
        "Le serveur temporaire est déconnecté et WD commence à acheminer votre trafic. WD vérifie ensuite le pays de sortie et, s’il diffère, se reconnecte via un autre serveur.",
    'region_vs_chain': "Par rapport à un proxy en chaîne",
    'region_vs_speed':
        "Plus rapide, avec moins de latence : aucun serveur tiers ne relaie votre trafic.",
    'region_vs_privacy':
        "Plus privé : les serveurs temporaires sont joints via WD par défaut, ils ne voient donc ni votre IP réelle ni votre trafic ultérieur.",
    'region_vs_security':
        "Plus sûr : votre trafic sort par WD, pas par un serveur tiers.",
    'region_servers_count': "Serveurs temporaires : {n}",
    'region_ipv6': "IPv6 intégré",
    'region_entry_hint': "Reste sur WD et change seulement le pays de sortie",
    'region_mode_off': "Par défaut",
    'region_mode_smart': "Pays",
    'region_mode_manual': "Serveur",
    'region_mode_smart_hint':
        "Des serveurs temporaires ouvrent WD dans le pays choisi, puis WD se connecte directement. Si la sortie se trouve dans un autre pays, WD essaie le serveur suivant et s’arrête quand il n’en reste plus. Les règles de routage existantes restent appliquées.",
    'region_mode_manual_hint':
        "Avancé : utilise toujours un serveur temporaire pour ouvrir WD, sans choisir de pays. Seule la position du serveur à la connexion est affichée ; la sortie WD finale peut se trouver ailleurs.",
  },
  'nl': {
    'region_title': "WD-uitgangsregio",
    'region_intro':
        "De tijdelijke servers worden na het maken van de WD-verbinding losgekoppeld. Je routeringsregels blijven gelden.",
    'region_transport':
        "Tijdelijk wordt één HTTP/3 CONNECT-IP-verbinding gebruikt. Je opgeslagen instellingen blijven behouden.",
    'region_dns': "Omzetten via WD",
    'region_choose': "Kies land of regio",
    'region_helper': "Tijdelijke server",
    'region_manual': "Server kiezen",
    'region_automatic':
        "Probeert beschikbare ingebouwde IPv6-, Proton VPN- en VPN Gate-servers tegelijk en gebruikt de eerste verbinding die klaar is. Maximaal 5 servers in 120 seconden.",
    'region_direct': "Rechtstreeks verbinden met deze server",
    'region_direct_warning':
        "De server ziet je netwerkadres. Schakel dit uit om MASQUE te gebruiken.",
    'region_socks':
        "SOCKS5 vereist UDP. Gebruik localhost voor een lokale proxy. SOCKS5-wachtwoorden worden onversleuteld verzonden.",
    'region_changed':
        "De instellingen zijn gewijzigd. Open deze pagina opnieuw.",
    'region_no_nodes':
        "Er zijn momenteel geen servers beschikbaar in deze regio.",
    'region_failed': "Verbinding via de gekozen server is mislukt.",
    'region_wrong_country':
        "Geen enkele server leidde naar een WD-uitgang in het gekozen land. De verbinding is gestopt.",
    'region_sources': "Serverbronnen",
    'region_setup':
        "Stel Proton VPN in of download de serverlijst van VPN Gate. Maak eerst verbinding met WD om het registreren en downloaden te vergemakkelijken.",
    'region_get_gate': "Serverlijst downloaden",
    'region_unknown': "Regio onbekend",
    'region_observed': "Serverregio bij verbinding",
    'region_mode': "Uitgang",
    'region_default_hint':
        "WD wijst een uitgang toe op basis van de locatie van je netwerk. Er worden geen tijdelijke servers gebruikt.",
    'region_home_default': "Standaarduitgang",
    'region_current': "Huidige uitgang",
    'region_via': "Verbonden via {source}",
    'region_recent': "Recent",
    'region_all': "Alle landen en regio’s",
    'region_none_now': "Er zijn nu geen servers beschikbaar",
    'region_switch_connected':
        "Kiezen verbindt meteen opnieuw. Voor een land duurt het vinden van een uitgang tot 2 minuten en pauzeert het WD-verkeer. Als geen server naar dat land leidt, stopt de verbinding.",
    'region_switch_idle':
        "Je keuze wordt nu opgeslagen en gebruikt wanneer je verbinding maakt.",
    'region_more': "Meer opties",
    'region_locked':
        "Wacht tot de verbindingswijziging klaar is of verbreek eerst de verbinding.",
    'region_searching': "Uitgang zoeken in {country}",
    'region_attempt': "Server {n} van {max}",
    'region_remaining': "Nog {time}",
    'region_badge_manual': "Handmatig",
    'region_clear_retry': "Standaarduitgang gebruiken en opnieuw verbinden",
    'region_privacy':
        "Bij het kiezen van een land kunnen Proton VPN en vrijwillige VPN Gate-servers tegelijk worden benaderd, ook als uiteindelijk een andere bron wordt gebruikt.",
    'region_direct_warp': "Rechtstreeks naar WD",
    'region_explain_title':
        "Rechtstreeks naar WD, met een uitgang in het gekozen land",
    'region_explain_summary':
        "Tijdelijke servers helpen alleen de verbinding op te zetten en verbreken daarna. Ze vervoeren nooit je verkeer.",
    'region_explain_more': "Hoe het werkt",
    'region_step_setup':
        "Een tijdelijke server (ingebouwde IPv6, Proton VPN of VPN Gate) opent de WD-verbinding, zodat Cloudflare een uitgang in dat land toewijst.",
    'region_step_migrate':
        "Daarna gaat dezelfde WD-verbinding terug naar je netwerk en praat rechtstreeks met het officiële Cloudflare-eindpunt.",
    'region_step_release':
        "De tijdelijke server wordt verbroken en WD vervoert je verkeer. WD controleert daarna het uitgangsland en verbindt via een andere server als het afwijkt.",
    'region_vs_chain': "Vergeleken met een ketenproxy",
    'region_vs_speed':
        "Sneller, met minder vertraging: geen externe server stuurt je verkeer door.",
    'region_vs_privacy':
        "Privéër: tijdelijke servers worden standaard via WD bereikt, dus ze zien je echte IP en je latere verkeer niet.",
    'region_vs_security':
        "Veiliger: je verkeer gaat naar buiten via WD, niet via een externe server.",
    'region_servers_count': "Tijdelijke servers: {n}",
    'region_ipv6': "Ingebouwde IPv6",
    'region_entry_hint': "Blijft op WD en wijzigt alleen het uitgangsland",
    'region_mode_off': "Standaard",
    'region_mode_smart': "Land",
    'region_mode_manual': "Server",
    'region_mode_smart_hint':
        "Tijdelijke servers openen WD in het gekozen land, daarna verbindt WD rechtstreeks. Ligt de uitgang in een ander land, dan probeert WD de volgende server en stopt als er geen meer is. Bestaande routeringsregels blijven gelden.",
    'region_mode_manual_hint':
        "Geavanceerd: gebruikt altijd één tijdelijke server om WD te openen, zonder land te kiezen. Alleen de locatie van de server bij het verbinden wordt getoond; de uiteindelijke WD-uitgang kan elders liggen.",
  },
  'tr': {
    'region_title': "WD çıkış bölgesi",
    'region_intro':
        "WD bağlantısı kurulunca geçici sunucuların bağlantısı kesilir. Mevcut yönlendirme kuralları korunur.",
    'region_transport':
        "Geçici olarak tek bir HTTP/3 CONNECT-IP bağlantısı kullanılır. Kayıtlı ayarlar korunur.",
    'region_dns': "WD üzerinden çözümle",
    'region_choose': "Ülke veya bölge seçin",
    'region_helper': "Geçici sunucu",
    'region_manual': "Sunucu seç",
    'region_automatic':
        "Kullanılabilir yerleşik IPv6, Proton VPN ve VPN Gate sunucularını aynı anda dener ve ilk hazır olan bağlantıyı kullanır. 120 saniyede en fazla 5 sunucu.",
    'region_direct': "Bu sunucuya doğrudan bağlan",
    'region_direct_warning':
        "Sunucu ağ adresinizi görebilir. MASQUE kullanmak için kapatın.",
    'region_socks':
        "SOCKS5 için UDP gerekir. Yerel vekil için localhost kullanın. SOCKS5 parolaları şifrelenmeden gönderilir.",
    'region_changed': "Ayarlar değişti. Bu sayfayı yeniden açın.",
    'region_no_nodes': "Bu bölgede şu anda kullanılabilir sunucu yok.",
    'region_failed': "Seçilen sunucu üzerinden bağlanılamadı.",
    'region_wrong_country':
        "Hiçbir sunucu seçilen ülkede bir WD çıkışı sağlamadı. Bağlantı durduruldu.",
    'region_sources': "Sunucu kaynakları",
    'region_setup':
        "Devam etmek için Proton VPN’i ayarlayın veya VPN Gate sunucu listesini indirin. Önce WD’a bağlanmak kaydı ve indirmeyi kolaylaştırabilir.",
    'region_get_gate': "Sunucu listesini indir",
    'region_unknown': "Bölge bilinmiyor",
    'region_observed': "Bağlantı anındaki sunucu bölgesi",
    'region_mode': "Çıkış",
    'region_default_hint':
        "WD, ağınızın konumuna göre bir çıkış atar. Geçici sunucu kullanılmaz.",
    'region_home_default': "Varsayılan çıkış",
    'region_current': "Geçerli çıkış",
    'region_via': "{source} üzerinden bağlandı",
    'region_recent': "Son kullanılanlar",
    'region_all': "Tüm ülkeler ve bölgeler",
    'region_none_now': "Şu anda kullanılabilir sunucu yok",
    'region_switch_connected':
        'Seçim yapınca hemen yeniden bağlanılır. Bir ülke için çıkış bulmak 2 dakikaya kadar sürer ve bu sırada WD trafiği durur. O ülkeye çıkan sunucu yoksa bağlantı kesilir.',
    'region_switch_idle':
        "Seçiminiz hemen kaydedilir ve bağlandığınızda kullanılır.",
    'region_more': "Diğer seçenekler",
    'region_locked':
        "Bağlantı değişikliğinin bitmesini bekleyin veya önce bağlantıyı kesin.",
    'region_searching': "{country} için çıkış aranıyor",
    'region_attempt': "Sunucu {n}/{max}",
    'region_remaining': "{time} kaldı",
    'region_badge_manual': "Elle",
    'region_clear_retry': "Varsayılan çıkışla yeniden bağlan",
    'region_privacy':
        "Ülke seçildiğinde, sonunda başka bir kaynak kullanılsa bile Proton VPN ve gönüllü VPN Gate sunucularıyla aynı anda iletişim kurulabilir.",
    'region_direct_warp': "Doğrudan WD'a",
    'region_explain_title':
        "Doğrudan WD'a, çıkış seçtiğiniz ülkede",
    'region_explain_summary':
        "Geçici sunucular yalnızca bağlantının kurulmasına yardım eder, ardından bağlantıyı keser. Trafiğinizi asla taşımaz.",
    'region_explain_more': "Nasıl çalışır",
    'region_step_setup':
        "Geçici bir sunucu (yerleşik IPv6, Proton VPN veya VPN Gate) WD bağlantısını açar; böylece Cloudflare o ülkede bir çıkış atar.",
    'region_step_migrate':
        "Ardından aynı WD bağlantısı ağınıza geri taşınır ve Cloudflare'ın resmi uç noktasıyla doğrudan konuşur.",
    'region_step_release':
        "Geçici sunucunun bağlantısı kesilir ve WD trafiğinizi taşımaya başlar. WD sonra çıkış ülkesini denetler, farklıysa başka bir sunucuyla yeniden bağlanır.",
    'region_vs_chain': "Zincir proxy ile karşılaştırıldığında",
    'region_vs_speed':
        "Daha hızlı ve daha düşük gecikme: Trafiğinizi hiçbir üçüncü taraf sunucu aktarmaz.",
    'region_vs_privacy':
        "Daha gizli: Geçici sunuculara varsayılan olarak WD üzerinden ulaşılır, bu yüzden gerçek IP'nizi ve sonraki trafiğinizi göremezler.",
    'region_vs_security':
        "Daha güvenli: Trafiğiniz üçüncü taraf bir sunucudan değil, WD'tan çıkar.",
    'region_servers_count': "Geçici sunucu: {n}",
    'region_ipv6': "Yerleşik IPv6",
    'region_entry_hint': "WD'ta kalır, yalnızca çıkış ülkesini değiştirir",
    'region_mode_off': "Varsayılan",
    'region_mode_smart': "Ülke",
    'region_mode_manual': "Sunucu",
    'region_mode_smart_hint':
        "Geçici sunucular WD'ı seçilen ülkede açar, ardından WD doğrudan bağlanır. Çıkış başka bir ülkedeyse WD sıradaki sunucuyu dener, sunucu kalmazsa durur. Mevcut yönlendirme kuralları geçerli kalır.",
    'region_mode_manual_hint':
        "Gelişmiş: Ülke seçmeden WD'ı açmak için her zaman tek bir geçici sunucu kullanır. Yalnızca bağlantı sırasındaki sunucu konumu gösterilir; son WD çıkışı başka yerde olabilir.",
  },
  'ru': {
    'region_title': "Регион выхода WD",
    'region_intro':
        "Временные серверы отключаются после установки соединения WD. Правила маршрутизации сохраняются.",
    'region_transport':
        "Временно используется одно соединение HTTP/3 CONNECT-IP. Сохранённые настройки не меняются.",
    'region_dns': "Разрешать через WD",
    'region_choose': "Выберите страну или регион",
    'region_helper': "Временный сервер",
    'region_manual': "Выбрать сервер",
    'region_automatic':
        "Параллельно пробует доступные встроенные IPv6, серверы Proton VPN и VPN Gate и использует первое готовое подключение. До 5 серверов за 120 секунд.",
    'region_direct': "Подключаться к серверу напрямую",
    'region_direct_warning':
        "Сервер будет видеть ваш сетевой адрес. Отключите для подключения через MASQUE.",
    'region_socks':
        "Для SOCKS5 нужен UDP. Для локального прокси укажите localhost. Пароли SOCKS5 передаются без шифрования.",
    'region_changed': "Настройки изменились. Откройте страницу заново.",
    'region_no_nodes': "В этом регионе сейчас нет доступных серверов.",
    'region_failed': "Не удалось подключиться через выбранный сервер.",
    'region_wrong_country':
        "Ни один сервер не дал выход WD в выбранной стране. Подключение остановлено.",
    'region_sources': "Источники серверов",
    'region_setup':
        "Настройте Proton VPN или загрузите список VPN Gate. Если сначала подключиться к WD, регистрация и загрузка могут пройти проще.",
    'region_get_gate': "Загрузить список серверов",
    'region_unknown': "Регион неизвестен",
    'region_observed': "Регион сервера при подключении",
    'region_mode': "Выход",
    'region_default_hint':
        "WD назначает выход по расположению вашей сети. Временные серверы не используются.",
    'region_home_default': "Выход по умолчанию",
    'region_current': "Текущий выход",
    'region_via': "Подключено через {source}",
    'region_recent': "Недавние",
    'region_all': "Все страны и регионы",
    'region_none_now': "Сейчас нет доступных серверов",
    'region_switch_connected':
        'После выбора сразу выполняется переподключение. Для страны поиск выхода занимает до 2 минут, трафик WD на это время приостанавливается. Если ни один сервер не выводит в эту страну, подключение останавливается.',
    'region_switch_idle':
        "Выбор сохраняется сразу и используется при подключении.",
    'region_more': "Другие параметры",
    'region_locked':
        "Дождитесь завершения изменения подключения или сначала отключитесь.",
    'region_searching': "Поиск выхода: {country}",
    'region_attempt': "Сервер {n} из {max}",
    'region_remaining': "Осталось {time}",
    'region_badge_manual': "Вручную",
    'region_clear_retry': "Выход по умолчанию и переподключение",
    'region_privacy':
        "При выборе страны приложение может одновременно связываться с Proton VPN и волонтёрскими серверами VPN Gate, даже если в итоге используется другой источник.",
    'region_direct_warp': "Напрямую к WD",
    'region_explain_title':
        "Напрямую к WD, с выходом в выбранной стране",
    'region_explain_summary':
        "Временные серверы только помогают установить подключение и затем отключаются. Они никогда не передают ваш трафик.",
    'region_explain_more': "Как это работает",
    'region_step_setup':
        "Временный сервер (встроенный IPv6, Proton VPN или VPN Gate) открывает подключение WD, чтобы Cloudflare назначил выход в этой стране.",
    'region_step_migrate':
        'Затем то же подключение WD возвращается в вашу сеть и работает напрямую с официальной конечной точкой Cloudflare.',
    'region_step_release':
        "Временный сервер отключается, и трафик идёт через WD. После этого WD проверяет страну выхода и, если она другая, переподключается через следующий сервер.",
    'region_vs_chain': "По сравнению с цепным прокси",
    'region_vs_speed':
        "Быстрее и с меньшей задержкой: никакой сторонний сервер не пересылает ваш трафик.",
    'region_vs_privacy':
        "Приватнее: к временным серверам по умолчанию подключаются через WD, поэтому они не видят ваш настоящий IP и дальнейший трафик.",
    'region_vs_security':
        "Безопаснее: трафик выходит через WD, а не через сторонний сервер.",
    'region_servers_count': "Временных серверов: {n}",
    'region_ipv6': "Встроенный IPv6",
    'region_entry_hint': "Остаётся в WD и меняет только страну выхода",
    'region_mode_off': "По умолчанию",
    'region_mode_smart': "Страна",
    'region_mode_manual': "Сервер",
    'region_mode_smart_hint':
        "Временные серверы открывают WD в выбранной стране, затем WD подключается напрямую. Если выход в другой стране, WD пробует следующий сервер и останавливается, когда серверов не осталось. Действующие правила маршрутизации сохраняются.",
    'region_mode_manual_hint':
        "Расширенно: всегда использует один временный сервер для открытия WD, без выбора страны. Показывается только местоположение сервера при подключении; итоговый выход WD может быть в другом месте.",
  },
  'de': {
    'region_title': "WD-Ausgangsregion",
    'region_intro':
        "Die temporären Server werden nach dem Aufbau der WD-Verbindung getrennt. Deine Routingregeln bleiben aktiv.",
    'region_transport':
        "Vorübergehend wird eine einzelne HTTP/3 CONNECT-IP-Verbindung verwendet. Gespeicherte Einstellungen bleiben erhalten.",
    'region_dns': "Über WD auflösen",
    'region_choose': "Land oder Region wählen",
    'region_helper': "Temporärer Server",
    'region_manual': "Server wählen",
    'region_automatic':
        "Testet verfügbare integrierte IPv6-, Proton-VPN- und VPN-Gate-Server parallel und nutzt die erste bereite Verbindung. Bis zu 5 Server in 120 Sekunden.",
    'region_direct': "Direkt mit diesem Server verbinden",
    'region_direct_warning':
        'Der Server sieht deine Netzwerkadresse. Für MASQUE deaktivieren.',
    'region_socks':
        "SOCKS5 benötigt UDP. Für lokale Proxys localhost angeben. SOCKS5-Passwörter werden unverschlüsselt gesendet.",
    'region_changed':
        'Die Einstellungen wurden geändert. Öffne die Seite erneut.',
    'region_no_nodes': "Derzeit sind in dieser Region keine Server verfügbar.",
    'region_failed': "Verbindung über den gewählten Server fehlgeschlagen.",
    'region_wrong_country':
        "Kein Server führte zu einem WD-Ausgang im gewählten Land. Die Verbindung wurde beendet.",
    'region_sources': "Serverquellen",
    'region_setup':
        "Richte Proton VPN ein oder lade die Serverliste von VPN Gate herunter. Eine vorherige Verbindung mit WD kann die Registrierung und den Download erleichtern.",
    'region_get_gate': "Serverliste herunterladen",
    'region_unknown': "Region unbekannt",
    'region_observed': "Serverregion beim Verbindungsaufbau",
    'region_mode': "Ausgang",
    'region_default_hint':
        "WD weist einen Ausgang anhand des Standorts deines Netzwerks zu. Es werden keine temporären Server verwendet.",
    'region_home_default': "Standardausgang",
    'region_current': "Aktueller Ausgang",
    'region_via': "Verbunden über {source}",
    'region_recent': "Zuletzt verwendet",
    'region_all': "Alle Länder und Regionen",
    'region_none_now': "Derzeit keine Server verfügbar",
    'region_switch_connected':
        'Nach der Auswahl wird sofort neu verbunden. Für ein Land dauert die Suche nach einem Ausgang bis zu 2 Minuten, währenddessen pausiert der WD-Verkehr. Führt kein Server in dieses Land, endet die Verbindung.',
    'region_switch_idle':
        "Deine Auswahl wird sofort gespeichert und beim Verbinden verwendet.",
    'region_more': "Weitere Optionen",
    'region_locked':
        "Warte, bis die Verbindungsänderung abgeschlossen ist, oder trenne zuerst die Verbindung.",
    'region_searching': 'Suche nach Ausgang: {country}',
    'region_attempt': "Server {n} von {max}",
    'region_remaining': "Noch {time}",
    'region_badge_manual': "Manuell",
    'region_clear_retry': "Standardausgang verwenden und neu verbinden",
    'region_privacy':
        "Bei der Länderwahl können Proton VPN und ehrenamtliche VPN-Gate-Server gleichzeitig kontaktiert werden, auch wenn am Ende eine andere Quelle genutzt wird.",
    'region_direct_warp': "Direkt zu WD",
    'region_explain_title':
        "Direkt zu WD, mit Ausgang im gewählten Land",
    'region_explain_summary':
        "Temporäre Server helfen nur beim Verbindungsaufbau und trennen sich dann. Sie transportieren nie deinen Datenverkehr.",
    'region_explain_more': "So funktioniert es",
    'region_step_setup':
        "Ein temporärer Server (integriertes IPv6, Proton VPN oder VPN Gate) öffnet die WD-Verbindung, damit Cloudflare einen Ausgang in diesem Land zuweist.",
    'region_step_migrate':
        "Danach wechselt dieselbe WD-Verbindung zurück in dein Netzwerk und spricht direkt mit dem offiziellen Cloudflare-Endpunkt.",
    'region_step_release':
        "Der temporäre Server wird getrennt und WD überträgt deinen Datenverkehr. Danach prüft WD das Ausgangsland und verbindet sich bei einer Abweichung über einen anderen Server neu.",
    'region_vs_chain': "Im Vergleich zum Kettenproxy",
    'region_vs_speed':
        "Schneller, mit geringerer Latenz: Kein Drittanbieter-Server leitet deinen Datenverkehr weiter.",
    'region_vs_privacy':
        "Privater: Temporäre Server werden standardmäßig über WD erreicht und sehen weder deine echte IP noch deinen späteren Datenverkehr.",
    'region_vs_security':
        "Sicherer: Dein Datenverkehr verlässt das Netz über WD, nicht über einen Drittanbieter-Server.",
    'region_servers_count': "Temporäre Server: {n}",
    'region_ipv6': "Integriertes IPv6",
    'region_entry_hint': "Bleibt bei WD und ändert nur das Ausgangsland",
    'region_mode_off': "Standard",
    'region_mode_smart': "Land",
    'region_mode_manual': "Server",
    'region_mode_smart_hint':
        "Temporäre Server öffnen WD im gewählten Land, danach verbindet sich WD direkt. Liegt der Ausgang in einem anderen Land, versucht WD den nächsten Server und stoppt, wenn keiner übrig ist. Bestehende Routing-Regeln gelten weiter.",
    'region_mode_manual_hint':
        "Erweitert: Öffnet WD immer über einen bestimmten temporären Server, ohne Land. Angezeigt wird nur der Standort des Servers beim Verbindungsaufbau; der endgültige WD-Ausgang kann woanders liegen.",
  },
  'fa': {
    'region_title': "منطقه خروجی WD",
    'region_intro':
        "پس از برقراری اتصال WD، سرورهای موقت قطع می‌شوند. قوانین مسیریابی شما همچنان فعال هستند.",
    'region_transport':
        "موقتاً از یک اتصال HTTP/3 CONNECT-IP استفاده می‌شود. تنظیمات ذخیره‌شده حفظ می‌شوند.",
    'region_dns': "ترجمه نام از طریق WD",
    'region_choose': "کشور یا منطقه را انتخاب کنید",
    'region_helper': "سرور موقت",
    'region_manual': "انتخاب سرور",
    'region_automatic':
        "سرورهای موجود IPv6 داخلی، Proton VPN و VPN Gate را هم‌زمان امتحان می‌کند و از نخستین اتصال آماده استفاده می‌کند. حداکثر ۵ سرور در ۱۲۰ ثانیه.",
    'region_direct': "اتصال مستقیم به این سرور",
    'region_direct_warning':
        "سرور نشانی شبکه شما را می‌بیند. برای استفاده از MASQUE این گزینه را خاموش کنید.",
    'region_socks':
        'SOCKS5 به UDP نیاز دارد. برای پروکسی محلی از localhost استفاده کنید. گذرواژه SOCKS5 بدون رمزگذاری فرستاده می‌شود.',
    'region_changed': "تنظیمات تغییر کرد. صفحه را دوباره باز کنید.",
    'region_no_nodes': "در حال حاضر سروری در این منطقه در دسترس نیست.",
    'region_failed': "اتصال از طریق سرور انتخابی انجام نشد.",
    'region_wrong_country':
        "هیچ سروری به خروجی WD در کشور انتخابی نرسید. اتصال متوقف شد.",
    'region_sources': "منابع سرور",
    'region_setup':
        "برای ادامه، Proton VPN را راه‌اندازی کنید یا فهرست سرورهای VPN Gate را بگیرید. اتصال اولیه به WD می‌تواند ثبت‌نام و دریافت فهرست را آسان‌تر کند.",
    'region_get_gate': "دریافت فهرست سرورها",
    'region_unknown': "منطقه نامشخص",
    'region_observed': "منطقهٔ سرور هنگام اتصال",
    'region_mode': "خروجی",
    'region_default_hint':
        "WD بر اساس مکان شبکه شما خروجی اختصاص می‌دهد. از سرور موقت استفاده نمی‌شود.",
    'region_home_default': "خروجی پیش‌فرض",
    'region_current': "خروجی فعلی",
    'region_via': "متصل از طریق {source}",
    'region_recent': "اخیر",
    'region_all': "همه کشورها و مناطق",
    'region_none_now': "اکنون سروری در دسترس نیست",
    'region_switch_connected':
        'با انتخاب، بی‌درنگ دوباره متصل می‌شود. برای یک کشور، یافتن خروجی تا ۲ دقیقه طول می‌کشد و ترافیک WD در این مدت متوقف است. اگر هیچ سروری به آن کشور نرسد، اتصال متوقف می‌شود.',
    'region_switch_idle':
        "انتخاب شما همین حالا ذخیره می‌شود و هنگام اتصال به کار می‌رود.",
    'region_more': "گزینه‌های بیشتر",
    'region_locked':
        "صبر کنید تا تغییر اتصال تمام شود یا ابتدا اتصال را قطع کنید.",
    'region_searching': "در حال یافتن خروجی در {country}",
    'region_attempt': "سرور {n} از {max}",
    'region_remaining': "{time} باقی مانده",
    'region_badge_manual': "دستی",
    'region_clear_retry': "استفاده از خروجی پیش‌فرض و اتصال دوباره",
    'region_privacy':
        "با انتخاب کشور، ممکن است هم‌زمان با Proton VPN و سرورهای داوطلب VPN Gate تماس گرفته شود، حتی اگر در نهایت منبع دیگری استفاده شود.",
    'region_direct_warp': "اتصال مستقیم به WD",
    'region_explain_title':
        "اتصال مستقیم به WD، با خروجی در کشور انتخابی",
    'region_explain_summary':
        "سرورهای موقت فقط به برقراری اتصال کمک می‌کنند و سپس قطع می‌شوند. آن‌ها هرگز ترافیک شما را منتقل نمی‌کنند.",
    'region_explain_more': "نحوه کار",
    'region_step_setup':
        "یک سرور موقت (IPv6 داخلی، Proton VPN یا VPN Gate) اتصال WD را باز می‌کند تا Cloudflare خروجی آن کشور را اختصاص دهد.",
    'region_step_migrate':
        "سپس همان اتصال WD به شبکه شما برمی‌گردد و مستقیم با نقطه پایانی رسمی Cloudflare کار می‌کند.",
    'region_step_release':
        "سرور موقت قطع می‌شود و WD انتقال ترافیک شما را آغاز می‌کند. سپس WD کشور خروجی را بررسی می‌کند و اگر متفاوت باشد با سرور دیگری دوباره متصل می‌شود.",
    'region_vs_chain': "در مقایسه با پروکسی زنجیره‌ای",
    'region_vs_speed':
        "سریع‌تر با تأخیر کمتر: هیچ سرور شخص ثالثی ترافیک شما را جابه‌جا نمی‌کند.",
    'region_vs_privacy':
        "خصوصی‌تر: سرورهای موقت به‌طور پیش‌فرض از طریق WD در دسترس قرار می‌گیرند، پس IP واقعی و ترافیک بعدی شما را نمی‌بینند.",
    'region_vs_security':
        "امن‌تر: ترافیک شما از WD خارج می‌شود، نه از یک سرور شخص ثالث.",
    'region_servers_count': "سرورهای موقت: {n}",
    'region_ipv6': "IPv6 داخلی",
    'region_entry_hint': "روی WD می‌ماند و فقط کشور خروجی را تغییر می‌دهد",
    'region_mode_off': "پیش‌فرض",
    'region_mode_smart': "کشور",
    'region_mode_manual': "سرور",
    'region_mode_smart_hint':
        "سرورهای موقت، WD را در کشور انتخابی باز می‌کنند و سپس WD مستقیم متصل می‌شود. اگر خروجی در کشور دیگری باشد، WD سرور بعدی را امتحان می‌کند و اگر سروری نماند متوقف می‌شود. قوانین مسیریابی فعلی همچنان اعمال می‌شوند.",
    'region_mode_manual_hint':
        "پیشرفته: بدون انتخاب کشور، همیشه از یک سرور موقت برای باز کردن WD استفاده می‌کند. فقط مکان سرور در زمان اتصال نمایش داده می‌شود؛ خروجی نهایی WD ممکن است جای دیگری باشد.",
  },
  'ar': {
    'region_title': "منطقة خروج WD",
    'region_intro':
        "ينقطع الاتصال بالخوادم المؤقتة بعد إنشاء اتصال WD. تظل قواعد التوجيه الحالية سارية.",
    'region_transport':
        "يُستخدم اتصال HTTP/3 CONNECT-IP واحد مؤقتًا مع الاحتفاظ بالإعدادات المحفوظة.",
    'region_dns': "حل الأسماء عبر WD",
    'region_choose': "اختر بلدًا أو منطقة",
    'region_helper': "خادم مؤقت",
    'region_manual': "اختيار خادم",
    'region_automatic':
        "يجرّب بالتوازي خوادم IPv6 المدمجة وProton VPN وVPN Gate المتاحة، ويستخدم أول اتصال جاهز. حتى 5 خوادم خلال 120 ثانية.",
    'region_direct': "اتصال مباشر بهذا الخادم",
    'region_direct_warning':
        "سيرى الخادم عنوان شبكتك. عطّل الخيار لاستخدام MASQUE.",
    'region_socks':
        "يتطلب SOCKS5 بروتوكول UDP. استخدم localhost للوكيل المحلي. تُرسل كلمات مرور SOCKS5 دون تشفير.",
    'region_changed': "تغيّرت الإعدادات. افتح الصفحة مجددًا.",
    'region_no_nodes': "لا توجد خوادم متاحة حاليًا في هذه المنطقة.",
    'region_failed': "تعذر الاتصال عبر الخادم المحدد.",
    'region_wrong_country':
        'لم يصل أي خادم إلى مخرج WD في البلد المختار. توقف الاتصال.',
    'region_sources': "مصادر الخوادم",
    'region_setup':
        "أعدّ Proton VPN أو نزّل قائمة خوادم VPN Gate للمتابعة. قد يساعد الاتصال أولًا بشبكة WD في التسجيل والتنزيل.",
    'region_get_gate': "تنزيل قائمة الخوادم",
    'region_unknown': "المنطقة غير معروفة",
    'region_observed': "منطقة الخادم عند الاتصال",
    'region_mode': 'المخرج',
    'region_default_hint':
        "يخصص WD مخرجًا حسب موقع شبكتك. لا تُستخدم خوادم مؤقتة.",
    'region_home_default': "المخرج الافتراضي",
    'region_current': "المخرج الحالي",
    'region_via': "متصل عبر {source}",
    'region_recent': "الأخيرة",
    'region_all': 'كل البلدان والمناطق',
    'region_none_now': "لا توجد خوادم متاحة الآن",
    'region_switch_connected':
        'يُعاد الاتصال فور الاختيار. عند اختيار بلد، يستغرق العثور على مخرج حتى دقيقتين مع إيقاف حركة WD مؤقتًا. إذا لم يصل أي خادم إلى ذلك البلد، يتوقف الاتصال.',
    'region_switch_idle': "يُحفظ اختيارك الآن ويُستخدم عند الاتصال.",
    'region_more': "خيارات إضافية",
    'region_locked': "انتظر حتى ينتهي تغيير الاتصال أو افصل الاتصال أولًا.",
    'region_searching': "جارٍ البحث عن مخرج في {country}",
    'region_attempt': "الخادم {n} من {max}",
    'region_remaining': "متبقٍ {time}",
    'region_badge_manual': "يدوي",
    'region_clear_retry': "استخدام المخرج الافتراضي وإعادة الاتصال",
    'region_privacy':
        'عند اختيار بلد، قد يتم الاتصال بخوادم Proton VPN وخوادم VPN Gate التطوعية في الوقت نفسه، حتى لو استُخدم مصدر آخر في النهاية.',
    'region_direct_warp': "اتصال مباشر بـ WD",
    'region_explain_title':
        'اتصال مباشر بـ WD، مع مخرج في البلد الذي تختاره',
    'region_explain_summary':
        "تساعد الخوادم المؤقتة فقط في إنشاء الاتصال ثم تنقطع، ولا تنقل حركة مرورك أبدًا.",
    'region_explain_more': "طريقة العمل",
    'region_step_setup':
        'يفتح خادم مؤقت (IPv6 المدمج أو Proton VPN أو VPN Gate) اتصال WD لكي تخصص Cloudflare مخرجًا في ذلك البلد.',
    'region_step_migrate':
        "بعد ذلك يعود اتصال WD نفسه إلى شبكتك ويتواصل مباشرة مع نقطة النهاية الرسمية لـ Cloudflare.",
    'region_step_release':
        'يُفصل الخادم المؤقت ويبدأ WD نقل حركة مرورك. ثم يتحقق WD من بلد المخرج، وإن اختلف يعيد الاتصال عبر خادم آخر.',
    'region_vs_chain': "مقارنةً بالوكيل المتسلسل",
    'region_vs_speed':
        "أسرع وبزمن انتقال أقل: لا يعيد أي خادم تابع لجهة خارجية توجيه حركة مرورك.",
    'region_vs_privacy':
        "خصوصية أكبر: يُوصَل إلى الخوادم المؤقتة عبر WD افتراضيًا، فلا ترى عنوان IP الحقيقي ولا حركة مرورك اللاحقة.",
    'region_vs_security':
        "أمان أكبر: تخرج حركة مرورك عبر WD وليس عبر خادم جهة خارجية.",
    'region_servers_count': "الخوادم المؤقتة: {n}",
    'region_ipv6': "IPv6 المدمج",
    'region_entry_hint': 'يبقى على WD ويغيّر بلد المخرج فقط',
    'region_mode_off': "افتراضي",
    'region_mode_smart': 'بلد',
    'region_mode_manual': "خادم",
    'region_mode_smart_hint':
        'تفتح خوادم مؤقتة اتصال WD في البلد المختار، ثم يتصل WD مباشرة. إذا كان المخرج في بلد آخر، يجرّب WD الخادم التالي ويتوقف عند نفاد الخوادم. تبقى قواعد التوجيه الحالية سارية.',
    'region_mode_manual_hint':
        'متقدم: يستخدم دائمًا خادمًا مؤقتًا واحدًا لفتح WD دون اختيار بلد. يُعرض موقع الخادم عند الاتصال فقط، وقد يكون مخرج WD النهائي في مكان آخر.',
  },
  'id': {
    'region_title': "Wilayah keluar WD",
    'region_intro':
        "Server sementara diputus setelah koneksi WD terbentuk. Aturan perutean yang ada tetap berlaku.",
    'region_transport':
        "Gunakan sementara satu koneksi HTTP/3 CONNECT-IP. Setelan tersimpan tetap sama.",
    'region_dns': "Resolusi melalui WD",
    'region_choose': "Pilih negara atau wilayah",
    'region_helper': "Server sementara",
    'region_manual': "Pilih server",
    'region_automatic':
        "Mencoba server IPv6 bawaan, Proton VPN, dan VPN Gate yang tersedia secara paralel, lalu memakai koneksi pertama yang siap. Hingga 5 server dalam 120 detik.",
    'region_direct': "Hubungkan langsung ke server ini",
    'region_direct_warning':
        "Server dapat melihat alamat jaringan Anda. Nonaktifkan untuk menggunakan MASQUE.",
    'region_socks':
        "SOCKS5 memerlukan UDP. Gunakan localhost untuk proksi lokal. Kata sandi SOCKS5 dikirim tanpa enkripsi.",
    'region_changed': "Setelan berubah. Buka kembali halaman ini.",
    'region_no_nodes':
        "Saat ini tidak ada server yang tersedia di wilayah ini.",
    'region_failed': "Tidak dapat terhubung melalui server pilihan.",
    'region_wrong_country':
        'Tidak ada server yang mengarah ke pintu keluar WD di negara pilihan. Koneksi dihentikan.',
    'region_sources': "Sumber server",
    'region_setup':
        "Siapkan Proton VPN atau unduh daftar server VPN Gate. Menghubungkan WD terlebih dahulu dapat mempermudah pendaftaran dan pengunduhan.",
    'region_get_gate': "Unduh daftar server",
    'region_unknown': "Wilayah tidak diketahui",
    'region_observed': "Wilayah server saat terhubung",
    'region_mode': 'Pintu keluar',
    'region_default_hint':
        'WD menetapkan pintu keluar berdasarkan lokasi jaringan Anda. Server sementara tidak digunakan.',
    'region_home_default': 'Pintu keluar default',
    'region_current': 'Pintu keluar saat ini',
    'region_via': "Terhubung melalui {source}",
    'region_recent': "Terbaru",
    'region_all': "Semua negara dan wilayah",
    'region_none_now': "Tidak ada server yang tersedia saat ini",
    'region_switch_connected':
        'Memilih akan langsung menyambung ulang. Untuk negara, mencari pintu keluar memerlukan hingga 2 menit dan menjeda lalu lintas WD. Jika tidak ada server yang mengarah ke negara itu, koneksi dihentikan.',
    'region_switch_idle':
        "Pilihan Anda langsung disimpan dan dipakai saat Anda terhubung.",
    'region_more': "Opsi lainnya",
    'region_locked':
        "Tunggu hingga perubahan koneksi selesai, atau putuskan koneksi terlebih dahulu.",
    'region_searching': 'Mencari pintu keluar di {country}',
    'region_attempt': "Server {n} dari {max}",
    'region_remaining': "Sisa {time}",
    'region_badge_manual': "Manual",
    'region_clear_retry': 'Gunakan pintu keluar default dan sambungkan ulang',
    'region_privacy':
        "Saat memilih negara, aplikasi dapat menghubungi Proton VPN dan server sukarelawan VPN Gate secara bersamaan, meskipun sumber lain yang akhirnya dipakai.",
    'region_direct_warp': "Langsung ke WD",
    'region_explain_title':
        'Langsung ke WD, dengan pintu keluar di negara pilihan',
    'region_explain_summary':
        "Server sementara hanya membantu membuat koneksi, lalu terputus. Server ini tidak pernah membawa lalu lintas Anda.",
    'region_explain_more': "Cara kerja",
    'region_step_setup':
        'Server sementara (IPv6 bawaan, Proton VPN, atau VPN Gate) membuka koneksi WD agar Cloudflare memberikan pintu keluar di negara itu.',
    'region_step_migrate':
        "Koneksi WD yang sama lalu kembali ke jaringan Anda dan berkomunikasi langsung dengan endpoint resmi Cloudflare.",
    'region_step_release':
        'Server sementara diputus dan WD mulai membawa lalu lintas Anda. WD lalu memeriksa negara pintu keluar dan menyambung ulang melalui server lain jika berbeda.',
    'region_vs_chain': "Dibandingkan proksi berantai",
    'region_vs_speed':
        "Lebih cepat dengan latensi lebih rendah: tidak ada server pihak ketiga yang meneruskan lalu lintas Anda.",
    'region_vs_privacy':
        "Lebih privat: server sementara diakses melalui WD secara default, sehingga tidak melihat IP asli maupun lalu lintas Anda berikutnya.",
    'region_vs_security':
        "Lebih aman: lalu lintas Anda keluar melalui WD, bukan melalui server pihak ketiga.",
    'region_servers_count': "Server sementara: {n}",
    'region_ipv6': "IPv6 bawaan",
    'region_entry_hint':
        'Tetap di WD dan hanya mengganti negara pintu keluar',
    'region_mode_off': "Default",
    'region_mode_smart': "Negara",
    'region_mode_manual': "Server",
    'region_mode_smart_hint':
        'Server sementara membuka WD di negara pilihan, lalu WD terhubung langsung. Jika pintu keluar berada di negara lain, WD mencoba server berikutnya dan berhenti jika tidak ada lagi. Aturan perutean yang ada tetap berlaku.',
    'region_mode_manual_hint':
        'Lanjutan: selalu memakai satu server sementara untuk membuka WD, tanpa memilih negara. Hanya lokasi server saat terhubung yang ditampilkan; pintu keluar WD akhir bisa berada di tempat lain.',
  },
  'it': {
    'region_title': "Area di uscita WD",
    'region_intro':
        "I server temporanei si disconnettono una volta stabilita la connessione WD. Le regole di instradamento restano attive.",
    'region_transport':
        "Viene usata temporaneamente una sola connessione HTTP/3 CONNECT-IP. Le impostazioni salvate restano invariate.",
    'region_dns': "Risolvi tramite WD",
    'region_choose': "Scegli Paese o area",
    'region_helper': "Server temporaneo",
    'region_manual': "Scegli server",
    'region_automatic':
        "Prova in parallelo i server IPv6 integrati, Proton VPN e VPN Gate disponibili e usa la prima connessione pronta. Fino a 5 server in 120 secondi.",
    'region_direct': "Connessione diretta al server",
    'region_direct_warning':
        "Il server vedrà il tuo indirizzo di rete. Disattiva per usare MASQUE.",
    'region_socks':
        "SOCKS5 richiede UDP. Per un proxy locale usa localhost. Le password SOCKS5 vengono inviate in chiaro.",
    'region_changed': "Le impostazioni sono cambiate. Riapri questa pagina.",
    'region_no_nodes':
        "Nessun server attualmente disponibile in questa regione.",
    'region_failed': "Connessione tramite il server scelto non riuscita.",
    'region_wrong_country':
        "Nessun server ha portato a un’uscita WD nel paese scelto. Connessione interrotta.",
    'region_sources': "Origini dei server",
    'region_setup':
        "Configura Proton VPN o scarica l’elenco dei server VPN Gate per continuare. Connettersi prima a WD può facilitare la registrazione e il download.",
    'region_get_gate': "Scarica elenco server",
    'region_unknown': "Regione sconosciuta",
    'region_observed': "Regione del server alla connessione",
    'region_mode': "Uscita",
    'region_default_hint':
        "WD assegna un’uscita in base alla posizione della tua rete. Non si usano server temporanei.",
    'region_home_default': "Uscita predefinita",
    'region_current': "Uscita attuale",
    'region_via': "Connesso tramite {source}",
    'region_recent': "Recenti",
    'region_all': "Tutti i paesi e le regioni",
    'region_none_now': "Nessun server disponibile al momento",
    'region_switch_connected':
        "La scelta riconnette subito. Per un paese, trovare un’uscita richiede fino a 2 minuti e mette in pausa il traffico WD. Se nessun server porta a quel paese, la connessione si interrompe.",
    'region_switch_idle':
        "La scelta viene salvata subito e usata quando ti connetti.",
    'region_more': "Altre opzioni",
    'region_locked':
        "Attendi il completamento della modifica della connessione oppure disconnettiti prima.",
    'region_searching': 'Ricerca di un’uscita: {country}',
    'region_attempt': "Server {n} di {max}",
    'region_remaining': "Rimangono {time}",
    'region_badge_manual': "Manuale",
    'region_clear_retry': "Usa l’uscita predefinita e riconnetti",
    'region_privacy':
        "Scegliendo un paese, si possono contattare contemporaneamente Proton VPN e server volontari di VPN Gate, anche se alla fine viene usata un’altra fonte.",
    'region_direct_warp': "Direttamente a WD",
    'region_explain_title':
        "Direttamente a WD, con uscita nel paese scelto",
    'region_explain_summary':
        "I server temporanei aiutano solo a stabilire la connessione e poi si disconnettono. Non trasportano mai il tuo traffico.",
    'region_explain_more': "Come funziona",
    'region_step_setup':
        "Un server temporaneo (IPv6 integrato, Proton VPN o VPN Gate) apre la connessione WD, così Cloudflare assegna un’uscita in quel paese.",
    'region_step_migrate':
        "La stessa connessione WD torna poi sulla tua rete e comunica direttamente con l’endpoint ufficiale di Cloudflare.",
    'region_step_release':
        "Il server temporaneo viene disconnesso e WD inizia a trasportare il tuo traffico. WD controlla poi il paese di uscita e, se è diverso, si riconnette tramite un altro server.",
    'region_vs_chain': "Rispetto a un proxy a catena",
    'region_vs_speed':
        "Più veloce e con latenza minore: nessun server di terze parti inoltra il tuo traffico.",
    'region_vs_privacy':
        "Più privato: ai server temporanei si accede tramite WD per impostazione predefinita, quindi non vedono il tuo IP reale né il traffico successivo.",
    'region_vs_security':
        "Più sicuro: il tuo traffico esce tramite WD, non tramite un server di terze parti.",
    'region_servers_count': "Server temporanei: {n}",
    'region_ipv6': "IPv6 integrato",
    'region_entry_hint': "Resta su WD e cambia solo il paese di uscita",
    'region_mode_off': "Predefinita",
    'region_mode_smart': "Paese",
    'region_mode_manual': "Server",
    'region_mode_smart_hint':
        "Server temporanei aprono WD nel paese scelto, poi WD si connette direttamente. Se l’uscita è in un altro paese, WD prova il server successivo e si ferma quando non ne restano. Le regole di instradamento esistenti restano valide.",
    'region_mode_manual_hint':
        "Avanzato: usa sempre un server temporaneo per aprire WD, senza scegliere un paese. Viene mostrata solo la posizione del server durante la connessione; l’uscita WD finale può trovarsi altrove.",
  },
  'pl': {
    'region_title': "Region wyjścia WD",
    'region_intro':
        "Po nawiązaniu połączenia WD serwery tymczasowe są odłączane. Reguły routingu pozostają aktywne.",
    'region_transport':
        "Tymczasowo używane jest jedno połączenie HTTP/3 CONNECT-IP. Zapisane ustawienia pozostają bez zmian.",
    'region_dns': "Rozwiązuj przez WD",
    'region_choose': "Wybierz kraj lub region",
    'region_helper': "Serwer tymczasowy",
    'region_manual': "Wybierz serwer",
    'region_automatic':
        "Równolegle próbuje dostępnych wbudowanych serwerów IPv6, Proton VPN i VPN Gate i używa pierwszego gotowego połączenia. Do 5 serwerów w 120 sekund.",
    'region_direct': "Połącz z serwerem bezpośrednio",
    'region_direct_warning':
        "Serwer zobaczy Twój adres sieciowy. Wyłącz, aby używać MASQUE.",
    'region_socks':
        "SOCKS5 wymaga UDP. Dla lokalnego proxy wpisz localhost. Hasła SOCKS5 są przesyłane bez szyfrowania.",
    'region_changed': "Ustawienia uległy zmianie. Otwórz stronę ponownie.",
    'region_no_nodes': "Obecnie w tym regionie nie ma dostępnych serwerów.",
    'region_failed': "Połączenie przez wybrany serwer nie powiodło się.",
    'region_wrong_country':
        "Żaden serwer nie prowadził do wyjścia WD w wybranym kraju. Połączenie przerwano.",
    'region_sources': "Źródła serwerów",
    'region_setup':
        "Skonfiguruj Proton VPN lub pobierz listę serwerów VPN Gate. Wcześniejsze połączenie z WD może ułatwić rejestrację i pobieranie.",
    'region_get_gate': "Pobierz listę serwerów",
    'region_unknown': "Nieznany region",
    'region_observed': "Region serwera podczas łączenia",
    'region_mode': "Wyjście",
    'region_default_hint':
        "WD przydziela wyjście na podstawie lokalizacji Twojej sieci. Serwery tymczasowe nie są używane.",
    'region_home_default': "Domyślne wyjście",
    'region_current': "Bieżące wyjście",
    'region_via': "Połączono przez {source}",
    'region_recent': "Ostatnie",
    'region_all': "Wszystkie kraje i regiony",
    'region_none_now': "Obecnie brak dostępnych serwerów",
    'region_switch_connected':
        'Po wybraniu połączenie zostanie od razu wznowione. Dla kraju znalezienie wyjścia trwa do 2 minut, a ruch WD jest w tym czasie wstrzymany. Jeśli żaden serwer nie prowadzi do tego kraju, połączenie zostaje przerwane.',
    'region_switch_idle':
        "Wybór zostaje zapisany od razu i użyty przy łączeniu.",
    'region_more': "Więcej opcji",
    'region_locked':
        "Poczekaj na zakończenie zmiany połączenia albo najpierw się rozłącz.",
    'region_searching': "Szukanie wyjścia: {country}",
    'region_attempt': "Serwer {n} z {max}",
    'region_remaining': "Zostało {time}",
    'region_badge_manual': "Ręcznie",
    'region_clear_retry': "Użyj domyślnego wyjścia i połącz ponownie",
    'region_privacy':
        "Przy wyborze kraju aplikacja może jednocześnie łączyć się z Proton VPN i wolontariackimi serwerami VPN Gate, nawet jeśli ostatecznie zostanie użyte inne źródło.",
    'region_direct_warp': "Bezpośrednio do WD",
    'region_explain_title':
        "Bezpośrednio do WD, z wyjściem w wybranym kraju",
    'region_explain_summary':
        "Serwery tymczasowe tylko pomagają nawiązać połączenie, a potem się rozłączają. Nigdy nie przenoszą Twojego ruchu.",
    'region_explain_more': "Jak to działa",
    'region_step_setup':
        "Serwer tymczasowy (wbudowane IPv6, Proton VPN lub VPN Gate) otwiera połączenie WD, aby Cloudflare przydzielił wyjście w tym kraju.",
    'region_step_migrate':
        "Następnie to samo połączenie WD wraca do Twojej sieci i komunikuje się bezpośrednio z oficjalnym punktem końcowym Cloudflare.",
    'region_step_release':
        "Serwer tymczasowy zostaje rozłączony, a WD zaczyna przenosić Twój ruch. Potem WD sprawdza kraj wyjścia i jeśli jest inny, łączy się ponownie przez kolejny serwer.",
    'region_vs_chain': "W porównaniu z proxy łańcuchowym",
    'region_vs_speed':
        "Szybciej i z mniejszym opóźnieniem: żaden zewnętrzny serwer nie przekazuje Twojego ruchu.",
    'region_vs_privacy':
        "Bardziej prywatnie: z serwerami tymczasowymi domyślnie łączysz się przez WD, więc nie widzą Twojego prawdziwego IP ani późniejszego ruchu.",
    'region_vs_security':
        "Bezpieczniej: Twój ruch wychodzi przez WD, a nie przez zewnętrzny serwer.",
    'region_servers_count': "Serwery tymczasowe: {n}",
    'region_ipv6': "Wbudowane IPv6",
    'region_entry_hint': "Pozostaje w WD i zmienia tylko kraj wyjścia",
    'region_mode_off': "Domyślne",
    'region_mode_smart': "Kraj",
    'region_mode_manual': "Serwer",
    'region_mode_smart_hint':
        "Serwery tymczasowe otwierają WD w wybranym kraju, potem WD łączy się bezpośrednio. Jeśli wyjście jest w innym kraju, WD próbuje następnego serwera i kończy, gdy żaden nie zostanie. Istniejące reguły routingu nadal obowiązują.",
    'region_mode_manual_hint':
        "Zaawansowane: zawsze używa jednego serwera tymczasowego do otwarcia WD, bez wyboru kraju. Widać tylko lokalizację serwera przy łączeniu; końcowe wyjście WD może być gdzie indziej.",
  },
  'th': {
    'region_title': 'ภูมิภาคทางออกของ WD',
    'region_intro':
        "ระบบจะตัดการเชื่อมต่อเซิร์ฟเวอร์ชั่วคราวเมื่อเชื่อมต่อ WD สำเร็จ กฎการกำหนดเส้นทางเดิมยังมีผล",
    'region_transport':
        "ใช้การเชื่อมต่อ HTTP/3 CONNECT-IP หนึ่งรายการชั่วคราว โดยคงการตั้งค่าที่บันทึกไว้",
    'region_dns': "แปลงชื่อผ่าน WD",
    'region_choose': "เลือกประเทศหรือภูมิภาค",
    'region_helper': "เซิร์ฟเวอร์ชั่วคราว",
    'region_manual': "เลือกเซิร์ฟเวอร์",
    'region_automatic':
        "ลองเซิร์ฟเวอร์ IPv6 ในตัว, Proton VPN และ VPN Gate ที่ใช้ได้พร้อมกัน แล้วใช้การเชื่อมต่อแรกที่พร้อม สูงสุด 5 เซิร์ฟเวอร์ภายใน 120 วินาที",
    'region_direct': "เชื่อมต่อเซิร์ฟเวอร์นี้โดยตรง",
    'region_direct_warning':
        "เซิร์ฟเวอร์จะเห็นที่อยู่เครือข่ายของคุณ ปิดตัวเลือกนี้เพื่อใช้ MASQUE",
    'region_socks':
        "SOCKS5 ต้องรองรับ UDP ใช้ localhost สำหรับพร็อกซีในเครื่อง รหัสผ่าน SOCKS5 จะถูกส่งโดยไม่เข้ารหัส",
    'region_changed': "การตั้งค่าเปลี่ยนไป โปรดเปิดหน้านี้อีกครั้ง",
    'region_no_nodes': "ไม่มีเซิร์ฟเวอร์ที่ใช้ได้ในภูมิภาคนี้ในขณะนี้",
    'region_failed': "เชื่อมต่อผ่านเซิร์ฟเวอร์ที่เลือกไม่ได้",
    'region_wrong_country':
        'ไม่มีเซิร์ฟเวอร์ที่ให้ทางออก WD ในประเทศที่เลือก จึงหยุดการเชื่อมต่อ',
    'region_sources': "แหล่งเซิร์ฟเวอร์",
    'region_setup':
        "ตั้งค่า Proton VPN หรือดาวน์โหลดรายชื่อเซิร์ฟเวอร์ VPN Gate เพื่อดำเนินการต่อ การเชื่อมต่อ WD ก่อนอาจช่วยให้ลงทะเบียนและดาวน์โหลดได้ง่ายขึ้น",
    'region_get_gate': "ดาวน์โหลดรายชื่อเซิร์ฟเวอร์",
    'region_unknown': "ไม่ทราบภูมิภาค",
    'region_observed': "ภูมิภาคของเซิร์ฟเวอร์ขณะเชื่อมต่อ",
    'region_mode': 'ทางออก',
    'region_default_hint':
        'WD กำหนดทางออกตามตำแหน่งเครือข่ายของคุณ ไม่ใช้เซิร์ฟเวอร์ชั่วคราว',
    'region_home_default': 'ทางออกเริ่มต้น',
    'region_current': 'ทางออกปัจจุบัน',
    'region_via': "เชื่อมต่อผ่าน {source}",
    'region_recent': "ล่าสุด",
    'region_all': "ทุกประเทศและภูมิภาค",
    'region_none_now': "ขณะนี้ไม่มีเซิร์ฟเวอร์ที่ใช้ได้",
    'region_switch_connected':
        'การเลือกจะเชื่อมต่อใหม่ทันที สำหรับประเทศ การค้นหาทางออกใช้เวลาสูงสุด 2 นาที และระหว่างนั้นข้อมูล WD จะหยุดชั่วคราว หากไม่มีเซิร์ฟเวอร์ที่ออกไปยังประเทศนั้น การเชื่อมต่อจะหยุด',
    'region_switch_idle': "บันทึกตัวเลือกทันทีและใช้เมื่อคุณเชื่อมต่อ",
    'region_more': "ตัวเลือกเพิ่มเติม",
    'region_locked':
        "โปรดรอให้การเปลี่ยนการเชื่อมต่อเสร็จสิ้น หรือยกเลิกการเชื่อมต่อก่อน",
    'region_searching': 'กำลังค้นหาทางออกใน {country}',
    'region_attempt': "เซิร์ฟเวอร์ {n}/{max}",
    'region_remaining': "เหลือ {time}",
    'region_badge_manual': "ด้วยตนเอง",
    'region_clear_retry': 'ใช้ทางออกเริ่มต้นแล้วเชื่อมต่อใหม่',
    'region_privacy':
        "เมื่อเลือกประเทศ แอปอาจติดต่อ Proton VPN และเซิร์ฟเวอร์อาสาสมัครของ VPN Gate พร้อมกัน แม้สุดท้ายจะใช้แหล่งอื่น",
    'region_direct_warp': "เชื่อมต่อ WD โดยตรง",
    'region_explain_title':
        'เชื่อมต่อ WD โดยตรง พร้อมทางออกในประเทศที่เลือก',
    'region_explain_summary':
        "เซิร์ฟเวอร์ชั่วคราวช่วยแค่ตั้งค่าการเชื่อมต่อแล้วตัดการเชื่อมต่อ และไม่เคยรับส่งข้อมูลของคุณ",
    'region_explain_more': "วิธีการทำงาน",
    'region_step_setup':
        'เซิร์ฟเวอร์ชั่วคราว (IPv6 ในตัว, Proton VPN หรือ VPN Gate) เปิดการเชื่อมต่อ WD เพื่อให้ Cloudflare กำหนดทางออกในประเทศนั้น',
    'region_step_migrate':
        "จากนั้นการเชื่อมต่อ WD เดิมจะย้ายกลับมายังเครือข่ายของคุณและเชื่อมต่อกับปลายทางทางการของ Cloudflare โดยตรง",
    'region_step_release':
        'เซิร์ฟเวอร์ชั่วคราวจะถูกตัด และ WD เริ่มส่งข้อมูลของคุณ จากนั้น WD จะตรวจสอบประเทศทางออก และเชื่อมต่อใหม่ผ่านเซิร์ฟเวอร์อื่นหากไม่ตรง',
    'region_vs_chain': "เมื่อเทียบกับพร็อกซีแบบลูกโซ่",
    'region_vs_speed':
        "เร็วกว่าและหน่วงน้อยกว่า: ไม่มีเซิร์ฟเวอร์บุคคลที่สามส่งต่อข้อมูลของคุณ",
    'region_vs_privacy':
        "เป็นส่วนตัวกว่า: เข้าถึงเซิร์ฟเวอร์ชั่วคราวผ่าน WD เป็นค่าเริ่มต้น จึงไม่เห็น IP จริงและข้อมูลภายหลังของคุณ",
    'region_vs_security':
        "ปลอดภัยกว่า: ข้อมูลของคุณออกทาง WD ไม่ใช่เซิร์ฟเวอร์บุคคลที่สาม",
    'region_servers_count': "เซิร์ฟเวอร์ชั่วคราว: {n}",
    'region_ipv6': "IPv6 ในตัว",
    'region_entry_hint': 'ยังคงใช้ WD และเปลี่ยนเฉพาะประเทศทางออก',
    'region_mode_off': "ค่าเริ่มต้น",
    'region_mode_smart': "ประเทศ",
    'region_mode_manual': "เซิร์ฟเวอร์",
    'region_mode_smart_hint':
        'เซิร์ฟเวอร์ชั่วคราวจะเปิด WD ในประเทศที่เลือก แล้ว WD จะเชื่อมต่อโดยตรง หากทางออกอยู่ในประเทศอื่น WD จะลองเซิร์ฟเวอร์ถัดไป และหยุดเมื่อไม่เหลือเซิร์ฟเวอร์ กฎการกำหนดเส้นทางเดิมยังมีผล',
    'region_mode_manual_hint':
        'ขั้นสูง: ใช้เซิร์ฟเวอร์ชั่วคราวเครื่องเดียวเปิด WD เสมอโดยไม่เลือกประเทศ แสดงเฉพาะตำแหน่งเซิร์ฟเวอร์ขณะเชื่อมต่อ ทางออก WD สุดท้ายอาจอยู่ที่อื่น',
  },
  'uk': {
    'region_title': "Регіон виходу WD",
    'region_intro':
        "Тимчасові сервери від’єднуються після встановлення з’єднання WD. Правила маршрутизації залишаються чинними.",
    'region_transport':
        "Тимчасово використовується одне з’єднання HTTP/3 CONNECT-IP. Збережені налаштування не змінюються.",
    'region_dns': "Визначати через WD",
    'region_choose': "Виберіть країну або регіон",
    'region_helper': "Тимчасовий сервер",
    'region_manual': "Вибрати сервер",
    'region_automatic':
        "Паралельно пробує доступні вбудовані IPv6, сервери Proton VPN і VPN Gate та використовує перше готове підключення. До 5 серверів за 120 секунд.",
    'region_direct': "Підключатися до сервера напряму",
    'region_direct_warning':
        "Сервер бачитиме вашу мережеву адресу. Вимкніть для використання MASQUE.",
    'region_socks':
        "Для SOCKS5 потрібен UDP. Для локального проксі вкажіть localhost. Паролі SOCKS5 передаються без шифрування.",
    'region_changed': "Налаштування змінилися. Відкрийте сторінку знову.",
    'region_no_nodes': "Зараз у цьому регіоні немає доступних серверів.",
    'region_failed': "Не вдалося підключитися через вибраний сервер.",
    'region_wrong_country':
        "Жоден сервер не дав вихід WD у вибраній країні. З’єднання припинено.",
    'region_sources': "Джерела серверів",
    'region_setup':
        "Налаштуйте Proton VPN або завантажте список серверів VPN Gate. Якщо спочатку підключитися до WD, реєстрація й завантаження можуть пройти легше.",
    'region_get_gate': "Завантажити список серверів",
    'region_unknown': "Регіон невідомий",
    'region_observed': "Регіон сервера під час підключення",
    'region_mode': "Вихід",
    'region_default_hint':
        "WD призначає вихід за розташуванням вашої мережі. Тимчасові сервери не використовуються.",
    'region_home_default': "Типовий вихід",
    'region_current': "Поточний вихід",
    'region_via': "Підключено через {source}",
    'region_recent': "Нещодавні",
    'region_all': "Усі країни та регіони",
    'region_none_now': "Зараз немає доступних серверів",
    'region_switch_connected':
        'Після вибору одразу виконується перепідключення. Для країни пошук виходу триває до 2 хвилин, трафік WD на цей час призупиняється. Якщо жоден сервер не виводить у цю країну, підключення зупиняється.',
    'region_switch_idle':
        "Вибір зберігається одразу й використовується під час підключення.",
    'region_more': "Інші параметри",
    'region_locked':
        "Дочекайтеся завершення зміни підключення або спочатку відключіться.",
    'region_searching': "Пошук виходу: {country}",
    'region_attempt': "Сервер {n} з {max}",
    'region_remaining': "Залишилося {time}",
    'region_badge_manual': "Вручну",
    'region_clear_retry': "Типовий вихід і повторне підключення",
    'region_privacy':
        "Під час вибору країни застосунок може одночасно звертатися до Proton VPN і волонтерських серверів VPN Gate, навіть якщо зрештою використано інше джерело.",
    'region_direct_warp': "Напряму до WD",
    'region_explain_title':
        "Напряму до WD, з виходом у вибраній країні",
    'region_explain_summary':
        "Тимчасові сервери лише допомагають встановити підключення, а потім відключаються. Вони ніколи не передають ваш трафік.",
    'region_explain_more': "Як це працює",
    'region_step_setup':
        "Тимчасовий сервер (вбудований IPv6, Proton VPN або VPN Gate) відкриває підключення WD, щоб Cloudflare призначив вихід у цій країні.",
    'region_step_migrate':
        'Потім те саме підключення WD повертається у вашу мережу й працює напряму з офіційною кінцевою точкою Cloudflare.',
    'region_step_release':
        "Тимчасовий сервер відключається, і трафік іде через WD. Після цього WD перевіряє країну виходу й, якщо вона інша, перепідключається через наступний сервер.",
    'region_vs_chain': "Порівняно з ланцюговим проксі",
    'region_vs_speed':
        "Швидше й з меншою затримкою: жоден сторонній сервер не пересилає ваш трафік.",
    'region_vs_privacy':
        "Приватніше: до тимчасових серверів типово підключаються через WD, тому вони не бачать ваш справжній IP і подальший трафік.",
    'region_vs_security':
        "Безпечніше: трафік виходить через WD, а не через сторонній сервер.",
    'region_servers_count': "Тимчасових серверів: {n}",
    'region_ipv6': "Вбудований IPv6",
    'region_entry_hint': "Залишається у WD і змінює лише країну виходу",
    'region_mode_off': "Типово",
    'region_mode_smart': "Країна",
    'region_mode_manual': "Сервер",
    'region_mode_smart_hint':
        "Тимчасові сервери відкривають WD у вибраній країні, потім WD підключається напряму. Якщо вихід в іншій країні, WD пробує наступний сервер і зупиняється, коли серверів не лишилося. Чинні правила маршрутизації зберігаються.",
    'region_mode_manual_hint':
        "Розширено: завжди використовує один тимчасовий сервер для відкриття WD, без вибору країни. Показується лише розташування сервера під час підключення; остаточний вихід WD може бути деінде.",
  },
  'vi': {
    'region_title': 'Khu vực lối ra WD',
    'region_intro':
        "Máy chủ tạm thời sẽ ngắt kết nối sau khi thiết lập WD. Các quy tắc định tuyến hiện có vẫn có hiệu lực.",
    'region_transport':
        "Tạm dùng một kết nối HTTP/3 CONNECT-IP. Cài đặt đã lưu được giữ nguyên.",
    'region_dns': "Phân giải qua WD",
    'region_choose': "Chọn quốc gia hoặc khu vực",
    'region_helper': "Máy chủ tạm thời",
    'region_manual': "Chọn máy chủ",
    'region_automatic':
        "Thử song song các máy chủ IPv6 tích hợp, Proton VPN và VPN Gate hiện có, rồi dùng kết nối đầu tiên sẵn sàng. Tối đa 5 máy chủ trong 120 giây.",
    'region_direct': "Kết nối trực tiếp tới máy chủ này",
    'region_direct_warning':
        "Máy chủ sẽ thấy địa chỉ mạng của bạn. Tắt để dùng MASQUE.",
    'region_socks':
        "SOCKS5 cần hỗ trợ UDP. Dùng localhost cho proxy cục bộ. Mật khẩu SOCKS5 được gửi không mã hóa.",
    'region_changed': "Cài đặt đã thay đổi. Hãy mở lại trang này.",
    'region_no_nodes': "Hiện không có máy chủ nào ở khu vực này.",
    'region_failed': "Không thể kết nối qua máy chủ đã chọn.",
    'region_wrong_country':
        'Không có máy chủ nào dẫn tới lối ra WD ở quốc gia đã chọn. Đã dừng kết nối.',
    'region_sources': "Nguồn máy chủ",
    'region_setup':
        "Thiết lập Proton VPN hoặc tải danh sách máy chủ VPN Gate để tiếp tục. Kết nối WD trước có thể giúp đăng ký và tải xuống dễ hơn.",
    'region_get_gate': "Tải danh sách máy chủ",
    'region_unknown': "Chưa rõ khu vực",
    'region_observed': "Khu vực máy chủ khi kết nối",
    'region_mode': 'Lối ra',
    'region_default_hint':
        'WD cấp lối ra theo vị trí mạng của bạn. Không dùng máy chủ tạm thời.',
    'region_home_default': 'Lối ra mặc định',
    'region_current': 'Lối ra hiện tại',
    'region_via': "Đã kết nối qua {source}",
    'region_recent': "Gần đây",
    'region_all': "Tất cả quốc gia và khu vực",
    'region_none_now': "Hiện không có máy chủ khả dụng",
    'region_switch_connected':
        'Chọn sẽ kết nối lại ngay. Với một quốc gia, việc tìm lối ra mất tới 2 phút và tạm dừng lưu lượng WD. Nếu không có máy chủ nào dẫn tới quốc gia đó, kết nối sẽ dừng.',
    'region_switch_idle': "Lựa chọn được lưu ngay và dùng khi bạn kết nối.",
    'region_more': "Tùy chọn khác",
    'region_locked':
        "Hãy chờ thay đổi kết nối hoàn tất hoặc ngắt kết nối trước.",
    'region_searching': 'Đang tìm lối ra tại {country}',
    'region_attempt': "Máy chủ {n}/{max}",
    'region_remaining': "Còn {time}",
    'region_badge_manual': "Thủ công",
    'region_clear_retry': 'Dùng lối ra mặc định và kết nối lại',
    'region_privacy':
        "Khi chọn quốc gia, ứng dụng có thể liên hệ đồng thời Proton VPN và các máy chủ tình nguyện của VPN Gate, kể cả khi cuối cùng dùng nguồn khác.",
    'region_direct_warp': "Kết nối thẳng tới WD",
    'region_explain_title':
        'Kết nối thẳng tới WD, lối ra ở quốc gia bạn chọn',
    'region_explain_summary':
        "Máy chủ tạm thời chỉ giúp thiết lập kết nối rồi ngắt. Chúng không bao giờ chuyển lưu lượng của bạn.",
    'region_explain_more': "Cách hoạt động",
    'region_step_setup':
        'Một máy chủ tạm thời (IPv6 tích hợp, Proton VPN hoặc VPN Gate) mở kết nối WD để Cloudflare cấp lối ra ở quốc gia đó.',
    'region_step_migrate':
        "Sau đó chính kết nối WD này chuyển về mạng của bạn và giao tiếp trực tiếp với điểm cuối chính thức của Cloudflare.",
    'region_step_release':
        'Máy chủ tạm thời bị ngắt và WD bắt đầu truyền lưu lượng của bạn. Sau đó WD kiểm tra quốc gia lối ra và kết nối lại qua máy chủ khác nếu không khớp.',
    'region_vs_chain': "So với proxy chuỗi",
    'region_vs_speed':
        "Nhanh hơn, độ trễ thấp hơn: không có máy chủ bên thứ ba chuyển tiếp lưu lượng của bạn.",
    'region_vs_privacy':
        "Riêng tư hơn: máy chủ tạm thời mặc định được truy cập qua WD nên không thấy IP thật và lưu lượng sau đó của bạn.",
    'region_vs_security':
        "An toàn hơn: lưu lượng của bạn đi ra qua WD, không qua máy chủ bên thứ ba.",
    'region_servers_count': "Máy chủ tạm thời: {n}",
    'region_ipv6': "IPv6 tích hợp",
    'region_entry_hint': 'Vẫn dùng WD và chỉ đổi quốc gia lối ra',
    'region_mode_off': "Mặc định",
    'region_mode_smart': "Quốc gia",
    'region_mode_manual': "Máy chủ",
    'region_mode_smart_hint':
        'Máy chủ tạm thời mở WD ở quốc gia đã chọn, rồi WD kết nối trực tiếp. Nếu lối ra ở quốc gia khác, WD thử máy chủ tiếp theo và dừng khi không còn máy chủ nào. Các quy tắc định tuyến hiện có vẫn áp dụng.',
    'region_mode_manual_hint':
        'Nâng cao: luôn dùng một máy chủ tạm thời để mở WD, không chọn quốc gia. Chỉ hiển thị vị trí máy chủ khi kết nối; lối ra WD cuối cùng có thể ở nơi khác.',
  },
};
