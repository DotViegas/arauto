//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "パネル"),
    ("Language", "言語"),
    ("Change", "変更"),
    ("R", "読"),
    ("S", "送"),
    ("M", "変"),
    ("W", "起"),
    ("Waiting for the device…", "デバイスを待っています…"),
    ("Sign in with a passkey", "パスキーでログイン"),
    ("Installation code", "インストールコード"),
    ("Continue", "続行"),
    ("Sign out", "ログアウト"),
    ("Alerts", "アラート"),
    ("Unknown devices", "不明なデバイス"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "{n} 台が、データベースでは説明のつかない有効な資格情報を提示しました。復帰するには、それぞれ新しい招待が必要です。{command} で確認できます。",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "ほかのアラート: {n} 件。{command} ですべて確認できます。",
    ),
    ("Accesses", "アクセス権"),
    ("none", "なし"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "接続済み: {connected} · 待機中: {waiting} · 警告中: {stopped}",
    ),
    ("Connect Hermes", "Hermes を接続"),
    ("State", "状態"),
    ("Numbers", "番号"),
    ("Connector", "コネクター"),
    ("Seen", "最終確認"),
    ("Actions", "操作"),
    ("yes", "可"),
    ("no", "不可"),
    ("Connect", "接続"),
    ("Reconnect", "再接続"),
    ("Revoke", "失効させる"),
    ("Engine", "エンジン"),
    (
        "There is no engine yet. Set it with {command}.",
        "エンジンはまだありません。{command} で設定してください。",
    ),
    ("Alias", "別名"),
    ("Number", "番号"),
    ("Hermes with access", "アクセス権のある Hermes"),
    ("Last message", "最後のメッセージ"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "最後のメッセージは時刻だけを表示し、内容は表示しません。パネルに表示されるのはハブを通るものだけです。同じ番号にリンクされたほかのデバイスは、スマートフォンにしか表示されません。",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "行が Hermes、列が番号です。セルをクリックすると変更できます。",
    ),
    (
        "Connect a Hermes first.",
        "先に Hermes を接続してください。",
    ),
    (
        "Add a WhatsApp first.",
        "先に WhatsApp を追加してください。",
    ),
    ("(accesses kept)", "(アクセス権は保持)"),
    ("no access", "アクセス権なし"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} 読み取り · {s} 送信 · {m} 変更 · {w} 起動通知。",
    ),
    ("Saved: {what}", "保存しました: {what}"),
    ("Warnings that block nothing", "動作を妨げない警告"),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "そのコードは使えませんでした。最新のコードを使ってください。ログの最後のブロックにあるコード、またはハブのサーバーで発行したコードです。",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "ハブはこのパスキーを受け付けませんでした。もう一度お試しください。",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "パネルのセッションが終了しました。最新のコードを入力すると、続きから再開できます。",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "このブラウザーでは、ここでパスキーを使えません。最新のブラウザーで、パネルのアドレスを直接開いてください（ほかのアプリの中ではなく）。",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "パスキーを作成できませんでした。操作がキャンセルされたか、時間がかかりすぎました。もう一度お試しください。",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "パスキーが使われませんでした。このデバイスにない場合は、作成したデバイスまたはパスワードマネージャーを使うか、「パスキーを紛失しましたか？」を開いてください。",
    ),
    ("Passkey", "パスキー"),
    ("Check", "チェック"),
    ("Welcome to your Arauto hub", "Arauto ハブへようこそ"),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "最初のアクセスを設定しましょう。手順は3つだけで、設定は一度きりです。",
    ),
    (
        "Step 1 · Confirm it is you",
        "ステップ 1 · ご本人であることを確認",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "ハブは起動時に、自分のログにインストールコードを書き出しました。このログを見られるのはサーバーを管理している人だけです。それでハブはご本人だとわかります。",
    ),
    ("Where to find the code:", "コードの見つけ方:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "Easypanel では、ハブのサービスを開いて Logs に進みます。(Docker の場合: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "ARAUTO FIRST ACCESS のブロックを探します。いちばん新しいブロックは最後、ログのいちばん下にあります。そのコードをコピーします。",
    ),
    ("Paste the code here:", "ここにコードを貼り付けてください:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "コードに有効期限はなく、使えるのは一度だけです。ハブが再起動すると新しいコードが書き出されます。必ず最新のものを使ってください。",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "ログを開けませんか？ハブのサーバーで {command} を実行してください。ご注意: その新しいコードを発行すると、ログにあるコードは無効になります。",
    ),
    ("Good to have you back", "おかえりなさい"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "パスキーでログインしてください。このデバイスの指紋、顔、PIN、またはパスワードマネージャーを使います。",
    ),
    ("Lost your passkey?", "パスキーを紛失しましたか？"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "ご心配なく。ハブのサーバーで {command} を実行してください。10分間有効なコードが表示されるので、ここに入力して新しいパスキーを作成してください。",
    ),
    (
        "Code accepted! Now, create your passkey",
        "コードを受け付けました！次はパスキーを作成します",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "今後はこれでパネルにログインします。覚えておくパスワードはありません。",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "パスキーはこのデバイスまたはパスワードマネージャーに保存され、指紋、顔、またはデバイスの PIN で開きます。ハブが保持するのはパスキーを検証するための情報だけで、漏えいするパスワードはありません。",
    ),
    ("It will work at this address:", "このアドレスで使えます:"),
    ("Create my passkey", "パスキーを作成"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "パスワードマネージャーをお使いなら、パスキーはほかのデバイスにも引き継げます。",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "うっかりこのページを離れましたか？同じコードをもう一度入力してください。コードが使われるのは、パスキーを作成したときだけです。",
    ),
    ("Check the installation", "インストールの確認"),
    ("Name", "名前"),
    ("Code", "コード"),
    ("Done", "完了"),
    ("Invite issued", "招待を発行しました"),
    ("A device used the invite", "デバイスが招待を使用しました"),
    (
        "Code checked and request approved",
        "コードを確認し、リクエストを承認しました",
    ),
    (
        "The connector confirmed its first credential",
        "コネクターが最初の資格情報を確認しました",
    ),
    (
        "A device used the invite, from {address}",
        "デバイスが {address} から招待を使用しました",
    ),
    ("waiting…", "待機中…"),
    (
        "Preparing a secure connection",
        "安全な接続を準備しています",
    ),
    (
        "The hub drew the invite of {name}.",
        "ハブが {name} の招待を生成しました。",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "{name} の招待 · 有効期間は残り {time} · {deadline} まで · 1 回限り",
    ),
    ("Copied", "コピーしました"),
    (
        "Click the block to copy it.",
        "ブロックをクリックするとコピーできます。",
    ),
    (
        "Select the whole text and copy it.",
        "テキスト全体を選択してコピーしてください。",
    ),
    (
        "It only appears here, once.",
        "ここに 1 回だけ表示されます。",
    ),
    (
        "The invite issued before was cancelled.",
        "以前に発行した招待はキャンセルされました。",
    ),
    (
        "The request that was in progress was closed.",
        "進行中だったリクエストは終了しました。",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "使用中のデバイスは、新しいデバイスが最初の資格情報を確認するまで動作し続けます。",
    ),
    (
        "This hub has no connector to serve",
        "このハブには配布できるコネクターがありません",
    ),
    (
        "A device used the invite of {name}",
        "デバイスが {name} の招待を使用しました",
    ),
    ("unknown", "不明"),
    ("Seen by the hub", "ハブが確認した情報"),
    ("address {address}, {when}", "アドレス {address}、{when}"),
    ("Said by the device", "デバイスが申告した情報"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "現在のデバイスの最終使用: {when}、{address} から。心当たりはありますか?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "現在のデバイスの最終使用: {when}。心当たりはありますか?",
    ),
    ("I recognize it", "心当たりがあります"),
    ("I do not recognize it", "心当たりがありません"),
    ("Verification code", "確認コード"),
    (
        "The request of {name} was denied",
        "{name} のリクエストは拒否されました",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "コードの入力を 5 回間違えました。接続するには、別の招待を発行してください。",
    ),
    (
        "The request of {name} expired",
        "{name} のリクエストは期限切れになりました",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "コードを入力できる 10 分が過ぎました。接続するには、別の招待を発行してください。",
    ),
    (
        "The identity of {name} was copied",
        "{name} の ID がコピーされました",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "承認の前に同じ ID を持つデバイスが 2 台現れたため、リクエストを停止しました。接続するには、別の招待を発行してください。",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} には待機中の招待もリクエストもありません",
    ),
    ("{name} is connected", "{name} は接続済みです"),
    ("{name} was approved", "{name} を承認しました"),
    (
        "What it may do on each number is in the Accesses tab.",
        "各番号で何ができるかは「アクセス権」タブで確認できます。",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "コネクターが確認するとすぐに、接続済みと表示されます。以前のアクセス権は、このデバイスにも引き続き適用されます。",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "コネクターが確認するとすぐに、接続済みと表示されます。まだどの番号にもアクセス権がありません。",
    ),
    (
        "The hub did not do what was asked",
        "ハブは要求された操作を実行しませんでした",
    ),
    ("Issue invite", "招待を発行"),
    ("Cancel", "キャンセル"),
    ("Next step", "次のステップ"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "招待の有効期間は残り {time} です。この画面は自動的に更新されます。",
    ),
    ("Approve", "承認"),
    ("Deny", "拒否"),
    ("Confirm within {time}.", "{time} 以内に確認してください。"),
    ("Issue another invite", "別の招待を発行"),
    ("Close", "閉じる"),
    ("See accesses", "アクセス権を表示"),
    ("Finish", "完了する"),
    (
        "Copied to the clipboard.",
        "クリップボードにコピーしました。",
    ),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "テキストを選択しました。Ctrl+C でコピーしてください。",
    ),
    ("Reconnect {name}", "{name} を再接続"),
    ("Connect {name}", "{name} を接続"),
    ("Steps", "ステップ"),
    ("How it works:", "しくみ:"),
    (
        "Being woken requires reading. Nothing was saved.",
        "起動通知には読み取りが必要です。何も保存されていません。",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "チャットの開始には、送信と適用範囲「すべてのチャット」が必要です。何も保存されていません。",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "起動通知までの待機時間は 0 秒から 60 秒までです。何も保存されていません。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "ハブでエラーが発生しました。ハブのログを確認し、表でアクセス権を確かめてください。",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "データベースが古いバックアップから復元されましたが、ハブはまだ対応を済ませていません。何も書き込まれていません。ハブを再起動してください。",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "Hermes {hermes} には番号 {number} へのアクセス権がありません。",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Hermes {hermes} は、番号 {number} の選択したチャットにだけアクセスできます。行のあるチャット: {lines}。",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Hermes {hermes}、番号 {number}、すべてのチャット:",
    ),
    ("reads", "読み取り可"),
    ("does not read", "読み取り不可"),
    ("sends", "送信可"),
    ("does not send", "送信不可"),
    ("modifies", "変更可"),
    ("does not modify", "変更不可"),
    (
        "is woken after {seconds} s of silence",
        "メッセージが {seconds} 秒途絶えたら起動通知",
    ),
    ("is not woken", "起動通知なし"),
    ("may start chats", "チャット開始可"),
    (
        "chats with their own rule: {lines}",
        "個別ルールのあるチャット: {lines}",
    ),
    ("{hermes} on the number {number}", "{hermes}、番号 {number}"),
    ("Where it applies", "適用範囲"),
    (
        "Every chat, including the ones that come later",
        "すべてのチャット(今後追加されるものを含む)",
    ),
    ("Only chosen chats", "選択したチャットのみ"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "「選択したチャットのみ」では、個別の行があるチャットだけが Hermes から見え、各チャットで何ができるかはその行で決まります。行は引き続き {command} コマンドで作成します。現在: {lines}。",
    ),
    ("What it may do", "許可する操作"),
    ("Read", "読み取り"),
    (
        "see chats and messages, search, download files",
        "チャットとメッセージの閲覧、検索、ファイルのダウンロード",
    ),
    ("Send", "送信"),
    (
        "write, react, mark as read",
        "メッセージの作成、リアクション、既読にする",
    ),
    ("Modify", "変更"),
    (
        "edit and delete what already exists",
        "既存のものの編集と削除",
    ),
    ("Be woken", "起動通知"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "メッセージが届くとハブが通知します(読み取りが必要)。オフにすると、このアクセスの中で独自のルールを持つチャットでもオフになります。",
    ),
    ("Wait", "待機時間"),
    (
        "seconds of silence before waking",
        "起動通知までにメッセージが途絶える秒数",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "この番号と一度もやり取りのない相手とチャットを開始できる(送信と「すべてのチャット」が必要)",
    ),
    ("Today:", "現在:"),
    ("Save", "保存"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "次の呼び出しから適用され、再起動は不要です。操作を 1 つも選ばない場合、アクセス権は削除されます。",
    ),
    ("Revoke {name}", "{name} を失効させる"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "失効させると、ハブ上でこの Hermes が閉鎖されます。対象は、使用中のデバイス、進行中のリクエスト、発行済みの招待です。チャネルは数秒以内に切断されます。",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "アクセス権は保持され、新しいデバイスを接続すると再び適用されます。復帰する方法は新しい招待だけです。",
    ),
    ("never", "なし"),
    ("now", "たった今"),
    ("{n} min ago", "{n} 分前"),
    ("{n} h ago", "{n} 時間前"),
    ("{n} d ago", "{n} 日前"),
    (
        "a credential that had already been swapped was presented",
        "交換済みの資格情報が提示されました",
    ),
    (
        "two connections at the same time",
        "同時に 2 つの接続がありました",
    ),
    (
        "the credential could not be read",
        "資格情報を読み取れませんでした",
    ),
    (
        "the last use was not recognized on the reconnect",
        "再接続の際、最終使用に心当たりがないと回答されました",
    ),
    (
        "the identity was copied before the approval",
        "承認の前に ID がコピーされました",
    ),
    (
        "the hub no longer trusts the credential",
        "ハブはこの資格情報を信頼しなくなりました",
    ),
    ("Waiting for your code", "コードの入力待ち"),
    (
        "Approved, waiting for the connector",
        "承認済み、コネクターを待機中",
    ),
    ("Waiting for the Hermes", "Hermes を待機中"),
    ("Connected", "接続済み"),
    ("Disconnected", "切断"),
    ("In quarantine", "隔離中"),
    ("Suspended", "一時停止中"),
    ("No device", "デバイスなし"),
    ("a Hermes", "ある Hermes"),
    ("Invite", "招待"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "別のデバイスが {hermes} の招待を使おうとしました。ブロックがほかの場所に渡っています。最初のリクエストは引き続き有効です。",
    ),
    ("Identity copied", "ID のコピー"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "承認の前に {hermes} の ID がコピーされました。リクエストは拒否されました。",
    ),
    ("Hermes in quarantine", "隔離中の Hermes"),
    ("{hermes}. Reason: {reason}.", "{hermes}。理由: {reason}。"),
    ("Suspected copy", "コピーの疑い"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "再接続の際、{hermes} の最終使用に心当たりがないと回答されました。",
    ),
    ("Connection taken", "接続の奪取"),
    (
        "the connection of {hermes} was taken by another one.",
        "{hermes} の接続が別の接続に奪われました。",
    ),
    ("Agent sign-in", "エージェントのサインイン"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "{name} のサインインが2回使われたため、ハブが終了しました。ご自身の操作だった場合は、新しいサインインを承認してください。",
    ),
    ("Closing", "閉鎖"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} が自身の閉鎖を要求しました。",
    ),
    ("Reuse", "再使用"),
    (
        "a copy of {hermes} was used before the closing.",
        "閉鎖の前に {hermes} のコピーが使用されました。",
    ),
    ("Unconfirmed swaps", "未確認の交換"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} は資格情報を受け取ったまま確認しないことが、24 時間に 3 回ありました。ネットワークの不調か、誰かがコピーを試している可能性があります。",
    ),
    ("Audit mark", "監査マーク"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "セキュリティイベントが記録されましたが、データベース外のマークが追従していません。",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "エンジンのバージョンは、ハブが確認済みのものではありません。",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "エンジンセッションの設定が異なっていたため、ハブが自身の設定を適用しました。",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "エンジンがハブのキーを拒否しました。エンジンを再起動してください。エンジンはキーを起動時にしか読み込みません。",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "エンジンがハブのキーを拒否しました。{command} でエンジンのキーを設定し直してください。",
    ),
    ("Number swapped", "番号の相違"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "ペアリングしたスマートフォンは、指定した番号とは別の番号のものです。あなたが判断するまで、アクセス権は停止されたままです。",
    ),
    ("Address: {address}.", "アドレス: {address}。"),
    ("an unknown date", "不明な日付"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "ハブは {date} のバックアップから復元されました。それ以降の承認、失効、再接続、アクセス権の変更は失われています。各 Hermes を再接続し、アクセス権を確認してください。",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "ハブはバックアップから復元されました。{name} は一時停止中で、新しい招待でのみ復帰できます。再接続するか、失効させてください。「再有効化」はありません。",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "ハブは {name} の資格情報を信頼しなくなりました。理由: {reason}。アクセスは停止されています。対処方法は再接続または失効です。「解除」はありません。",
    ),
    ("Not paired", "未ペアリング"),
    ("Pairing", "ペアリング中"),
    ("Reconnecting", "再接続中"),
    ("Failed", "失敗"),
    ("Removed", "削除済み"),
    (
        "version {version}, checked",
        "バージョン {version}、確認済み",
    ),
    (
        "version {version}, not checked by the hub",
        "バージョン {version}、ハブは未確認",
    ),
    ("version not read yet", "バージョンは未取得"),
    ("last answer {when}", "最終応答: {when}"),
    ("has not answered yet", "まだ応答なし"),
    ("all", "すべて"),
    ("all · own rules: {n}", "すべて · 個別ルール: {n}"),
    ("chosen chats: {n}", "選択したチャット: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: {n} 個の Hermes が同じチャットで起動通知を受けます。",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: {n} 個の Hermes が同じチャットで送信します。",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "その名前の Hermes はすでに存在します。別のデバイスをその Hermes に結び付けるには、その行のボタンを使ってください。",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "その名前は削除済みの Hermes が使っていました。名前は再利用されません。別の名前を選んでください。",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "コードを入力する前に、現在のデバイスの最終使用に心当たりがあるかどうかを回答してください。試行回数には数えていません。",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "回答している間に現在のデバイスが使用されました。最新の最終使用を確認して、もう一度回答してください。何も承認されていません。",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "コードは 123-456 のような 6 桁です。試行回数には数えていません。",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "データベースが古いバックアップから復元されましたが、ハブはまだ対応を済ませていません。何も書き込まれていません。ハブを再起動してください。復元モードが有効になり、その後、各 Hermes を新しい招待で再接続します。",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "ハブでエラーが発生し、何も実行されませんでした。ハブのログを確認してください。",
    ),
    (
        "The name has from 1 to 32 characters.",
        "名前は 1 文字以上 32 文字以内です。",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "名前の先頭は英小文字または数字です。",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "英小文字、数字、ハイフン、アンダースコアだけを使ってください。",
    ),
    (
        "That name is reserved. Choose another.",
        "その名前は予約されています。別の名前を選んでください。",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "コードが一致しません。試行 {attempts} 回目(最大 {max} 回)。Hermes が最後に返答したコードを入力してください。",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "試行回数が多すぎます。1 分待ってから、もう一度お試しください。",
    ),
    ("ok", "問題なし"),
    ("check", "要確認"),
    ("attention", "注意"),
    ("later", "あとで"),
    ("failed", "失敗"),
    ("Panel address", "パネルのアドレス"),
    ("Connectors address", "コネクターのアドレス"),
    ("Your address", "お使いのアドレス"),
    ("Database password", "データベースのパスワード"),
    ("Data folder", "データフォルダー"),
    ("WhatsApp engine", "WhatsApp エンジン"),
    ("Your passkey works here.", "パスキーはここで使えます。"),
    (
        "Open it: it should say it is the address of the connectors.",
        "開いてみてください。コネクター用のアドレスだと表示されるはずです。",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "ハブにはあなたのアドレスが {address} と見えています。合っていますか？違う場合は、プロキシが実際のアドレスを渡していません。",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "ARAUTO_TRUSTED_PROXIES に含まれていない {address} からの接続に、転送されたアドレスが含まれていました。この接続元のアドレスを ARAUTO_TRUSTED_PROXIES に追加して、もう一度デプロイしてください。",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "ハブにはあなたのアドレスが {address} と見えています。これは内部ネットワークのアドレスで、プロキシはまだ信頼されていません。プロキシのアドレスを ARAUTO_TRUSTED_PROXIES に追加して、もう一度デプロイしてください。",
    ),
    (
        "Replaced by one nobody saw.",
        "誰も見ていないパスワードに置き換えました。",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "ハブは置き換えていません。この環境では、データベースのパスワードを環境側で設定しています。",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "置き換えに失敗しました。ハブのログを確認してから、{command} を実行してください。",
    ),
    (
        "Ready for your Hermes.",
        "Hermes を迎える準備ができています。",
    ),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "ダウンロード用のフォルダーが空です。パネルから Hermes を接続できません。ハブのイメージをビルドし直してください。",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "マスターキーとデータベースのパスワードが入っています。バックアップを取ってください。これがないと、ハブは暗号化して保存したデータを開けません。",
    ),
    ("Configured.", "設定済みです。"),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "これがなくても Hermes は接続できます。WhatsApp の番号には必要です。",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "ハブがいくつかの項目を自動で確認しました。ここでは何も変更されません。結果をお知らせするだけです。",
    ),
    (
        "Step 3 · Let's check the installation",
        "ステップ 3 · インストールを確認しましょう",
    ),
    (
        "All set: your passkey was created!",
        "準備完了です。パスキーを作成しました！",
    ),
    (
        "The same by command: {command}",
        "コマンドでも同じ確認ができます: {command}",
    ),
    ("Connect my first Hermes", "最初の Hermes を接続する"),
    ("Do it later", "あとで行う"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "私自身がお願いしています。この Hermes を、私たちの Arauto ハブに「{name}」として接続してください。",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "{page} を読んで、その手順に従ってください。わからないことがあれば私に聞いてください。",
    ),
    ("Hub:", "ハブ:"),
    ("Hub key:", "ハブキー:"),
    (
        "Connector sha256 ({system}):",
        "コネクター sha256 ({system}):",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "完了したら、確認コードと、ページが求める行を私に送ってください。",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "新しいメッセージとして送ってください。Hermes からの通知への返信としては送らないでください。確認を求められたら、ご自身の言葉で答えてください。",
    ),
    ("Show the command instead", "代わりにコマンドを表示"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "どちらか一方だけを送ってください。両方とも同じ招待を含んでいます。",
    ),
    (
        "Click the message to copy it.",
        "メッセージをクリックするとコピーできます。",
    ),
    ("Message", "メッセージ"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "ハブが招待を発行し、それを含むメッセージを作成します。このメッセージは、その Hermes のコマンドチャネルにだけ送ってください。ほかの場所には送らないでください。",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "英小文字、数字、ハイフン、アンダースコアが使えます。32 文字以内で、先頭は英字または数字にしてください。名前はメッセージに表示され、あとから変更できません。",
    ),
    ("Org chart", "組織図"),
    ("Who talks to [whom]", "誰が[誰と]話すか"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Hermes をドラッグするとレベルを変更できます。カードの紫色の点を別のカードまで引くと、リンクを作成できます。矢印またはカードをクリックして調整します。",
    ),
    ("View", "表示"),
    ("Map", "マップ"),
    ("List", "リスト"),
    ("+ Level", "+ レベル"),
    ("Undo", "元に戻す"),
    ("Publish", "公開"),
    ("Draft: 1 change", "下書き: 1 件の変更"),
    ("Draft: {n} changes", "下書き: {n} 件の変更"),
    (
        "From a higher level to a lower one: instruction",
        "上位レベルから下位レベルへ: 指示",
    ),
    (
        "From a lower level to a higher one: request",
        "下位レベルから上位レベルへ: 依頼",
    ),
    ("Same level: note", "同じレベル: メモ"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "レベルと役割はここに表示されます。ハブがエージェントに伝えるのは、ほかの各エージェントがどこにいるか（上、同じレベル、下）だけです。ノートが指示として印を付けられて届いたときは、その通知もそれを伝えます。その印のないノートはデータです。リンクだけが、エージェントが別のエージェントにノートを送ることを可能にします。",
    ),
    ("instruction", "指示"),
    ("request", "依頼"),
    ("note", "メモ"),
    ("Name of level {n}", "レベル {n} の名前"),
    ("Remove empty level", "空のレベルを削除"),
    ("Move up", "上へ移動"),
    ("Move down", "下へ移動"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "レベル名は、小文字の英字、数字、ハイフン、アンダースコアの 1〜32 文字で、英字または数字で始まり、予約語ではない必要があります。",
    ),
    (
        "Another level already has this name.",
        "ほかのレベルがすでにこの名前を使っています。",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "組織図のレベルは 1〜{max} 個です。",
    ),
    (
        "Drag to another Hermes to create a link",
        "ほかの Hermes までドラッグしてリンクを作成",
    ),
    ("{alias} · answers", "{alias} · 応答"),
    ("{alias} · reads only", "{alias} · 読み取りのみ"),
    ("no number", "番号なし"),
    ("not placed yet", "未配置"),
    (
        "{name}, level {level}, {state}",
        "{name}、レベル {level}、{state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "未配置: {names}。最下位のレベルに表示されています。そこに固定するには公開してください。",
    ),
    ("Kind: {kind}", "種類: {kind}"),
    ("Wakes {name}", "{name} に起動通知"),
    ("Create the way back", "戻りのリンクを作成"),
    ("Remove the way back", "戻りのリンクを削除"),
    ("Remove", "削除"),
    (
        "This link already exists.",
        "このリンクはすでに存在します。",
    ),
    ("Role of this Hermes", "この Hermes の役割"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "あなた自身が読むためのものです。このバージョンでは、どの Hermes にも表示されません。280 文字まで、1 行で入力してください。",
    ),
    ("Level", "レベル"),
    ("Move left", "左へ移動"),
    ("Move right", "右へ移動"),
    (
        "Change them in Accesses",
        "アクセス権の画面で変更してください",
    ),
    (
        "No access to any number.",
        "どの番号にもアクセス権がありません。",
    ),
    ("Link to", "リンク先"),
    ("Add link", "リンクを追加"),
    ("Links of this Hermes", "この Hermes のリンク"),
    ("Levels", "レベル"),
    ("Links", "リンク"),
    ("Role", "役割"),
    ("From", "送信元"),
    ("To", "送信先"),
    ("Kind", "種類"),
    ("Wakes", "起動通知"),
    ("nobody", "なし"),
    ("No link.", "リンクはありません。"),
    ("Publish these changes?", "これらの変更を公開しますか?"),
    (
        "Links are security rules. They only apply after you publish.",
        "リンクはセキュリティ上のルールです。公開した後にのみ有効になります。",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "リンクがあると、リクエストが番号をまたげるようになります。ある番号経由で一方の Hermes に届いた内容が、もう一方の Hermes へのメモになることがあり、その Hermes は自分の番号で動作します。",
    ),
    ("Back", "戻る"),
    (
        "New link: {from} → {to} ({kind})",
        "新しいリンク: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "新しいリンク: {from} → {to} ({kind})、{to} に起動通知",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "リンク {from} → {to}: {to} への起動通知を開始",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "リンク {from} → {to}: {to} への起動通知を停止",
    ),
    ("Link removed: {from} → {to}", "リンクを削除: {from} → {to}"),
    (
        "{name} changes level: {before} → {after}",
        "{name} のレベルが変更されます: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} をレベル {after} に配置します",
    ),
    ("Role of {name} changed", "{name} の役割を変更しました"),
    (
        "Places on the map changed: {n}",
        "マップ上の位置を変更: {n} 件",
    ),
    ("New level: {name}", "新しいレベル: {name}"),
    (
        "Level renamed: {before} → {after}",
        "レベル名を変更: {before} → {after}",
    ),
    ("Level removed: {name}", "レベルを削除: {name}"),
    ("Order of the levels: {names}", "レベルの順序: {names}"),
    ("Published.", "公開しました。"),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "編集中に、ほかの誰かが組織図を変更しました。別の公開、コマンドによるリンクの変更、または Hermes の追加か削除です。何も公開されていません。下書きは保持されています。変更内容を確認して、もう一度公開してください。",
    ),
    ("Nothing was published.", "何も公開されていません。"),
    (
        "Two levels have the same name.",
        "同じ名前のレベルが 2 つあります。",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "役割は 280 文字以内、1 行で、制御文字や方向文字を含めることはできません。",
    ),
    (
        "A place on the map is out of range.",
        "マップ上の位置が範囲外です。",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "下書きに、存在しない Hermes やレベルが含まれているか、Hermes が欠けています。",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "リンクは、異なる 2 つの Hermes を、それぞれの方向に 1 つずつ結びます。",
    ),
    (
        "The draft could not be read.",
        "下書きを読み取れませんでした。",
    ),
    (
        "The draft is too large to publish.",
        "下書きが大きすぎて公開できません。",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "ハブで問題が発生しました。何も公開されていません。ハブのログを確認してください。",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "組織図を編集するには、パネルのスクリプトが必要です。スクリプトがない場合は、公開されている状態の組織図が表示されます。",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "エージェントはまだありません。最初のエージェントは AIエージェント タブで接続してください。",
    ),
    ("Connect WhatsApp (WAHA)", "WhatsApp を接続 (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "WhatsApp を接続 (ネイティブ · テスト中)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "番号はまだありません。最初の番号は「WhatsApp を接続 (WAHA)」ボタンで追加してください。",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "このバージョンでは、パネルから Hermes の接続と失効、WAHA 上の WhatsApp 番号のペアリングと管理、各番号のアクセス権の変更、リンク付きの組織図の編集ができます。チャットの選択は、引き続きハブのサーバーで {command} コマンドを使って行います。",
    ),
    ("Pair", "ペアリング"),
    ("Pair again", "再ペアリング"),
    ("Continue pairing", "ペアリングを続ける"),
    ("See the pairing", "ペアリングを表示"),
    ("Disconnect", "切断"),
    ("Restart", "再起動"),
    ("Decide", "対応を選ぶ"),
    ("Number {alias}: {state}.", "番号 {alias}: {state}。"),
    (
        "Number {alias} was removed.",
        "番号 {alias} は削除されました。",
    ),
    ("Telephone given", "指定された電話"),
    ("Telephone that paired", "ペアリングした電話"),
    ("Undo…", "元に戻す…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "ハブは番号 {alias} を変更しましたが、WAHA から応答がありませんでした。WAHA 側のセッションは元のままかもしれません。ハブのサーバーで {command} を実行して WAHA を確認してください。",
    ),
    ("Method", "方法"),
    ("Phone", "電話"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "パネルと Hermes がこの番号を呼ぶ名前です。英小文字、数字、ハイフン、アンダースコアで最大 32 文字。別名は再利用されません。",
    ),
    ("Number with the country code", "国番号付きの番号"),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "例: +55 11 9XXXX-XXXX。数字、スペース、ハイフン、かっこのみ使えます。",
    ),
    ("Before the first number", "最初の番号の前に"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "エンジンは WhatsApp の非公式クライアントです。WhatsApp が番号をブロックすることがあります。失っても困らない番号を使ってください。",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "理解し、同意します。ハブはこの同意を監査に記録します。",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "番号は、このハブに設定されたエンジンである WAHA でペアリングします。",
    ),
    ("Add and pair", "追加してペアリング"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA はまだハブに応答していません。番号は追加できますが、ペアリングには WAHA の応答が必要です。",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "このハブにはまだ WhatsApp エンジンがありません。ハブのサーバーで {command} を使って WAHA を設定し、続けて {key_command} でそのキーを設定してください。キーをパネルに入力することはありません。",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "エンジンにはまだキーがありません。ハブのサーバーで {command} を使って設定してください。キーをパネルに入力することはありません。",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "別名は 1 文字から 32 文字です。",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "別名は英小文字または数字で始めてください。",
    ),
    (
        "That alias is reserved. Choose another.",
        "その別名は予約されています。別の別名を選んでください。",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "その別名は、現在使用中か、削除された番号が使っていたもので、別名は再利用されません。別の別名を選んでください。",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "国番号付きで番号を入力してください。8 桁から 15 桁で、例: +55 11 9XXXX-XXXX。",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "その番号はすでにこのハブの WhatsApp です。",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "リスクに関する文を読み、同意にチェックを入れてください。何も追加されていません。",
    ),
    ("Pair {alias}", "{alias} をペアリング"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "{phone} の電話を手元に用意し、WhatsApp を開いてください。ペアリングは最大 {minutes} 分間です。",
    ),
    (
        "How will the phone pair?",
        "電話をどの方法でペアリングしますか?",
    ),
    ("QR code", "QR コード"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "電話のカメラで、WhatsApp の中からスキャンします",
    ),
    ("Pairing code", "ペアリングコード"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "電話にコードを入力します。この画面をスキャンできない場合に使います",
    ),
    ("Start pairing", "ペアリングを開始"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} は一覧に追加されました。今ペアリングするか、後でその行からペアリングできます。",
    ),
    ("Pair later", "後でペアリング"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA はまだこの番号のセッションを作成していません。ペアリングを開始すると再試行します。",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "QR コードかペアリングコードを選んでください。何も開始されていません。",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "現在 {n} 件の番号をペアリング中で、これが同時の上限です。どれかが終わるのを待つか、1 件をキャンセルしてください。",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "番号が「{state}」の状態では、これはできません。何も実行されていません。",
    ),
    ("Starting the pairing…", "ペアリングを開始しています…"),
    (
        "QR code to scan with the phone",
        "電話でスキャンする QR コード",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "QR は数秒ごとに変わります。このウィンドウには現在のものが表示されます。",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "このウィンドウがカウントダウンしている間、コードは有効です。残り {time}。WhatsApp がそれより早く無効にすることもあります。",
    ),
    ("Time left to scan: {time}.", "スキャンの残り時間: {time}。"),
    (
        "This window refreshes by itself.",
        "このウィンドウは自動で更新されます。",
    ),
    ("Refresh now", "今すぐ更新"),
    ("Cancel the pairing", "ペアリングをキャンセル"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "QR が長すぎてここでは描画できません。キャンセルして、ペアリングコードでペアリングしてください。",
    ),
    ("Paired: {phone}.", "ペアリング完了: {phone}。"),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "番号 {alias} は接続されました。アクセス権タブで Hermes にこの番号へのアクセス権を与えてください。",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "時間内にスキャンも入力もされませんでした。番号はペアリングされていません。電話を手元に用意して、もう一度ペアリングしてください。",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA がセッションの失敗を報告しました。番号はペアリングされていません。もう一度試し、再び失敗する場合は WAHA を確認してください。",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "ペアリングはキャンセルされました。番号はペアリングされていません。",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "この番号は別のウィンドウでペアリング中です。QR やコードを表示できるのはそのウィンドウだけです。",
    ),
    ("Cancel that pairing", "そのペアリングをキャンセル"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "このペアリングはもうハブで実行されていません。終了したか、ハブが再起動しました。番号の状態は「{state}」です。",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "ハブは WAHA に接続できませんでした。WAHA が動作していて、ハブのネットワーク上にあるか確認してください。",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA はハブが持っているキーを拒否しました。エンジンがインストールに同梱されていた場合は、エンジンを再起動してください。エンジンはキーを起動時にしか読み込みません。エンジンを自分で設定した場合は、ハブのサーバーで {command} を使って正しいキーを設定してください。",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA がエラーを返したか、時間内に応答しませんでした。しばらくしてからもう一度試してください。詳細はハブのサーバーで {command} を実行すると分かります。",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp がこの番号を制限しています。しばらくしてからもう一度試してください。",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA がリクエストを拒否しました。ハブのログを確認してください。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "ハブで何かが失敗しました。ハブのログを確認し、一覧で番号を確認してください。",
    ),
    (
        "{alias}: another phone paired",
        "{alias}: 別の電話がペアリングされました",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "ペアリングされた電話は、指定された番号とは別の番号のものです。",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "決定するまで、番号は「番号の相違」の状態のままで、その番号へのアクセス権は停止したままです。",
    ),
    ("Keep this one", "これを維持"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "取り消すと、WAHA はその電話の WhatsApp から外れ（リンク済みのデバイスから消えます）、WAHA が保持しているこの番号の履歴は消去されます。",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "WAHA がこの番号の履歴を消去することを理解しました。",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "取り消しで何が消去されるかを理解したことにチェックを入れてください。何も実行されていません。",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "ペアリングされた電話は、すでにこのハブの別の番号です。このペアリングを取り消すか、先にもう一方の番号を削除してください。",
    ),
    ("Disconnect {alias}", "{alias} を切断"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "切断すると、WAHA でのこの番号のセッションが停止します。WAHA が WhatsApp から外れることはなく、WAHA は履歴を保持します。切断中は、どの Hermes もこの番号で読み取りも送信もできません。再び使うには、もう一度ペアリングしてください。",
    ),
    (
        "Type the alias {alias} to confirm.",
        "確認のため、別名 {alias} を入力してください。",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "入力した別名が一致しません。何も実行されていません。",
    ),
    ("Remove {alias}", "{alias} を削除"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "削除すると、この番号へのすべてのアクセス権が今すぐ終了します。その別名は二度と使われません。",
    ),
    (
        "What happens to its session in WAHA",
        "WAHA でのこの番号のセッションをどうするか",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "停止して WAHA に残す（WAHA が保持する履歴もそのまま）",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "WAHA を WhatsApp から外して削除する：WAHA が保持する履歴は消去されます",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto にはまだメッセージのアーカイブがありません。履歴は WAHA が保持するものだけです。",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "WAHA でのこの番号のセッションをどうするか選んでください。何も実行されていません。",
    ),
    ("In test", "テスト中"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Arauto に組み込む WhatsApp エンジンを検討中です。このバージョンには含まれておらず、このウィンドウは何も実行しません。",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "当面は、「WhatsApp を接続 (WAHA)」ボタンから WAHA で番号をペアリングします。",
    ),
    ("Open the WAHA window", "WAHA のウィンドウを開く"),
    ("Try again", "もう一度試す"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "電話でスキャンしてください: WhatsApp › リンク済みのデバイス › デバイスをリンク。",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "電話で: WhatsApp › リンク済みのデバイス › デバイスをリンク › 電話番号でリンク の順に進み、次のコードを入力してください：",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "この設定がある場合、このリンクで届いたメモは、通知の上限の範囲内で {name} に起動通知を送ります。",
    ),
    ("Who gives it orders", "誰が命令を出すか"),
    ("not recorded", "未登録"),
    ("its own chat", "自分自身とのチャット"),
    ("{n} telephones", "電話 {n} 件"),
    ("1 telephone", "電話 1 件"),
    ("Orders", "命令"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "WhatsApp で {hermes} に命令を出すのは誰か",
    ),
    (
        "This is the number {alias} in Arauto.",
        "これは Arauto の番号 {alias} です。",
    ),
    ("Orders come from", "命令の出どころ"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "自分自身の WhatsApp、自分とのチャット内（self-chat モード）",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto は、{hermes} を含むすべての Hermes が、{hermes} がこれらの命令を受ける会話に書き込むことを拒否します。読み取りはアクセスの設定に従います。",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "ここに何も登録されていなければ、Arauto は何もブロックしません。{hermes} が命令を受ける会話に書き込める Hermes が、あなた、または命令を出す人になりすます可能性があります。",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} はすでにこの電話で命令を受けています。",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "ハブでエラーが発生しました。ハブのログを確認し、その Hermes の登録内容を確かめてください。",
    ),
    (
        "A Hermes could give {hermes} orders",
        "ある Hermes が {hermes} に命令を出せるようになります",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "何もブロックされていません。{hermes} が命令を受ける会話に書き込める Hermes は、命令を出す人になりすませます。",
    ),
    ("Go back", "戻る"),
    ("gives orders to {hermes}", "{hermes} に命令を出す"),
    (
        "{hermes} takes orders here",
        "{hermes} はここで命令を受ける",
    ),
    (
        "Orders on WhatsApp for {alias}",
        "{alias} の WhatsApp での命令",
    ),
    ("Its WhatsApp", "その WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "{hermes} 自身の WhatsApp が動いている電話：{hermes} はそこで命令を受けます。",
    ),
    ("It has no WhatsApp", "WhatsApp はありません"),
    ("A number of Arauto", "Arauto の番号"),
    ("Choose a number", "番号を選んでください"),
    ("Another telephone", "別の電話"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "「別の電話」を選んだときだけ読み取ります。+ と国番号から始めてください（例：+55 11 9XXXX-XXXX）。",
    ),
    ("These telephones", "これらの電話"),
    ("its WhatsApp", "その WhatsApp"),
    ("Other telephones", "その他の電話"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Arauto の番号ではない電話を、1 行に 1 件ずつ。合計で最大 16 件です。",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} を選びました。保存するまで何も保存されません。",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{before} の代わりに {alias} をその WhatsApp として選びました。保存するまで何も保存されません。",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "その WhatsApp の選択肢を選んでください。何も保存されていません。",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} は現在 Arauto の番号ではありません。何も保存されていません。",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "その WhatsApp が動いている別の電話を入力するか、別の選択肢を選んでください。何も保存されていません。",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "その WhatsApp の別の電話が電話として読み取れません。8〜15 桁で、+ と国番号から始めてください。何も保存されていません。",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "「その他の電話」の {n} 行目は電話ではありません。何も保存されていません。",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "自分自身とのチャットと電話の一覧は別々の答えです。一覧を空にするか、「これらの電話」を選んでください。何も保存されていません。",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "先に {hermes} の WhatsApp を選んでください。チャットには 2 つの端があります。何も保存されていません。",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "その WhatsApp が同時に命令を出すことはできません。そのチャットは self-chat モードです。何も保存されていません。",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "命令を出せる電話は最大 16 件です。現在 {n} 件です。何も保存されていません。",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "入力された電話 1 件の確認が必要です。何も保存されていません。",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "入力された電話 {n} 件の確認が必要です。何も保存されていません。",
    ),
    ("Line {n}", "{n} 行目"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "電話ではありません。8〜15 桁で、+ と国番号から始めてください。",
    ),
    ("Not a number of Arauto.", "Arauto の番号ではありません。"),
    (
        "The same telephone as line {n}: it counts once.",
        "{n} 行目と同じ電話です。1 件として数えます。",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "上で選んだ {alias} と同じ電話です。1 件として数えます。",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "これはその WhatsApp です。同時に命令を出すことはできません。",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "+ なしで入力されたため、先頭の数字を国番号として読み取りました。その国でない場合は、+ と国番号から入力してください。もう一度保存すると、読み取ったとおりに保持されます。",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "16 件中 {n} 件（上で選んだ番号を含む）。",
    ),
    (
        "These chats stop being protected",
        "これらのチャットは保護されなくなります",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "これまでその WhatsApp だった {bridge} と、次との間：",
    ),
    ("itself (self-chat mode)", "自分自身（self-chat モード）"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto は、これらのチャットにあらゆる Hermes が再び書き込み、{hermes} に命令を出す人になりすますことを許可します。",
    ),
    ("Remove the protection", "保護を解除"),
    ("Save without protection", "保護なしで保存"),
    (
        "What {alias} is for it",
        "{alias} がその Hermes にとって何か",
    ),
    ("A telephone that gives it orders", "命令を出す電話"),
    (
        "Its WhatsApp, where it takes orders",
        "その WhatsApp（命令を受ける場所）",
    ),
    (
        "takes orders on {alias} now",
        "現在 {alias} で命令を受けています",
    ),
    (
        "{alias} gives it orders now",
        "{alias} は現在命令を出しています",
    ),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "ここでは何も保存されません。{alias} を選んだ状態で Hermes のウィンドウが開きます。",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Hermes と、{alias} がその Hermes にとって何かを選んでください。",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} は {hermes} の WhatsApp です。同時に命令を出すことはできません。",
    ),
    ("Actions: {name}", "操作: {name}"),
    (
        "Issues the first invite for {name}.",
        "{name} に最初の招待を発行します。",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "進行中の {name} の接続に戻ります。",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "招待を発行します。使われると、{name} は新しい端末に移ります。",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "WhatsApp でどのチャットまたはどの電話番号が指示を出せるか。",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "ハブで {name} を閉じます。先に確認します。",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "QR コードまたはペアリングコードで {alias} をペアリングするウィンドウを開きます。",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "進行中の {alias} のペアリングに戻ります。",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "パネルの別のセッションが始めた {alias} のペアリングを表示します。",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "すべての Hermes に対して {alias} を停止します。エイリアスの入力を求めます。",
    ),
    (
        "Starts the failed session of {alias} again.",
        "失敗した {alias} のセッションをもう一度開始します。",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "別の電話が {alias} としてペアリングされました: 残すか取り消すか。",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "この番号のチャットで指示を受ける Hermes。",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "{alias} をハブから外します。エイリアスの入力を求めます。",
    ),
    ("Dismiss", "非表示にする"),
    ("Dismiss: {title}", "非表示にする: {title}"),
    ("Nothing has arrived yet", "まだ何も届いていません"),
    (
        "Type the name {name} to confirm.",
        "確認のため、名前 {name} を入力してください。",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "入力した名前が一致しません。何も実行されていません。",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}。"),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "保存しました。WhatsApp で {hermes} に指示できる相手: {orders}。",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "WhatsApp の外: Telegram など、別の会話プラットフォーム",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "この場合、Arauto は {hermes} について何も拒否しません。ハブはこれを確認できません。{hermes} が WhatsApp でも指示を受ける場合は、代わりにその WhatsApp を登録してください。",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "WhatsApp の外からの指示には電話番号は不要です。「WhatsApp はありません」を選び、「これらの電話」と「その他の電話」は空のままにしてください。何も保存されていません。",
    ),
    ("outside WhatsApp", "WhatsApp の外"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "保存しました。{hermes} は WhatsApp の外から指示を受けます。Arauto はこれについて何も拒否しません。",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "私自身がお願いしています。この Hermes を、私たちの Arauto ハブに「{name}」として再接続してください。この Hermes はすでにこのハブへの接続を持っています。今回の接続がそれを置き換えます。",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "私自身がお願いしています。この Hermes を、私たちの Arauto ハブに「{name}」として再接続してください。この Hermes は以前に接続されていました。今回の接続でそれを元に戻します。",
    ),
    ("Why:", "理由:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "ハブがこの Hermes の資格情報を信頼しなくなりました（AR-501）。新しい接続だけが元に戻します。",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "このハブはバックアップから復元されたため、すべての Hermes は新しい接続で戻ります。",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "以前のリクエストは承認されましたが、コネクターがまだ確認していません。この新しいリクエストがそれを置き換えます。",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "以前のリクエストはパネルでの確認コードを待っているところでした。この新しいリクエストがそれを置き換えます。",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "以前のリクエストは承認されましたが、コネクターが {hours} 時間以内に確認しませんでした（AR-303）。原因の一つは、承認後に gateway が再起動されなかったことです。",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "以前のリクエストの確認コードが {minutes} 分以内に入力されず、リクエストの期限が切れました（AR-302）。",
    ),
    (
        "its previous request was closed before it connected.",
        "以前のリクエストは、接続される前に閉じられました。",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "この Hermes は {days} 日間ハブに届かず、接続の期限が切れました（AR-507）。",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "管理者がハブでこれまでの接続を閉じました（AR-502）。",
    ),
    (
        "its previous connection was closed at its own request.",
        "これまでの接続は、本人の要望で閉じられました。",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "以前の招待は、使われないまま {invite_minutes} 分の期限が過ぎました。",
    ),
    (
        "the admin asked for a new connection.",
        "管理者が新しい接続を求めました。",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "コネクターはバージョン {old} からバージョン {new} に変わります。",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "コネクターは、このハブが提供するものより古いです。今回の接続がそれを置き換えます。",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "コネクターは、このハブが提供するものではありません。今回の接続がそれを置き換えます。",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "{page} を読んで、その手順に従ってください。その中の「Reconnect」の節があなたに当てはまります。わからないことがあれば私に聞いてください。",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "招待（1回限り、発行から {minutes} 分間有効、{deadline} UTC まで。時刻を確認するのはハブで、あなたではありません）:",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} は古いコネクター{old}で動いています。このハブが提供するのは {new} です。更新するには再接続してください。その Arauto ツールは gateway が再起動するまで動き続け、新しいコネクターはその再起動から動きます。",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} には新しいコネクターがインストールされていますが、その後 gateway が再起動されていないため、まだ古いものが動いています。オペレーターに gateway を一度再起動してもらってください。再接続は必要ありません。",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} が申告したコネクターは、このハブが提供するものではありません。",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} が動かしているコネクター {version} のビルドは、このハブが現在提供しているものと異なります。通常はインストール後にハブが更新されたためです。更新するには再接続してください。",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} はこのハブに接続されていますが、コネクターは {ago} からハブに届いていません。まず gateway の再起動を試してください。別のマシンに移った場合や .arauto フォルダーを失った場合にのみ再接続してください。",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "今すぐ発行すると、メッセージは Hermes に次のように伝えます。理由: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "このウィンドウを開いた後で状態が変わりました。メッセージには、現在の理由が書かれます: {reason}",
    ),
    ("Outdated: {n}", "古い: {n}"),
    ("Revoked", "取り消し済み"),
    ("Expired", "期限切れ"),
    ("Left", "退出"),
    ("Restart pending", "再起動待ち"),
    ("stage|Start", "開始"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "キー"),
    ("stage|Connect", "接続"),
    ("stage|Test", "テスト"),
    ("stage|Ready", "準備"),
    ("Before you start", "始める前に"),
    (
        "Find your company's business portfolio",
        "会社のビジネスポートフォリオを探す",
    ),
    (
        "Create a new app, only for Arauto",
        "Arauto 専用の新しいアプリを作成する",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "WhatsApp アカウントと、Meta が作成したテスト用番号を探す",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Arauto がメッセージを送信するためのキーを作成する",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "アプリシークレットをコピーし、メッセージが Meta から届いていると Arauto が分かるようにする",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "テンプレートを作成するシステム用に、別のキーを作成する",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Meta と Arauto を接続し、メッセージが届くようにする",
    ),
    (
        "Send a test message and answer it",
        "テストメッセージを送信して返信する",
    ),
    (
        "Add a payment method to the account",
        "アカウントに支払い方法を追加する",
    ),
    (
        "Publish the app, so real messages arrive",
        "アプリを公開し、実際のメッセージが届くようにする",
    ),
    (
        "Choose the name people will see",
        "相手に表示される名前を決める",
    ),
    (
        "Check that your company is verified by Meta",
        "会社が Meta で認証済みであることを確認する",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "すべて準備できたことを確認し、移行を確定する",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "スマートフォンの WhatsApp アカウントを削除する",
    ),
    ("Add the number in Meta", "Meta に番号を追加する"),
    (
        "Register the number for Arauto",
        "Arauto 用に番号を登録する",
    ),
    ("A real message both ways", "双方向の実際のメッセージ"),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "ハブで問題が発生しました。ハブのログを確認して、もう一度お試しください。",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "先にチェックボックスにチェックを入れてください。何も保存されていません。",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto はすでにこの項目を Meta で確認しています。チェックは Arauto の確認の代わりにはなりません。",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "完了したとのことですが、Arauto はこれを確認できません。",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "このメッセージングアカウントは、このビジネスポートフォリオに属しています。",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "このメッセージングアカウントは別のビジネスポートフォリオに属しています。ミッション 1 または 3 を確認してください。",
    ),
    ("Found: the app {name}.", "見つかりました: アプリ {name}。"),
    (
        "Meta accepted the app secret.",
        "Meta がアプリシークレットを受け付けました。",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta がキーを受け付けました。有効期限はなく、Arauto に必要な 2 つの権限があります。",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta がキーを受け付けました。Arauto に不要な権限 business_management も含まれています。その権限なしで作り直すこともできます。",
    ),
    (
        "Found: the Messaging account {name}.",
        "見つかりました: メッセージングアカウント {name}。",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "見つかりました: 末尾が {digits} の番号（名前: {name}）。",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta が Arauto のアドレスを確認しました。",
    ),
    (
        "The app receives the events of this Messaging account.",
        "アプリはこのメッセージングアカウントのイベントを受信します。",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto が Meta から署名付きイベントを受信しました。アプリシークレットとアドレスは正常です。",
    ),
    (
        "The display name is set ({status}).",
        "表示名が設定されています（{status}）。",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "表示名は設定済みですが、Meta はまだ承認していません（{status}）。先に進めます。Meta は後で審査します。",
    ),
    ("The business is verified.", "会社は認証済みです。"),
    (
        "Paste the {field} first.",
        "先に {field} を貼り付けてください。",
    ),
    (
        "Checked after the step \"{step}\".",
        "「{step}」のステップの後に確認しました。",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta はこれを Arauto に表示しません。完了したらチェックを入れてください。",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto はまだ署名付きイベントを受信していません。Meta の Webhook 設定で、messages フィールドの横にあるテストを押してください。",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "ID は数字だけです。Meta の画面からもう一度コピーしてください。",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "これは ID ではなくキーのようです。消去して、「{field}」フィールドだけに貼り付けてください。",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "これはキーではなく ID のようです。「{field}」フィールドに貼り付けてください。",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "これは Meta のアクセスキーではないようです。キー全体をもう一度コピーしてください。",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "これはアプリシークレットではないようです。アプリの基本設定からもう一度コピーしてください。",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "同じ ID が 2 つのフィールドに入っています。各フィールドにはそれぞれの ID を入れます。「{field}」フィールドを確認してください。",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta はアプリ ID とアプリシークレットの組み合わせを拒否しました。アプリの基本設定からアプリシークレットをもう一度コピーし、アプリ ID を確認してください。",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta がキーを拒否しました。失効している、期限が切れている、または全体がコピーされていません。システムユーザーの新しいキーを作成して、もう一度貼り付けてください。",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "これは一時的なキーで、まもなく使えなくなります。有効期限を Never にして、システムユーザーのキーを作成してください。",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "このキーはシステムユーザーのものではありません。システムユーザーの画面でキーを作成してください。",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "このキーは別のアプリ用に作成されています。作り直して、アプリ ID のアプリを選んでください。",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "このキーではメッセージを送信できません。権限 whatsapp_business_messaging にチェックを入れて、キーを作り直してください。",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "このキーではアカウントを読み取れません。権限 whatsapp_business_management にチェックを入れて、キーを作り直してください。",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta によると、このキーにはこの操作に必要な権限がありません。システムユーザーがアプリと 2 つのアカウントの両方を持っていることを確認して、キーを作り直してください。",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta はこの ID を認識していないか、キーから見えません。「{field}」フィールドをコピーしたか確認してください。",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "システムユーザーは WhatsApp アカウントにアクセスできません。ビジネス設定で、WhatsApp アカウントとメッセージングアカウントの両方を割り当ててから、もう一度確認してください。",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "この電話番号 ID は、このメッセージングアカウントにありません。同じ API Setup 画面から電話番号 ID をコピーしてください。",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta はまだ Arauto のアドレスを確認していません。アドレスを確認し、新しい確認値を作成して（有効期間は {minutes} 分）貼り付け、Meta で Verify and save を押してください。",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "アプリはまだこのメッセージングアカウントのイベントを受信していません。「アプリを購読」を押してください。",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta が表示名を拒否しました。WhatsApp Manager で別の名前を選んでください。",
    ),
    (
        "The business is not verified yet ({status}).",
        "会社はまだ認証されていません（{status}）。",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta はポリシー上の理由で、現在これをブロックしています。Meta のビジネス設定で、アカウントのアラートを確認してください。",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta が Arauto に待つよう求めました。数分後にもう一度お試しください。",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta の応答に問題がありました。数分後にもう一度お試しください。",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta に拒否されました（コード {code}）。",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto は Meta に接続できませんでした。サーバーのインターネット接続を確認して、もう一度お試しください。",
    ),
    ("Meta found the app.", "Meta がアプリを見つけました。"),
    (
        "Meta found the Messaging account.",
        "Meta がメッセージングアカウントを見つけました。",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta がメッセージングアカウント内の電話番号を見つけました。",
    ),
    ("The display name is set.", "表示名が設定されています。"),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "表示名は設定済みですが、Meta はまだ承認していません。先に進めます。Meta は後で審査します。",
    ),
    (
        "The business is not verified yet.",
        "会社はまだ認証されていません。",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta に拒否されました。しばらくしてからもう一度確認してください。",
    ),
    (
        "Checked after an earlier mission.",
        "以前のミッションの後に確認しました。",
    ),
    ("Business portfolio ID", "ビジネスポートフォリオ ID"),
    ("App ID", "アプリ ID"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "メッセージングアカウント ID（旧 WhatsApp Business アカウント ID）",
    ),
    ("Phone number ID", "電話番号 ID"),
    ("The business portfolio", "ビジネスポートフォリオ"),
    ("The app", "アプリ"),
    ("The app secret", "アプリシークレット"),
    ("The access key of Arauto", "Arauto のアクセスキー"),
    ("The Messaging account", "メッセージングアカウント"),
    ("The phone number", "電話番号"),
    ("The separate key for templates", "テンプレート用の別のキー"),
    ("The webhook address", "Webhook のアドレス"),
    (
        "The app receives the account's events",
        "アプリはアカウントのイベントを受信する",
    ),
    ("A signed test event", "署名付きテストイベント"),
    ("A payment method", "支払い方法"),
    ("The display name", "表示名"),
    ("The app in Live mode", "Live モードのアプリ"),
    ("The business verification", "会社の認証"),
    ("Meta access token", "Meta アクセストークン"),
    ("App secret", "アプリシークレット"),
    ("ID", "ID"),
    ("an earlier mission", "以前のミッション"),
    ("Where", "場所"),
    (
        "(opens Meta in a new tab)",
        "（Meta を新しいタブで開きます）",
    ),
    ("What to copy", "コピーするもの"),
    (
        "This screen looks different?",
        "この画面が違って見えますか？",
    ),
    ("What it is", "これは何か"),
    ("What it looks like", "見た目"),
    ("Meta's page", "Meta のページ"),
    ("Read it at Meta", "Meta で確認する"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta は画面を随時変更します。値はどこにあっても同じです。貼り付けて確認を押すと、正しいかどうかが分かります。",
    ),
    ("Screens checked on", "画面の確認日"),
    ("Meta's page for this step", "このステップの Meta のページ"),
    ("on Meta:", "Meta で:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} を {set} に設定 · Meta が {ok} に受け付け",
    ),
    ("{label} set {set}", "{label} を {set} に設定"),
    ("Replace", "置き換える"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto はこれを二度と表示しません。あなたにも表示しません。",
    ),
    ("Save and check", "保存して確認"),
    ("Paste it only here.", "ここにだけ貼り付けてください。"),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "チャットやメールで送らないでください。Arauto は封印して保管し、二度と表示しません。",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "保存しました。ミッション 4 の後、キーで確認しました。",
    ),
    ("Paste them in Arauto", "Arauto に貼り付ける"),
    ("Paste it in Arauto", "Arauto に貼り付ける"),
    ("Check with Meta", "Meta と照合する"),
    ("You need", "必要なもの"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Meta（Facebook）にある会社のビジネスポートフォリオの管理者アクセス。",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "パソコン: Meta の画面はパソコンのほうが操作しやすいです。",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "ご自身のスマートフォン（テストメッセージ用、ミッション 8）。",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "どのミッションでも中断できます。Arauto はこれまでの操作を保存し、あなたまたは別の管理者が、最初の未完了のミッションから再開できます。",
    ),
    ("Only digits, about 15 of them.", "数字のみ、約 15 桁。"),
    ("Open Business info", "Business info を開く"),
    (
        "Sign in with the account that is admin of the company.",
        "会社の管理者であるアカウントでサインインします。",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "左側のメニューで: {a} → {b}。",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Meta のフィールド"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "画面上の場所"),
    (
        "Under the company name, at the top of the page.",
        "会社名の下、ページの上部。",
    ),
    ("Looks like", "見た目"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "Meta が会社のアカウントに付ける番号です。アプリと WhatsApp 番号はそのアカウントに属します。",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "数字のみ。「Business portfolio ID」という語とともに表示されます。",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "会社にすでにアプリがあっても、新しいアプリを作成してください。アプリは WhatsApp のイベントを 1 つのアドレスにしか送信しません。別のシステムのアプリを Arauto に向けると、そのシステムが切断されます。",
    ),
    ("Open Create app", "「アプリを作成」を開く"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}: {b} を選びます。{c}。"),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: 会社のポートフォリオ（ミッション 1 のもの）を選びます。{b}。",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: Meta には会社の認証と App Review が表示されます。ご自身の番号を使うだけなら App Review の提出は不要です。{b}。",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}。"),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}、上部の最初のフィールド。",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "作成したばかりのアプリの番号です。Arauto はこのアプリの名義で Meta と通信します。",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "数字のみ。My Apps のアプリのカードにも「App ID」として表示されます。",
    ),
    ("Open the app's API Setup", "アプリの API Setup を開く"),
    (
        "In the app: {a} → {b} → {c}.",
        "アプリで: {a} → {b} → {c}。",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Meta がアカウントを求めたら、{a} で会社のアカウントを選びます。",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "今は {a} に触れないでください。そのキーは 1 日しか有効ではありません。正しいキーはミッション 4 で作成します。",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "Meta の 1 つ目の値"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "（旧 WhatsApp Business アカウント ID）",
    ),
    ("2nd value on Meta", "Meta の 2 つ目の値"),
    (
        "{a}, under the test number in {b}",
        "{a}、{b} のテスト用番号の下",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "どちらも数字のみです。別の番号なので、取り違えないでください。",
    ),
    ("Messaging account ID", "メッセージングアカウント ID"),
    ("Test number's phone number ID", "テスト用番号の電話番号 ID"),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "WhatsApp の番号を保管するアカウントと、Meta がすべての新しいアプリに無料で提供するテスト用番号。",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "2 つの異なる番号で、数字のみ。どちらも API Setup ページにあります。",
    ),
    ("Open System users", "「システムユーザー」を開く"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: 名前を {name}、ロールを {d} にします。",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "それを選択 → {a}: ミッション 2 のアプリに {b}。続いて 2 つのアカウントそれぞれに {c}: {d} の下のものと {e} の下のもの。",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: アプリを選び、有効期限は Never、{send} と {manage} にチェックを入れます。{a}。",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Meta の値"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "Generate token の直後にウィンドウで Meta が一度だけ表示するキー。",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "英数字の長いテキストで、数百文字あります。",
    ),
    (
        "the key from Generate token",
        "Generate token で作成したキー",
    ),
    ("Mission {n}:", "ミッション {n}:"),
    ("Check again", "もう一度確認"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "「システムユーザー」の永続キー: 会社のユーザーで、人ではなくプログラムです。",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "長いテキストです。API Setup ページのキーは別の一時的なものです。",
    ),
    ("Open the app's Basic settings", "アプリの基本設定を開く"),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}。Meta から Facebook のパスワードを求められます。",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "Basic の上部、App ID の隣。",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "英数字 32 文字（0–9、a–f）。",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta は Arauto に送るすべてのメッセージにこのシークレットで署名します。Arauto は、これで署名されていないものをすべて拒否します。",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 文字。「表示」をクリックするまで隠されています。",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: 別のシステムユーザー（別の名前）。",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "そのキーは、そのシステムのチームが求める方法で渡してください。Arauto には絶対に貼り付けないでください。",
    ),
    ("When it is done", "完了したら"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto はこのキーを見られません。保存するのはあなたのチェックだけです。",
    ),
    ("Copy", "コピー"),
    (
        "Open the app's Configuration",
        "アプリの Configuration を開く",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}。"),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "下の 2 つの値を {a} と {b} に貼り付けてから、{c}。",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "表示される一覧で {field} を購読し、その行の {a} を押します。",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "Meta にコピー"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "ハブにはまだ Meta 用のアドレスがありません。Arauto をインストールした人が、ハブのサーバーで ARAUTO_LISTEN_WEBHOOK と ARAUTO_WEBHOOK_URL を設定します。",
    ),
    (
        "The verify value works for {left} more, once.",
        "確認値はあと {left} 有効で、一度だけ使えます。",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "確認値を作成しました。表示されるのは一度だけです。Meta に貼り付けていない場合は、もう一度作成してください。",
    ),
    ("Make a verify value", "確認値を作成"),
    (
        "Waiting for Meta to check the address…",
        "Meta がアドレスを確認するのを待っています…",
    ),
    (
        "The app does not receive the account's events yet.",
        "アプリはまだアカウントのイベントを受信していません。",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Meta のテストイベントを待っています（上のステップ 3）。",
    ),
    ("Subscribe the app", "アプリを購読"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "Webhook は、人々があなたの番号に送ったメッセージと、Arauto が送ったメッセージの配信通知を、Meta が届けるアドレスです。",
    ),
    (
        "An https address of your hub, and the field messages.",
        "ハブの https アドレスと、messages フィールド。",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta は、会話を開始するメッセージに料金がかかります。支払い方法がないと、Meta はそれを拒否します。",
    ),
    (
        "Open the accounts in Business settings",
        "ビジネス設定でアカウントを開く",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → ミッション 3 のアカウント。",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "右側のパネルで: {a} → {b}。",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    ("I added a payment method", "支払い方法を追加しました"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto はこれを Meta から読み取れません。保存するのはあなたのチェックだけです。",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "支払い方法は、広告ではなくメッセージングアカウントに属します。",
    ),
    (
        "A card or another method, in the account's panel.",
        "カードなどの方法を、アカウントのパネルで設定します。",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "アプリが開発中の間は、Meta のテストは動作しますが、一部の実際のメッセージは Arauto に届きません。ご自身のアプリの公開に Meta の審査は不要です。",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: {c}（会社のプライバシーページ）と {d} を入力します。{e}。",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "完了条件: {a} でアプリが {b} と表示されること。",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "アプリが公開されています（Mode: Live）",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto はこれを Meta から読み取れません。最後のミッションの最初の実際のメッセージが、それを証明します。",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "開発中のアプリは作成者だけのものです。公開すると、実際の人々に対応します。",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "My Apps のアプリのカードで: 「Mode: Live」。",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "表示名は、キャンペーン用の番号を追加するとき（ミッション 16）に入力します。Meta が受け付けるよう、今のうちに Meta のルールに従って決めてください。",
    ),
    ("Open Meta's name rules", "Meta の名前ルールを開く"),
    (
        "The name must be your company's, or clearly tied to it.",
        "名前は会社の名前、または会社と明確に結び付いたものにしてください。",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "あとで変更するには: {a} → {b} → 番号 → {c} → {d} → {e}。",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "名前を決めました"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto は、ミッション 16 の後に Meta から名前と審査結果を読み取ります。",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "相手のスマートフォンのチャット上部に表示される名前。",
    ),
    ("Your company's name.", "会社の名前。"),
    ("What Meta says", "Meta の説明"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "未認証でも先に進めます。認証されるまでは、Meta は 1 日 250 人まで連絡できるようにします。",
    ),
    (
        "Open Authorizations and verifications",
        "Authorizations and verifications を開く",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Meta の手順に従ってください。審査は Meta が行い、Arauto は結果を読み取ります。",
    ),
    ("I sent it for verification", "認証に提出しました"),
    (
        "Arauto reads Meta's answer when you check again.",
        "もう一度確認すると、Arauto が Meta の回答を読み取ります。",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "会社が実在することを Meta が確認するものです。1 日に連絡できる人数が増えます。",
    ),
    (
        "A status: verified, in review or not verified.",
        "状態: 認証済み、審査中、または未認証。",
    ),
    ("Stages", "ステージ"),
    ("Missions", "ミッション"),
    (
        "Mission {n}: {goal} · {state}",
        "ミッション {n}: {goal} · {state}",
    ),
    ("done", "完了"),
    ("current", "現在"),
    ("left", "残り"),
    ("Mission {n} of {all}", "ミッション {n} / {all}"),
    ("{done} done · {left} left", "完了 {done} · 残り {left}"),
    ("Stop here", "ここで止める"),
    ("Start", "開始"),
    ("See the list", "一覧を見る"),
    ("Next mission", "次のミッション"),
    (
        "The next mission opens when this one is done.",
        "このミッションが完了すると、次のミッションが開きます。",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "WhatsApp を接続（公式 · Meta）",
    ),
    ("Close: your progress is kept", "閉じる: 進捗は保存されます"),
    ("Mission {n}", "ミッション {n}"),
    ("not set", "未設定"),
    ("Meta test number", "Meta のテスト用番号"),
    ("official · Meta", "公式 · Meta"),
    ("Setting up", "設定中"),
    ("Continue setup", "設定を続ける"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta はこのアクセストークンの有効期限を示しませんでした。永続トークンを作成してください（ミッション 4）。",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "アプリはこのメッセージングアカウントのイベントを受信しています。別のアプリも受信しています。Arauto のアプリが専用のもので、ミッション 2 で作成したものか確認してください。",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "アプリはまだこのメッセージングアカウントのイベントを受信しておらず、別のアプリが受信しています。Arauto のアプリが専用のもので、ミッション 2 で作成したものか確認してから、「アプリを購読」を押してください。",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "アプリをメッセージングアカウントに購読させますか？",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto は、このメッセージングアカウントのイベントをミッション 2 のアプリに送るよう Meta に依頼します。Meta の設定が 1 つ変わります。ほかのアプリには手を加えません。",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "別のアプリがすでにこのメッセージングアカウントのイベントを受信しています。ほかのシステムのものなら、そのままにしてください。受信は続きます。Arauto は自分専用のアプリを使う必要があり、そのアプリは使いません。",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "確認しました: ミッション 2 のアプリをこのメッセージングアカウントに購読させる",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "確認するにはチェックボックスにチェックを入れてください。Meta では何も変更されていません。",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "ミッション 2 で Arauto 用に作成したアプリだけを使ってください。アプリは WhatsApp のイベントを 1 つのアドレスにしか送信しません。別のシステムのアプリを Arauto に向けると、そのシステムが切断されます。",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "あなたの返信が Arauto に届きました。Meta がこの番号のメッセージをハブに届けています。",
    ),
    ("A test message answered", "返信があったテストメッセージ"),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Meta のテスト用番号は、テストリストにあるスマートフォンにしかメッセージを送れません。API Setup の To でご自身のスマートフォンを追加してから、もう一度送信してください。",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: ご自身のスマートフォンを追加します。WhatsApp がコードを送るので、そのスマートフォンで入力してください。",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "ここに戻ってください。"),
    ("Send from Arauto", "Arauto から送信"),
    (
        "Your phone (the one on Meta's test list)",
        "お使いのスマートフォン（Meta のテストリストにあるもの）",
    ),
    ("Send test message", "テストメッセージを送信"),
    (
        "Meta took the test message from its test number.",
        "Meta はテスト用番号からのテストメッセージを受け取りました。",
    ),
    (
        "Now answer it on your phone with any word.",
        "今度は、スマートフォンから好きな言葉で返信してください。",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "すべてが動いていることの証明: Arauto が送り、Meta が届け、あなたの返信が戻ってきます。",
    ),
    (
        "A short message from Meta's test number.",
        "Meta のテスト用番号からの短いメッセージ。",
    ),
    ("Approved", "承認済み"),
    (
        "Approved, but this version cannot send it",
        "承認済みですが、このバージョンでは送信できません",
    ),
    ("Meta is reviewing", "Meta が審査中"),
    ("Rejected", "却下"),
    ("Paused", "一時停止"),
    ("Disabled", "無効"),
    (
        "Templates Meta has for this account",
        "このアカウントに対して Meta が持つテンプレート",
    ),
    ("Category", "カテゴリ"),
    (
        "The list was read from Meta {when}.",
        "一覧は {when} に Meta から読み取りました。",
    ),
    ("Refresh from Meta", "Meta から更新"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta は {name} を却下しました。テンプレートのシステムが修正して、もう一度送る必要があります。",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "承認済みのテンプレートはまだありません。Meta が 1 つ承認すると、次のミッションが開きます。",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Meta があらかじめ承認する定型メッセージです。会話を始められるのはテンプレートだけです。",
    ),
    ("A name, a language and a state.", "名前、言語、状態。"),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "キーとアプリシークレットを Meta が受け付けました（ミッション 4、5）。",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook を接続してテストしました（ミッション 7）。",
    ),
    (
        "Test message sent and answered (mission 8).",
        "テストメッセージを送信し、返信がありました（ミッション 8）。",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "支払い方法: 完了したとのことです（ミッション 9）。",
    ),
    (
        "App published: you said it is done (mission 10).",
        "アプリを公開: 完了したとのことです（ミッション 10）。",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "緑: Arauto が Meta で確認しました。輪: 完了したとのことです。琥珀色: お知らせで、先に進むのは止めません。",
    ),
    (
        "Move {alias} to the official API?",
        "{alias} を公式 API に移しますか？",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "番号 {alias} は WhatsApp アプリと WAHA から外れます:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "スマートフォンで、その WhatsApp アカウントを削除します。スマートフォンと WAHA の履歴は失われます。",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA はこの番号の対応をやめます。アクセス権のある Hermes は、最後まで送信しないでください。",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "残るもの: 別名、アクセス権、各連絡先の Hermes セッション。残らないもの: グループ。",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "この番号で送信する Hermes は停止しており、会話の途中の人もいません",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "確認するにはチェックボックスにチェックを入れてください。何も変更していません。",
    ),
    (
        "Type the alias to confirm:",
        "確認のため、別名を入力してください:",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "入力した別名は、この番号の別名ではありません。何も変更していません。",
    ),
    ("Move the number", "番号を移す"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "移す番号を選んでください。WhatsApp アプリと WAHA から外れ、Meta に移ります。別名、アクセス権、各連絡先の Hermes セッションは残ります。",
    ),
    ("Numbers of WAHA", "WAHA の番号"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "移せる WAHA の番号がありません。先に「WhatsApp を接続 (WAHA)」で追加してペアリングしてください。",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "番号 {alias} は WhatsApp アプリと WAHA から外れ、Meta に移ります。その前に:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} は、このハブの WAHA の番号ではありません。",
    ),
    ("Start the move", "移行を開始"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "番号は WhatsApp アプリか Meta のプラットフォームのどちらか一方にだけ置けます。両方には置けません。",
    ),
    (
        "The list above, all green.",
        "上の一覧がすべて緑であること。",
    ),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "{alias} のスマートフォンで。スマートフォンのチャット履歴は失われます。ミッション 17 までにこの番号へ送られたメッセージは、Meta で待機します。",
    ),
    ("On the phone", "スマートフォンで"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "WhatsApp（または WhatsApp Business）を開きます。",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    ("Type the number and confirm.", "番号を入力して確認します。"),
    ("Then", "その後"),
    (
        "I deleted the WhatsApp account",
        "WhatsApp アカウントを削除しました",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto はスマートフォンを見られません。保存するのはあなたのチェックだけです。",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "番号が空くまで、Meta で数分かかります。お待ちください:",
    ),
    ("Time left: {left}", "残り時間: {left}"),
    (
        "The number should be free now.",
        "番号はもう空いているはずです。",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta は、まだ WhatsApp アプリにある番号を拒否します。",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "WhatsApp 自身のメニュー（スマートフォン上）です。機種やバージョンによって異なる場合があります。",
    ),
    ("Send code by SMS", "コードを SMS で送る"),
    ("Send code by call", "コードを電話で送る"),
    (
        "Code Meta sent to the phone",
        "Meta がスマートフォンに送ったコード",
    ),
    ("Verify", "確認"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "WhatsApp Manager で Phone numbers を開く",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}。"),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "ミッション 11 の表示名を入力し、続けて番号を入力します。Meta が SMS または電話でスマートフォンにコードを送るので、そこで入力してください。",
    ),
    (
        "Open the new number and copy its {a}.",
        "新しい番号を開き、その {a} をコピーします。",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "{alias} の番号が見つかりました。コードは確認済みです。",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta はまだ表示名を確認していません。先に進めます。",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "{alias} と同じ電話番号です。次に、Arauto が登録します。",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta が表示名を拒否しました (DECLINED)。変更して（ミッション 11）、もう一度確認してください。",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Meta が示す番号は、{alias} の番号と異なります。",
    ),
    ("This id", "この ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "正しい番号の ID をコピーするか、正しい番号を Meta に追加してください。",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta は、この番号があなたのものだとまだ確認していません。",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta がスマートフォンにコードを送りました。下に入力してください。",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta がコードを拒否しました（コード {code}）。確認するか、別のコードを依頼してください。",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "Meta 内でのあなたの電話番号の番号です。電話番号そのものとは異なります。",
    ),
    ("Digits only, about 15.", "数字のみ、約 15 桁。"),
    ("Registered", "登録済み"),
    (
        "Registered on Meta's platform.",
        "Meta のプラットフォームに登録しました。",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} は公式になりました。別名とアクセス権は同じです。",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "{alias} の WAHA セッションを停止しました。履歴は WAHA に残ります。",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "{alias} の WAHA セッションをログアウトして削除しました。",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA が応答しませんでした。ハブの運用者に、{alias} の WAHA セッションを手動で停止するよう依頼してください。",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "後で Meta が表示名を承認したら、同じ PIN でもう一度登録して、相手に名前が表示されるようにしてください。PIN は Arauto の外で保管してください。Arauto は保存しません。",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta が登録を拒否しました（コード {code}）。何も移していません。",
    ),
    ("The way back", "元に戻す方法"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} は以前のまま WAHA にあります。別名とアクセス権も以前のとおりです。",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "スマートフォンに WhatsApp をもう一度インストールして、番号を確認します。",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "WhatsApps の {alias} の行で: 操作 → 再ペアリング。",
    ),
    ("Two-step PIN", "2 段階認証の PIN"),
    ("PIN (6 digits)", "PIN（6 桁）"),
    ("Register the number", "番号を登録"),
    (
        "Also delete the WAHA session of this number with its history",
        "この番号の WAHA セッションも履歴ごと削除する",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "チェックしない場合、WAHA はセッションを停止するだけで、履歴は残します。",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "番号にすでに 2 段階認証の PIN がある場合は、それを入力します。ない場合は 6 桁を選んでください。それが PIN になります。Arauto の外で保管してください。再登録のときに Meta が求めます。Arauto は保存しません。",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "登録すると、Arauto のために、番号が Meta のプラットフォームで有効になります。",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "Arauto が行います。Meta にはそのためのボタンがありません。",
    ),
    ("{alias} is official", "{alias} は公式です"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "あなたのメッセージが届き、Arauto の返信もあなたに届きました。アクセス権のある Hermes は、これまでどおり使います。",
    ),
    ("1. From your phone", "1. お使いのスマートフォンから"),
    (
        "Write any word to {alias} on WhatsApp.",
        "WhatsApp で {alias} に好きな言葉を送ってください。",
    ),
    (
        "Your message arrived, signed by Meta.",
        "あなたのメッセージが、Meta の署名付きで届きました。",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "まだ何も届いていません。アプリが公開されているか確認し（ミッション 10）、もう一度送ってください。",
    ),
    ("Waiting for your message…", "メッセージを待っています…"),
    ("2. Arauto answers", "2. Arauto が返信"),
    ("Send an answer", "返信を送る"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "これは電話番号ではありません。国番号付きで、+ の後は数字のみで入力してください。",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "PIN は 6 桁です。何も送信していません。",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "コードは 6 桁です。何も送信していません。",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "これは、このハブの WAHA の番号ではありません。何も変更していません。",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "この電話番号 ID は、すでにハブの別の番号のものです。何も変更していません。",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "そのメッセージのチャットは、もうハブにありません。何も送信していません。",
    ),
    ("Restricted number", "制限された番号"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta が公式の番号またはそのアカウントを制限しました。Meta が解除するまで送信できません。Meta の Business settings で、アカウントのアラートを確認してください。",
    ),
    ("Meta keys", "Meta のキー"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta が公式エンジンのキーを拒否しました。公式エンジンのセットアップガイドのミッション 4 と 5 で置き換えてください。",
    ),
    ("Payment", "支払い"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta が、アカウントの支払いの問題で送信を 1 件拒否しました。公式エンジンのセットアップガイドのミッション 9 で、支払い方法を確認してください。",
    ),
    ("Not registered", "未登録"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta によると、公式の番号が Cloud API に登録されていません。もう一度登録してください。Arauto は PIN をもう一度求めます。",
    ),
    ("Restricted", "制限中"),
    ("Keys refused", "キー拒否"),
    ("Payment problem", "支払いの問題"),
    ("Quality high", "品質: 高"),
    ("Quality medium", "品質: 中"),
    ("Quality low", "品質: 低"),
    ("Quality not rated", "品質: 未評価"),
    ("limit 250 people a day, shared", "上限 1 日 250 人、共有"),
    (
        "limit 2,000 people a day, shared",
        "上限 1 日 2,000 人、共有",
    ),
    (
        "limit 10,000 people a day, shared",
        "上限 1 日 10,000 人、共有",
    ),
    (
        "limit 100,000 people a day, shared",
        "上限 1 日 100,000 人、共有",
    ),
    ("no limit on people a day", "1 日の人数に上限なし"),
    ("name approved", "名前: 承認済み"),
    ("name declined", "名前: 却下"),
    ("name in review", "名前: 審査中"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "別名とアクセス権は同じです。番号はスマートフォンのアプリと WAHA から外れます。公式ガイドを最後のステージで開きます。",
    ),
    ("Move to the official API", "公式 API に移す"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp が {alias} を制限しました。今は送信できません。",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta が {alias} のキーを拒否しました。置き換えてください。",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta が、アカウントの支払いの問題で {alias} の送信を 1 件拒否しました。支払い方法を確認してください（ミッション 9）。",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} は Cloud API に登録されていません。もう一度登録してください。Arauto は PIN をもう一度求めます。",
    ),
    ("High", "高"),
    ("Medium", "中"),
    ("Low", "低"),
    ("Unknown", "不明"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "1 日 250 人。このビジネスポートフォリオのすべての番号で共有",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "1 日 2,000 人。このビジネスポートフォリオのすべての番号で共有",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "1 日 10,000 人。このビジネスポートフォリオのすべての番号で共有",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "1 日 100,000 人。このビジネスポートフォリオのすべての番号で共有",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "1 日の人数に上限なし。このビジネスポートフォリオのすべての番号で共有",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta がこの番号のキーを拒否しました。下の「キーを置き換える」を使ってください。",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta によると、この番号は Cloud API に登録されていません。下の「再登録」を使ってください。",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta が、アカウントの支払いの問題で送信を 1 件拒否しました。支払い方法を確認してください（セットアップガイドのミッション 9）。",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp がこの番号を制限しました。今は送信できません。Meta の Business settings で、アカウントのアラートを確認してください。",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta が登録を拒否しました（コード {code}）。番号は以前のままです。",
    ),
    (
        "Registered again. The number answers as before.",
        "もう一度登録しました。番号はこれまでどおり応答します。",
    ),
    (
        "The templates were read from Meta.",
        "テンプレートを Meta から読み取りました。",
    ),
    ("Quality", "品質"),
    ("Messaging limit", "メッセージ上限"),
    ("Not read from Meta yet", "まだ Meta から読み取っていません"),
    ("Display name", "表示名"),
    ("Declined", "却下"),
    ("In review", "審査中"),
    ("Templates", "テンプレート"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "テンプレートはまだありません。「Meta から更新」を押して一覧を読み取ってください。",
    ),
    ("Header", "ヘッダー"),
    ("Values", "値"),
    ("text", "テキスト"),
    ("image", "画像"),
    ("not supported", "未対応"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "テンプレートは Meta のツールで作成します。送信できるのは承認済みのものだけです。",
    ),
    ("Replace keys", "キーを置き換える"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "空のフィールドでミッション 4 を開きます。ミッション 5 は、アプリシークレットについて同じことをします。",
    ),
    ("Setup guide", "セットアップガイド"),
    ("Register again", "再登録"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "新しい表示名が承認されると Meta が求めます。以前と同じ PIN をもう一度入力してください。Arauto は保存しません。",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "これらの WhatsApp の命令用チャットは、移行とともに終わり、Arauto は保護をやめます:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: 自身の WhatsApp がこの番号で動いています。誰が命令するかの記録は削除され、その後は別の Hermes からノート経由で命令を受けます。",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: この番号が WhatsApp で命令を出しています。この番号は記録から外れます。",
    ),
    ("Template", "テンプレート"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta が {alias} に付ける品質が「低」に下がりました。Meta が制限する可能性があります。相手が期待していないメッセージの送信を減らしてください。",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta が公式の番号に付ける品質が「低」に下がりました。Meta が制限する可能性があります。相手が期待していないメッセージの送信を減らしてください。",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "Meta が {alias} に付ける品質が「中」に下がりました。相手が期待していないメッセージの送信を減らしてください。",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "Meta が公式の番号に付ける品質が「中」に下がりました。相手が期待していないメッセージの送信を減らしてください。",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta がテンプレート {template} を一時停止しました。Meta が停止を解除するまで送信できません。公式の番号の「操作」で確認してください。",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta がテンプレート {template} を無効にしました。もう送信できません。公式の番号の「操作」で確認してください。",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta が公式の番号のテンプレートを一時停止または無効にしました。公式の番号の「操作」で確認してください。",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "番号 {alias}（{phone}）は WhatsApp アプリと WAHA から外れ、Meta に移ります。その前に:",
    ),
    ("Keys", "キー"),
    (
        "Set {set} · Meta accepted them {ok}",
        "{set} に設定 · Meta が {ok} に受け付け",
    ),
    ("Set {set}", "{set} に設定"),
    ("Not set", "未設定"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta が {alias} のキーを拒否しました。その「操作」の「キーを置き換える」で置き換えてください。",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta によると、{alias} は Cloud API に登録されていません。その「操作」の「再登録」でもう一度登録してください。",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta が、アカウントの支払いの問題で {alias} の送信を 1 件拒否しました。セットアップガイドのミッション 9 で支払い方法を確認してください。",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp が {alias} を制限しました。今は送信できません。Meta の Business settings で、アカウントのアラートを確認してください。",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} は {hermes} への命令を受け付けています。公式 API へ移す前に「一般向け対応」に設定してください。何も変更していません。",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "{number} からの命令を受け取るには {hermes} を再接続してください。コネクターがこの種類の番号より古いです。",
    ),
    ("Public service", "一般向け対応"),
    ("Orders for {hermes}", "{hermes} への命令"),
    ("Orders: no Hermes", "命令: Hermes なし"),
    (
        "No telephone: nothing here is an order",
        "電話番号なし: ここでは何も命令になりません",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "この番号は別の Hermes への命令を受け付けています。その Hermes だけがアクセスできます。先に「一般向け対応」に設定してください。何も保存されていません。",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} は Arauto 経由で {hermes} への命令を受け付けているため、この記録には入れられません。何も変更していません。",
    ),
    ("Numbers and roles", "番号と役割"),
    ("Role of {alias}", "{alias} の役割"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "ここには誰でも書き込めます。書かれた内容はデータであり、命令にはなりません。",
    ),
    ("Orders for one Hermes", "1 つの Hermes への命令"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "命令を出せるのはリストの電話番号だけです。それ以外の人には返信されず、誰も起動しません。",
    ),
    ("Telephones that may give orders", "命令を出せる電話番号"),
    (
        "One per line, with + and the country code. At most 16.",
        "1 行に 1 つ、+ と国番号から始めます。最大 16 件です。",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "電話番号はまだありません。この番号では何も命令になりません。",
    ),
    (
        "{n} of 16: remove {k}.",
        "{n} / 16: {k} 件削除してください。",
    ),
    (
        "16 of 16: the list is full.",
        "16 / 16: リストがいっぱいです。",
    ),
    ("{n} of 16", "{n} / 16"),
    (
        "is not a telephone: start with + and the country code.",
        "は電話番号ではありません。+ と国番号から始めてください。",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "今後、{alias} のメッセージはすべて再びデータとして扱われ、電話番号のリストは消去されます。すでに {hermes} にある命令の会話はそこに残ります。",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "{alias} が {hermes} への命令を受け付けるようにしますか？",
    ),
    ("Telephones on the list", "リストの電話番号"),
    ("none yet", "まだありません"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "このリストの電話番号から届くメッセージはすべて {hermes} への命令になり、持っているツールで実行されます。間違った電話番号は見知らぬ人に命令を出させてしまいます。この番号が命令を受け付けている間は、{hermes} だけがこの番号を使えます。",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "{hermes} がこの番号に自前の WhatsApp 連携も持っている場合は、オフにしてください。メッセージのたびに {hermes} が 2 回起動されます。Arauto はこれを確認できません。",
    ),
    (
        "Yes, take orders for {hermes}",
        "はい、{hermes} への命令を受け付ける",
    ),
    ("Refused", "拒否"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "命令を受け付けられるのは WAHA 上の番号だけです。公式 API の番号は一般向けに対応します。何も変更していません。",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} も {alias} にアクセスできます。命令を受け付ける番号は 1 つの Hermes だけのものです。先にそのアクセスを外してください。何も変更していません。",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} が {alias} で命令を受け付けるには、読み取り・送信・起動通知が必要です。不足: {verbs}。何も変更していません。",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} は {hermes} の WhatsApp 命令の記録に入っています（操作「命令」）。その記録にある番号は Arauto 経由で命令を受け付けられません。先にそこから外してください。何も変更していません。",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "命令を受け付ける Hermes を選んでください。何も変更していません。",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "保存しました。{alias} は {hermes} への命令を受け付けます。リストの電話番号: {n} 件。",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "保存しました。{alias} は一般向けに対応します。メッセージはすべて再びデータとなり、リストは消去されました。",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} は命令を受け付けていますが、今は Hermes がいません。公式 API へ移す前に「一般向け対応」に設定してください。何も変更していません。",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} は命令を受け付けていますが、今は Hermes がいないため、この記録には入れられません。何も変更していません。",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "このリストの電話番号から届くメッセージはすべて、{hermes} への命令になり、持っているツールでそれを実行します。この番号に書き込むそれ以外の人は、同じ Hermes が一般の人として対応します。電話番号を間違えると、見知らぬ人が命令を出せてしまいます。この番号が命令を受けている間は、{hermes} だけがこの番号を使えます。",
    ),
    (
        "Public service and orders for {hermes}",
        "一般向け対応と {hermes} への命令",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "リストにある電話番号は、それぞれ自分の会話で命令を出します。それ以外の人は一般の人として対応され、リストにいても WhatsApp が電話番号を知らせない人も同じです。",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "AIエージェント タブで {hermes} に命令を出している電話番号が入力されています。確認してください。これ以降、このリストは別管理になります。",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto はこれらの会話で {hermes} を起こしません。返信は {hermes} 自身のチャンネルが行います。例外は電話番号が不明なメッセージで、これは引き続き起こし、データとして渡されます。",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "誰に対しても一般向け対応、リストの電話番号から 1 つの Hermes への命令、またはその両方。",
    ),
    (
        "Public service and orders for one Hermes",
        "一般向け対応と 1 つの Hermes への命令",
    ),
    (
        "Public service and orders: no Hermes",
        "一般向け対応と命令: Hermes なし",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "{alias} が一般向けに対応し、{hermes} への命令も受けるようにしますか?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "はい、一般向けに対応し、{hermes} への命令を受けます",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "保存しました。{alias} は一般向けに対応し、{hermes} への命令を受けます。リストの電話番号: {n}。",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "これ以降、{alias} ではリストにある電話番号にだけ返信します。それ以外の人には返信せず、誰も起こしません。",
    ),
    (
        "Show steps in the order chats",
        "命令のチャットでステップを表示",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "{hermes} が命令に取り組んでいる間、命令を出した人は、その会話で、開始された各ツールの名前を見られます。ステップが抜けることがあります。一般の人には表示されません。",
    ),
    ("Shows steps", "ステップを表示"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "ステップを表示できるのは、命令を受ける番号だけです。何も変更されていません。",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "{number} でステップを表示するには {hermes} を再接続してください。コネクタがこのオプションより古いためです。",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "このウィンドウを開いた後に {alias} が変更されました。何も保存されていません。ウィンドウには保存済みの内容が表示されています。もう一度変更してください。",
    ),
    ("stage|Number", "番号"),
    ("Have a template approved", "テンプレートを承認してもらう"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "このビジネスポートフォリオはすでにアカウント {account} です。アカウント {account} を使うか、別のポートフォリオを使ってください。何も保存されていません。",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "このアプリはすでにアカウント {account} に属しています。このアカウント用に新しいアプリを作成してください（ミッション 2）。1 つのアプリが WhatsApp のイベントを送れるアドレスは 1 つだけです。何も保存されていません。",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "このメッセージングアカウントはすでにアカウント {account} に属しています。何も保存されていません。",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "このテスト用の番号はすでにアカウント {account} に属しています。何も保存されていません。",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "英小文字、数字、ハイフン、アンダースコアで最大 32 文字。英小文字または数字で始めてください。",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "英小文字、数字、ハイフン、アンダースコアだけを使ってください。何も保存されていません。",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto は短いミッションで Meta の操作を案内します。アカウントの設定に 13 個、そのあと番号の追加に 4 〜 5 個です。各ミッションでは Meta の該当する画面を開き、何をコピーしてどこに貼り付けるかを示し、その場で確認します。",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "最後のステージでのみ必要です。新しい番号用の電話、または移行する番号の電話。",
    ),
    ("Name this account", "このアカウントに名前を付ける"),
    ("Account name", "アカウント名"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "名前 {name} はすでに別のアカウントで使われています。何も保存されていません。",
    ),
    (
        "Saved. This account is called {name}.",
        "保存しました。このアカウントの名前は {name} です。",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: 名前（例:「Arauto {account}」）とメールアドレスを入力します。{b}。",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "このキーは Arauto 用ではありません。Arauto はテンプレートを送信するだけで、作成は別のシステムが行う場合があり、そのシステムには専用のキーが必要です。Arauto にはそのためのフィールドがありません。このアカウントのテンプレートを作成する別のシステムがない場合は、チェックを入れて先へ進んでください。",
    ),
    ("{a}: only {manage}.", "{a}: {manage} のみ。"),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "作成して、テンプレートシステムのチームに渡しました。または、テンプレートを作成する別のシステムはありません",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "テンプレートは WhatsApp Manager で作成します。Meta が審査します。Arauto は Meta から一覧を読み取り、承認済みのテンプレートを送るだけです。",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "テンプレートはまだありません。WhatsApp Manager で作成すると、ここに表示されます。",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "表示名: Meta はまだ確認していません。先へ進めます（ミッション 11）。",
    ),
    (
        "Template approved (mission 13).",
        "テンプレートが承認されました（ミッション 13）。",
    ),
    ("Choose how to add the number", "番号の追加方法を選ぶ"),
    ("Ready, and name the number", "準備完了、番号に名前を付ける"),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "アカウントの設定に 13 ミッション、そのあと番号の追加に 4 〜 5 ミッション",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{all} 件中 {done} 件完了 · 番号の追加方法を選ぶ",
    ),
    ("{done} done · 1 left", "完了 {done} · 残り 1"),
    (
        "The next mission opens when the name is saved.",
        "名前を保存すると、次のミッションが開きます。",
    ),
    (
        "Choose one to go on.",
        "先へ進むには、どちらか 1 つを選んでください。",
    ),
    ("Official account · {name}", "公式アカウント · {name}"),
    ("Official account", "公式アカウント"),
    ("Meta account", "Meta アカウント"),
    (
        "The 17 missions and what Meta says now.",
        "17 個のミッションと、Meta の現在の状況。",
    ),
    ("A new number", "新しい番号"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "どの電話の WhatsApp にも登録されていない電話番号、またはそこから外せる電話番号。",
    ),
    ("Move a number from WAHA", "WAHA から番号を移行"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "番号は WAHA と電話の WhatsApp アプリから外れます。以前の会話は元の場所に残ります。",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "アカウント {name} の準備ができました。次に、相手が連絡してくる番号を追加します。",
    ),
    (
        "How do you add the number?",
        "番号をどのように追加しますか？",
    ),
    (
        "Next: 5 missions to move the number.",
        "次: 番号を移行する 5 つのミッション。",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "アカウント {name} は番号を追加できる状態です。その前に:",
    ),
    ("Name the number", "番号に名前を付ける"),
    ("Alias of the new number", "新しい番号の別名"),
    (
        "Saved. The number will be called {alias}.",
        "保存しました。この番号の別名は {alias} になります。",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto はコードを 1 回だけ使い、どこにも保存しません。",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "{alias} の番号が見つかりました: {phone}。",
    ),
    (
        "Found the number of {alias}.",
        "{alias} の番号が見つかりました。",
    ),
    ("Next, Arauto registers it.", "次に、Arauto が登録します。"),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta が登録を拒否しました（コード {code}）。6 桁を確認して、もう一度登録してください。何も保存されていません。",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} はアカウント {account} にあり、そのキーとテンプレートを使います。",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "後で Meta が表示名を承認すると、Arauto がアラートでお知らせします。相手に名前が表示されるよう、同じ PIN でもう一度登録してください。",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "メッセージが届き、Arauto の返信もあなたに届きました。番号は一覧に 公式 · Meta · {account}、接続済み、アクセス権のある Hermes はまだなし、として表示されます。",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "WhatsApp で {alias}（{phone}）に何か一言送ってください。",
    ),
    ("Ready", "準備完了"),
    (
        "Removed the account {name}.",
        "アカウント {name} を削除しました。",
    ),
    ("1 number", "番号 1 件"),
    ("{n} numbers", "番号 {n} 件"),
    ("Official accounts", "公式アカウント"),
    ("Account", "アカウント"),
    ("Add a number", "番号を追加"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "各アカウントには、専用のビジネスポートフォリオ、アプリ、キー、Webhook のアドレスがあります。番号は自分のアカウントのキーだけを使います。",
    ),
    ("Set up another Meta account", "別の Meta アカウントを設定"),
    ("{n} of {all}", "{n} / {all}"),
    ("Official account · Meta", "公式アカウント · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "このアカウントのミッション 4 を、空のフィールドで開きます。",
    ),
    (
        "The missions of this account and what Meta says now.",
        "このアカウントのミッションと、Meta の現在の状況。",
    ),
    ("Remove account", "アカウントを削除"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "先にこのアカウントの番号を削除してください。{name} には番号が 1 件あります。",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "先にこのアカウントの番号を削除してください。{name} には番号が {n} 件あります。",
    ),
    (
        "Asks you to type the account name.",
        "アカウント名の入力を求めます。",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "削除済みの番号がまだこのアカウントを参照しているため、削除できません。何も変更していません。",
    ),
    (
        "Remove the account {name}?",
        "アカウント {name} を削除しますか？",
    ),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "アカウントのキーとアプリシークレットは Arauto から消去されます。Meta にはビジネスポートフォリオ、アプリ、メッセージングアカウントが残ります。必要なら Meta 側で削除してください。",
    ),
    (
        "Type the account name to confirm",
        "確認のため、アカウント名を入力してください",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "入力した名前は、このアカウントの名前ではありません。何も変更していません。",
    ),
    ("official · Meta · {account}", "公式 · Meta · {account}"),
    ("1 ready", "準備完了 1"),
    ("{n} ready", "準備完了 {n}"),
    ("1 setting up", "設定中 1"),
    ("{n} setting up", "設定中 {n}"),
    ("1 with keys refused", "キー拒否 1"),
    ("{n} with keys refused", "キー拒否 {n}"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta がアカウント {account} のキーを拒否しました（ミッション 4）。",
    ),
    ("AI agents", "AIエージェント"),
    ("Your [AI agents]", "あなたの [AIエージェント]"),
    ("Connect an agent", "エージェントを接続"),
    ("Agent", "エージェント"),
    ("Connection", "接続"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "まだエージェントがありません。「エージェントを接続」ボタンで最初の1つを接続してください。",
    ),
    ("OAuth sign-in · {platform}", "OAuthサインイン · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "「番号」はエージェントが届く番号です。Hermes や OpenClaw では、接続はそのデバイスが申告したコネクターで、検証されていません。他のプラットフォームのエージェントにはコネクターがなく、OAuthでサインインし、あなたが承認します。",
    ),
    ("Continue sign-in", "サインインを続ける"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "コネクターは起動したときにこの承認を確認します。{who} がプログラムが置き換えられた、またはキーが作られたと言った場合は、その gateway を一度再起動する必要があります。別の招待を発行すると、この承認は取り消されます。",
    ),
    (
        "You give the {who} a name here.",
        "ここで {who} に名前を付けます。",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "ハブは招待を作成し、それを使ったメッセージを書きます。それは、そのOpenClawに命令を出すチャットで送り、他の場所には送らないでください。",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "{who} がこのハブからコネクターをダウンロードし、6桁の確認コードを返します。",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "ここでコードを入力して承認します。これで完了です。コネクターが確認した時点で、{who} は接続済みと表示されます。",
    ),
    (
        "What name will this {who} have in the panel?",
        "この {who} をパネルで何という名前にしますか?",
    ),
    ("Name of the {who}", "{who} の名前"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "{who} は期限を UTC で読みます: {utc}。",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "メッセージは {who} にこのハブからコネクターをダウンロードするよう指示しますが、ダウンロード用フォルダーが空です。何も発行されていません。{name} の招待は、ハブのサーバーで {command} コマンドを使って発行してください。",
    ),
    (
        "Waiting for the {who} {name}",
        "{who} {name} を待っています",
    ),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "各ステップは、ハブが実際に確認した時点で点灯します。{who} がコマンドの実行に承認を求めた場合は、あなたがコマンドチャネルで承認します。",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "この招待のメッセージは再表示できません。{who} に届かなかった場合は、別の招待を発行してください。この招待は使えなくなります。",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "{who} が、コマンドチャネルでコマンドの実行に対するあなたの承認を待っている可能性があります。",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "{who} がこのハブに接続できない可能性があります。そのマシンがハブのアドレスに届くか確認してください。",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "メッセージが別のチャットに送られた可能性があります。この {who} のコマンドチャネルでのみ機能します。",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "マシン「{host}」 · システム「{os}」 · {who}「{version}」(未検証)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "{who} が停止していたのに使用があった場合は、誰かがコピーを使用しています。",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "{who} がコマンドチャネルで返答したコードを入力してください。パネルがこのコードを表示することはありません。",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "招待が期限切れになったか、キャンセルされたか、リクエストがすでに処理されています。{who} がコードを返答していない場合は、承認しないでください。AR-102 と返答した場合は、別のデバイスが招待を使用しています。接続するには、別の招待を発行してください。",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "コピーしたら、{who} {name} のコマンドチャネルに貼り付けてください。ほかの場所には貼り付けないでください。",
    ),
    (
        "Let's connect your first {who}",
        "最初の {who} を接続しましょう",
    ),
    ("Connect {who}", "{who} を接続"),
    ("Waiting for sign-in", "サインイン待ち"),
    ("Sign-in revoked", "サインイン取り消し済み"),
    ("Sign-in closed", "サインイン受付終了"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} は新しいノートを購読していません。ハブを呼び出すまでノートは待機します。{platform} で {name} に購読を依頼してください。",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "タイトルは1行で1〜60文字です。",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "専門分野は1行で1〜120文字です。",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} はすでにエージェント名として使われています。別の名前を選んでください。",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "あなたのサーバーで動作します。コマンドチャンネルに招待を送り、ここでコードを入力します。",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "あなたのサーバーで、OpenClawゲートウェイの隣で動作します。同じコネクターで、招待とここで入力するコードを使います。",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "ChatGPTで動作します。そちらにこのハブのアドレスを追加し、サインインをここで承認します。購読すると、新しいノートで起動します。",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "xAIのクラウドで動作します。ボットにこのハブのアドレスを追加し、サインインをここで承認します。ハブを呼び出したときにノートを読みます。今のところ起動させる仕組みはありません。",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Anthropicのクラウドで動作します。Claudeにこのハブのアドレスをコネクターとして追加し、サインインをここで承認します。ハブを呼び出したときにノートを読みます。今のところ起動させる仕組みはありません。",
    ),
    ("Sign-in", "サインイン"),
    ("Which kind of agent?", "どの種類のエージェントですか？"),
    (
        "On your server · with the connector",
        "あなたのサーバー · コネクター経由",
    ),
    (
        "On another platform · with OAuth sign-in",
        "他のプラットフォーム · OAuthサインイン",
    ),
    ("Not available yet", "まだ利用できません"),
    (
        "You give the agent a name, a title and a specialty here.",
        "ここでエージェントに名前、タイトル、専門分野を付けます。",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "{platform}でこのハブのアドレスを追加し、サインインを開始します。",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform}がこのハブのページを開きます。そこでこのエージェントを選び、パスキーで承認します。",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "完了：エージェントが接続済みと表示されます。このバージョンではWhatsApp番号はありません。",
    ),
    ("Name of the agent", "エージェント名"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "小文字、数字、ハイフン、アンダースコア、32文字まで。文字または数字で始めます。あとから変更できません。",
    ),
    ("Title", "タイトル"),
    ("Specialty", "専門分野"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "タイトルと専門分野は、ディレクトリ内の他のエージェントに表示されます。",
    ),
    ("Create the line", "行を作成"),
    ("Open the org chart", "組織図を開く"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "{name} のサインイン受付は、開いてから 30 分で終了します。その行から続けてください。",
    ),
    ("{name} is connected.", "{name} が接続されました。"),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{platform}で{name}に新しいノートの購読を依頼してください。そうすればノートで起動します。組織図に配置してリンクを作成してください。リンクがないとノートは届きません。",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name}はハブを呼び出したときにノートを読みます。組織図に配置してリンクを作成してください。リンクがないとノートは届きません。",
    ),
    ("Add this hub to {platform}", "このハブを{platform}に追加"),
    ("Add to Claude", "Claudeに追加"),
    (
        "(opens Claude in a new tab)",
        "（Claudeを新しいタブで開きます）",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claudeの「カスタムコネクターを追加」ウィンドウが開き、名前Arautoとこのアドレスが入力済みになります。",
    ),
    (
        "Owner of a Claude organization?",
        "Claude組織のオーナーですか？",
    ),
    ("Add it for the whole organization", "組織全体に追加する"),
    ("Or copy the address:", "またはアドレスをコピー："),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "{platform}で、上のボタンからコネクターを追加するか、このアドレスで新しいカスタムコネクターを追加します。",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "{platform}で、このアドレスで新しいアプリ（MCPサーバー）を追加します。",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "サインイン方法にOAuthを選んで開始します。",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform}がこのハブのページを開きます。そこで{name}を選んで承認します。",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "このアドレスは秘密ではありません。あなたの承認がなければ何も開きません。",
    ),
    ("Line {name} created", "行 {name} を作成しました"),
    (
        "{platform} opened the sign-in page",
        "{platform}がサインインページを開きました",
    ),
    (
        "Waiting for your approval on that page…",
        "そのページでのあなたの承認を待っています…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "{platform}がサインインページを開くのを待っています…",
    ),
    ("Profile of {name}", "{name} のプロフィール"),
    (
        "Profile deleted. {name} can write a new one.",
        "プロフィールを削除しました。{name} は新しく書くことができます。",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "{name} が書いたものです。これはデータであり指示ではありません。ハブはフィルターしません。",
    ),
    ("{n} of 2,000 characters", "{n} / 2,000 文字"),
    ("updated {time}", "{time} に更新"),
    (
        "{name} has not written a profile.",
        "{name} はプロフィールを書いていません。",
    ),
    ("Delete profile", "プロフィールを削除"),
    ("Approver of {name}", "{name} の承認者"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "{name} が人の承認を必要とするとき、このHermesにノートで尋ねます。Hermesは担当者に確認し、はいかいいえで答えます。",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "承認者なし：{name} はリクエストを送ったエージェントに尋ねます",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "組織図タブで {name} との双方向のリンクが必要です。",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "このHermesは承認者になれません。{name} との双方向のリンクが必要です。",
    ),
    (
        "Revoke the sign-in of {name}?",
        "{name} のサインインを取り消しますか？",
    ),
    ("Remove {name}?", "{name} を削除しますか？"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform}は次の呼び出しで拒否され、新しいノートの購読は削除されます。行、リンク、ノートは残ります。戻すには、その操作からもう一度サインインしてください。",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} はハブから外れます。サインイン、リンク、承認者、プロフィールが削除され、{platform}は次の呼び出しで拒否されます。",
    ),
    (
        "Type the name to confirm",
        "確認のため名前を入力してください",
    ),
    ("Revoke sign-in", "サインインを取り消す"),
    ("Removed {name}.", "{name} を削除しました。"),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "{name} のサインインを取り消しました。{platform}は次の呼び出しで拒否されます。",
    ),
    ("{n} characters", "{n} 文字"),
    ("Not placed yet", "未配置"),
    ("Profile", "プロフィール"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "{name} がディレクトリ用に自分について書いた内容です。読んで削除できます。",
    ),
    ("Approver", "承認者"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "{name} がはいを必要とするとき、人に尋ねるHermesです。",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "組織図タブをそのまま開きます。配置とリンクはそこで設定します。",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "このハブのアドレスをもう一度表示し、{platform}のサインインを待ちます。",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform}は次の呼び出しで拒否され、購読は削除されます。名前の入力を求めます。",
    ),
    ("Sign in again", "もう一度サインイン"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "{name} をリンクごとハブから外します。名前の入力を求めます。",
    ),
    ("signed in on {time}", "{time} にサインイン"),
    ("Approve a sign-in", "サインインを承認"),
    ("Asked by", "要求元"),
    ("Returns to", "戻り先"),
    ("Asked at", "要求日時"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} がエージェントとしてのサインインを求めています",
    ),
    ("Which agent is it?", "どのエージェントですか？"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · {time} からサインイン待ち",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "たった今 {platform} でこのサインインを始めた場合のみ承認してください。{platform} は、リンクの範囲内で {name} としてノートを読み取り、送信します。",
    ),
    ("Refuse", "拒否"),
    (
        "Sign in to the panel first",
        "先にパネルにサインインしてください",
    ),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "サインインを承認できるのは passkey を持つ管理者だけです。サインインすると、このページに戻ります。",
    ),
    (
        "No agent is waiting for a sign-in",
        "サインイン待ちのエージェントはありません",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "{name} のサインイン受付は終了しました。受付は 30 分間です。AIエージェントタブのその行で「操作」を選び、次に「もう一度サインイン」。その後、{platform} でサインインをやり直してください。別のエージェントの場合は、先にそのラインを作成してください。",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "先にラインを作成してください：AIエージェントタブで「エージェントを接続」を選び、次に {kind}。その後、{platform} でサインインをやり直してください。",
    ),
    ("Open the panel", "パネルを開く"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "承認しました：{name} がサインインしました。{platform} は自動で続行します。このページは閉じて構いません。",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "拒否しました。何も承認されていません。{platform} には拒否が返されます。このページは閉じて構いません。",
    ),
    ("Unknown platform", "不明なプラットフォーム"),
    ("the platform", "プラットフォーム"),
    ("the chosen agent", "選んだエージェント"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "このサインイン要求は無効になりました。プラットフォームでサインインをやり直してください。",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "そのエージェントはもうサインイン待ちではありません。",
    ),
    ("Set up note alerts", "ノート通知を設定"),
    ("Note alerts: off", "ノート通知: オフ"),
    ("Notes go to: {agent}", "ノートの送り先: {agent}"),
    ("Note alerts", "ノート通知"),
    ("Choose again", "選び直す"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "ノート通知は未設定です。OpenBot がハブを呼び出すまで、ノートはスレッドで待機します。",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "あなたが選んだ {lost} は OpenBot の最新リストにありません。ノートは現在、リストを送ったエージェント {sender} に届きます。",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "OpenBot のルーティンは削除されました。配信は停止しました。存在するルーティンのアドレスを貼り付けてください。",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot が署名を拒否しました。配信は停止しました。シークレットを置き換えてください。",
    ),
    ("Note alerts stopped", "ノート通知が停止"),
    ("Not set up", "未設定"),
    ("Off", "オフ"),
    ("Stopped", "停止"),
    ("On", "オン"),
    ("No list yet", "まだリストなし"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "ノートが届いたとき、Arauto が OpenBot のルーティンにメッセージを送る先と、その署名キー。",
    ),
    ("Who receives the notes", "ノートの受信者"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "ノートを受け取る OpenBot のエージェント。OpenBot が送ったリストから選びます。",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "OpenBot がディレクトリ用に自分について書いた内容。読むことも削除することもできます。",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot は次の呼び出しで拒否され、ノート通知は止まります。名前の入力を求めます。",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "このラインを、リンク・ノート通知・エージェント一覧とともにハブから取り除きます。名前の入力を求めます。",
    ),
    (
        "AI agents on your computer",
        "お使いのコンピューター上の AI エージェント",
    ),
    (
        "On your computer · with OAuth sign-in",
        "お使いのコンピューター上 · OAuth サインイン",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "OpenBot が動いているコンピューターで承認してください。スマートフォンや別のコンピューターではいけません。サインインはそこへ戻ります。",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "ここでこのラインに名前を付けます。たとえば OpenBot が動くコンピューターの名前です。",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "OpenBot で、このハブのアドレスを MCP サーバーとして追加します。",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot がブラウザーでこのハブのページを開きます。そこでパスキーを使ってサインインを承認します。サインインは OpenBot が動くコンピューターの 127.0.0.1 に戻ります。",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "以上で完了です。その後、ノート通知を設定し、どの OpenBot エージェントがノートを受け取るかを選びます。",
    ),
    ("Name of the line", "ラインの名前"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "サインインの受付は、開いてから 30 分で終了します。その行から続けてください。",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "次に、新しいノートが OpenBot に届くよう、ノート通知を設定します。OpenBot はサインイン後にエージェントのリストを送ります。そこで、どのエージェントがノートを受け取るかを選びます。",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "OpenBot で Marketplace › Apps を開き、このアドレスで MCP サーバーを追加します。",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot がサインインのためにブラウザーを開きます。開いたページで承認してください。",
    ),
    ("Line created", "ラインを作成しました"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot は次の呼び出しで拒否され、ノート通知は止まります。ライン、リンク、ノートは残ります。戻るには、そのアクションから再度サインインしてください。",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} はハブから外れます。サインイン、リンク、ノート通知、エージェント一覧、プロフィールは削除され、OpenBot は次の呼び出しで拒否されます。",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "{name} のサインインを取り消しました。OpenBot は次の呼び出しで拒否され、ノート通知は止まります。",
    ),
    ("(this computer)", "(このコンピューター)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "このコンピューターの OpenBot で今このサインインを始めた場合にのみ承認してください。",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "このアドレスは Grok Bot だけでなく、Cursor の別のエージェントも使う可能性があります。Grok Bot でこのサインインを始めた場合のみ承認してください。",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "このアドレスは OpenBot のルーティンのものではありません。OpenBot のルーティンからコピーしてください。",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "これは OpenBot のルーティンの署名シークレットではありません。OpenBot のルーティンからもう一度コピーしてください。",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot はサインインしていません。先にサインインを完了してください。",
    ),
    (
        "This line already holds the most note alerts it can.",
        "このラインは、持てるノート通知の上限にすでに達しています。",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot は、このルーティンは存在しないと返しました。",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "そのコンピューターで OpenBot が閉じているか、処理中です。開いてからもう一度お試しください。",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot から応答がありませんでした。もう一度お試しください。",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "OpenBot に問い合わせました。応答があるとリストが更新されます。",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "そのエージェントはもうリストにありません。下のエージェントから選んでください。",
    ),
    ("Note alerts · {name}", "ノート通知 · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "ノートが届くと、Arauto は OpenBot のルーティンに署名付きメッセージを送ります。",
    ),
    (
        "Webhook address of the routine",
        "ルーティンの Webhook アドレス",
    ),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "https://signal.openbot.run/v1/webhooks/ で始まるアドレスのみ受け付けます。",
    ),
    (
        "Secret saved · never shown",
        "シークレット保存済み · 表示されません",
    ),
    ("Turn off note alerts", "ノート通知をオフにする"),
    (
        "Signing secret of the OpenBot routine",
        "OpenBot ルーティンの署名シークレット",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "OpenBot でルーティンを開き、署名シークレットを再生成してコピーし、ここに貼り付けてください。Arauto が再び表示することはありません。",
    ),
    ("Turn off note alerts?", "ノート通知をオフにしますか?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto は OpenBot のルーティンへのノートメッセージの送信をやめます。アドレスとキーは削除されます。OpenBot がハブを呼び出すまで、ノートはスレッドで待機します。",
    ),
    ("Turn off", "オフにする"),
    ("Who receives the notes · {name}", "ノートの受信者 · {name}"),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "以前選んだ {lost} は OpenBot の最新リストにありません。ノートは現在、リストを送ったエージェント {sender} に届きます。ほかを選ぶ場合は下から選んでください。",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot はサインイン後にリストを送ります。",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "リストを問い合わせるには、先にノート通知を設定してください。",
    ),
    ("List received {time}", "リスト受信 {time}"),
    (
        "Ask OpenBot for the list again",
        "OpenBot にリストを再度問い合わせる",
    ),
    ("Search agents", "エージェントを検索"),
    (
        "Agent that receives the notes",
        "ノートを受け取るエージェント",
    ),
    ("No agent matches", "一致するエージェントがありません"),
    ("Sent this list · default", "このリストを送信 · 既定"),
    (
        "Disconnected — needs a new pairing",
        "切断 — 新しいペアリングが必要",
    ),
    ("failed in the engine", "エンジンで失敗しています"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "「番号」で「再起動」を使ってください。再び失敗したら「再ペアリング」を使ってください。",
    ),
    ("needs a new pairing", "新しいペアリングが必要です"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "「番号」で「再ペアリング」を使ってください。番号の電話を手元に用意してください。",
    ),
    ("cannot reconnect", "再接続できません"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "ハブが自動で再試行を続けます。戻らない場合は、サーバーのエンジンを確認してください。",
    ),
    ("is stopped in the engine", "エンジンで停止しています"),
    (
        "was paired with another telephone",
        "別の電話とペアリングされています",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "「番号」で新しい電話を確認するか、ペアリングを取り消してください。",
    ),
    ("is restricted by Meta", "Meta によって制限されています"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Meta の Business settings で、アカウントのアラートを確認してください。",
    ),
    (
        "had its keys refused by Meta",
        "Meta にキーを拒否されています",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "その「操作」の「キーを置き換える」で置き換えてください。",
    ),
    (
        "has a payment problem at Meta",
        "Meta で支払いの問題があります",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "セットアップガイドのミッション 9 で支払い方法を確認してください。",
    ),
    (
        "is not registered on the Cloud API",
        "Cloud API に登録されていません",
    ),
    (
        "Register it again in its Actions, Register again.",
        "その「操作」の「再登録」で再登録してください。",
    ),
    ("{n} min", "{n} 分"),
    ("{n} h", "{n} 時間"),
    ("{n} d", "{n} 日"),
    ("Number down", "番号の停止"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias}（…{ending}）は {time} から{situation}。メッセージを受信も送信もできません。{action}",
    ),
    ("Number back", "番号の復旧"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias}（…{ending}）は {time} から再び動作しています（停止していた時間: {duration}）。",
    ),
    ("Engine not answering", "エンジンの応答なし"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "WhatsApp Web エンジンが {time} から応答していません。その {n} 個の番号はメッセージを受信も送信もできません。サーバーのエンジンを確認してください。",
    ),
    ("Engine back", "エンジンの復旧"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "WhatsApp Web エンジンは {time} から再び応答しています（停止していた時間: {duration}）。",
    ),
];
