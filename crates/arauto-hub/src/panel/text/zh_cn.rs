//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "面板"),
    ("Language", "语言"),
    ("Change", "更改"),
    ("R", "读"),
    ("S", "发"),
    ("M", "改"),
    ("W", "醒"),
    ("Waiting for the device…", "正在等待设备…"),
    ("Sign in with a passkey", "使用通行密钥登录"),
    ("Installation code", "安装码"),
    ("Continue", "继续"),
    ("Sign out", "退出登录"),
    ("Alerts", "告警"),
    ("Unknown devices", "未知设备"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "有 {n} 个设备出示了有效凭据，但数据库中没有对应记录。每个设备都只能通过新的邀请恢复。用 {command} 查看。",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "还有 {n} 条告警。用 {command} 查看全部。",
    ),
    ("Accesses", "访问权限"),
    ("none", "无"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "已连接：{connected} · 等待中：{waiting} · 告警中：{stopped}",
    ),
    ("Connect Hermes", "连接 Hermes"),
    ("State", "状态"),
    ("Numbers", "号码"),
    ("Connector", "连接器"),
    ("Seen", "最近出现"),
    ("Actions", "操作"),
    ("yes", "是"),
    ("no", "否"),
    ("Connect", "连接"),
    ("Reconnect", "重新连接"),
    ("Revoke", "撤销"),
    ("Engine", "引擎"),
    (
        "There is no engine yet. Set it with {command}.",
        "还没有引擎。用 {command} 设置。",
    ),
    ("Alias", "别名"),
    ("Number", "号码"),
    ("Hermes with access", "有访问权限的 Hermes"),
    ("Last message", "最后一条消息"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "最后一条消息只显示时间，从不显示内容。面板只列出经过 hub 的内容：同一号码关联的其他设备只在手机上显示。",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "行是 Hermes，列是号码。点击单元格即可更改。",
    ),
    ("Connect a Hermes first.", "请先连接一个 Hermes。"),
    ("Add a WhatsApp first.", "请先添加一个 WhatsApp。"),
    ("(accesses kept)", "（访问权限已保留）"),
    ("no access", "无访问权限"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} 读取 · {s} 发送 · {m} 修改 · {w} 被唤醒。",
    ),
    ("Saved: {what}", "已保存：{what}"),
    ("Warnings that block nothing", "不阻止任何操作的警告"),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "这个安装码无效。请使用最新的：日志最后一个块中的安装码，或在 hub 的服务器上签发的安装码。",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "hub 没有接受这个通行密钥。请重试。",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "您的面板会话已结束。输入最新的安装码，即可从中断的地方继续。",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "此浏览器无法在这里使用通行密钥。请用最新的浏览器，直接在面板地址打开面板（不要在其他应用内打开）。",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "通行密钥没有创建成功：请求被取消，或等待时间太长。再试一次即可。",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "没有使用任何通行密钥。如果它不在此设备上，请使用您创建它的那台设备或密码管理器，或者打开“丢了通行密钥？”。",
    ),
    ("Passkey", "通行密钥"),
    ("Check", "检查"),
    ("Welcome to your Arauto hub", "欢迎使用您的 Arauto hub"),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "我们来设置您的首次访问。只需三个简单的步骤，而且只需做一次。",
    ),
    ("Step 1 · Confirm it is you", "第 1 步 · 确认是您本人"),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "hub 启动时，在自己的日志中写入了一个安装码。只有管理服务器的人才能看到这份日志：hub 就是这样确认是您本人的。",
    ),
    ("Where to find the code:", "在哪里找到安装码："),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "在 Easypanel 中，打开 hub 的服务，进入 Logs。（使用 Docker 时：{command}）",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "找到 ARAUTO FIRST ACCESS 块：最新的是最后一个，在日志的最底部。复制其中的安装码。",
    ),
    ("Paste the code here:", "请在这里粘贴安装码："),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "安装码不会过期，只能使用一次。hub 重启后会写入新的安装码：请始终使用最新的那个。",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "打不开日志？请在 hub 的服务器上运行 {command}。注意：这个新安装码会让日志中的安装码失效。",
    ),
    ("Good to have you back", "欢迎回来"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "请用您的通行密钥登录：使用此设备的指纹、面容或 PIN，或者您的密码管理器。",
    ),
    ("Lost your passkey?", "丢了通行密钥？"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "没关系。请在 hub 的服务器上运行 {command}。它会显示一个 10 分钟内有效的安装码：在这里输入它，然后创建新的通行密钥。",
    ),
    (
        "Code accepted! Now, create your passkey",
        "安装码已接受！现在来创建您的通行密钥",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "今后您就用它登录面板，不需要记任何密码。",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "通行密钥保存在此设备或您的密码管理器中，用您的指纹、面容或设备的 PIN 打开。hub 只保存用来验证通行密钥的内容：没有可泄露的密码。",
    ),
    ("It will work at this address:", "它将在此地址生效："),
    ("Create my passkey", "创建我的通行密钥"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "如果您使用密码管理器，通行密钥可以同步到您的其他设备。",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "不小心离开了这个页面？再输入同一个安装码即可：只有在创建通行密钥时它才会被用掉。",
    ),
    ("Check the installation", "检查安装情况"),
    ("Name", "名称"),
    ("Code", "验证码"),
    ("Done", "完成"),
    ("Invite issued", "邀请已签发"),
    ("A device used the invite", "有设备使用了邀请"),
    (
        "Code checked and request approved",
        "验证码已核对，请求已批准",
    ),
    (
        "The connector confirmed its first credential",
        "连接器已确认其第一份凭据",
    ),
    (
        "A device used the invite, from {address}",
        "有设备使用了邀请，来自 {address}",
    ),
    ("waiting…", "等待中…"),
    ("Preparing a secure connection", "正在准备安全连接"),
    (
        "The hub drew the invite of {name}.",
        "hub 已为 {name} 生成邀请。",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "{name} 的邀请 · 剩余有效期 {time} · 截止 {deadline} · 仅限使用一次",
    ),
    ("Copied", "已复制"),
    ("Click the block to copy it.", "点击文本块即可复制。"),
    (
        "Select the whole text and copy it.",
        "请选中全部文本并复制。",
    ),
    ("It only appears here, once.", "它只在这里显示一次。"),
    (
        "The invite issued before was cancelled.",
        "之前签发的邀请已取消。",
    ),
    (
        "The request that was in progress was closed.",
        "进行中的请求已关闭。",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "在新设备确认其第一份凭据之前，正在使用的设备继续工作。",
    ),
    (
        "This hub has no connector to serve",
        "此 hub 没有可提供的连接器",
    ),
    (
        "A device used the invite of {name}",
        "有设备使用了 {name} 的邀请",
    ),
    ("unknown", "未知"),
    ("Seen by the hub", "hub 观察到的"),
    ("address {address}, {when}", "地址 {address}，{when}"),
    ("Said by the device", "设备声明的"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "当前设备的最后一次使用：{when}，来自 {address}。您认得这次使用吗？",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "当前设备的最后一次使用：{when}。您认得这次使用吗？",
    ),
    ("I recognize it", "我认得"),
    ("I do not recognize it", "我不认得"),
    ("Verification code", "验证码"),
    ("The request of {name} was denied", "{name} 的请求已被拒绝"),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "验证码已第五次输入错误。如需连接，请签发新的邀请。",
    ),
    ("The request of {name} expired", "{name} 的请求已过期"),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "输入验证码的 10 分钟已过。如需连接，请签发新的邀请。",
    ),
    ("The identity of {name} was copied", "{name} 的身份已被复制"),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "批准之前有两个设备以相同身份出现，请求已被中止。如需连接，请签发新的邀请。",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} 没有邀请，也没有等待中的请求",
    ),
    ("{name} is connected", "{name} 已连接"),
    ("{name} was approved", "{name} 已批准"),
    (
        "What it may do on each number is in the Accesses tab.",
        "它在每个号码上可以做什么，见“访问权限”标签页。",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "连接器一经确认，即显示为已连接。它原有的访问权限会重新适用于此设备。",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "连接器一经确认，即显示为已连接。它目前对任何号码都没有访问权限。",
    ),
    (
        "The hub did not do what was asked",
        "hub 未执行所请求的操作",
    ),
    ("Issue invite", "签发邀请"),
    ("Cancel", "取消"),
    ("Next step", "下一步"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "邀请的剩余有效期为 {time}。此页面会自动刷新。",
    ),
    ("Approve", "批准"),
    ("Deny", "拒绝"),
    ("Confirm within {time}.", "请在 {time} 内确认。"),
    ("Issue another invite", "签发新的邀请"),
    ("Close", "关闭"),
    ("See accesses", "查看访问权限"),
    ("Finish", "结束"),
    ("Copied to the clipboard.", "已复制到剪贴板。"),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "文本已选中。请按 Ctrl+C 复制。",
    ),
    ("Reconnect {name}", "重新连接 {name}"),
    ("Connect {name}", "连接 {name}"),
    ("Steps", "步骤"),
    ("How it works:", "工作方式："),
    (
        "Being woken requires reading. Nothing was saved.",
        "被唤醒需要读取权限。未保存任何内容。",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "发起会话需要发送权限，且范围须为“所有会话”。未保存任何内容。",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "唤醒前的等待时间为 0 到 60 秒。未保存任何内容。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "hub 中出现故障。请查看 hub 的日志，并在矩阵中核对访问权限。",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "数据库已从较旧的备份恢复，hub 尚未对此进行处理。未写入任何内容。请重启 hub。",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "Hermes {hermes} 对号码 {number} 没有访问权限。",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Hermes {hermes} 只能访问号码 {number} 的选定会话。有规则行的会话：{lines}。",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Hermes {hermes} 在号码 {number} 上，所有会话：",
    ),
    ("reads", "可读取"),
    ("does not read", "不可读取"),
    ("sends", "可发送"),
    ("does not send", "不可发送"),
    ("modifies", "可修改"),
    ("does not modify", "不可修改"),
    (
        "is woken after {seconds} s of silence",
        "静默 {seconds} 秒后被唤醒",
    ),
    ("is not woken", "不被唤醒"),
    ("may start chats", "可发起会话"),
    (
        "chats with their own rule: {lines}",
        "有单独规则的会话：{lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} 在号码 {number} 上",
    ),
    ("Where it applies", "适用范围"),
    (
        "Every chat, including the ones that come later",
        "所有会话，包括以后出现的会话",
    ),
    ("Only chosen chats", "仅选定会话"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "选择“仅选定会话”时，对该 Hermes 而言只存在有单独规则行的会话，它在每个会话中可以做什么由该规则行决定。规则行仍需用 {command} 命令创建。当前：{lines}。",
    ),
    ("What it may do", "可以做什么"),
    ("Read", "读取"),
    (
        "see chats and messages, search, download files",
        "查看会话和消息、搜索、下载文件",
    ),
    ("Send", "发送"),
    ("write, react, mark as read", "写消息、回应、标记为已读"),
    ("Modify", "修改"),
    ("edit and delete what already exists", "编辑和删除已有内容"),
    ("Be woken", "被唤醒"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "消息到达时 hub 发出通知（需要读取权限）。关闭它时，也会在此访问中有独立规则的聊天里关闭。",
    ),
    ("Wait", "等待时间"),
    ("seconds of silence before waking", "唤醒前的静默秒数"),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "可以与从未和该号码交谈过的人发起会话（需要发送权限和所有会话）",
    ),
    ("Today:", "当前："),
    ("Save", "保存"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "从下一次调用起生效，无需重启任何程序。如果一项都不勾选，访问权限将被移除。",
    ),
    ("Revoke {name}", "撤销 {name}"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "撤销会在 hub 中关闭该 Hermes：正在使用的设备、进行中的请求和已签发的邀请。通道会在几秒内断开。",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "访问权限会保留，并在连接新设备后重新生效。恢复的唯一途径是新的邀请。",
    ),
    ("never", "从未"),
    ("now", "刚刚"),
    ("{n} min ago", "{n} 分钟前"),
    ("{n} h ago", "{n} 小时前"),
    ("{n} d ago", "{n} 天前"),
    (
        "a credential that had already been swapped was presented",
        "出示了已被更换的凭据",
    ),
    ("two connections at the same time", "同时出现两个连接"),
    ("the credential could not be read", "无法读取凭据"),
    (
        "the last use was not recognized on the reconnect",
        "重新连接时最后一次使用未被认可",
    ),
    (
        "the identity was copied before the approval",
        "身份在批准之前被复制",
    ),
    (
        "the hub no longer trusts the credential",
        "hub 不再信任该凭据",
    ),
    ("Waiting for your code", "正在等待您输入验证码"),
    (
        "Approved, waiting for the connector",
        "已批准，正在等待连接器",
    ),
    ("Waiting for the Hermes", "正在等待 Hermes"),
    ("Connected", "已连接"),
    ("Disconnected", "已断开"),
    ("In quarantine", "隔离中"),
    ("Suspended", "已暂停"),
    ("No device", "无设备"),
    ("a Hermes", "某个 Hermes"),
    ("Invite", "邀请"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "另一个设备试图使用 {hermes} 的邀请。文本块流到了别处。第一个请求仍然有效。",
    ),
    ("Identity copied", "身份被复制"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "{hermes} 的身份在批准之前被复制。请求已被拒绝。",
    ),
    ("Hermes in quarantine", "Hermes 隔离中"),
    ("{hermes}. Reason: {reason}.", "{hermes}。原因：{reason}。"),
    ("Suspected copy", "疑似副本"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "重新连接时，{hermes} 的最后一次使用未被认可。",
    ),
    ("Connection taken", "连接被接管"),
    (
        "the connection of {hermes} was taken by another one.",
        "{hermes} 的连接已被另一个连接接管。",
    ),
    ("Agent sign-in", "代理登录"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "{name} 的登录被使用了两次:中心已将其结束。如果是您本人操作,请批准新的登录。",
    ),
    ("Closing", "关闭"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} 请求关闭自身。",
    ),
    ("Reuse", "重复使用"),
    (
        "a copy of {hermes} was used before the closing.",
        "{hermes} 的副本在关闭之前被使用过。",
    ),
    ("Unconfirmed swaps", "未确认的更换"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} 在 24 小时内三次收到凭据而未确认。可能是网络不佳，也可能是有人在尝试使用副本。",
    ),
    ("Audit mark", "审计标记"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "已写入一条安全事件，但数据库之外的标记没有同步更新。",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "引擎的版本不是 hub 已检查过的版本。",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "某个引擎会话使用了其他配置，hub 已应用自己的配置。",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "引擎拒绝了 hub 的密钥。请重启引擎：它只在启动时读取密钥。",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "引擎拒绝了 hub 的密钥。请用 {command} 重新设置它的密钥。",
    ),
    ("Number swapped", "号码不符"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "完成配对的手机所属号码与所提供的号码不同。在您作出决定之前，访问权限保持停用。",
    ),
    ("Address: {address}.", "地址：{address}。"),
    ("an unknown date", "未知日期"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "hub 已从 {date} 的备份恢复。此后批准、撤销、重新连接的内容以及对访问权限的更改均已丢失。请重新连接每个 Hermes 并核对访问权限。",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "hub 已从备份恢复。{name} 已暂停，只能通过新的邀请恢复：请重新连接或撤销它。没有“重新激活”这一操作。",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "hub 不再信任 {name} 的凭据。原因：{reason}。它的访问已停用。解决办法：重新连接或撤销。没有“解除”这一操作。",
    ),
    ("Not paired", "未配对"),
    ("Pairing", "配对中"),
    ("Reconnecting", "重新连接中"),
    ("Failed", "失败"),
    ("Removed", "已移除"),
    ("version {version}, checked", "版本 {version}，已检查"),
    (
        "version {version}, not checked by the hub",
        "版本 {version}，hub 未检查",
    ),
    ("version not read yet", "尚未读取版本"),
    ("last answer {when}", "最后一次响应：{when}"),
    ("has not answered yet", "尚未响应"),
    ("all", "全部"),
    ("all · own rules: {n}", "全部 · 单独规则：{n}"),
    ("chosen chats: {n}", "选定会话：{n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}：有 {n} 个 Hermes 在相同的会话中被唤醒。",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}：有 {n} 个 Hermes 在相同的会话中发送。",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "已有使用该名称的 Hermes。如需为它关联另一个设备，请使用它所在行的按钮。",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "该名称属于一个已移除的 Hermes，名称不会重复使用。请另选一个。",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "输入验证码之前，请先说明您是否认得当前设备的最后一次使用。未计入尝试次数。",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "在您回答期间，当前设备被使用过。请查看它现在的最后一次使用并重新回答。未批准任何内容。",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "验证码为 6 位数字，例如 123-456。未计入尝试次数。",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "数据库已从较旧的备份恢复，hub 尚未对此进行处理。未写入任何内容。请重启 hub：它会开启恢复模式，之后每个 Hermes 都需用新的邀请重新连接。",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "hub 中出现故障，未执行任何操作。请查看 hub 的日志。",
    ),
    (
        "The name has from 1 to 32 characters.",
        "名称长度为 1 到 32 个字符。",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "名称须以小写字母或数字开头。",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "只能使用小写字母、数字、连字符和下划线。",
    ),
    (
        "That name is reserved. Choose another.",
        "该名称已被保留。请另选一个。",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "验证码不匹配。第 {attempts} 次尝试，共 {max} 次。请输入 Hermes 最后回复的验证码。",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "当前尝试次数过多。请等待一分钟后重试。",
    ),
    ("ok", "正常"),
    ("check", "请核对"),
    ("attention", "注意"),
    ("later", "稍后"),
    ("failed", "失败"),
    ("Panel address", "面板地址"),
    ("Connectors address", "连接器地址"),
    ("Your address", "您的地址"),
    ("Database password", "数据库密码"),
    ("Data folder", "数据文件夹"),
    ("WhatsApp engine", "WhatsApp 引擎"),
    ("Your passkey works here.", "您的通行密钥在这里可以使用。"),
    (
        "Open it: it should say it is the address of the connectors.",
        "请打开它：页面应当说明这是连接器的地址。",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "hub 看到您的地址是 {address}。这是您的地址吗？如果不是，说明代理没有传递真实地址。",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "{address} 不在 ARAUTO_TRUSTED_PROXIES 中，但来自它的一个连接带来了转发的地址。请把这个连接的来源地址加入 ARAUTO_TRUSTED_PROXIES，然后重新部署。",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "hub 看到您的地址是 {address}，这是内部网络的地址：代理尚未被信任。请把代理的地址加入 ARAUTO_TRUSTED_PROXIES，然后重新部署。",
    ),
    (
        "Replaced by one nobody saw.",
        "已换成一个无人见过的新密码。",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "hub 没有替换：此安装环境自行设置数据库密码。",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "替换失败。请查看 hub 的日志，然后运行 {command}。",
    ),
    ("Ready for your Hermes.", "已为您的 Hermes 准备就绪。"),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "下载文件夹是空的：无法通过面板连接 Hermes。请重新构建 hub 的镜像。",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "里面存放着主密钥和数据库密码。请备份：没有它，hub 就无法打开它加密保存的内容。",
    ),
    ("Configured.", "已配置。"),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "没有它也可以连接 Hermes；WhatsApp 号码则需要它。",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "hub 自己检查了几项内容。这里不会更改任何东西：只是让您了解检查结果。",
    ),
    (
        "Step 3 · Let's check the installation",
        "第 3 步 · 来检查一下安装情况",
    ),
    (
        "All set: your passkey was created!",
        "一切就绪：您的通行密钥已创建！",
    ),
    (
        "The same by command: {command}",
        "用命令也能得到同样的结果：{command}",
    ),
    ("Connect my first Hermes", "连接我的第一个 Hermes"),
    ("Do it later", "以后再说"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "是我本人在请你：把这个 Hermes 以“{name}”的名称连接到我们的 Arauto hub。",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "请阅读 {page} 并按其中的说明操作。如有不清楚的地方，请问我。",
    ),
    ("Hub:", "hub："),
    ("Hub key:", "hub 密钥："),
    ("Connector sha256 ({system}):", "连接器 sha256 ({system})："),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "完成后，请把验证码和页面要求的那几行发给我。",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "请把它作为一条新消息发送，不要作为对它某条通知的回复。如果它要求您确认，请用您自己的话回答。",
    ),
    ("Show the command instead", "改为显示指令"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "两种方式只需发送其中一种，不要都发：它们包含同一个邀请。",
    ),
    ("Click the message to copy it.", "点击消息即可复制。"),
    ("Message", "消息"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "hub 会生成一个邀请并用它写成一条消息，您只需把这条消息发到该 Hermes 的指令通道，不要发到其他任何地方。",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "小写字母、数字、连字符和下划线，最多 32 个字符，以字母或数字开头。名称会显示在消息中，之后不能更改。",
    ),
    ("Org chart", "组织架构图"),
    ("Who talks to [whom]", "谁与[谁]对话"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "拖动 Hermes 可更改其层级。将卡片上的紫色圆点拖到另一张卡片，即可创建链接。点击箭头或卡片可进行调整。",
    ),
    ("View", "视图"),
    ("Map", "地图"),
    ("List", "列表"),
    ("+ Level", "+ 层级"),
    ("Undo", "撤销"),
    ("Publish", "发布"),
    ("Draft: 1 change", "草稿：1 项更改"),
    ("Draft: {n} changes", "草稿：{n} 项更改"),
    (
        "From a higher level to a lower one: instruction",
        "从较高层级到较低层级：指示",
    ),
    (
        "From a lower level to a higher one: request",
        "从较低层级到较高层级：请求",
    ),
    ("Same level: note", "同一层级：便条"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "层级和职责显示在这里。hub 只告诉智能体其他每个智能体所在的位置：上方、同一层级或下方。当便条带着指示标记送达时，它的通知也会说明这一点。没有该标记的便条是数据。只有链接才能让一个智能体向另一个智能体发送便条。",
    ),
    ("instruction", "指示"),
    ("request", "请求"),
    ("note", "便条"),
    ("Name of level {n}", "第 {n} 层级的名称"),
    ("Remove empty level", "移除空层级"),
    ("Move up", "上移"),
    ("Move down", "下移"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "层级名称由 1 到 32 个小写字母、数字、连字符或下划线组成，以字母或数字开头，且不能是保留字。",
    ),
    (
        "Another level already has this name.",
        "已有另一个层级使用此名称。",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "组织架构图有 1 到 {max} 个层级。",
    ),
    (
        "Drag to another Hermes to create a link",
        "拖到另一个 Hermes 以创建链接",
    ),
    ("{alias} · answers", "{alias} · 应答"),
    ("{alias} · reads only", "{alias} · 仅读取"),
    ("no number", "无号码"),
    ("not placed yet", "尚未安排位置"),
    (
        "{name}, level {level}, {state}",
        "{name}，第 {level} 层级，{state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "尚未安排位置：{names}。它们显示在最低层级；发布后才会保留在那里。",
    ),
    ("Kind: {kind}", "类型：{kind}"),
    ("Wakes {name}", "唤醒 {name}"),
    ("Create the way back", "创建返程链接"),
    ("Remove the way back", "移除返程链接"),
    ("Remove", "移除"),
    ("This link already exists.", "此链接已存在。"),
    ("Role of this Hermes", "此 Hermes 的职责"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "供您自己阅读：在此版本中没有任何 Hermes 会看到它。最多 280 个字符，单行。",
    ),
    ("Level", "层级"),
    ("Move left", "左移"),
    ("Move right", "右移"),
    ("Change them in Accesses", "请在“访问权限”中更改"),
    ("No access to any number.", "没有任何号码的访问权限。"),
    ("Link to", "链接到"),
    ("Add link", "添加链接"),
    ("Links of this Hermes", "此 Hermes 的链接"),
    ("Levels", "层级"),
    ("Links", "链接"),
    ("Role", "职责"),
    ("From", "来源"),
    ("To", "目标"),
    ("Kind", "类型"),
    ("Wakes", "唤醒"),
    ("nobody", "无人"),
    ("No link.", "没有链接。"),
    ("Publish these changes?", "发布这些更改？"),
    (
        "Links are security rules. They only apply after you publish.",
        "链接属于安全规则。发布之后才会生效。",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "链接会让请求跨越号码：通过某个号码到达一个 Hermes 的内容，可能变成发给另一个 Hermes 的便条，而后者会在自己的号码上执行操作。",
    ),
    ("Back", "返回"),
    (
        "New link: {from} → {to} ({kind})",
        "新链接：{from} → {to}（{kind}）",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "新链接：{from} → {to}（{kind}），唤醒 {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "链接 {from} → {to}：现在会唤醒 {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "链接 {from} → {to}：不再唤醒 {to}",
    ),
    ("Link removed: {from} → {to}", "链接已移除：{from} → {to}"),
    (
        "{name} changes level: {before} → {after}",
        "{name} 更换层级：{before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} 被安排到层级 {after}",
    ),
    ("Role of {name} changed", "{name} 的职责已更改"),
    ("Places on the map changed: {n}", "地图上已更改的位置：{n}"),
    ("New level: {name}", "新层级：{name}"),
    (
        "Level renamed: {before} → {after}",
        "层级已重命名：{before} → {after}",
    ),
    ("Level removed: {name}", "层级已移除：{name}"),
    ("Order of the levels: {names}", "层级顺序：{names}"),
    ("Published.", "已发布。"),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "在您编辑期间，有人更改了组织架构图：另一次发布、通过命令更改的链接，或新增或移除的 Hermes。没有发布任何内容。您的草稿已保留：请检查更改后重新发布。",
    ),
    ("Nothing was published.", "没有发布任何内容。"),
    ("Two levels have the same name.", "有两个层级同名。"),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "职责最多 280 个字符，单行，且不含控制字符或方向字符。",
    ),
    (
        "A place on the map is out of range.",
        "地图上有一个位置超出范围。",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "草稿中包含不存在的 Hermes 或层级，或遗漏了某个 Hermes。",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "一个链接连接两个不同的 Hermes，每个方向各一次。",
    ),
    ("The draft could not be read.", "无法读取草稿。"),
    ("The draft is too large to publish.", "草稿太大，无法发布。"),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "hub 出现故障。没有发布任何内容。请查看 hub 的日志。",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "编辑组织架构图需要面板的脚本。没有脚本时，这里显示的是已发布的组织架构图。",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "还没有智能体。请在 AI 智能体 标签页中连接第一个。",
    ),
    ("Connect WhatsApp (WAHA)", "连接 WhatsApp (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "连接 WhatsApp (原生 · 测试中)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "还没有号码。用“连接 WhatsApp (WAHA)”按钮添加第一个号码。",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "在此版本中，面板可以连接和撤销 Hermes，在 WAHA 上配对和管理 WhatsApp 号码，更改每个号码的访问权限，并编辑带链接的组织架构图。选择聊天仍需在 hub 服务器上用 {command} 命令完成。",
    ),
    ("Pair", "配对"),
    ("Pair again", "重新配对"),
    ("Continue pairing", "继续配对"),
    ("See the pairing", "查看配对"),
    ("Disconnect", "断开连接"),
    ("Restart", "重启"),
    ("Decide", "处理"),
    ("Number {alias}: {state}.", "号码 {alias}：{state}。"),
    ("Number {alias} was removed.", "号码 {alias} 已移除。"),
    ("Telephone given", "填写的电话"),
    ("Telephone that paired", "完成配对的电话"),
    ("Undo…", "撤销…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "hub 已更改号码 {alias}，但 WAHA 没有响应：它在 WAHA 中的会话可能仍是原样。请在 hub 服务器上用 {command} 检查 WAHA。",
    ),
    ("Method", "方式"),
    ("Phone", "手机"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "面板和 Hermes 用来称呼此号码的名称：小写字母、数字、连字符和下划线，最多 32 个字符。别名绝不会被重复使用。",
    ),
    ("Number with the country code", "带国家代码的号码"),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "例如 +55 11 9XXXX-XXXX。只能包含数字、空格、连字符和括号。",
    ),
    ("Before the first number", "添加第一个号码之前"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "引擎是非官方的 WhatsApp 客户端。WhatsApp 可能会封禁该号码。请使用您可以承受损失的号码。",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "我已了解并接受。hub 会在审计中记录这次接受。",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "号码通过 WAHA 配对，WAHA 是此 hub 上设置的引擎。",
    ),
    ("Add and pair", "添加并配对"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA 还没有响应过 hub。您可以添加号码；配对则需要 WAHA 有响应。",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "此 hub 上还没有 WhatsApp 引擎。请在 hub 服务器上用 {command} 设置 WAHA，再用 {key_command} 设置它的密钥。密钥绝不会在面板中输入。",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "引擎还没有密钥。请在 hub 服务器上用 {command} 设置。密钥绝不会在面板中输入。",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "别名长度为 1 到 32 个字符。",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "别名以小写字母或数字开头。",
    ),
    (
        "That alias is reserved. Choose another.",
        "该别名是保留的。请选择另一个。",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "该别名正在使用，或曾被已移除的号码使用，而别名绝不会被重复使用。请选择另一个。",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "请输入带国家代码的号码：8 到 15 位数字，例如 +55 11 9XXXX-XXXX。",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "该号码已经是此 hub 的一个 WhatsApp。",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "请阅读有关风险的说明，并勾选表示您接受。没有添加任何内容。",
    ),
    ("Pair {alias}", "配对 {alias}"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "请准备好 {phone} 的手机，并打开 WhatsApp。配对最长持续 {minutes} 分钟。",
    ),
    ("How will the phone pair?", "手机要如何配对？"),
    ("QR code", "二维码"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "在 WhatsApp 里用手机摄像头扫描",
    ),
    ("Pairing code", "配对码"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "在手机上输入一个代码，适用于手机无法扫描此屏幕的情况",
    ),
    ("Start pairing", "开始配对"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} 已加入列表。现在配对，或稍后从它所在的行配对。",
    ),
    ("Pair later", "稍后配对"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA 还没有创建此号码的会话。开始配对会再试一次。",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "请选择二维码或配对码。没有开始任何操作。",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "现在有 {n} 个号码正在配对，已达同时配对的上限。请等待其中一个结束，或取消一个。",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "号码处于“{state}”状态时无法执行此操作。没有执行任何操作。",
    ),
    ("Starting the pairing…", "正在开始配对…"),
    ("QR code to scan with the phone", "用手机扫描的二维码"),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "二维码每隔几秒就会变化：此窗口显示的是当前的二维码。",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "此窗口倒计时期间代码有效：剩余 {time}。WhatsApp 也可能提前让它失效。",
    ),
    ("Time left to scan: {time}.", "扫描剩余时间：{time}。"),
    ("This window refreshes by itself.", "此窗口会自动刷新。"),
    ("Refresh now", "立即刷新"),
    ("Cancel the pairing", "取消配对"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "二维码太长，无法在此绘制。请取消，改用配对码进行配对。",
    ),
    ("Paired: {phone}.", "已配对：{phone}。"),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "号码 {alias} 已连接。请在“访问权限”标签页中让某个 Hermes 访问它。",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "在规定时间内没有扫描或输入任何内容。号码未配对；请准备好手机后重新配对。",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA 报告会话失败。号码未配对。请重试；如果再次失败，请检查 WAHA。",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "配对已取消。号码未配对。",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "此号码正在另一个窗口中配对。只有那个窗口会显示二维码或代码。",
    ),
    ("Cancel that pairing", "取消那次配对"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "此配对已不在 hub 中运行：它已结束，或 hub 已重启。号码处于“{state}”状态。",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "hub 无法连接到 WAHA。请检查它是否正在运行，并且位于 hub 的网络中。",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA 拒绝了 hub 持有的密钥。如果引擎由安装包带来，请重启引擎：它只在启动时读取密钥。如果引擎是你自己设置的，请在 hub 服务器上用 {command} 设置正确的密钥。",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA 返回了错误，或没有及时响应。请稍后重试；在 hub 服务器上运行 {command} 可以了解更多。",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp 正在限制此号码。请稍后重试。",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA 拒绝了该请求。请查看 hub 的日志。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "hub 出现故障。请查看 hub 的日志，并在列表中检查该号码。",
    ),
    (
        "{alias}: another phone paired",
        "{alias}：另一部手机完成了配对",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "完成配对的手机属于与所填号码不同的号码。",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "在您处理之前，号码保持“号码不符”状态，其访问权限保持停止。",
    ),
    ("Keep this one", "保留此项"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "撤销会让 WAHA 退出该手机的 WhatsApp（它会从已关联的设备中消失），并清除 WAHA 保存的此号码的历史记录。",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "我了解 WAHA 会清除它保存的此号码的历史记录。",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "请勾选表示您了解撤销会清除什么。没有执行任何操作。",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "完成配对的手机已经是此 hub 的另一个号码。请撤销这次配对，或先移除另一个号码。",
    ),
    ("Disconnect {alias}", "断开 {alias}"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "断开连接会停止 WAHA 中此号码的会话。这不会让 WAHA 退出 WhatsApp，WAHA 仍会保留历史记录。断开期间，没有任何 Hermes 能通过它读取或发送。若要再次使用，请重新配对。",
    ),
    (
        "Type the alias {alias} to confirm.",
        "请输入别名 {alias} 以确认。",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "输入的别名不匹配。没有执行任何操作。",
    ),
    ("Remove {alias}", "移除 {alias}"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "移除会立即结束对此号码的所有访问。它的别名绝不会再被使用。",
    ),
    (
        "What happens to its session in WAHA",
        "它在 WAHA 中的会话将如何处理",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "停止它并保留在 WAHA 中，连同 WAHA 保存的历史记录",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "让 WAHA 退出 WhatsApp 并删除它：WAHA 会清除它保存的历史记录",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto 还没有消息存档：历史记录只有 WAHA 保存的那部分。",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "请选择它在 WAHA 中的会话将如何处理。没有执行任何操作。",
    ),
    ("In test", "测试中"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "正在研究内置于 Arauto 的 WhatsApp 引擎。它不属于此版本，此窗口不执行任何操作。",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "目前，号码通过 WAHA 配对，使用“连接 WhatsApp (WAHA)”按钮。",
    ),
    ("Open the WAHA window", "打开 WAHA 窗口"),
    ("Try again", "重试"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "用手机扫描：WhatsApp › 已关联的设备 › 关联设备。",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "在手机上：WhatsApp › 已关联的设备 › 关联设备 › 改为用手机号码关联，然后输入此代码：",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "有此标记时，通过该链接发出的便条会在通知限额内唤醒 {name}。",
    ),
    ("Who gives it orders", "谁向它下达指令"),
    ("not recorded", "未记录"),
    ("its own chat", "它自己的聊天"),
    ("{n} telephones", "{n} 个电话"),
    ("1 telephone", "1 个电话"),
    ("Orders", "指令"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "谁在 WhatsApp 上向 {hermes} 下达指令",
    ),
    (
        "This is the number {alias} in Arauto.",
        "这是 Arauto 中的号码 {alias}。",
    ),
    ("Orders come from", "指令来自"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "它自己的 WhatsApp，在与自己的聊天中（self-chat 模式）",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto 拒绝任何 Hermes（包括 {hermes}）在 {hermes} 接收这些指令的聊天中写入。读取则遵循访问权限。",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "如果这里没有记录任何内容，Arauto 不会拦截任何东西：能在 {hermes} 接收指令的聊天中写入的 Hermes，可能冒充你，或冒充下达指令的人。",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} 已在这部电话上接收指令。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "hub 中出现故障。请查看 hub 的日志，并核对该 Hermes 的记录。",
    ),
    (
        "A Hermes could give {hermes} orders",
        "某个 Hermes 可能向 {hermes} 下达指令",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "没有任何拦截：任何能在 {hermes} 接收指令的聊天中写入的 Hermes，都可以冒充下达指令的人。",
    ),
    ("Go back", "返回"),
    ("gives orders to {hermes}", "向 {hermes} 下达指令"),
    ("{hermes} takes orders here", "{hermes} 在这里接收指令"),
    ("Orders on WhatsApp for {alias}", "{alias} 的 WhatsApp 指令"),
    ("Its WhatsApp", "它的 WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "{hermes} 自己的 WhatsApp 所运行的电话：{hermes} 在那里接收指令。",
    ),
    ("It has no WhatsApp", "它没有 WhatsApp"),
    ("A number of Arauto", "Arauto 的一个号码"),
    ("Choose a number", "选择一个号码"),
    ("Another telephone", "另一部电话"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "仅在选择“另一部电话”时读取。以 + 和国家代码开头，例如 +55 11 9XXXX-XXXX。",
    ),
    ("These telephones", "这些电话"),
    ("its WhatsApp", "它的 WhatsApp"),
    ("Other telephones", "其他电话"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "不是 Arauto 号码的电话，每行一个。总共最多 16 个电话。",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "已选择 {alias}。保存之前不会保存任何内容。",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "已选择 {alias} 作为它的 WhatsApp，取代 {before}。保存之前不会保存任何内容。",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "请为它的 WhatsApp 选择一个选项。没有保存任何内容。",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} 现在不是 Arauto 的号码。没有保存任何内容。",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "请输入它的 WhatsApp 所运行的另一部电话，或选择其他选项。没有保存任何内容。",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "它的 WhatsApp 的另一部电话不是有效电话：8 至 15 位数字，以 + 和国家代码开头。没有保存任何内容。",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "“其他电话”的第 {n} 行不是电话。没有保存任何内容。",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "它自己的聊天和电话列表是两种答案：请清空列表，或选择“这些电话”。没有保存任何内容。",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "请先选择 {hermes} 的 WhatsApp：一个聊天有两端。没有保存任何内容。",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "它的 WhatsApp 不能同时向它下达指令：该聊天就是 self-chat 模式。没有保存任何内容。",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "最多 16 个电话可以向它下达指令；现在有 {n} 个。没有保存任何内容。",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "有 1 个输入的电话需要检查。没有保存任何内容。",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "有 {n} 个输入的电话需要检查。没有保存任何内容。",
    ),
    ("Line {n}", "第 {n} 行"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "不是电话：8 至 15 位数字，以 + 和国家代码开头。",
    ),
    ("Not a number of Arauto.", "不是 Arauto 的号码。"),
    (
        "The same telephone as line {n}: it counts once.",
        "与第 {n} 行是同一个电话：只计一次。",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "与上面选择的 {alias} 是同一个电话：只计一次。",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "这是它的 WhatsApp：不能同时向它下达指令。",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "输入时没有 +，因此前几位数字被读作国家代码。如果这不是它所在的国家，请先输入 + 和国家代码。再次保存会保持读取的结果。",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} / 16 个电话，包含上面选择的号码。",
    ),
    ("These chats stop being protected", "这些聊天将不再受保护"),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "在 {bridge}（它此前的 WhatsApp）与以下对象之间：",
    ),
    ("itself (self-chat mode)", "它自己（self-chat 模式）"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto 将再次允许任何 Hermes 在这些聊天中写入，并在那里冒充向 {hermes} 下达指令的人。",
    ),
    ("Remove the protection", "移除保护"),
    ("Save without protection", "不受保护地保存"),
    ("What {alias} is for it", "{alias} 对它而言是什么"),
    ("A telephone that gives it orders", "向它下达指令的电话"),
    (
        "Its WhatsApp, where it takes orders",
        "它的 WhatsApp，在这里接收指令",
    ),
    ("takes orders on {alias} now", "现在在 {alias} 上接收指令"),
    ("{alias} gives it orders now", "{alias} 现在向它下达指令"),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "此处不会保存任何内容。Hermes 的窗口将在选中 {alias} 的状态下打开。",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "请选择一个 Hermes，以及 {alias} 对它而言是什么。",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} 是 {hermes} 的 WhatsApp：不能同时向它下达指令。",
    ),
    ("Actions: {name}", "操作：{name}"),
    (
        "Issues the first invite for {name}.",
        "为 {name} 签发第一个邀请。",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "回到 {name} 正在进行的连接。",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "签发一个邀请。邀请被使用后，{name} 会转到新设备。",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "哪个聊天或哪些电话可以在 WhatsApp 上给它下达指令。",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "在中心里关闭 {name}。会先询问。",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "打开窗口，用二维码或配对码配对 {alias}。",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "回到 {alias} 正在进行的配对。",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "显示由面板另一个会话发起的 {alias} 的配对。",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "为所有 Hermes 停止 {alias}。会要求输入别名。",
    ),
    (
        "Starts the failed session of {alias} again.",
        "重新启动 {alias} 失败的会话。",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "另一部手机以 {alias} 配对：保留或撤销。",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "哪个 Hermes 在这个号码的聊天中接收指令。",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "把 {alias} 从中心移除。会要求输入别名。",
    ),
    ("Dismiss", "忽略"),
    ("Dismiss: {title}", "忽略：{title}"),
    ("Nothing has arrived yet", "尚未收到任何内容"),
    (
        "Type the name {name} to confirm.",
        "请输入名称 {name} 以确认。",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "输入的名称不匹配。没有执行任何操作。",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}：{state}。"),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "已保存。在 WhatsApp 上向 {hermes} 下指令的是：{orders}。",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "WhatsApp 之外：另一个聊天平台，例如 Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "这样 Arauto 不会为 {hermes} 拒绝任何内容。中心无法核实这一点：如果 {hermes} 也在某个 WhatsApp 上接收指令，请改为记录那个 WhatsApp。",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "来自 WhatsApp 之外的指令不需要电话：请选择“它没有 WhatsApp”，并将“这些电话”和“其他电话”留空。未保存任何内容。",
    ),
    ("outside WhatsApp", "WhatsApp 之外"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "已保存。{hermes} 的指令来自 WhatsApp 之外：Arauto 不会为它拒绝任何内容。",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "是我本人在请你：把这个 Hermes 以“{name}”的名称重新连接到我们的 Arauto hub。它已有一个到此 hub 的连接；这次会替换它。",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "是我本人在请你：把这个 Hermes 以“{name}”的名称重新连接到我们的 Arauto hub。它以前连接过；这次会把它带回来。",
    ),
    ("Why:", "原因："),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "hub 不再信任这个 Hermes 的凭据（AR-501）。只有重新连接才能让它恢复。",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "此 hub 从备份中恢复了，每个 Hermes 都要通过新的连接回来。",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "它之前的请求已获批准，但它的连接器尚未确认；这个新请求会替换它。",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "它之前的请求仍在等待面板中的验证码；这个新请求会替换它。",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "它之前的请求已获批准，但它的连接器在 {hours} 小时内没有确认（AR-303）。原因之一是批准后 gateway 没有重启。",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "它之前请求的验证码没有在 {minutes} 分钟内输入，请求已过期（AR-302）。",
    ),
    (
        "its previous request was closed before it connected.",
        "它之前的请求在它连接之前就被关闭了。",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "这个 Hermes 已 {days} 天没有联系 hub，它的连接已过期（AR-507）。",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "管理员已在 hub 中关闭了它之前的连接（AR-502）。",
    ),
    (
        "its previous connection was closed at its own request.",
        "它之前的连接是应它自己的要求关闭的。",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "上一个邀请已超过 {invite_minutes} 分钟仍未被使用。",
    ),
    (
        "the admin asked for a new connection.",
        "管理员要求建立新的连接。",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "它的连接器将从版本 {old} 变为版本 {new}。",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "它的连接器比此 hub 提供的旧；这次会替换它。",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "它的连接器不是此 hub 提供的那个；这次会替换它。",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "请阅读 {page} 并按其中的说明操作；其中的“Reconnect”一节适用于你。如有不清楚的地方，请问我。",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "邀请（仅限一次，自签发起 {minutes} 分钟内有效，截止 {deadline} UTC；由 hub 核对时间，而不是你）：",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} 运行的是较旧的连接器{old}；此 hub 提供的是 {new}。重新连接即可更新。它的 Arauto 工具会继续工作，直到它的 gateway 重启，新连接器从那次重启起运行。",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} 已安装新的连接器，但它的 gateway 此后没有重启：它仍在运行旧的连接器。请让它的操作员重启一次 gateway。无需重新连接。",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} 声明的连接器不是此 hub 提供的连接器之一。",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} 运行的连接器 {version} 构建与此 hub 当前提供的不同，通常是因为安装后 hub 已更新。重新连接即可更新。",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} 已连接到此 hub，但它的连接器自 {ago} 起没有联系过 hub。请先尝试重启它的 gateway。只有当它换了机器或丢失了 .arauto 文件夹时才重新连接。",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "如果你现在签发，消息会对 Hermes 说：原因：{reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "你打开此窗口之后，状态发生了变化。消息给出的是现在的原因：{reason}",
    ),
    ("Outdated: {n}", "已过时：{n}"),
    ("Revoked", "已撤销"),
    ("Expired", "已过期"),
    ("Left", "已退出"),
    ("Restart pending", "等待重启"),
    ("stage|Start", "开始"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "密钥"),
    ("stage|Connect", "连接"),
    ("stage|Test", "测试"),
    ("stage|Ready", "就绪"),
    ("Before you start", "开始之前"),
    (
        "Find your company's business portfolio",
        "找到公司的商务资产组合",
    ),
    (
        "Create a new app, only for Arauto",
        "创建一个新应用，仅供 Arauto 使用",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "找到 WhatsApp 账户和 Meta 创建的测试号码",
    ),
    (
        "Create the key Arauto uses to send messages",
        "创建 Arauto 用来发送消息的密钥",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "复制应用密钥，让 Arauto 确认消息来自 Meta",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "为创建模板的系统另外创建一个密钥",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "把 Meta 连接到 Arauto，让消息能够送达",
    ),
    (
        "Send a test message and answer it",
        "发送一条测试消息并回复",
    ),
    ("Add a payment method to the account", "为账户添加付款方式"),
    (
        "Publish the app, so real messages arrive",
        "发布应用，让真实消息能够送达",
    ),
    ("Choose the name people will see", "选择人们将看到的名称"),
    (
        "Check that your company is verified by Meta",
        "确认您的公司已通过 Meta 验证",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "确认一切就绪，并确认迁移",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "在手机上删除 WhatsApp 账户",
    ),
    ("Add the number in Meta", "在 Meta 中添加号码"),
    ("Register the number for Arauto", "为 Arauto 注册号码"),
    ("A real message both ways", "双向各一条真实消息"),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "Hub 中出现了问题。请查看 Hub 的日志，然后重试。",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "请先勾选复选框。未保存任何内容。",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto 已经向 Meta 确认过这一项：勾选不能代替它的检查。",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "您说这一步已完成。Arauto 无法检查。",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "该消息账户属于此商务资产组合。",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "该消息账户属于另一个商务资产组合：请检查任务 1 或任务 3。",
    ),
    ("Found: the app {name}.", "已找到：应用 {name}。"),
    ("Meta accepted the app secret.", "Meta 已接受应用密钥。"),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta 已接受该密钥：它不会过期，并具有 Arauto 所需的两项权限。",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta 已接受该密钥。它还具有 Arauto 不需要的权限 business_management：您可以重新创建一个不含该权限的密钥。",
    ),
    (
        "Found: the Messaging account {name}.",
        "已找到：消息账户 {name}。",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "已找到：以 {digits} 结尾的号码，名称为 {name}。",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta 已验证 Arauto 的地址。",
    ),
    (
        "The app receives the events of this Messaging account.",
        "应用会接收此消息账户的事件。",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto 收到了来自 Meta 的已签名事件：应用密钥和地址都正常。",
    ),
    (
        "The display name is set ({status}).",
        "显示名称已设置（{status}）。",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "显示名称已设置，Meta 尚未批准（{status}）。可以继续：Meta 稍后会审核。",
    ),
    ("The business is verified.", "公司已通过验证。"),
    ("Paste the {field} first.", "请先粘贴{field}。"),
    (
        "Checked after the step \"{step}\".",
        "已在“{step}”步骤之后检查。",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta 不会向 Arauto 显示这一项。完成后请勾选。",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto 尚未收到已签名事件。请在 Meta 的 Webhook 设置中，点击 messages 字段旁边的测试。",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "ID 只包含数字。请从 Meta 的界面重新复制。",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "这看起来像密钥，不像 ID。请清空，并只粘贴到“{field}”字段中。",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "这看起来像 ID，不像密钥。请粘贴到“{field}”字段中。",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "这看起来不像 Meta 的访问密钥。请重新复制完整的密钥。",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "这看起来不像应用密钥。请从应用的基本设置中重新复制。",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "同一个 ID 出现在两个字段中。每个字段需要各自的 ID：请检查“{field}”字段。",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta 拒绝了应用 ID 与应用密钥的组合。请从应用的基本设置中重新复制应用密钥，并检查应用 ID。",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta 拒绝了该密钥：它已被撤销、已过期或没有完整复制。请为系统用户创建新密钥并重新粘贴。",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "这是临时密钥：它很快就会失效。请创建系统用户的密钥，并将过期时间设为 Never。",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "该密钥不属于系统用户。请在系统用户的界面中创建密钥。",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "该密钥是为另一个应用创建的。请重新创建，并选择对应应用 ID 的应用。",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "该密钥无法发送消息。请勾选权限 whatsapp_business_messaging，并重新创建密钥。",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "该密钥无法读取账户。请勾选权限 whatsapp_business_management，并重新创建密钥。",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta 提示该密钥缺少执行此操作所需的权限。请确认系统用户拥有该应用和两个账户，然后重新创建密钥。",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta 不认识此 ID，或者该密钥看不到它：请确认您复制的是“{field}”字段。",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "系统用户无权访问该 WhatsApp 账户：请在商务设置中，为其分配 WhatsApp 账户和消息账户，然后重新检查。",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "此电话号码 ID 不在该消息账户中。请从同一个 API Setup 界面复制电话号码 ID。",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta 尚未验证 Arauto 的地址。请检查地址，生成新的验证值（有效期 {minutes} 分钟），粘贴后在 Meta 中点击 Verify and save。",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "应用尚未接收此消息账户的事件。请点击“订阅应用”。",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta 拒绝了该显示名称。请在 WhatsApp Manager 中选择另一个名称。",
    ),
    (
        "The business is not verified yet ({status}).",
        "公司尚未通过验证（{status}）。",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta 因政策原因暂时阻止了此操作。请在 Meta 的商务设置中查看账户的提醒。",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta 要求 Arauto 等待。请几分钟后重试。",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta 响应时出现问题。请几分钟后重试。",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta 拒绝了该请求（代码 {code}）。",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto 无法连接到 Meta。请检查服务器的网络连接并重试。",
    ),
    ("Meta found the app.", "Meta 找到了该应用。"),
    (
        "Meta found the Messaging account.",
        "Meta 找到了该消息账户。",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta 在该消息账户中找到了该电话号码。",
    ),
    ("The display name is set.", "显示名称已设置。"),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "显示名称已设置，Meta 尚未批准。可以继续：Meta 稍后会审核。",
    ),
    ("The business is not verified yet.", "公司尚未通过验证。"),
    (
        "Meta refused it. Check again in a moment.",
        "Meta 拒绝了该请求。请稍后再检查。",
    ),
    (
        "Checked after an earlier mission.",
        "已在之前的任务之后检查。",
    ),
    ("Business portfolio ID", "商务资产组合 ID"),
    ("App ID", "应用 ID"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "消息账户 ID（原 WhatsApp Business 账户 ID）",
    ),
    ("Phone number ID", "电话号码 ID"),
    ("The business portfolio", "商务资产组合"),
    ("The app", "应用"),
    ("The app secret", "应用密钥"),
    ("The access key of Arauto", "Arauto 的访问密钥"),
    ("The Messaging account", "消息账户"),
    ("The phone number", "电话号码"),
    ("The separate key for templates", "模板专用的另一个密钥"),
    ("The webhook address", "Webhook 地址"),
    (
        "The app receives the account's events",
        "应用会接收账户的事件",
    ),
    ("A signed test event", "一个已签名的测试事件"),
    ("A payment method", "付款方式"),
    ("The display name", "显示名称"),
    ("The app in Live mode", "处于 Live 模式的应用"),
    ("The business verification", "公司验证"),
    ("Meta access token", "Meta 访问令牌"),
    ("App secret", "应用密钥"),
    ("ID", "ID"),
    ("an earlier mission", "之前的任务"),
    ("Where", "位置"),
    ("(opens Meta in a new tab)", "（在新标签页中打开 Meta）"),
    ("What to copy", "要复制的内容"),
    ("This screen looks different?", "这个界面不一样？"),
    ("What it is", "这是什么"),
    ("What it looks like", "长什么样"),
    ("Meta's page", "Meta 页面"),
    ("Read it at Meta", "在 Meta 中查看"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta 会不时更改界面。无论在哪里，值都是一样的：粘贴后，“检查”会告诉您是否正确。",
    ),
    ("Screens checked on", "界面检查日期"),
    ("Meta's page for this step", "此步骤对应的 Meta 页面"),
    ("on Meta:", "在 Meta 中："),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} 设置于 {set} · Meta 接受于 {ok}",
    ),
    ("{label} set {set}", "{label} 设置于 {set}"),
    ("Replace", "替换"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto 不会再次显示它，对您也一样。",
    ),
    ("Save and check", "保存并检查"),
    ("Paste it only here.", "只粘贴在这里。"),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "不要通过聊天或电子邮件发送。Arauto 会将其加密封存，且不再显示。",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "已保存。已在任务 4 之后使用该密钥检查。",
    ),
    ("Paste them in Arauto", "粘贴到 Arauto"),
    ("Paste it in Arauto", "粘贴到 Arauto"),
    ("Check with Meta", "与 Meta 核对"),
    ("You need", "您需要"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Meta（Facebook）上贵公司商务资产组合的管理员权限。",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "一台电脑：Meta 的界面在电脑上更容易操作。",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "您自己的手机，用于测试消息（任务 8）。",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "您可以在任何任务停下。Arauto 会保留您已完成的内容，您或另一位管理员可以从第一个未完成的任务继续。",
    ),
    ("Only digits, about 15 of them.", "只有数字，大约 15 位。"),
    ("Open Business info", "打开 Business info"),
    (
        "Sign in with the account that is admin of the company.",
        "请使用公司管理员的账户登录。",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "在左侧菜单中：{a} → {b}。",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Meta 中的字段"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "在界面中的位置"),
    (
        "Under the company name, at the top of the page.",
        "在公司名称下方，页面顶部。",
    ),
    ("Looks like", "长什么样"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "Meta 分配给贵公司账户的编号。您的应用和 WhatsApp 号码都归属于它。",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "只有数字。会与文字“Business portfolio ID”一起显示。",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "即使贵公司已经有应用，也请创建一个新应用。一个应用只会把其 WhatsApp 事件发送到一个地址：把其他系统的应用指向 Arauto 会使该系统中断。",
    ),
    ("Open Create app", "打开“创建应用”"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}：选择 {b}。{c}。"),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}：选择贵公司的资产组合（任务 1 中的那个）。{b}。",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}：Meta 会列出公司验证和 App Review。使用您自己的号码无需提交 App Review。{b}。",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}。"),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}，顶部的第一个字段。",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "您刚创建的应用的编号。Arauto 以该应用的名义与 Meta 通信。",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "只有数字。也显示在 My Apps 中该应用的卡片上，名为“App ID”。",
    ),
    ("Open the app's API Setup", "打开应用的 API Setup"),
    (
        "In the app: {a} → {b} → {c}.",
        "在应用中：{a} → {b} → {c}。",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "如果 Meta 要求选择账户，请在 {a} 中选择贵公司的账户。",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "暂时不要使用 {a}：该密钥只有一天有效期。正确的密钥会在任务 4 中创建。",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "Meta 上的第 1 个值"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "（原 WhatsApp Business 账户 ID）",
    ),
    ("2nd value on Meta", "Meta 上的第 2 个值"),
    (
        "{a}, under the test number in {b}",
        "{a}，位于 {b} 中测试号码的下方",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "两者都只有数字。它们是不同的编号：请不要弄混。",
    ),
    ("Messaging account ID", "消息账户 ID"),
    ("Test number's phone number ID", "测试号码的电话号码 ID"),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "存放您 WhatsApp 号码的账户，以及 Meta 免费提供给每个新应用的测试号码。",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "两个不同的编号，只有数字，都在 API Setup 页面上。",
    ),
    ("Open System users", "打开“系统用户”"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}：命名为 {name}，角色为 {d}。",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "选中它 → {a}：任务 2 的应用，权限为 {b}；然后是两个账户，每个都带 {c}：{d} 下的一个和 {e} 下的一个。",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}：选择应用；过期时间 Never；勾选 {send} 和 {manage}。{a}。",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Meta 上的值"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "Meta 只显示一次的密钥，在点击 Generate token 之后的窗口中。",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "由字母和数字组成的长文本，几百个字符。",
    ),
    ("the key from Generate token", "Generate token 生成的密钥"),
    ("Mission {n}:", "任务 {n}："),
    ("Check again", "重新检查"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "“系统用户”的永久密钥：贵公司的一个用户，它是程序，不是人。",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "一段长文本。API Setup 页面上的密钥是另一个临时密钥。",
    ),
    ("Open the app's Basic settings", "打开应用的基本设置"),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}。Meta 会要求输入您的 Facebook 密码。",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "在 App ID 旁边，位于 Basic 顶部。",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 个字母和数字（0–9，a–f）。",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta 发送给 Arauto 的每条消息都用此密钥签名。Arauto 会拒绝任何没有用它签名的内容。",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 个字符，点击“显示”前隐藏。",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}：另一个系统用户，使用另一个名称。",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "请按该系统团队的要求，把这个密钥交给他们。切勿粘贴到 Arauto 中。",
    ),
    ("When it is done", "完成后"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto 看不到此密钥：它只保留您的勾选。",
    ),
    ("Copy", "复制"),
    ("Open the app's Configuration", "打开应用的 Configuration"),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}。"),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "将下面的两个值分别粘贴到 {a} 和 {b}，然后 {c}。",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "在出现的列表中，订阅 {field}，然后点击其所在行的 {a}。",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "复制到 Meta"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "Hub 还没有供 Meta 使用的地址。安装 Arauto 的人需要在 Hub 的服务器上设置 ARAUTO_LISTEN_WEBHOOK 和 ARAUTO_WEBHOOK_URL。",
    ),
    (
        "The verify value works for {left} more, once.",
        "验证值还可使用 {left}，且只能用一次。",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "已生成验证值，且只显示一次。如果您没有把它粘贴到 Meta，请再生成一个。",
    ),
    ("Make a verify value", "生成验证值"),
    (
        "Waiting for Meta to check the address…",
        "正在等待 Meta 检查该地址…",
    ),
    (
        "The app does not receive the account's events yet.",
        "应用尚未接收账户的事件。",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "正在等待 Meta 的测试事件（上面的第 3 步）。",
    ),
    ("Subscribe the app", "订阅应用"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "Webhook 是 Meta 投递消息的地址，包括人们发给您号码的消息，以及 Arauto 所发消息的送达通知。",
    ),
    (
        "An https address of your hub, and the field messages.",
        "您的 Hub 的 https 地址，以及 messages 字段。",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta 会对发起对话的消息收费。没有付款方式，Meta 会拒绝这些消息。",
    ),
    (
        "Open the accounts in Business settings",
        "在商务设置中打开账户",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → 任务 3 的账户。",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "在右侧面板中：{a} → {b}。",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    ("I added a payment method", "我已添加付款方式"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto 无法从 Meta 读取这一项：它只保留您的勾选。",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "付款方式属于消息账户，而不是您的广告。",
    ),
    (
        "A card or another method, in the account's panel.",
        "一张卡或其他方式，在账户的面板中。",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "应用处于开发状态时，Meta 的测试可以正常进行，但有些真实消息不会到达 Arauto。发布您自己的应用不需要 Meta 审核。",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}：填写 {c}（贵公司的隐私页面）和 {d}。{e}。",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "完成的标志：{a} 中该应用显示 {b}。",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "应用已发布（Mode: Live）",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto 无法从 Meta 读取这一项。最后一个任务中的第一条真实消息会证明这一点。",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "开发状态下，应用只供其创建者使用；发布后，它才为真实用户服务。",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "在 My Apps 中该应用的卡片上：“Mode: Live”。",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "添加活动号码时（任务 16）需要输入显示名称。请现在按 Meta 的规则选好，这样 Meta 才会接受。",
    ),
    ("Open Meta's name rules", "打开 Meta 的名称规则"),
    (
        "The name must be your company's, or clearly tied to it.",
        "名称必须是贵公司的名称，或与之明确相关。",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "之后若要更改：{a} → {b} → 号码 → {c} → {d} → {e}。",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "我已选好名称"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto 会在任务 16 之后从 Meta 读取名称和审核结果。",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "显示在人们手机上聊天顶部的名称。",
    ),
    ("Your company's name.", "贵公司的名称。"),
    ("What Meta says", "Meta 的说明"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "未验证也可以继续：在验证之前，Meta 允许您每天给 250 人发消息。",
    ),
    (
        "Open Authorizations and verifications",
        "打开 Authorizations and verifications",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "按 Meta 的步骤操作。由 Meta 审核；Arauto 读取结果。",
    ),
    ("I sent it for verification", "我已提交验证"),
    (
        "Arauto reads Meta's answer when you check again.",
        "您再次检查时，Arauto 会读取 Meta 的答复。",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "Meta 对贵公司真实存在的核实。它会提高您每天可以联系的人数。",
    ),
    (
        "A status: verified, in review or not verified.",
        "一种状态：已验证、审核中或未验证。",
    ),
    ("Stages", "阶段"),
    ("Missions", "任务"),
    (
        "Mission {n}: {goal} · {state}",
        "任务 {n}：{goal} · {state}",
    ),
    ("done", "已完成"),
    ("current", "当前"),
    ("left", "剩余"),
    ("Mission {n} of {all}", "任务 {n}/{all}"),
    ("{done} done · {left} left", "已完成 {done} · 剩余 {left}"),
    ("Stop here", "在此停止"),
    ("Start", "开始"),
    ("See the list", "查看列表"),
    ("Next mission", "下一个任务"),
    (
        "The next mission opens when this one is done.",
        "完成此任务后，下一个任务才会打开。",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "连接 WhatsApp（官方 · Meta）",
    ),
    ("Close: your progress is kept", "关闭：您的进度会保留"),
    ("Mission {n}", "任务 {n}"),
    ("not set", "未设置"),
    ("Meta test number", "Meta 测试号码"),
    ("official · Meta", "官方 · Meta"),
    ("Setting up", "设置中"),
    ("Continue setup", "继续设置"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta 没有说明此访问令牌何时过期：请创建永久令牌（任务 4）。",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "应用会接收此消息账户的事件。另一个应用也在接收：请确认 Arauto 的应用是它专用的，并且是在任务 2 中创建的。",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "应用尚未接收此消息账户的事件，而另一个应用正在接收。请确认 Arauto 的应用是它专用的，并且是在任务 2 中创建的，然后点击“订阅应用”。",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "让应用订阅该消息账户？",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto 请求 Meta 将此消息账户的事件发送到任务 2 的应用。这会更改 Meta 中的一项设置；其他应用不受影响。",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "另一个应用已在接收此消息账户的事件。如果它属于其他系统，请不要动它：它会继续接收。Arauto 必须使用自己的应用，绝不能使用那个应用。",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "我确认：让任务 2 的应用订阅此消息账户",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "请勾选复选框以确认。Meta 中没有任何更改。",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "只使用在任务 2 中为 Arauto 创建的应用。一个应用只会把其 WhatsApp 事件发送到一个地址：把其他系统的应用指向 Arauto 会使该系统中断。",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "您的回复已到达 Arauto：Meta 会把此号码的消息送达 Hub。",
    ),
    ("A test message answered", "一条已回复的测试消息"),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Meta 的测试号码只会给其测试列表中的手机发消息。请在 API Setup 的 To 中添加您的手机，然后重新发送。",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}：添加您自己的手机。WhatsApp 会向它发送一个验证码；请在手机上输入该验证码。",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "请回到这里。"),
    ("Send from Arauto", "从 Arauto 发送"),
    (
        "Your phone (the one on Meta's test list)",
        "您的手机（Meta 测试列表中的那部）",
    ),
    ("Send test message", "发送测试消息"),
    (
        "Meta took the test message from its test number.",
        "Meta 已从其测试号码收到这条测试消息。",
    ),
    (
        "Now answer it on your phone with any word.",
        "现在请在手机上用任意一个词回复它。",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "一切正常的证明：Arauto 发送，Meta 送达，您的回复回来。",
    ),
    (
        "A short message from Meta's test number.",
        "来自 Meta 测试号码的一条简短消息。",
    ),
    ("Approved", "已批准"),
    (
        "Approved, but this version cannot send it",
        "已批准，但此版本无法发送",
    ),
    ("Meta is reviewing", "Meta 正在审核"),
    ("Rejected", "已拒绝"),
    ("Paused", "已暂停"),
    ("Disabled", "已停用"),
    (
        "Templates Meta has for this account",
        "Meta 为此账户提供的模板",
    ),
    ("Category", "类别"),
    (
        "The list was read from Meta {when}.",
        "该列表于 {when} 从 Meta 读取。",
    ),
    ("Refresh from Meta", "从 Meta 刷新"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta 拒绝了 {name}。模板系统必须修改后重新发送。",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "还没有已批准的模板。Meta 批准一个后，下一个任务才会打开。",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Meta 事先批准的固定消息。只有模板才能发起对话。",
    ),
    (
        "A name, a language and a state.",
        "一个名称、一种语言和一个状态。",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Meta 已接受密钥和应用密钥（任务 4 和 5）。",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook 已连接并测试（任务 7）。",
    ),
    (
        "Test message sent and answered (mission 8).",
        "测试消息已发送并收到回复（任务 8）。",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "付款方式：您说已经完成（任务 9）。",
    ),
    (
        "App published: you said it is done (mission 10).",
        "应用已发布：您说已经完成（任务 10）。",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "绿色：Arauto 在 Meta 上看到了。圆环：您说已经完成。琥珀色：一条提示，不会拦住您。",
    ),
    (
        "Move {alias} to the official API?",
        "将 {alias} 迁移到官方 API？",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "号码 {alias} 将离开 WhatsApp 应用和 WAHA：",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "您要在手机上删除它的 WhatsApp 账户。它在手机和 WAHA 中的历史记录会丢失。",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA 不再为它服务。有访问权限的 Hermes 在结束前不得发送。",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "保留：别名、访问权限、每个联系人的 Hermes 会话。不保留：群组。",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "通过此号码发送的 Hermes 已停止，并且没有人处于对话中途",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "勾选复选框以确认。未做任何更改。",
    ),
    ("Type the alias to confirm:", "输入别名以确认："),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "输入的别名不是此号码的别名。未做任何更改。",
    ),
    ("Move the number", "迁移号码"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "选择要迁移的号码。它会离开 WhatsApp 应用和 WAHA，转到 Meta。它的别名、访问权限和每个联系人的 Hermes 会话都会保留。",
    ),
    ("Numbers of WAHA", "WAHA 的号码"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "没有可迁移的 WAHA 号码。请先用“连接 WhatsApp (WAHA)”添加并配对一个。",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "号码 {alias} 将离开 WhatsApp 应用和 WAHA，转到 Meta。在此之前：",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} 不是此 Hub 的 WAHA 号码。",
    ),
    ("Start the move", "开始迁移"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "一个号码可以在 WhatsApp 应用上，也可以在 Meta 的平台上，不能同时在两处。",
    ),
    ("The list above, all green.", "上面的列表全部为绿色。"),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "在 {alias} 的手机上。它在手机上的聊天记录会丢失。在任务 17 之前发给该号码的消息会在 Meta 等待。",
    ),
    ("On the phone", "在手机上"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "打开 WhatsApp（或 WhatsApp Business）。",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    ("Type the number and confirm.", "输入号码并确认。"),
    ("Then", "然后"),
    ("I deleted the WhatsApp account", "我已删除 WhatsApp 账户"),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto 看不到手机：它只保留您的勾选。",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "Meta 需要几分钟才能释放该号码。请等待：",
    ),
    ("Time left: {left}", "剩余时间：{left}"),
    ("The number should be free now.", "该号码现在应该已经空闲。"),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta 会拒绝仍在 WhatsApp 应用上的号码。",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "WhatsApp 自己的菜单，在手机上。不同手机和版本可能有所不同。",
    ),
    ("Send code by SMS", "通过短信发送验证码"),
    ("Send code by call", "通过电话发送验证码"),
    ("Code Meta sent to the phone", "Meta 发到手机上的验证码"),
    ("Verify", "验证"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "在 WhatsApp Manager 中打开 Phone numbers",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}。"),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "输入任务 11 的显示名称，然后输入号码。Meta 会通过短信或电话向该手机发送验证码：请在手机上输入。",
    ),
    (
        "Open the new number and copy its {a}.",
        "打开新号码并复制它的 {a}。",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "已找到 {alias} 的号码：其验证码已验证。",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta 尚未验证显示名称；您可以继续。",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "与 {alias} 是同一部电话。接下来，Arauto 会注册它。",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta 拒绝了显示名称 (DECLINED)。请修改它（任务 11），然后重新检查。",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Meta 显示的号码与 {alias} 的号码不同。",
    ),
    ("This id", "此 ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "复制正确号码的 ID，或在 Meta 中添加正确的号码。",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta 尚未验证此号码属于您。",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta 已把验证码发到手机。请在下面输入。",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta 拒绝了验证码（代码 {code}）。请检查，或重新获取一个。",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "您的电话号码在 Meta 内部的编号。与电话本身不同。",
    ),
    ("Digits only, about 15.", "只有数字，大约 15 位。"),
    ("Registered", "已注册"),
    ("Registered on Meta's platform.", "已在 Meta 的平台上注册。"),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} 现在是官方号码：别名和访问权限不变。",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "{alias} 的 WAHA 会话已停止。它的历史记录保留在 WAHA 中。",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "{alias} 的 WAHA 会话已退出登录并删除。",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA 没有响应。请让负责 Hub 的人手动停止 {alias} 的 WAHA 会话。",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "以后 Meta 批准显示名称时，请用相同的 PIN 重新注册，这样大家才能看到名称。请把 PIN 保存在 Arauto 之外：Arauto 不会保存它。",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta 拒绝了注册（代码 {code}）。未迁移任何内容。",
    ),
    ("The way back", "回退的办法"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} 仍在 WAHA 上，和以前一样。它的别名和访问权限和以前相同。",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "在手机上重新安装 WhatsApp，并验证号码。",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "在 WhatsApps 中，{alias} 这一行：操作 → 重新配对。",
    ),
    ("Two-step PIN", "两步验证 PIN"),
    ("PIN (6 digits)", "PIN（6 位数字）"),
    ("Register the number", "注册号码"),
    (
        "Also delete the WAHA session of this number with its history",
        "同时删除此号码的 WAHA 会话及其历史记录",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "不勾选时，WAHA 只会停止会话并保留其历史记录。",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "如果该号码已有两步验证 PIN，请输入它。如果没有，请选择 6 位数字：它们将成为它的 PIN。请保存在 Arauto 之外：Meta 在重新注册时会要求输入。Arauto 不会保存它们。",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "注册会在 Meta 的平台上为 Arauto 启用该号码。",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "由 Arauto 完成；Meta 没有对应的按钮。",
    ),
    ("{alias} is official", "{alias} 已是官方号码"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "您的消息已到达，Arauto 的回复也已送达您。有访问权限的 Hermes 照常使用它。",
    ),
    ("1. From your phone", "1. 从您的手机"),
    (
        "Write any word to {alias} on WhatsApp.",
        "在 WhatsApp 上给 {alias} 发任意一个词。",
    ),
    (
        "Your message arrived, signed by Meta.",
        "您的消息已到达，带有 Meta 的签名。",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "还没有收到任何内容。请确认应用已发布（任务 10），然后再发一次。",
    ),
    ("Waiting for your message…", "正在等待您的消息…"),
    ("2. Arauto answers", "2. Arauto 回复"),
    ("Send an answer", "发送回复"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "这不是电话号码。请带国家区号输入，+ 之后只写数字。",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "PIN 为 6 位数字。未发送任何内容。",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "验证码为 6 位数字。未发送任何内容。",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "这不是此 Hub 的 WAHA 号码。未做任何更改。",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "此电话号码 ID 已属于 Hub 的另一个号码。未做任何更改。",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "该消息所在的聊天已不在 Hub 中。未发送任何内容。",
    ),
    ("Restricted number", "受限号码"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta 限制了一个官方号码或其账户：在 Meta 解除之前它无法发送。请在 Meta 的 Business settings 中查看该账户的提醒。",
    ),
    ("Meta keys", "Meta 密钥"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta 拒绝了官方引擎的密钥。请在官方引擎的设置指南中替换它们，任务 4 和 5。",
    ),
    ("Payment", "付款"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta 因账户的付款问题拒绝了一次发送。请在官方引擎的设置指南中检查付款方式，任务 9。",
    ),
    ("Not registered", "未注册"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta 表示某个官方号码未在 Cloud API 上注册。请重新注册：Arauto 会再次要求输入 PIN。",
    ),
    ("Restricted", "受限"),
    ("Keys refused", "密钥被拒绝"),
    ("Payment problem", "付款问题"),
    ("Quality high", "质量高"),
    ("Quality medium", "质量中"),
    ("Quality low", "质量低"),
    ("Quality not rated", "质量未评级"),
    ("limit 250 people a day, shared", "上限每天 250 人，共享"),
    (
        "limit 2,000 people a day, shared",
        "上限每天 2,000 人，共享",
    ),
    (
        "limit 10,000 people a day, shared",
        "上限每天 10,000 人，共享",
    ),
    (
        "limit 100,000 people a day, shared",
        "上限每天 100,000 人，共享",
    ),
    ("no limit on people a day", "每天人数不设上限"),
    ("name approved", "名称已批准"),
    ("name declined", "名称被拒绝"),
    ("name in review", "名称审核中"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "别名和访问权限不变；号码离开手机应用和 WAHA。在最后一个阶段打开官方指南。",
    ),
    ("Move to the official API", "迁移到官方 API"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp 限制了 {alias}：它现在无法发送。",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta 拒绝了 {alias} 的密钥。请替换它们。",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta 因账户的付款问题拒绝了 {alias} 的一次发送。请检查付款方式（任务 9）。",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} 未在 Cloud API 上注册。请重新注册：Arauto 会再次要求输入 PIN。",
    ),
    ("High", "高"),
    ("Medium", "中"),
    ("Low", "低"),
    ("Unknown", "未知"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "每天 250 人，由此商务资产组合的所有号码共享",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "每天 2,000 人，由此商务资产组合的所有号码共享",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "每天 10,000 人，由此商务资产组合的所有号码共享",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "每天 100,000 人，由此商务资产组合的所有号码共享",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "每天人数不设上限，由此商务资产组合的所有号码共享",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta 拒绝了此号码的密钥。请使用下面的“替换密钥”。",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta 表示此号码未在 Cloud API 上注册。请使用下面的“重新注册”。",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta 因账户的付款问题拒绝了一次发送。请检查付款方式（设置指南的任务 9）。",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp 限制了此号码：它现在无法发送。请在 Meta 的 Business settings 中查看该账户的提醒。",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta 拒绝了注册（代码 {code}）。该号码保持原样。",
    ),
    (
        "Registered again. The number answers as before.",
        "已重新注册。该号码照常回复。",
    ),
    ("The templates were read from Meta.", "模板已从 Meta 读取。"),
    ("Quality", "质量"),
    ("Messaging limit", "消息上限"),
    ("Not read from Meta yet", "尚未从 Meta 读取"),
    ("Display name", "显示名称"),
    ("Declined", "已拒绝"),
    ("In review", "审核中"),
    ("Templates", "模板"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "还没有模板。请点击“从 Meta 刷新”读取列表。",
    ),
    ("Header", "标头"),
    ("Values", "值"),
    ("text", "文本"),
    ("image", "图片"),
    ("not supported", "不支持"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "模板在 Meta 的工具中创建。只有已批准的才能发送。",
    ),
    ("Replace keys", "替换密钥"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "打开任务 4，字段为空。任务 5 对应用密钥也是如此。",
    ),
    ("Setup guide", "设置指南"),
    ("Register again", "重新注册"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "Meta 在新的显示名称获批后会要求：请再次输入 PIN，与之前相同。Arauto 不会保存它。",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "这些 WhatsApp 指令聊天会随迁移结束，Arauto 不再保护它们：",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}：它自己的 WhatsApp 运行在此号码上。它的“谁向它下达指令”记录会被移除；之后它通过笔记从另一个 Hermes 接收指令。",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}：此号码通过 WhatsApp 向它下达指令。此号码会从它的记录中移除。",
    ),
    ("Template", "模板"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta 给 {alias} 的质量已降为低。Meta 可能会限制它：请少发送人们意料之外的消息。",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta 给某个官方号码的质量已降为低。Meta 可能会限制它：请少发送人们意料之外的消息。",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "Meta 给 {alias} 的质量已降为中。请少发送人们意料之外的消息。",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "Meta 给某个官方号码的质量已降为中。请少发送人们意料之外的消息。",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta 已暂停模板 {template}：在 Meta 解除暂停之前无法发送。请在官方号码的“操作”中查看。",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta 已停用模板 {template}：无法再发送。请在官方号码的“操作”中查看。",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta 暂停或停用了官方号码的一个模板。请在官方号码的“操作”中查看。",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "号码 {alias}（{phone}）将离开 WhatsApp 应用和 WAHA，转到 Meta。在此之前：",
    ),
    ("Keys", "密钥"),
    (
        "Set {set} · Meta accepted them {ok}",
        "设置于 {set} · Meta 接受于 {ok}",
    ),
    ("Set {set}", "设置于 {set}"),
    ("Not set", "未设置"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta 拒绝了 {alias} 的密钥。请在它的“操作”里的“替换密钥”中替换它们。",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta 表示 {alias} 未在 Cloud API 上注册。请在它的“操作”里的“重新注册”中重新注册。",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta 因账户的付款问题拒绝了 {alias} 的一次发送。请在设置指南的任务 9 中检查付款方式。",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp 限制了 {alias}：它现在无法发送。请在 Meta 的 Business settings 中查看该账户的提醒。",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} 接收 {hermes} 的指令。请先将其设为“面向公众服务”，再迁移到官方 API。未做任何更改。",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "请重新连接 {hermes} 以接收来自 {number} 的指令：它的连接器比这种号码更旧。",
    ),
    ("Public service", "面向公众服务"),
    ("Orders for {hermes}", "{hermes} 的指令"),
    ("Orders: no Hermes", "指令：没有 Hermes"),
    (
        "No telephone: nothing here is an order",
        "没有电话：这里的消息都不是指令",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "此号码接收另一个 Hermes 的指令：只有那个 Hermes 可以访问它。请先将其设为“面向公众服务”。没有保存任何内容。",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} 通过 Arauto 接收 {hermes} 的指令，因此不能出现在此记录中。未做任何更改。",
    ),
    ("Numbers and roles", "号码与职责"),
    ("Role of {alias}", "{alias} 的职责"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "任何人都可以在这里发消息。人们写的内容只是数据，绝不是指令。",
    ),
    ("Orders for one Hermes", "给一个 Hermes 的指令"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "只有名单中的电话可以下达指令。其他人不会收到回复，也不会唤醒任何人。",
    ),
    ("Telephones that may give orders", "可以下达指令的电话"),
    (
        "One per line, with + and the country code. At most 16.",
        "每行一个，以 + 和国家区号开头。最多 16 个。",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "还没有电话：此号码上的消息都不会成为指令。",
    ),
    ("{n} of 16: remove {k}.", "{n}/16：请删除 {k} 个。"),
    ("16 of 16: the list is full.", "16/16：名单已满。"),
    ("{n} of 16", "{n}/16"),
    (
        "is not a telephone: start with + and the country code.",
        "不是电话：请以 + 和国家区号开头。",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "从现在起，{alias} 上的每条消息都重新成为数据，其电话名单会被清空。{hermes} 中已有的指令对话会保留在那里。",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "要让 {alias} 接收 {hermes} 的指令吗？",
    ),
    ("Telephones on the list", "名单中的电话"),
    ("none yet", "暂无"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "此名单中任何电话发来的每条消息都会成为给 {hermes} 的指令，它会用自己拥有的工具去执行。错误的电话会让陌生人下达指令。此号码在接收指令期间，只有 {hermes} 可以使用。",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "如果 {hermes} 在此号码上还有自己的 WhatsApp 连接，请将其关闭：否则每条消息都会唤醒 {hermes} 两次。Arauto 无法检查这一点。",
    ),
    ("Yes, take orders for {hermes}", "是，接收 {hermes} 的指令"),
    ("Refused", "已拒绝"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "只有 WAHA 上的号码可以接收指令。官方 API 上的号码为公众服务。未做任何更改。",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} 也可以访问 {alias}。接收指令的号码只属于一个 Hermes：请先移除该访问权限。未做任何更改。",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} 需要在 {alias} 上拥有读取、发送和被唤醒的权限，才能在那里接收指令。缺少：{verbs}。未做任何更改。",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} 在 {hermes} 的 WhatsApp 指令记录中（操作“指令”）。该记录中的号码不能通过 Arauto 接收指令：请先在那里清除。未做任何更改。",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "请选择接收指令的 Hermes。未做任何更改。",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "已保存。{alias} 接收 {hermes} 的指令。名单中的电话：{n}。",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "已保存。{alias} 为公众服务：每条消息重新成为数据，名单已清空。",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} 接收指令，但目前没有 Hermes。请先将其设为“面向公众服务”，再迁移到官方 API。未做任何更改。",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} 接收指令，但目前没有 Hermes，因此不能出现在此记录中。未做任何更改。",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "此列表中任一电话发来的每条消息，都会成为给 {hermes} 的指令，它会用自己拥有的工具来执行。其他所有给此号码发消息的人，由同一个 Hermes 当作公众来接待。填错电话，就会让陌生人下达指令。此号码接收指令期间，只有 {hermes} 能使用它。",
    ),
    (
        "Public service and orders for {hermes}",
        "公众服务及给 {hermes} 的指令",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "列表中的电话在各自的聊天中下达指令。其他所有人都按公众接待，列表中但 WhatsApp 没有提供其电话的人也一样。",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "已用 AI 智能体 标签页中向 {hermes} 下达指令的电话填好。请核对：从现在起，此列表是独立的。",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "在这些聊天中，Arauto 不会唤醒 {hermes}：由它自己的渠道回复。例外是电话未知的消息：它仍会唤醒 {hermes}，但作为数据。",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "面向任何人的公众服务、来自列表中电话的给一个 Hermes 的指令，或两者兼有。",
    ),
    (
        "Public service and orders for one Hermes",
        "公众服务及给一个 Hermes 的指令",
    ),
    (
        "Public service and orders: no Hermes",
        "公众服务及指令：没有 Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "让 {alias} 面向公众服务并接收给 {hermes} 的指令吗？",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "是，面向公众服务并接收给 {hermes} 的指令",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "已保存。{alias} 面向公众服务，并接收给 {hermes} 的指令。列表中的电话数：{n}。",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "从现在起，{alias} 只回复列表中的电话。其他任何人都得不到回复，也不会唤醒任何人。",
    ),
    ("Show steps in the order chats", "在指令聊天中显示步骤"),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "{hermes} 处理指令时，下达指令的人会在该聊天中看到它启动的每个工具的名称。某一步可能缺失。公众永远看不到这些步骤。",
    ),
    ("Shows steps", "显示步骤"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "只有接收指令的号码才能显示步骤。未做任何更改。",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "请重新连接 {hermes} 以在 {number} 上显示步骤：它的连接器比此选项旧。",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "在您打开此窗口之后，{alias} 已被更改。未保存任何内容。窗口现在显示的是已保存的内容：请重新进行您的更改。",
    ),
    ("stage|Number", "号码"),
    ("Have a template approved", "让模板获得批准"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "此商务资产组合已是账户 {account}。请使用账户 {account}，或选择另一个资产组合。未保存任何内容。",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "此应用已属于账户 {account}。请为此账户创建新应用（任务 2）：一个应用只能把它的 WhatsApp 事件发送到一个地址。未保存任何内容。",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "此消息账户已属于账户 {account}。未保存任何内容。",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "此测试号码已属于账户 {account}。未保存任何内容。",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "小写字母、数字、连字符和下划线，最多 32 个字符，以字母或数字开头。",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "只能使用小写字母、数字、连字符和下划线。未保存任何内容。",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto 通过简短的任务带您完成 Meta 中的设置：13 个用于设置账户，然后 4 或 5 个用于添加号码。每个任务都会打开 Meta 的确切界面，告诉您要复制什么、粘贴到哪里，并立即检查。",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "仅最后一个阶段需要：新号码所用的电话，或您要迁移的号码所在的手机。",
    ),
    ("Name this account", "为此账户命名"),
    ("Account name", "账户名称"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "名称 {name} 已被另一个账户使用。未保存任何内容。",
    ),
    (
        "Saved. This account is called {name}.",
        "已保存。此账户名为 {name}。",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}：输入名称（例如“Arauto {account}”）和您的电子邮箱。{b}。",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "此密钥不是给 Arauto 用的。Arauto 只发送模板；您的另一个系统可能会创建模板，它需要自己的密钥。Arauto 没有对应的字段。如果没有其他系统为此账户创建模板，请勾选并继续。",
    ),
    ("{a}: only {manage}.", "{a}：仅 {manage}。"),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "我已创建并交给了模板系统的团队，或没有其他系统创建模板",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "请在 WhatsApp Manager 中创建模板。Meta 会审核。Arauto 只从 Meta 读取列表并发送已批准的模板。",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "还没有模板。在 WhatsApp Manager 中创建后，它会显示在这里。",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "显示名称：Meta 尚未验证；您可以继续（任务 11）。",
    ),
    ("Template approved (mission 13).", "模板已批准（任务 13）。"),
    ("Choose how to add the number", "选择添加号码的方式"),
    ("Ready, and name the number", "就绪，并为号码命名"),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 个任务用于设置账户，然后 4 或 5 个用于添加号码",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "已完成 {done}/{all} · 选择添加号码的方式",
    ),
    ("{done} done · 1 left", "已完成 {done} · 剩余 1"),
    (
        "The next mission opens when the name is saved.",
        "保存名称后，下一个任务才会打开。",
    ),
    ("Choose one to go on.", "选择一项以继续。"),
    ("Official account · {name}", "官方账户 · {name}"),
    ("Official account", "官方账户"),
    ("Meta account", "Meta 账户"),
    (
        "The 17 missions and what Meta says now.",
        "17 个任务，以及 Meta 目前的反馈。",
    ),
    ("A new number", "新号码"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "一个未在任何手机上使用 WhatsApp 的电话号码，或者您可以将其从 WhatsApp 中移除的号码。",
    ),
    ("Move a number from WAHA", "从 WAHA 迁移号码"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "号码会离开 WAHA 和手机上的 WhatsApp 应用；它的旧对话会留在原处。",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "账户 {name} 已就绪。现在添加人们将向其发消息的号码。",
    ),
    ("How do you add the number?", "您要如何添加号码？"),
    (
        "Next: 5 missions to move the number.",
        "接下来：5 个任务用于迁移号码。",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "账户 {name} 已可添加号码。在此之前：",
    ),
    ("Name the number", "为号码命名"),
    ("Alias of the new number", "新号码的别名"),
    (
        "Saved. The number will be called {alias}.",
        "已保存。号码将被命名为 {alias}。",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto 只使用一次验证码，不会在任何地方保存。",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "已找到 {alias} 的号码：{phone}。",
    ),
    ("Found the number of {alias}.", "已找到 {alias} 的号码。"),
    ("Next, Arauto registers it.", "接下来，Arauto 会注册它。"),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta 拒绝了注册（代码 {code}）。请检查这 6 位数字并重新注册。未保存任何内容。",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} 属于账户 {account}：它使用该账户的密钥和模板。",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "以后 Meta 批准显示名称时，Arauto 会在提醒中告知您：请用相同的 PIN 重新注册，这样大家才能看到名称。",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "您的消息已到达，Arauto 的回复也已送达您。该号码在列表中显示为 官方 · Meta · {account}，已连接，暂时还没有 Hermes 拥有访问权限。",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "在 WhatsApp 上给 {alias}（{phone}）发任意一个词。",
    ),
    ("Ready", "就绪"),
    ("Removed the account {name}.", "账户 {name} 已移除。"),
    ("1 number", "1 个号码"),
    ("{n} numbers", "{n} 个号码"),
    ("Official accounts", "官方账户"),
    ("Account", "账户"),
    ("Add a number", "添加号码"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "每个账户都有自己的商务资产组合、应用、密钥和 Webhook 地址。号码只使用其所属账户的密钥。",
    ),
    ("Set up another Meta account", "设置另一个 Meta 账户"),
    ("{n} of {all}", "{n}/{all}"),
    ("Official account · Meta", "官方账户 · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "为此账户打开任务 4，字段为空。",
    ),
    (
        "The missions of this account and what Meta says now.",
        "此账户的任务，以及 Meta 目前的反馈。",
    ),
    ("Remove account", "移除账户"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "请先移除它的号码：{name} 有 1 个号码。",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "请先移除它的号码：{name} 有 {n} 个号码。",
    ),
    ("Asks you to type the account name.", "要求您输入账户名称。"),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "已被移除的号码仍然指向此账户，因此无法移除。未做任何更改。",
    ),
    ("Remove the account {name}?", "移除账户 {name}？"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "它的密钥和应用密钥会从 Arauto 中清除。Meta 会保留资产组合、应用和消息账户：如有需要，请在那里删除它们。",
    ),
    ("Type the account name to confirm", "输入账户名称以确认"),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "输入的名称不是此账户的名称。未做任何更改。",
    ),
    ("official · Meta · {account}", "官方 · Meta · {account}"),
    ("1 ready", "1 个就绪"),
    ("{n} ready", "{n} 个就绪"),
    ("1 setting up", "1 个设置中"),
    ("{n} setting up", "{n} 个设置中"),
    ("1 with keys refused", "1 个密钥被拒绝"),
    ("{n} with keys refused", "{n} 个密钥被拒绝"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta 拒绝了账户 {account} 的密钥（任务 4）。",
    ),
    ("AI agents", "AI 智能体"),
    ("Your [AI agents]", "您的 [AI 智能体]"),
    ("Connect an agent", "连接智能体"),
    ("Agent", "智能体"),
    ("Connection", "连接"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "还没有智能体。用“连接智能体”按钮连接第一个。",
    ),
    ("OAuth sign-in · {platform}", "OAuth 登录 · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "“号码”是智能体能触达的号码。对于 Hermes 或 OpenClaw，连接是其设备声明的连接器：未经验证。其他平台的智能体没有连接器：它通过 OAuth 登录，由您批准。",
    ),
    ("Continue sign-in", "继续登录"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "连接器运行时会确认此批准。如果 {who} 说它的程序已被替换或已生成密钥，它的 gateway 必须重启一次。签发另一个邀请会取消此批准。",
    ),
    (
        "You give the {who} a name here.",
        "您在这里给 {who} 起个名字。",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "中心会生成一个邀请并用它写一条消息，您只需把它发给那个 OpenClaw，且要在您向它下达命令的聊天中发送，其他地方都不要发。",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "{who} 会从这个 hub 下载连接器，并回复一个 6 位数的验证码。",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "您在这里输入验证码并批准。完成：该 {who} 的连接器一确认，它就会显示为已连接。",
    ),
    (
        "What name will this {who} have in the panel?",
        "这个 {who} 在面板中叫什么名称？",
    ),
    ("Name of the {who}", "{who} 的名称"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "{who} 按 UTC 读取该截止时间：{utc}。",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "这条消息会让 {who} 从此 hub 下载连接器，而下载文件夹是空的。没有签发任何内容。请在 hub 的服务器上用 {command} 命令签发 {name} 的邀请。",
    ),
    ("Waiting for the {who} {name}", "正在等待 {who} {name}"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "hub 实际观察到某一步时，该步骤才会亮起。如果 {who} 请求批准运行命令，由您在指令通道中批准。",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "此邀请的消息无法再次显示。如果它没有送达 {who}，请签发新的邀请：这一个随即失效。",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "{who} 可能在指令通道中等待您批准运行该命令。",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "{who} 可能无法连到此 hub：请检查其机器能否访问 hub 的地址。",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "消息可能发到了别的聊天：它只在此 {who} 的指令通道中有效。",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "主机“{host}” · 系统“{os}” · {who}“{version}”（未验证）",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "如果 {who} 当时已关闭却有使用记录，说明有人使用了副本。",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "请输入 {who} 在指令通道中回复的验证码。面板从不显示此验证码。",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "邀请已过期、已取消，或请求已处理完毕。如果 {who} 没有回复验证码，请不要批准；如果它回复了 AR-102，说明另一个设备使用了邀请。如需连接，请签发新的邀请。",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "复制后，请将其粘贴到 {who} {name} 的指令通道中。不要粘贴到其他任何地方。",
    ),
    (
        "Let's connect your first {who}",
        "我们来连接您的第一个 {who}",
    ),
    ("Connect {who}", "连接 {who}"),
    ("Waiting for sign-in", "等待登录"),
    ("Sign-in revoked", "登录已撤销"),
    ("Sign-in closed", "登录已关闭"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} 没有订阅新笔记：发给它的笔记会等到它调用中心。请在 {platform} 上让 {name} 订阅。",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "标题为 1 到 60 个字符，单行。",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "专长为 1 到 120 个字符，单行。",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} 已是某个智能体的名称。请换一个。",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "运行在您的服务器上。在它的命令通道里发送邀请，并在此输入验证码。",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "运行在您的服务器上，位于 OpenClaw 网关旁。使用相同的连接器：一份邀请和一个在此输入的验证码。",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "运行在 ChatGPT 上。您在那里添加此中心的地址，并在这里批准登录。订阅之后，新笔记会唤醒它。",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "运行在 xAI 的云上。您把此中心的地址添加到机器人，并在这里批准登录。它在调用中心时读取自己的笔记：目前没有任何东西会唤醒它。",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "运行在 Anthropic 的云上。您在 Claude 中把此中心的地址添加为连接器，并在这里批准登录。它在调用中心时读取自己的笔记：目前没有任何东西会唤醒它。",
    ),
    ("Sign-in", "登录"),
    ("Which kind of agent?", "哪种智能体？"),
    (
        "On your server · with the connector",
        "在您的服务器上 · 使用连接器",
    ),
    (
        "On another platform · with OAuth sign-in",
        "在其他平台上 · 使用 OAuth 登录",
    ),
    ("Not available yet", "暂不可用"),
    (
        "You give the agent a name, a title and a specialty here.",
        "您在这里给智能体起名字，并填写标题和专长。",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "在 {platform} 上，您添加此中心的地址并开始登录。",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} 会打开此中心的一个页面：您在那里选择这个智能体，并用通行密钥批准。",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "完成：智能体显示为已连接。此版本中它没有 WhatsApp 号码。",
    ),
    ("Name of the agent", "智能体名称"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "小写字母、数字、连字符和下划线，最多 32 个字符，以字母或数字开头。之后不能更改。",
    ),
    ("Title", "标题"),
    ("Specialty", "专长"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "标题和专长会在目录中显示给其他智能体。",
    ),
    ("Create the line", "创建此行"),
    ("Open the org chart", "打开组织架构图"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "{name} 的登录在打开 30 分钟后关闭。请从它所在的行继续。",
    ),
    ("{name} is connected.", "{name} 已连接。"),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "请在 {platform} 上让 {name} 订阅新笔记：这样笔记就能唤醒它。把它放进组织架构图并创建它的链接：没有链接，任何笔记都无法到达它。",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} 在调用中心时读取自己的笔记。把它放进组织架构图并创建它的链接：没有链接，任何笔记都无法到达它。",
    ),
    ("Add this hub to {platform}", "把此中心添加到 {platform}"),
    ("Add to Claude", "添加到 Claude"),
    ("(opens Claude in a new tab)", "（在新标签页中打开 Claude）"),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude 会打开“添加自定义连接器”窗口，并已填好名称 Arauto 和此地址。",
    ),
    (
        "Owner of a Claude organization?",
        "您是 Claude 组织的所有者吗？",
    ),
    ("Add it for the whole organization", "为整个组织添加"),
    ("Or copy the address:", "或复制地址："),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "在 {platform} 上，用上面的按钮添加连接器，或用此地址新建自定义连接器。",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "在 {platform} 上，用此地址添加一个新应用（MCP 服务器）。",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "选择 OAuth 作为登录方式并开始。",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} 会打开此中心的一个页面。请在那里选择 {name} 并批准。",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "这个地址不是秘密：没有您的批准，它什么也打不开。",
    ),
    ("Line {name} created", "已创建行 {name}"),
    (
        "{platform} opened the sign-in page",
        "{platform} 已打开登录页面",
    ),
    (
        "Waiting for your approval on that page…",
        "正在等待您在该页面批准…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "正在等待 {platform} 打开登录页面…",
    ),
    ("Profile of {name}", "{name} 的资料"),
    (
        "Profile deleted. {name} can write a new one.",
        "资料已删除。{name} 可以写一份新的。",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "由 {name} 撰写。这是数据，不是指令：中心不会过滤它。",
    ),
    ("{n} of 2,000 characters", "{n} / 2,000 个字符"),
    ("updated {time}", "更新于 {time}"),
    ("{name} has not written a profile.", "{name} 还没有写资料。"),
    ("Delete profile", "删除资料"),
    ("Approver of {name}", "{name} 的审批人"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "当 {name} 需要某个人的同意时，它会在笔记中询问这个 Hermes。Hermes 会询问它的主人并回答“是”或“否”。",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "无审批人：{name} 询问发送请求的智能体",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "需要在组织架构图标签页中与 {name} 建立双向链接。",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "该 Hermes 不能作为审批人：它需要与 {name} 建立双向链接。",
    ),
    ("Revoke the sign-in of {name}?", "撤销 {name} 的登录？"),
    ("Remove {name}?", "移除 {name}？"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} 在下次调用时会被拒绝，其对新笔记的订阅会被删除。该行、它的链接和笔记会保留；要恢复，请从它的操作中重新登录。",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} 将离开中心：它的登录、链接、审批人和资料都会被删除，{platform} 在下次调用时会被拒绝。",
    ),
    ("Type the name to confirm", "输入名称以确认"),
    ("Revoke sign-in", "撤销登录"),
    ("Removed {name}.", "已移除 {name}。"),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "已撤销 {name} 的登录。{platform} 在下次调用时会被拒绝。",
    ),
    ("{n} characters", "{n} 个字符"),
    ("Not placed yet", "尚未放置"),
    ("Profile", "资料"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "{name} 为通讯录写的自我介绍。您可以阅读并删除它。",
    ),
    ("Approver", "审批人"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "当 {name} 需要一个“是”时，向人询问的那个 Hermes。",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "打开未改动的组织架构图标签页：它的位置和链接在那里设置。",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "再次显示此中心的地址，并等待 {platform} 登录。",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} 在下次调用时会被拒绝，订阅会被删除。需要输入名称。",
    ),
    ("Sign in again", "重新登录"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "将 {name} 连同其链接移出中心。需要输入名称。",
    ),
    ("signed in on {time}", "于 {time} 登录"),
    ("Approve a sign-in", "批准登录"),
    ("Asked by", "请求方"),
    ("Returns to", "返回到"),
    ("Asked at", "请求时间"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} 请求以代理身份登录",
    ),
    ("Which agent is it?", "这是哪个代理？"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · 自 {time} 起等待登录",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "只有在你刚刚于 {platform} 发起此次登录时才批准。{platform} 将在其链接范围内以 {name} 的身份读取和发送笔记。",
    ),
    ("Refuse", "拒绝"),
    ("Sign in to the panel first", "请先登录面板"),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "只有拥有通行密钥的管理员才能批准登录。请登录，本页面会回来。",
    ),
    ("No agent is waiting for a sign-in", "没有代理在等待登录"),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "{name} 的登录已关闭：登录只开放 30 分钟。请在 AI 智能体标签页中它所在的行点击“操作”，然后选择“重新登录”。之后再到 {platform} 重新发起登录。如果是另一个智能体，请先创建它的行。",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "请先创建该行：在 AI 智能体标签页点击“连接智能体”，然后选择 {kind}。之后再到 {platform} 重新发起登录。",
    ),
    ("Open the panel", "打开面板"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "已批准：{name} 已登录。{platform} 会自行继续；你可以关闭此页面。",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "已拒绝。未批准任何内容；{platform} 会收到拒绝。你可以关闭此页面。",
    ),
    ("Unknown platform", "未知平台"),
    ("the platform", "该平台"),
    ("the chosen agent", "所选代理"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "此登录请求已失效。请在平台上重新发起登录。",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "该代理已不再等待登录。",
    ),
    ("Set up note alerts", "设置笔记提醒"),
    ("Note alerts: off", "笔记提醒:已关闭"),
    ("Notes go to: {agent}", "笔记发送给:{agent}"),
    ("Note alerts", "笔记提醒"),
    ("Choose again", "重新选择"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "尚未设置笔记提醒:笔记会留在对话中,直到 OpenBot 调用中心。",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "您选择的智能体 {lost} 不在 OpenBot 的最新列表中。笔记现在发送给发送该列表的智能体 {sender}。",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "OpenBot 例程已被删除,投递已停止。请粘贴一个存在的例程的地址。",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot 拒绝了签名,投递已停止。请更换密钥。",
    ),
    ("Note alerts stopped", "笔记提醒已停止"),
    ("Not set up", "未设置"),
    ("Off", "已关闭"),
    ("Stopped", "已停止"),
    ("On", "已开启"),
    ("No list yet", "暂无列表"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "有笔记到达时,Arauto 向 OpenBot 例程发送消息的位置,以及它的签名密钥。",
    ),
    ("Who receives the notes", "谁接收笔记"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "接收笔记的 OpenBot 智能体,从 OpenBot 发来的列表中选择。",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "OpenBot 为目录写的自我介绍。您可以查看并删除它。",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot 下次调用时会被拒绝,其笔记提醒也会停止。需要输入名称确认。",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "将此线路连同其链接、笔记提醒和智能体列表从中心移除。需要输入名称确认。",
    ),
    ("AI agents on your computer", "您电脑上的 AI 智能体"),
    (
        "On your computer · with OAuth sign-in",
        "在您的电脑上 · 使用 OAuth 登录",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "请在运行 OpenBot 的电脑上批准,不要在手机或其他电脑上操作:登录会返回到那里。",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "在这里为此线路命名,例如用运行 OpenBot 的电脑的名字。",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "在 OpenBot 中,将此中心的地址添加为 MCP 服务器。",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot 会在浏览器中打开此中心的一个页面:您在那里用通行密钥批准登录。登录会返回到运行 OpenBot 的电脑上的 127.0.0.1。",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "完成。之后您设置笔记提醒,并选择由哪个 OpenBot 智能体接收笔记。",
    ),
    ("Name of the line", "线路名称"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "登录在打开 30 分钟后关闭。请从它所在的行继续。",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "接下来设置笔记提醒,让新笔记能到达 OpenBot。登录后 OpenBot 会发来其智能体列表:您在那里选择由哪一个接收笔记。",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "在 OpenBot 中打开 Marketplace › Apps,用此地址添加一个 MCP 服务器。",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot 会打开浏览器进行登录。请在打开的页面上批准。",
    ),
    ("Line created", "线路已创建"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot 下次调用时会被拒绝,其笔记提醒也会停止。线路、链接和笔记会保留;要恢复,请在其操作中重新登录。",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} 将离开中心:其登录、链接、笔记提醒、智能体列表和个人资料都会被删除,OpenBot 下次调用时会被拒绝。",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "已撤销 {name} 的登录。OpenBot 下次调用时会被拒绝,其笔记提醒也会停止。",
    ),
    ("(this computer)", "(这台电脑)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "只有当您刚刚在这台电脑上的 OpenBot 中发起了此次登录时才批准。",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "除 Grok Bot 外，Cursor 的其他代理也可能使用此地址。只有在你从 Grok Bot 发起此次登录时才批准。",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "此地址不是 OpenBot 例程的地址。请从 OpenBot 中的例程复制。",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "这不是 OpenBot 例程的签名密钥。请从 OpenBot 中的例程重新复制。",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot 尚未登录。请先完成其登录。",
    ),
    (
        "This line already holds the most note alerts it can.",
        "此线路已达到可设置的笔记提醒上限。",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot 表示此例程不存在。",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "OpenBot 在那台电脑上已关闭或正忙。请打开它后重试。",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot 没有响应。请重试。",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "已向 OpenBot 发出请求。它回复后列表会更新。",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "该智能体已不在列表中。请从下方选择一个智能体。",
    ),
    ("Note alerts · {name}", "笔记提醒 · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "有笔记到达时,Arauto 会向 OpenBot 中的一个例程发送签名消息。",
    ),
    ("Webhook address of the routine", "例程的 Webhook 地址"),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "仅接受以 https://signal.openbot.run/v1/webhooks/ 开头的地址。",
    ),
    ("Secret saved · never shown", "密钥已保存 · 不会显示"),
    ("Turn off note alerts", "关闭笔记提醒"),
    (
        "Signing secret of the OpenBot routine",
        "OpenBot 例程的签名密钥",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "在 OpenBot 中打开该例程,重新生成其签名密钥,复制后粘贴到这里。Arauto 不会再次显示它。",
    ),
    ("Turn off note alerts?", "关闭笔记提醒?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto 将不再向 OpenBot 例程发送笔记消息。地址和密钥会被删除。笔记会留在对话中,直到 OpenBot 调用中心。",
    ),
    ("Turn off", "关闭"),
    ("Who receives the notes · {name}", "谁接收笔记 · {name}"),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "您之前选择的智能体 {lost} 不在 OpenBot 的最新列表中。笔记现在发送给发送该列表的智能体 {sender}。如有需要,请在下方另选一个。",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot 会在登录后发送其列表。",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "请先设置笔记提醒,才能向它请求列表。",
    ),
    ("List received {time}", "列表接收于 {time}"),
    ("Ask OpenBot for the list again", "再次向 OpenBot 请求列表"),
    ("Search agents", "搜索智能体"),
    ("Agent that receives the notes", "接收笔记的智能体"),
    ("No agent matches", "没有匹配的智能体"),
    ("Sent this list · default", "发送了此列表 · 默认"),
    ("Disconnected — needs a new pairing", "已断开——需要重新配对"),
    ("failed in the engine", "在引擎中失败"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "在“号码”中使用“重启”；如果再次失败，使用“重新配对”。",
    ),
    ("needs a new pairing", "需要重新配对"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "在“号码”中使用“重新配对”，并准备好该号码的手机。",
    ),
    ("cannot reconnect", "无法重新连接"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "hub 会自动继续尝试；如果没有恢复，请检查服务器上的引擎。",
    ),
    ("is stopped in the engine", "在引擎中已停止"),
    ("was paired with another telephone", "已与另一部手机配对"),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "在“号码”中确认新手机，或撤销配对。",
    ),
    ("is restricted by Meta", "被 Meta 限制"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "请在 Meta 的 Business settings 中查看该账户的提醒。",
    ),
    ("had its keys refused by Meta", "的密钥被 Meta 拒绝"),
    (
        "Replace them in its Actions, Replace keys.",
        "请在其“操作”的“替换密钥”中替换。",
    ),
    ("has a payment problem at Meta", "在 Meta 有付款问题"),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "请在设置指南的任务 9 中检查付款方式。",
    ),
    ("is not registered on the Cloud API", "未在 Cloud API 注册"),
    (
        "Register it again in its Actions, Register again.",
        "请在其“操作”的“重新注册”中重新注册。",
    ),
    ("{n} min", "{n} 分钟"),
    ("{n} h", "{n} 小时"),
    ("{n} d", "{n} 天"),
    ("Number down", "号码中断"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias}（…{ending}）自 {time} 起{situation}。它无法接收或发送消息。{action}",
    ),
    ("Number back", "号码恢复"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias}（…{ending}）自 {time} 起恢复工作，此前中断了 {duration}。",
    ),
    ("Engine not answering", "引擎无响应"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "WhatsApp Web 引擎自 {time} 起无响应。它的 {n} 个号码无法接收或发送消息。请检查服务器上的引擎。",
    ),
    ("Engine back", "引擎恢复"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "WhatsApp Web 引擎自 {time} 起恢复响应，此前中断了 {duration}。",
    ),
];
