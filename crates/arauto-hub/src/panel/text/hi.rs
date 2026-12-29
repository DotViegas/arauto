//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "पैनल"),
    ("Language", "भाषा"),
    ("Change", "बदलें"),
    ("R", "प"),
    ("S", "भ"),
    ("M", "ब"),
    ("W", "ज"),
    ("Waiting for the device…", "डिवाइस की प्रतीक्षा…"),
    ("Sign in with a passkey", "पासकी से साइन इन करें"),
    ("Installation code", "इंस्टॉलेशन कोड"),
    ("Continue", "जारी रखें"),
    ("Sign out", "साइन आउट करें"),
    ("Alerts", "अलर्ट"),
    ("Unknown devices", "अज्ञात डिवाइस"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "{n} ने ऐसा मान्य क्रेडेंशियल पेश किया जिसका डेटाबेस में कोई हिसाब नहीं है। हर एक के लिए वापसी का रास्ता नया आमंत्रण है। इन्हें {command} से देखें।",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "और अलर्ट: {n}। सभी को {command} से देखें।",
    ),
    ("Accesses", "पहुँच"),
    ("none", "कोई नहीं"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "कनेक्टेड: {connected} · प्रतीक्षा में: {waiting} · अलर्ट पर: {stopped}",
    ),
    ("Connect Hermes", "Hermes कनेक्ट करें"),
    ("State", "स्थिति"),
    ("Numbers", "नंबर"),
    ("Connector", "कनेक्टर"),
    ("Seen", "देखा गया"),
    ("Actions", "कार्रवाइयाँ"),
    ("yes", "हाँ"),
    ("no", "नहीं"),
    ("Connect", "कनेक्ट करें"),
    ("Reconnect", "फिर से कनेक्ट करें"),
    ("Revoke", "निरस्त करें"),
    ("Engine", "इंजन"),
    (
        "There is no engine yet. Set it with {command}.",
        "अभी कोई इंजन नहीं है। इसे {command} से सेट करें।",
    ),
    ("Alias", "उपनाम"),
    ("Number", "नंबर"),
    ("Hermes with access", "पहुँच वाले Hermes"),
    ("Last message", "आखिरी संदेश"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "आखिरी संदेश का केवल समय दिखाया जाता है, उसकी सामग्री कभी नहीं। पैनल वही दिखाता है जो हब से होकर गुज़रता है: उसी नंबर के दूसरे लिंक किए गए डिवाइस केवल फ़ोन पर दिखते हैं।",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "पंक्तियों में Hermes, कॉलम में नंबर। किसी सेल को बदलने के लिए उस पर क्लिक करें।",
    ),
    ("Connect a Hermes first.", "पहले एक Hermes कनेक्ट करें।"),
    ("Add a WhatsApp first.", "पहले एक WhatsApp जोड़ें।"),
    ("(accesses kept)", "(पहुँच सुरक्षित रखी गई)"),
    ("no access", "कोई पहुँच नहीं"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} पढ़ना · {s} भेजना · {m} बदलाव करना · {w} जगाया जाना।",
    ),
    ("Saved: {what}", "सहेजा गया: {what}"),
    ("Warnings that block nothing", "चेतावनियाँ जो कुछ नहीं रोकतीं"),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "उस कोड ने काम नहीं किया। सबसे ताज़ा कोड इस्तेमाल करें: लॉग के आखिरी ब्लॉक वाला, या हब के सर्वर पर जारी किया गया।",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "हब ने यह पासकी स्वीकार नहीं की। फिर से कोशिश करें।",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "आपका पैनल सत्र समाप्त हो गया। जहाँ छोड़ा था वहीं से आगे बढ़ने के लिए सबसे ताज़ा कोड लिखें।",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "यह ब्राउज़र यहाँ पासकी इस्तेमाल नहीं कर सकता। पैनल को किसी अपडेटेड ब्राउज़र में, सीधे उसके पते पर खोलें (किसी दूसरे ऐप के अंदर नहीं)।",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "पासकी नहीं बनी: अनुरोध रद्द हो गया या उसमें बहुत देर लगी। बस फिर से कोशिश करें।",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "कोई पासकी इस्तेमाल नहीं हुई। अगर वह इस डिवाइस पर नहीं है, तो वह डिवाइस या पासवर्ड मैनेजर इस्तेमाल करें जहाँ आपने उसे बनाया था, या “पासकी खो गई?” खोलें।",
    ),
    ("Passkey", "पासकी"),
    ("Check", "जाँच"),
    ("Welcome to your Arauto hub", "आपके Arauto हब में आपका स्वागत है"),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "आइए पहली बार के लिए आपका एक्सेस सेट करें। इसमें तीन छोटे चरण लगते हैं, और यह सिर्फ़ एक बार करना होता है।",
    ),
    ("Step 1 · Confirm it is you", "चरण 1 · पुष्टि करें कि यह आप हैं"),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "हब ने शुरू होते समय अपने लॉग में एक इंस्टॉलेशन कोड लिखा था। यह लॉग सिर्फ़ वही देख सकता है जो सर्वर संभालता है: इसी से हब जानता है कि यह आप हैं।",
    ),
    ("Where to find the code:", "कोड कहाँ मिलेगा:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "Easypanel में हब की सर्विस खोलें और Logs पर जाएँ। (Docker में: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "ARAUTO FIRST ACCESS ब्लॉक ढूँढें: सबसे नया ब्लॉक आखिरी होता है, लॉग के सबसे नीचे। उसका कोड कॉपी करें।",
    ),
    ("Paste the code here:", "कोड यहाँ पेस्ट करें:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "कोड की समय-सीमा खत्म नहीं होती और यह सिर्फ़ एक बार काम करता है। हब दोबारा चालू हो तो वह नया कोड लिखता है: हमेशा सबसे ताज़ा कोड इस्तेमाल करें।",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "लॉग नहीं खुल रहा? हब के सर्वर पर {command} चलाएँ। ध्यान दें: वह नया कोड लॉग वाले कोड को रद्द कर देता है।",
    ),
    ("Good to have you back", "आपका फिर से स्वागत है"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "अपनी पासकी से साइन इन करें: इस डिवाइस का फ़िंगरप्रिंट, चेहरा या पिन, या आपका पासवर्ड मैनेजर।",
    ),
    ("Lost your passkey?", "पासकी खो गई?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "कोई बात नहीं। हब के सर्वर पर {command} चलाएँ। वह 10 मिनट तक मान्य एक कोड दिखाता है: उसे यहाँ लिखें और नई पासकी बनाएँ।",
    ),
    (
        "Code accepted! Now, create your passkey",
        "कोड स्वीकार हो गया! अब अपनी पासकी बनाएँ",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "अब से आप इसी से पैनल में साइन इन करेंगे, याद रखने के लिए कोई पासवर्ड नहीं।",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "पासकी इस डिवाइस पर या आपके पासवर्ड मैनेजर में रहती है, और आपके फ़िंगरप्रिंट, चेहरे या डिवाइस के पिन से खुलती है। हब केवल वही रखता है जिससे पासकी की जाँच होती है: लीक होने के लिए कोई पासवर्ड नहीं है।",
    ),
    ("It will work at this address:", "यह इस पते पर काम करेगी:"),
    ("Create my passkey", "मेरी पासकी बनाएँ"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "अगर आप पासवर्ड मैनेजर इस्तेमाल करते हैं, तो पासकी आपके दूसरे डिवाइसों पर भी पहुँच सकती है।",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "गलती से यह पेज छोड़ दिया? वही कोड फिर से लिखें: वह तभी इस्तेमाल हुआ माना जाता है जब पासकी बन जाती है।",
    ),
    ("Check the installation", "इंस्टॉलेशन की जाँच करें"),
    ("Name", "नाम"),
    ("Code", "कोड"),
    ("Done", "पूर्ण"),
    ("Invite issued", "आमंत्रण जारी हुआ"),
    ("A device used the invite", "एक डिवाइस ने आमंत्रण इस्तेमाल किया"),
    (
        "Code checked and request approved",
        "कोड जाँचा गया और अनुरोध स्वीकृत हुआ",
    ),
    (
        "The connector confirmed its first credential",
        "कनेक्टर ने अपने पहले क्रेडेंशियल की पुष्टि की",
    ),
    (
        "A device used the invite, from {address}",
        "एक डिवाइस ने आमंत्रण इस्तेमाल किया, पता {address} से",
    ),
    ("waiting…", "प्रतीक्षा में…"),
    (
        "Preparing a secure connection",
        "सुरक्षित कनेक्शन तैयार किया जा रहा है",
    ),
    (
        "The hub drew the invite of {name}.",
        "हब ने {name} का आमंत्रण तैयार किया।",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "{name} के लिए आमंत्रण · अभी {time} और मान्य · {deadline} तक · केवल एक बार इस्तेमाल",
    ),
    ("Copied", "कॉपी किया गया"),
    (
        "Click the block to copy it.",
        "ब्लॉक को कॉपी करने के लिए उस पर क्लिक करें।",
    ),
    (
        "Select the whole text and copy it.",
        "पूरा टेक्स्ट चुनें और कॉपी करें।",
    ),
    (
        "It only appears here, once.",
        "यह केवल यहाँ, एक ही बार दिखता है।",
    ),
    (
        "The invite issued before was cancelled.",
        "पहले जारी किया गया आमंत्रण रद्द कर दिया गया।",
    ),
    (
        "The request that was in progress was closed.",
        "जो अनुरोध चल रहा था उसे बंद कर दिया गया।",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "इस्तेमाल में चल रहा डिवाइस तब तक काम करता रहेगा जब तक नया डिवाइस अपने पहले क्रेडेंशियल की पुष्टि नहीं करता।",
    ),
    (
        "This hub has no connector to serve",
        "इस हब के पास देने के लिए कोई कनेक्टर नहीं है",
    ),
    (
        "A device used the invite of {name}",
        "एक डिवाइस ने {name} का आमंत्रण इस्तेमाल किया",
    ),
    ("unknown", "अज्ञात"),
    ("Seen by the hub", "हब ने देखा"),
    ("address {address}, {when}", "पता {address}, {when}"),
    ("Said by the device", "डिवाइस ने बताया"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "मौजूदा डिवाइस का आखिरी इस्तेमाल: {when}, पता {address} से। क्या आप इसे पहचानते हैं?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "मौजूदा डिवाइस का आखिरी इस्तेमाल: {when}। क्या आप इसे पहचानते हैं?",
    ),
    ("I recognize it", "मैं इसे पहचानता हूँ"),
    ("I do not recognize it", "मैं इसे नहीं पहचानता"),
    ("Verification code", "सत्यापन कोड"),
    (
        "The request of {name} was denied",
        "{name} का अनुरोध अस्वीकार कर दिया गया",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "कोड पाँचवीं बार गलत लिखा गया। कनेक्ट करने के लिए दूसरा आमंत्रण जारी करें।",
    ),
    (
        "The request of {name} expired",
        "{name} के अनुरोध की समय-सीमा खत्म हो गई",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "कोड लिखने के 10 मिनट बीत गए। कनेक्ट करने के लिए दूसरा आमंत्रण जारी करें।",
    ),
    (
        "The identity of {name} was copied",
        "{name} की पहचान कॉपी की गई",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "स्वीकृति से पहले दो डिवाइस एक ही पहचान के साथ आए, और अनुरोध रोक दिया गया। कनेक्ट करने के लिए दूसरा आमंत्रण जारी करें।",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} का न कोई आमंत्रण है और न कोई अनुरोध प्रतीक्षा में",
    ),
    ("{name} is connected", "{name} कनेक्टेड है"),
    ("{name} was approved", "{name} स्वीकृत हुआ"),
    (
        "What it may do on each number is in the Accesses tab.",
        "हर नंबर पर यह क्या कर सकता है, यह पहुँच टैब में है।",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "कनेक्टर के पुष्टि करते ही यह कनेक्टेड दिखेगा। इसके पास पहले से जो पहुँच थी, वह इस डिवाइस पर फिर से लागू होगी।",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "कनेक्टर के पुष्टि करते ही यह कनेक्टेड दिखेगा। इसके पास अभी किसी नंबर की पहुँच नहीं है।",
    ),
    (
        "The hub did not do what was asked",
        "हब ने वह नहीं किया जो कहा गया था",
    ),
    ("Issue invite", "आमंत्रण जारी करें"),
    ("Cancel", "रद्द करें"),
    ("Next step", "अगला चरण"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "आमंत्रण अभी {time} और मान्य है। यह स्क्रीन अपने आप रीफ़्रेश होती है।",
    ),
    ("Approve", "स्वीकृत करें"),
    ("Deny", "अस्वीकार करें"),
    ("Confirm within {time}.", "{time} के भीतर पुष्टि करें।"),
    ("Issue another invite", "दूसरा आमंत्रण जारी करें"),
    ("Close", "बंद करें"),
    ("See accesses", "पहुँच देखें"),
    ("Finish", "समाप्त करें"),
    ("Copied to the clipboard.", "क्लिपबोर्ड पर कॉपी किया गया।"),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "टेक्स्ट चुना हुआ है। इसे Ctrl+C से कॉपी करें।",
    ),
    ("Reconnect {name}", "{name} को फिर से कनेक्ट करें"),
    ("Connect {name}", "{name} को कनेक्ट करें"),
    ("Steps", "चरण"),
    ("How it works:", "यह कैसे काम करता है:"),
    (
        "Being woken requires reading. Nothing was saved.",
        "जगाए जाने के लिए पढ़ना ज़रूरी है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "चैट शुरू करने के लिए भेजना और दायरा \"हर चैट\" ज़रूरी है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "जगाने से पहले की प्रतीक्षा 0 से 60 सेकंड तक होती है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "हब में कुछ विफल हुआ। हब का लॉग देखें और मैट्रिक्स में पहुँच जाँचें।",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "डेटाबेस एक पुराने बैकअप से वापस आया है और हब ने इसे अभी तक नहीं सँभाला है। कुछ भी लिखा नहीं गया। हब को फिर से चालू करें।",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "Hermes {hermes} के पास नंबर {number} की कोई पहुँच नहीं है।",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Hermes {hermes} नंबर {number} की केवल चुनी हुई चैट तक पहुँचता है। पंक्ति वाली चैट: {lines}।",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Hermes {hermes}, नंबर {number} पर, हर चैट में:",
    ),
    ("reads", "पढ़ता है"),
    ("does not read", "नहीं पढ़ता"),
    ("sends", "भेजता है"),
    ("does not send", "नहीं भेजता"),
    ("modifies", "बदलाव करता है"),
    ("does not modify", "बदलाव नहीं करता"),
    (
        "is woken after {seconds} s of silence",
        "{seconds} s की चुप्पी के बाद जगाया जाता है",
    ),
    ("is not woken", "जगाया नहीं जाता"),
    ("may start chats", "चैट शुरू कर सकता है"),
    (
        "chats with their own rule: {lines}",
        "अपने नियम वाली चैट: {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes}, नंबर {number} पर",
    ),
    ("Where it applies", "यह कहाँ लागू होता है"),
    (
        "Every chat, including the ones that come later",
        "हर चैट, बाद में आने वाली भी",
    ),
    ("Only chosen chats", "केवल चुनी हुई चैट"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "\"केवल चुनी हुई चैट\" के साथ, Hermes के लिए केवल वही चैट मौजूद हैं जिनकी अपनी पंक्ति है, और हर एक में यह क्या कर सकता है, यह पंक्ति से तय होता है। पंक्तियाँ अभी भी {command} कमांड से बनाई जाती हैं। आज: {lines}।",
    ),
    ("What it may do", "यह क्या कर सकता है"),
    ("Read", "पढ़ना"),
    (
        "see chats and messages, search, download files",
        "चैट और संदेश देखना, खोजना, फ़ाइलें डाउनलोड करना",
    ),
    ("Send", "भेजना"),
    (
        "write, react, mark as read",
        "लिखना, प्रतिक्रिया देना, पढ़ा हुआ चिह्नित करना",
    ),
    ("Modify", "बदलाव करना"),
    (
        "edit and delete what already exists",
        "जो पहले से मौजूद है उसे संपादित करना और हटाना",
    ),
    ("Be woken", "जगाया जाना"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "संदेश आने पर हब सूचना देता है (पढ़ना ज़रूरी है)। इसे बंद करने पर यह इस एक्सेस की उन चैट में भी बंद हो जाता है जिनका अपना नियम है।",
    ),
    ("Wait", "प्रतीक्षा"),
    ("seconds of silence before waking", "जगाने से पहले चुप्पी के सेकंड"),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "ऐसे व्यक्ति से चैट शुरू कर सकता है जिसने नंबर से कभी बात नहीं की (भेजना और हर चैट ज़रूरी है)",
    ),
    ("Today:", "आज:"),
    ("Save", "सहेजें"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "यह अगली कॉल से लागू होता है, कुछ भी फिर से चालू करने की ज़रूरत नहीं। कोई क्रिया चिह्नित न होने पर पहुँच हटा दी जाती है।",
    ),
    ("Revoke {name}", "{name} को निरस्त करें"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "निरस्त करने से Hermes हब में बंद हो जाता है: इस्तेमाल में चल रहा डिवाइस, चल रहा अनुरोध और जारी किया गया आमंत्रण। चैनल कुछ ही सेकंड में टूट जाता है।",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "पहुँच सुरक्षित रहती है और नया डिवाइस कनेक्ट होने पर फिर से लागू होती है। वापसी का एकमात्र रास्ता नया आमंत्रण है।",
    ),
    ("never", "कभी नहीं"),
    ("now", "अभी"),
    ("{n} min ago", "{n} मिनट पहले"),
    ("{n} h ago", "{n} घं. पहले"),
    ("{n} d ago", "{n} दिन पहले"),
    (
        "a credential that had already been swapped was presented",
        "ऐसा क्रेडेंशियल पेश किया गया जिसकी अदला-बदली पहले ही हो चुकी थी",
    ),
    ("two connections at the same time", "एक ही समय पर दो कनेक्शन"),
    ("the credential could not be read", "क्रेडेंशियल पढ़ा नहीं जा सका"),
    (
        "the last use was not recognized on the reconnect",
        "फिर से कनेक्ट करते समय आखिरी इस्तेमाल पहचाना नहीं गया",
    ),
    (
        "the identity was copied before the approval",
        "स्वीकृति से पहले पहचान कॉपी की गई",
    ),
    (
        "the hub no longer trusts the credential",
        "हब अब क्रेडेंशियल पर भरोसा नहीं करता",
    ),
    ("Waiting for your code", "आपके कोड की प्रतीक्षा में"),
    (
        "Approved, waiting for the connector",
        "स्वीकृत, कनेक्टर की प्रतीक्षा में",
    ),
    ("Waiting for the Hermes", "Hermes की प्रतीक्षा में"),
    ("Connected", "कनेक्टेड"),
    ("Disconnected", "डिस्कनेक्टेड"),
    ("In quarantine", "क्वारंटीन में"),
    ("Suspended", "निलंबित"),
    ("No device", "कोई डिवाइस नहीं"),
    ("a Hermes", "एक Hermes"),
    ("Invite", "आमंत्रण"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "किसी दूसरे डिवाइस ने {hermes} का आमंत्रण इस्तेमाल करने की कोशिश की। ब्लॉक कहीं और पहुँच गया। पहला अनुरोध अब भी कायम है।",
    ),
    ("Identity copied", "पहचान कॉपी हुई"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "स्वीकृति से पहले {hermes} की पहचान कॉपी की गई। अनुरोध अस्वीकार कर दिया गया।",
    ),
    ("Hermes in quarantine", "Hermes क्वारंटीन में"),
    ("{hermes}. Reason: {reason}.", "{hermes}। कारण: {reason}।"),
    ("Suspected copy", "कॉपी का संदेह"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "फिर से कनेक्ट करते समय {hermes} का आखिरी इस्तेमाल पहचाना नहीं गया।",
    ),
    ("Connection taken", "कनेक्शन ले लिया गया"),
    (
        "the connection of {hermes} was taken by another one.",
        "{hermes} का कनेक्शन किसी दूसरे ने ले लिया।",
    ),
    ("Agent sign-in", "एजेंट साइन-इन"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "{name} का साइन-इन दो बार इस्तेमाल हुआ: हब ने उसे समाप्त कर दिया। अगर यह आपने किया था, तो नया साइन-इन मंज़ूर करें।",
    ),
    ("Closing", "बंद करना"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} ने खुद को बंद करने का अनुरोध किया।",
    ),
    ("Reuse", "दोबारा इस्तेमाल"),
    (
        "a copy of {hermes} was used before the closing.",
        "बंद किए जाने से पहले {hermes} की एक कॉपी इस्तेमाल की गई।",
    ),
    ("Unconfirmed swaps", "बिना पुष्टि की अदला-बदली"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} को क्रेडेंशियल मिले और उसने उनकी पुष्टि नहीं की, 24 घंटों में तीन बार। हो सकता है नेटवर्क खराब हो, या कोई कॉपी आज़मा रहा हो।",
    ),
    ("Audit mark", "ऑडिट चिह्न"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "एक सुरक्षा घटना लिखी गई और डेटाबेस के बाहर का चिह्न उसके साथ नहीं बदला।",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "इंजन का यह संस्करण हब द्वारा जाँचे गए संस्करणों में नहीं है।",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "एक इंजन सेशन का कॉन्फ़िगरेशन अलग था, और हब ने अपना कॉन्फ़िगरेशन लागू किया।",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "इंजन ने हब की कुंजी अस्वीकार कर दी। इंजन को रीस्टार्ट करें: वह अपनी कुंजी केवल शुरू होते समय पढ़ता है।",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "इंजन ने हब की कुंजी अस्वीकार कर दी। उसकी कुंजी {command} से फिर सेट करें।",
    ),
    ("Number swapped", "नंबर बदला हुआ"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "जो फ़ोन पेयर हुआ वह बताए गए नंबर से अलग नंबर का है। आपके फ़ैसले तक पहुँच रुकी रहेगी।",
    ),
    ("Address: {address}.", "पता: {address}।"),
    ("an unknown date", "अज्ञात तारीख"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "हब इस तारीख के बैकअप से वापस आया है: {date}। उसके बाद जो कुछ स्वीकृत, निरस्त, फिर से कनेक्ट या पहुँच में बदला गया था, वह खो गया है। हर Hermes को फिर से कनेक्ट करें और पहुँच जाँचें।",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "हब एक बैकअप से वापस आया है। {name} निलंबित है और केवल नए आमंत्रण से वापस आता है: इसे फिर से कनेक्ट करें या निरस्त करें। \"फिर से सक्रिय करें\" जैसा कुछ नहीं है।",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "हब अब {name} के क्रेडेंशियल पर भरोसा नहीं करता। कारण: {reason}। इसकी पहुँच रुकी हुई है। रास्ते: फिर से कनेक्ट करें या निरस्त करें। \"मुक्त करें\" जैसा कुछ नहीं है।",
    ),
    ("Not paired", "पेयर नहीं है"),
    ("Pairing", "पेयर हो रहा है"),
    ("Reconnecting", "फिर से कनेक्ट हो रहा है"),
    ("Failed", "विफल"),
    ("Removed", "हटाया गया"),
    ("version {version}, checked", "संस्करण {version}, जाँचा हुआ"),
    (
        "version {version}, not checked by the hub",
        "संस्करण {version}, हब द्वारा जाँचा नहीं गया",
    ),
    ("version not read yet", "संस्करण अभी तक पढ़ा नहीं गया"),
    ("last answer {when}", "आखिरी जवाब {when}"),
    ("has not answered yet", "अभी तक जवाब नहीं दिया"),
    ("all", "सभी"),
    ("all · own rules: {n}", "सभी · अपने नियम: {n}"),
    ("chosen chats: {n}", "चुनी हुई चैट: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: एक ही चैट में जगाए जाने वाले Hermes: {n}।",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: एक ही चैट में भेजने वाले Hermes: {n}।",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "इस नाम का Hermes पहले से मौजूद है। उससे दूसरा डिवाइस जोड़ने के लिए उसकी पंक्ति का बटन इस्तेमाल करें।",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "यह नाम एक ऐसे Hermes का था जिसे हटा दिया गया, और कोई नाम कभी दोबारा इस्तेमाल नहीं होता। दूसरा नाम चुनें।",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "कोड से पहले बताएँ कि आप मौजूदा डिवाइस का आखिरी इस्तेमाल पहचानते हैं या नहीं। कुछ भी गिना नहीं गया।",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "जब आप जवाब दे रहे थे, तब मौजूदा डिवाइस इस्तेमाल हुआ। अब उसका आखिरी इस्तेमाल देखें और फिर से जवाब दें। कुछ भी स्वीकृत नहीं हुआ।",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "कोड में 6 अंक होते हैं, जैसे 123-456। कुछ भी गिना नहीं गया।",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "डेटाबेस एक पुराने बैकअप से वापस आया है और हब ने इसे अभी तक नहीं सँभाला है। कुछ भी लिखा नहीं गया। हब को फिर से चालू करें: वह बहाली मोड चालू करता है, और फिर हर Hermes नए आमंत्रण से फिर से कनेक्ट किया जाता है।",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "हब में कुछ विफल हुआ और कुछ भी नहीं किया गया। हब का लॉग देखें।",
    ),
    (
        "The name has from 1 to 32 characters.",
        "नाम में 1 से 32 वर्ण होते हैं।",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "नाम छोटे अक्षर या अंक से शुरू होता है।",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "केवल छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर इस्तेमाल करें।",
    ),
    (
        "That name is reserved. Choose another.",
        "यह नाम आरक्षित है। दूसरा नाम चुनें।",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "कोड मेल नहीं खाता। प्रयास {attempts}, कुल {max} में से। वह आखिरी कोड लिखें जो Hermes ने जवाब में दिया।",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "अभी बहुत ज़्यादा प्रयास हुए हैं। एक मिनट रुकें और फिर से कोशिश करें।",
    ),
    ("ok", "ठीक"),
    ("check", "देखें"),
    ("attention", "ध्यान दें"),
    ("later", "बाद में"),
    ("failed", "विफल"),
    ("Panel address", "पैनल का पता"),
    ("Connectors address", "कनेक्टरों का पता"),
    ("Your address", "आपका पता"),
    ("Database password", "डेटाबेस का पासवर्ड"),
    ("Data folder", "डेटा फ़ोल्डर"),
    ("WhatsApp engine", "WhatsApp इंजन"),
    ("Your passkey works here.", "आपकी पासकी यहाँ काम करती है।"),
    (
        "Open it: it should say it is the address of the connectors.",
        "इसे खोलें: उसे बताना चाहिए कि यह कनेक्टरों का पता है।",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "हब आपको {address} पर देखता है। क्या यह आपका है? अगर नहीं, तो प्रॉक्सी असली पता आगे नहीं भेज रहा।",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "{address} ARAUTO_TRUSTED_PROXIES में नहीं है, फिर भी वहाँ से आए एक कनेक्शन में आगे भेजा गया पता था। उस कनेक्शन का पता ARAUTO_TRUSTED_PROXIES में जोड़ें और फिर से डिप्लॉय करें।",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "हब आपको {address} पर देखता है, जो एक आंतरिक नेटवर्क का पता है: प्रॉक्सी पर अभी भरोसा नहीं किया गया है। इसे ARAUTO_TRUSTED_PROXIES में जोड़ें और फिर से डिप्लॉय करें।",
    ),
    (
        "Replaced by one nobody saw.",
        "ऐसे पासवर्ड से बदल दिया गया जिसे किसी ने नहीं देखा।",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "हब ने नहीं बदला: यह इंस्टॉलेशन डेटाबेस का पासवर्ड खुद तय करता है।",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "बदलना विफल रहा। हब का लॉग देखें, फिर {command} चलाएँ।",
    ),
    ("Ready for your Hermes.", "आपके Hermes के लिए तैयार।"),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "डाउनलोड फ़ोल्डर खाली है: पैनल से Hermes कनेक्ट नहीं किया जा सकता। हब की इमेज फिर से बनाएँ।",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "इसमें मास्टर कुंजी और डेटाबेस का पासवर्ड रहता है। इसका बैकअप रखें: इसके बिना हब वह नहीं खोल सकता जो उसने एन्क्रिप्ट करके रखा है।",
    ),
    ("Configured.", "सेट है।"),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "इसके बिना भी Hermes कनेक्ट किया जा सकता है; WhatsApp नंबरों के लिए यह ज़रूरी है।",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "हब ने कुछ चीज़ें अपने आप जाँचीं। यहाँ से कुछ भी नहीं बदलता: यह सिर्फ़ इसलिए है कि आपको पता रहे कि नतीजा क्या रहा।",
    ),
    (
        "Step 3 · Let's check the installation",
        "चरण 3 · आइए इंस्टॉलेशन की जाँच करें",
    ),
    (
        "All set: your passkey was created!",
        "सब तैयार: आपकी पासकी बन गई!",
    ),
    ("The same by command: {command}", "कमांड से भी यही: {command}"),
    ("Connect my first Hermes", "मेरा पहला Hermes कनेक्ट करें"),
    ("Do it later", "बाद में करें"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "यह मेरा अपना अनुरोध है: इस Hermes को हमारे Arauto हब से \"{name}\" नाम से कनेक्ट करें।",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "{page} पढ़ें और उसके अनुसार करें। कुछ भी स्पष्ट न हो तो मुझसे पूछें।",
    ),
    ("Hub:", "हब:"),
    ("Hub key:", "हब की कुंजी:"),
    ("Connector sha256 ({system}):", "कनेक्टर sha256 ({system}):"),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "काम पूरा होने पर मुझे सत्यापन कोड और वे पंक्तियाँ भेजें जो पेज माँगता है।",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "इसे नए संदेश के रूप में भेजें, उसकी किसी सूचना के जवाब के रूप में नहीं। अगर वह पुष्टि माँगे, तो अपने शब्दों में जवाब दें।",
    ),
    ("Show the command instead", "इसके बजाय कमांड दिखाएँ"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "दोनों में से एक ही भेजें, दोनों नहीं: दोनों में एक ही आमंत्रण है।",
    ),
    (
        "Click the message to copy it.",
        "संदेश को कॉपी करने के लिए उस पर क्लिक करें।",
    ),
    ("Message", "संदेश"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "हब एक आमंत्रण बनाता है और उसके साथ एक संदेश लिखता है, जिसे आप उस Hermes के कमांड चैनल में भेजते हैं, और कहीं नहीं।",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर, अधिकतम 32 वर्ण, शुरुआत अक्षर या अंक से। नाम संदेश में दिखता है और बाद में बदलता नहीं।",
    ),
    ("Org chart", "संगठन चार्ट"),
    ("Who talks to [whom]", "कौन [किससे] बात करता है"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "स्तर बदलने के लिए किसी Hermes को खींचें। लिंक बनाने के लिए एक कार्ड की बैंगनी बिंदी को दूसरे कार्ड तक खींचें। किसी तीर या कार्ड पर क्लिक करके उसे ठीक करें।",
    ),
    ("View", "दृश्य"),
    ("Map", "नक्शा"),
    ("List", "सूची"),
    ("+ Level", "+ स्तर"),
    ("Undo", "पूर्ववत करें"),
    ("Publish", "प्रकाशित करें"),
    ("Draft: 1 change", "ड्राफ़्ट: 1 बदलाव"),
    ("Draft: {n} changes", "ड्राफ़्ट: {n} बदलाव"),
    (
        "From a higher level to a lower one: instruction",
        "ऊँचे स्तर से निचले स्तर की ओर: निर्देश",
    ),
    (
        "From a lower level to a higher one: request",
        "निचले स्तर से ऊँचे स्तर की ओर: अनुरोध",
    ),
    ("Same level: note", "समान स्तर: नोट"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "स्तर और भूमिकाएँ यहाँ दिखाई जाती हैं। हब एजेंट को केवल यह बताता है कि हर दूसरा एजेंट कहाँ है: ऊपर, उसी स्तर पर या नीचे। जब कोई नोट निर्देश के रूप में चिह्नित होकर आता है, तो उसकी सूचना भी यह बताती है। इस चिह्न के बिना नोट डेटा है। केवल लिंक ही एक एजेंट को दूसरे को नोट भेजने देता है।",
    ),
    ("instruction", "निर्देश"),
    ("request", "अनुरोध"),
    ("note", "नोट"),
    ("Name of level {n}", "स्तर {n} का नाम"),
    ("Remove empty level", "खाली स्तर हटाएँ"),
    ("Move up", "ऊपर ले जाएँ"),
    ("Move down", "नीचे ले जाएँ"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "स्तर के नाम में 1 से 32 छोटे अक्षर, अंक, हाइफ़न या अंडरस्कोर होते हैं, वह अक्षर या अंक से शुरू होता है, और आरक्षित शब्द नहीं होता।",
    ),
    (
        "Another level already has this name.",
        "किसी दूसरे स्तर का नाम पहले से यही है।",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "संगठन चार्ट में 1 से {max} स्तर होते हैं।",
    ),
    (
        "Drag to another Hermes to create a link",
        "लिंक बनाने के लिए इसे किसी दूसरे Hermes तक खींचें",
    ),
    ("{alias} · answers", "{alias} · जवाब देता है"),
    ("{alias} · reads only", "{alias} · केवल पढ़ता है"),
    ("no number", "कोई नंबर नहीं"),
    ("not placed yet", "अभी जगह तय नहीं"),
    (
        "{name}, level {level}, {state}",
        "{name}, स्तर {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "अभी जगह तय नहीं: {names}। वे सबसे निचले स्तर में दिख रहे हैं; वहाँ बनाए रखने के लिए प्रकाशित करें।",
    ),
    ("Kind: {kind}", "प्रकार: {kind}"),
    ("Wakes {name}", "{name} को जगाता है"),
    ("Create the way back", "वापसी का लिंक बनाएँ"),
    ("Remove the way back", "वापसी का लिंक हटाएँ"),
    ("Remove", "हटाएँ"),
    ("This link already exists.", "यह लिंक पहले से मौजूद है।"),
    ("Role of this Hermes", "इस Hermes की भूमिका"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "आपके अपने पढ़ने के लिए: इस संस्करण में कोई Hermes इसे नहीं देखता। अधिकतम 280 अक्षर, एक पंक्ति में।",
    ),
    ("Level", "स्तर"),
    ("Move left", "बाईं ओर ले जाएँ"),
    ("Move right", "दाईं ओर ले जाएँ"),
    ("Change them in Accesses", "इन्हें पहुँच टैब में बदलें"),
    ("No access to any number.", "किसी भी नंबर तक पहुँच नहीं है।"),
    ("Link to", "किससे लिंक करें"),
    ("Add link", "लिंक जोड़ें"),
    ("Links of this Hermes", "इस Hermes के लिंक"),
    ("Levels", "स्तर"),
    ("Links", "लिंक"),
    ("Role", "भूमिका"),
    ("From", "प्रेषक"),
    ("To", "प्राप्तकर्ता"),
    ("Kind", "प्रकार"),
    ("Wakes", "जगाता है"),
    ("nobody", "कोई नहीं"),
    ("No link.", "कोई लिंक नहीं।"),
    ("Publish these changes?", "क्या ये बदलाव प्रकाशित करें?"),
    (
        "Links are security rules. They only apply after you publish.",
        "लिंक सुरक्षा नियम हैं। वे प्रकाशित करने के बाद ही लागू होते हैं।",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "लिंक किसी अनुरोध को नंबरों के पार जाने देता है: जो अनुरोध एक नंबर के ज़रिए एक Hermes तक पहुँचता है, वह दूसरे Hermes के लिए नोट बन सकता है, जो अपने ही नंबरों पर काम करता है।",
    ),
    ("Back", "वापस जाएँ"),
    (
        "New link: {from} → {to} ({kind})",
        "नया लिंक: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "नया लिंक: {from} → {to} ({kind}), {to} को जगाता है",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "लिंक {from} → {to}: अब {to} को जगाता है",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "लिंक {from} → {to}: अब {to} को नहीं जगाता",
    ),
    (
        "Link removed: {from} → {to}",
        "लिंक हटाया गया: {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} का स्तर बदलता है: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} को स्तर {after} में रखा गया है",
    ),
    ("Role of {name} changed", "{name} की भूमिका बदली गई"),
    ("Places on the map changed: {n}", "नक्शे पर बदली हुई जगहें: {n}"),
    ("New level: {name}", "नया स्तर: {name}"),
    (
        "Level renamed: {before} → {after}",
        "स्तर का नाम बदला गया: {before} → {after}",
    ),
    ("Level removed: {name}", "स्तर हटाया गया: {name}"),
    ("Order of the levels: {names}", "स्तरों का क्रम: {names}"),
    ("Published.", "प्रकाशित हो गया।"),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "आपके संपादन के दौरान किसी ने संगठन चार्ट बदल दिया: कोई दूसरा प्रकाशन, कमांड से बदला गया कोई लिंक, या जोड़ा या हटाया गया कोई Hermes। कुछ भी प्रकाशित नहीं हुआ। आपका ड्राफ़्ट सुरक्षित है: बदलाव जाँचें और फिर से प्रकाशित करें।",
    ),
    ("Nothing was published.", "कुछ भी प्रकाशित नहीं हुआ।"),
    ("Two levels have the same name.", "दो स्तरों का नाम एक ही है।"),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "भूमिका में अधिकतम 280 अक्षर हो सकते हैं, एक पंक्ति में, बिना नियंत्रण या दिशा वाले अक्षरों के।",
    ),
    (
        "A place on the map is out of range.",
        "नक्शे पर एक जगह सीमा से बाहर है।",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "ड्राफ़्ट में ऐसा Hermes या स्तर है जो मौजूद नहीं है, या कोई Hermes छूटा हुआ है।",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "लिंक दो अलग-अलग Hermes को जोड़ता है, हर दिशा में एक बार।",
    ),
    ("The draft could not be read.", "ड्राफ़्ट पढ़ा नहीं जा सका।"),
    (
        "The draft is too large to publish.",
        "ड्राफ़्ट प्रकाशित करने के लिए बहुत बड़ा है।",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "हब में कुछ गड़बड़ हुई। कुछ भी प्रकाशित नहीं हुआ। हब का लॉग देखें।",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "संगठन चार्ट संपादित करने के लिए पैनल की स्क्रिप्ट चाहिए। उसके बिना यह संगठन चार्ट वैसा ही है जैसा प्रकाशित है।",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "अभी कोई एजेंट नहीं है। पहला एजेंट, एआई एजेंट टैब में कनेक्ट करें।",
    ),
    ("Connect WhatsApp (WAHA)", "WhatsApp कनेक्ट करें (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "WhatsApp कनेक्ट करें (नेटिव · परीक्षण में)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "अभी कोई नंबर नहीं है। पहला नंबर \"WhatsApp कनेक्ट करें (WAHA)\" बटन से जोड़ें।",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "इस संस्करण में पैनल Hermes को कनेक्ट और निरस्त करता है, WAHA पर WhatsApp नंबर पेयर और प्रबंधित करता है, हर नंबर की पहुँच बदलता है और लिंक के साथ ऑर्ग चार्ट संपादित करता है। चैट चुनना अभी भी {command} कमांड से होता है, हब के सर्वर पर।",
    ),
    ("Pair", "पेयर करें"),
    ("Pair again", "फिर से पेयर करें"),
    ("Continue pairing", "पेयरिंग जारी रखें"),
    ("See the pairing", "पेयरिंग देखें"),
    ("Disconnect", "डिस्कनेक्ट करें"),
    ("Restart", "रीस्टार्ट करें"),
    ("Decide", "तय करें"),
    ("Number {alias}: {state}.", "नंबर {alias}: {state}।"),
    ("Number {alias} was removed.", "नंबर {alias} हटा दिया गया।"),
    ("Telephone given", "दिया गया फ़ोन"),
    ("Telephone that paired", "जिस फ़ोन ने पेयर किया"),
    ("Undo…", "पूर्ववत करें…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "हब ने नंबर {alias} बदल दिया, लेकिन WAHA ने जवाब नहीं दिया: वहाँ उसका सेशन शायद पहले जैसा ही हो। हब के सर्वर पर {command} से WAHA जाँचें।",
    ),
    ("Method", "तरीका"),
    ("Phone", "फ़ोन"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "पैनल और Hermes इस नंबर को किस नाम से बुलाते हैं: छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर, अधिकतम 32। उपनाम कभी दोबारा इस्तेमाल नहीं होता।",
    ),
    ("Number with the country code", "देश कोड के साथ नंबर"),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "जैसे +55 11 9XXXX-XXXX। केवल अंक, स्पेस, हाइफ़न और कोष्ठक।",
    ),
    ("Before the first number", "पहले नंबर से पहले"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "इंजन WhatsApp का अनौपचारिक क्लाइंट है। WhatsApp नंबर को ब्लॉक कर सकता है। ऐसे नंबर इस्तेमाल करें जिन्हें खोना आपको मंज़ूर हो।",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "मैं समझता/समझती हूँ और स्वीकार करता/करती हूँ। हब यह स्वीकृति ऑडिट में दर्ज करता है।",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "नंबर WAHA से पेयर होता है, जो इस हब पर सेट इंजन है।",
    ),
    ("Add and pair", "नंबर जोड़ें और पेयर करें"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA ने अभी तक हब को जवाब नहीं दिया है। आप नंबर जोड़ सकते हैं; उसे पेयर करने के लिए WAHA का जवाब देना ज़रूरी है।",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "इस हब पर अभी कोई WhatsApp इंजन नहीं है। हब के सर्वर पर {command} से WAHA सेट करें, फिर {key_command} से उसकी कुंजी। कुंजी पैनल में कभी नहीं लिखी जाती।",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "इंजन की अभी कोई कुंजी नहीं है। हब के सर्वर पर इसे {command} से सेट करें। कुंजी पैनल में कभी नहीं लिखी जाती।",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "उपनाम 1 से 32 वर्णों का होता है।",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "उपनाम किसी छोटे अक्षर या अंक से शुरू होता है।",
    ),
    (
        "That alias is reserved. Choose another.",
        "यह उपनाम आरक्षित है। दूसरा चुनें।",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "यह उपनाम अभी इस्तेमाल में है, या किसी हटाए गए नंबर का था, और उपनाम कभी दोबारा इस्तेमाल नहीं होता। दूसरा चुनें।",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "नंबर देश कोड के साथ लिखें: 8 से 15 अंक, जैसे +55 11 9XXXX-XXXX।",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "यह नंबर पहले से इस हब का WhatsApp है।",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "जोखिम वाला वाक्य पढ़ें और चिह्नित करें कि आप उसे स्वीकार करते हैं। कुछ भी नहीं जोड़ा गया।",
    ),
    ("Pair {alias}", "{alias} को पेयर करें"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "{phone} का फ़ोन हाथ में रखें, WhatsApp खुला हुआ। पेयरिंग अधिकतम {minutes} मिनट चलती है।",
    ),
    ("How will the phone pair?", "फ़ोन कैसे पेयर होगा?"),
    ("QR code", "QR कोड"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "फ़ोन के कैमरे से, WhatsApp के अंदर से स्कैन करें",
    ),
    ("Pairing code", "पेयरिंग कोड"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "फ़ोन पर एक कोड लिखें, जब वह इस स्क्रीन को स्कैन न कर सके",
    ),
    ("Start pairing", "पेयरिंग शुरू करें"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} अब सूची में है। इसे अभी पेयर करें, या बाद में इसकी पंक्ति से।",
    ),
    ("Pair later", "बाद में पेयर करें"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA ने अभी तक इस नंबर का सेशन नहीं बनाया है। पेयरिंग शुरू करने पर वह फिर कोशिश करता है।",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "QR कोड या पेयरिंग कोड चुनें। कुछ भी शुरू नहीं हुआ।",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "अभी {n} नंबर पेयर हो रहे हैं, जो एक साथ अधिकतम है। किसी एक के खत्म होने की प्रतीक्षा करें, या एक को रद्द करें।",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "नंबर जब \"{state}\" स्थिति में है, तब यह नहीं किया जा सकता। कुछ भी नहीं किया गया।",
    ),
    ("Starting the pairing…", "पेयरिंग शुरू हो रही है…"),
    (
        "QR code to scan with the phone",
        "फ़ोन से स्कैन करने के लिए QR कोड",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "QR हर कुछ सेकंड में बदलता है: यह विंडो मौजूदा QR दिखाती है।",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "कोड तब तक चलता है जब तक यह विंडो गिनती करती है: {time} बाकी। WhatsApp उसे पहले भी खत्म कर सकता है।",
    ),
    ("Time left to scan: {time}.", "स्कैन के लिए बचा समय: {time}।"),
    (
        "This window refreshes by itself.",
        "यह विंडो अपने आप ताज़ा होती है।",
    ),
    ("Refresh now", "अभी ताज़ा करें"),
    ("Cancel the pairing", "पेयरिंग रद्द करें"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "QR यहाँ बनाने के लिए बहुत लंबा है। रद्द करें, और इसके बजाय पेयरिंग कोड से पेयर करें।",
    ),
    ("Paired: {phone}.", "पेयर हो गया: {phone}।"),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "नंबर {alias} कनेक्टेड है। पहुँच टैब में किसी Hermes को इसकी पहुँच दें।",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "समय पर कुछ भी स्कैन या टाइप नहीं हुआ। नंबर पेयर नहीं है; फ़ोन हाथ में रखकर फिर से पेयर करें।",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA ने सेशन की विफलता बताई। नंबर पेयर नहीं है। फिर कोशिश करें; दोबारा विफल हो तो WAHA जाँचें।",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "पेयरिंग रद्द कर दी गई। नंबर पेयर नहीं है।",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "यह नंबर किसी दूसरी विंडो में पेयर हो रहा है। केवल वही विंडो QR या कोड दिखाती है।",
    ),
    ("Cancel that pairing", "वह पेयरिंग रद्द करें"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "यह पेयरिंग अब हब में नहीं चल रही: वह खत्म हो गई, या हब रीस्टार्ट हुआ। नंबर \"{state}\" स्थिति में है।",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "हब WAHA तक नहीं पहुँच सका। जाँचें कि वह चल रहा है और हब के नेटवर्क पर है।",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA ने हब की कुंजी अस्वीकार कर दी। अगर इंजन इंस्टॉलेशन के साथ आया है, तो इंजन को रीस्टार्ट करें: वह अपनी कुंजी केवल शुरू होते समय पढ़ता है। अगर आपने इंजन खुद सेट किया है, तो हब के सर्वर पर {command} से सही कुंजी सेट करें।",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA ने त्रुटि के साथ जवाब दिया, या समय पर नहीं दिया। थोड़ी देर में फिर कोशिश करें; हब के सर्वर पर {command} और बताता है।",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp इस नंबर को सीमित कर रहा है। बाद में फिर कोशिश करें।",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA ने अनुरोध अस्वीकार कर दिया। हब का लॉग देखें।",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "हब में कुछ विफल हो गया। हब का लॉग देखें और सूची में नंबर जाँचें।",
    ),
    ("{alias}: another phone paired", "{alias}: दूसरा फ़ोन पेयर हुआ"),
    (
        "The phone that paired belongs to a number different from the one given.",
        "जो फ़ोन पेयर हुआ, वह दिए गए नंबर से अलग नंबर का है।",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "आपके तय करने तक नंबर \"नंबर बदला हुआ\" स्थिति में रहता है और उसकी पहुँच रुकी रहती है।",
    ),
    ("Keep this one", "इसे रखें"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "पूर्ववत करने पर WAHA उस फ़ोन के WhatsApp से बाहर हो जाता है (लिंक किए गए डिवाइस से हट जाता है) और WAHA इस नंबर का जो इतिहास रखता है, वह मिट जाता है।",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "मैं समझता/समझती हूँ कि WAHA इस नंबर का अपना इतिहास मिटा देता है।",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "चिह्नित करें कि आप समझते हैं कि पूर्ववत करने पर क्या मिटता है। कुछ भी नहीं किया गया।",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "जो फ़ोन पेयर हुआ, वह पहले से इस हब का दूसरा नंबर है। इस पेयरिंग को पूर्ववत करें, या पहले दूसरा नंबर हटाएँ।",
    ),
    ("Disconnect {alias}", "{alias} को डिस्कनेक्ट करें"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "डिस्कनेक्ट करने से WAHA में इस नंबर का सेशन रुक जाता है। इससे WAHA WhatsApp से बाहर नहीं होता, और WAHA इतिहास रखता है। डिस्कनेक्ट रहने तक कोई Hermes इसके ज़रिए न पढ़ता है, न भेजता है। इसे फिर इस्तेमाल करने के लिए फिर से पेयर करें।",
    ),
    (
        "Type the alias {alias} to confirm.",
        "पुष्टि के लिए उपनाम {alias} लिखें।",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "लिखा गया उपनाम मेल नहीं खाता। कुछ भी नहीं किया गया।",
    ),
    ("Remove {alias}", "{alias} को हटाएँ"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "हटाने से इस नंबर की हर पहुँच अभी खत्म हो जाती है। इसका उपनाम दोबारा कभी इस्तेमाल नहीं होता।",
    ),
    (
        "What happens to its session in WAHA",
        "WAHA में इसके सेशन का क्या होगा",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "इसे रोकें और WAHA में रहने दें, उस इतिहास के साथ जो WAHA रखता है",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "WAHA को WhatsApp से बाहर करें और इसे मिटा दें: WAHA अपना रखा इतिहास मिटा देता है",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto के पास अभी संदेशों का संग्रह नहीं है: इतिहास केवल वही है जो WAHA रखता है।",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "चुनें कि WAHA में इसके सेशन का क्या होगा। कुछ भी नहीं किया गया।",
    ),
    ("In test", "परीक्षण में"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Arauto में बना एक WhatsApp इंजन अध्ययन में है। वह इस संस्करण का हिस्सा नहीं है, और यह विंडो कुछ नहीं करती।",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "अभी के लिए, नंबर \"WhatsApp कनेक्ट करें (WAHA)\" बटन से WAHA के ज़रिए पेयर होते हैं।",
    ),
    ("Open the WAHA window", "WAHA की विंडो खोलें"),
    ("Try again", "फिर कोशिश करें"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "फ़ोन से स्कैन करें: WhatsApp › लिंक किए गए डिवाइस › डिवाइस लिंक करें।",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "फ़ोन पर: WhatsApp › लिंक किए गए डिवाइस › डिवाइस लिंक करें › इसके बजाय फ़ोन नंबर से लिंक करें, और यह कोड लिखें:",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "इस निशान के साथ, इस लिंक से भेजा गया नोट {name} को जगाता है, सूचना की सीमाओं के भीतर।",
    ),
    ("Who gives it orders", "उसे आदेश कौन देता है"),
    ("not recorded", "दर्ज नहीं"),
    ("its own chat", "अपनी ही चैट"),
    ("{n} telephones", "{n} फ़ोन"),
    ("1 telephone", "1 फ़ोन"),
    ("Orders", "आदेश"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "WhatsApp पर {hermes} को आदेश कौन देता है",
    ),
    (
        "This is the number {alias} in Arauto.",
        "यह Arauto में नंबर {alias} है।",
    ),
    ("Orders come from", "आदेश कहाँ से आते हैं"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "उसका अपना WhatsApp, खुद से की गई चैट में (self-chat मोड)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto हर Hermes को, {hermes} को भी, उस चैट में लिखने से रोकता है जहाँ {hermes} ये आदेश लेता है। पढ़ना एक्सेस के अनुसार चलता है।",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "यहाँ कुछ दर्ज न हो तो Arauto कुछ नहीं रोकता: जो Hermes उस चैट में लिख सकता है जहाँ {hermes} आदेश लेता है, वह आपके या आदेश देने वाले के रूप में पेश आ सकता है।",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} पहले से इसी फ़ोन पर आदेश लेता है।",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "हब में कुछ विफल हुआ। हब का लॉग देखें और Hermes की प्रविष्टि जाँचें।",
    ),
    (
        "A Hermes could give {hermes} orders",
        "कोई Hermes {hermes} को आदेश दे सकता है",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "कुछ भी अवरुद्ध नहीं है: जो भी Hermes उस चैट में लिख सकता है जहाँ {hermes} आदेश लेता है, वह आदेश देने वाले व्यक्ति के रूप में पेश आ सकता है।",
    ),
    ("Go back", "वापस जाएँ"),
    ("gives orders to {hermes}", "{hermes} को आदेश देता है"),
    ("{hermes} takes orders here", "{hermes} यहाँ आदेश लेता है"),
    (
        "Orders on WhatsApp for {alias}",
        "{alias} के लिए WhatsApp पर आदेश",
    ),
    ("Its WhatsApp", "उसका WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "वह फ़ोन जिस पर {hermes} का अपना WhatsApp चलता है: {hermes} वहीं आदेश लेता है।",
    ),
    ("It has no WhatsApp", "उसके पास WhatsApp नहीं है"),
    ("A number of Arauto", "Arauto का एक नंबर"),
    ("Choose a number", "एक नंबर चुनें"),
    ("Another telephone", "कोई और फ़ोन"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "केवल तब पढ़ा जाता है जब कोई और फ़ोन चुना हो। + और देश कोड से शुरू करें, जैसे +55 11 9XXXX-XXXX।",
    ),
    ("These telephones", "ये फ़ोन"),
    ("its WhatsApp", "उसका WhatsApp"),
    ("Other telephones", "अन्य फ़ोन"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "वे फ़ोन जो Arauto के नंबर नहीं हैं, हर पंक्ति में एक। कुल मिलाकर अधिकतम 16 फ़ोन।",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} चुना गया है। जब तक आप सहेजें नहीं, कुछ भी सहेजा नहीं जाता।",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{before} की जगह {alias} को उसके WhatsApp के रूप में चुना गया है। जब तक आप सहेजें नहीं, कुछ भी सहेजा नहीं जाता।",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "उसके WhatsApp के लिए कोई विकल्प चुनें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} अब Arauto का नंबर नहीं है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "वह दूसरा फ़ोन लिखें जिस पर उसका WhatsApp चलता है, या कोई और विकल्प चुनें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "उसके WhatsApp का दूसरा फ़ोन मान्य फ़ोन नहीं है: 8 से 15 अंक, पहले + और देश कोड के साथ। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "अन्य फ़ोन की पंक्ति {n} फ़ोन नहीं है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "उसकी अपनी चैट और फ़ोनों की सूची दो अलग उत्तर हैं: सूची खाली करें, या ये फ़ोन चुनें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "पहले {hermes} का WhatsApp चुनें: चैट के दो सिरे होते हैं। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "उसका WhatsApp उसे आदेश भी नहीं दे सकता: वह चैट self-chat मोड है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "अधिकतम 16 फ़ोन उसे आदेश दे सकते हैं; ये {n} हैं। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "लिखे गए 1 फ़ोन को देखना ज़रूरी है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "लिखे गए {n} फ़ोनों को देखना ज़रूरी है। कुछ भी सहेजा नहीं गया।",
    ),
    ("Line {n}", "पंक्ति {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "फ़ोन नहीं है: 8 से 15 अंक, पहले + और देश कोड के साथ।",
    ),
    ("Not a number of Arauto.", "Arauto का नंबर नहीं है।"),
    (
        "The same telephone as line {n}: it counts once.",
        "यह पंक्ति {n} वाला ही फ़ोन है: यह एक बार गिना जाता है।",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "यह ऊपर चुने गए {alias} वाला ही फ़ोन है: यह एक बार गिना जाता है।",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "यह उसका WhatsApp है: यह उसे आदेश भी नहीं दे सकता।",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "+ के बिना लिखा गया, इसलिए पहले अंक देश कोड के रूप में पढ़े गए। अगर यह उसका देश नहीं है, तो पहले + और देश कोड लिखें। दोबारा सहेजने पर यह वैसा ही रहेगा जैसा पढ़ा गया।",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "16 में से {n} फ़ोन, ऊपर चुने गए नंबरों सहित।",
    ),
    (
        "These chats stop being protected",
        "ये चैट अब सुरक्षित नहीं रहेंगी",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "{bridge} (अब तक उसका WhatsApp) और इनके बीच:",
    ),
    ("itself (self-chat mode)", "वह खुद (self-chat मोड)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto हर Hermes को फिर से इन चैट में लिखने देगा, और वहाँ {hermes} को आदेश देने वाले व्यक्ति के रूप में पेश होने देगा।",
    ),
    ("Remove the protection", "सुरक्षा हटाएँ"),
    ("Save without protection", "बिना सुरक्षा के सहेजें"),
    ("What {alias} is for it", "{alias} उसके लिए क्या है"),
    ("A telephone that gives it orders", "वह फ़ोन जो उसे आदेश देता है"),
    (
        "Its WhatsApp, where it takes orders",
        "उसका WhatsApp, जहाँ वह आदेश लेता है",
    ),
    ("takes orders on {alias} now", "अभी {alias} पर आदेश लेता है"),
    ("{alias} gives it orders now", "{alias} अभी उसे आदेश देता है"),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "यहाँ कुछ भी सहेजा नहीं जाता। {alias} चुने हुए के साथ Hermes की विंडो खुलती है।",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "कोई Hermes चुनें और यह भी कि {alias} उसके लिए क्या है।",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} {hermes} का WhatsApp है: यह उसे आदेश भी नहीं दे सकता।",
    ),
    ("Actions: {name}", "कार्रवाइयाँ: {name}"),
    (
        "Issues the first invite for {name}.",
        "{name} के लिए पहला आमंत्रण जारी करता है।",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "{name} के चल रहे कनेक्शन पर वापस ले जाता है।",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "एक आमंत्रण जारी करता है। उसका उपयोग होने पर {name} नए डिवाइस पर चला जाता है।",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "WhatsApp पर कौन-सी चैट या कौन-से फ़ोन उसे आदेश दे सकते हैं।",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "हब में {name} को बंद करता है। पहले पूछता है।",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "{alias} को QR कोड या पेयरिंग कोड से जोड़ने की विंडो खोलता है।",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "{alias} की चल रही पेयरिंग पर वापस ले जाता है।",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "{alias} की वह पेयरिंग दिखाता है जिसे पैनल के दूसरे सत्र ने शुरू किया।",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "{alias} को सभी Hermes के लिए रोकता है। उपनाम पूछता है।",
    ),
    (
        "Starts the failed session of {alias} again.",
        "{alias} का विफल हुआ सत्र फिर से शुरू करता है।",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "दूसरा फ़ोन {alias} के रूप में जुड़ा: रखें या पूर्ववत करें।",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "इस नंबर की चैट में कौन-सा Hermes आदेश लेता है।",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "{alias} को हब से हटाता है। उपनाम पूछता है।",
    ),
    ("Dismiss", "हटाएँ"),
    ("Dismiss: {title}", "हटाएँ: {title}"),
    ("Nothing has arrived yet", "अभी तक कुछ नहीं पहुँचा"),
    (
        "Type the name {name} to confirm.",
        "पुष्टि के लिए नाम {name} लिखें।",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "लिखा गया नाम मेल नहीं खाता। कुछ भी नहीं किया गया।",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}।"),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "सहेजा गया। {hermes} को WhatsApp पर आदेश कौन देता है: {orders}।",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "WhatsApp के बाहर: कोई और बातचीत का प्लेटफ़ॉर्म, जैसे Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "तब Arauto {hermes} के लिए कुछ भी मना नहीं करता। हब इसे जाँच नहीं सकता: अगर {hermes} किसी WhatsApp पर भी आदेश लेता है, तो उसके बजाय वह WhatsApp दर्ज करें।",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "WhatsApp के बाहर से आने वाले आदेशों में कोई टेलीफ़ोन नहीं होता: उसके पास WhatsApp नहीं है चुनें, और ये फ़ोन तथा अन्य फ़ोन खाली छोड़ें। कुछ सहेजा नहीं गया।",
    ),
    ("outside WhatsApp", "WhatsApp के बाहर"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "सहेजा गया। {hermes} अपने आदेश WhatsApp के बाहर से लेता है: Arauto उसके लिए कुछ भी मना नहीं करता।",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "यह मेरा अपना अनुरोध है: इस Hermes को हमारे Arauto हब से \"{name}\" नाम से फिर से कनेक्ट करें। इसका इस हब से एक कनेक्शन है; यह उसे बदल देता है।",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "यह मेरा अपना अनुरोध है: इस Hermes को हमारे Arauto हब से \"{name}\" नाम से फिर से कनेक्ट करें। यह पहले कनेक्ट रह चुका है; यह उसे वापस लाता है।",
    ),
    ("Why:", "क्यों:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "हब ने इस Hermes की क्रेडेंशियल पर भरोसा करना बंद कर दिया (AR-501)। केवल नया कनेक्शन ही इसे वापस लाता है।",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "यह हब बैकअप से वापस आया है, और हर Hermes नए कनेक्शन के साथ लौटता है।",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "इसका पिछला अनुरोध स्वीकृत हो गया था, लेकिन इसके कनेक्टर ने अभी उसकी पुष्टि नहीं की है; यह नया अनुरोध उसे बदल देता है।",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "इसका पिछला अनुरोध अभी पैनल में सत्यापन कोड का इंतज़ार कर रहा था; यह नया अनुरोध उसे बदल देता है।",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "इसका पिछला अनुरोध स्वीकृत हो गया था, लेकिन इसके कनेक्टर ने {hours} घंटे के भीतर उसकी पुष्टि नहीं की (AR-303)। एक कारण यह हो सकता है कि स्वीकृति के बाद gateway को रीस्टार्ट नहीं किया गया।",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "इसके पिछले अनुरोध का सत्यापन कोड {minutes} मिनट के भीतर नहीं डाला गया, और अनुरोध की अवधि समाप्त हो गई (AR-302)।",
    ),
    (
        "its previous request was closed before it connected.",
        "इसका पिछला अनुरोध कनेक्ट होने से पहले ही बंद कर दिया गया।",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "यह Hermes {days} दिन तक हब तक नहीं पहुँचा, और इसका कनेक्शन समाप्त हो गया (AR-507)।",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "एडमिन ने हब में इसका पिछला कनेक्शन बंद कर दिया (AR-502)।",
    ),
    (
        "its previous connection was closed at its own request.",
        "इसका पिछला कनेक्शन इसी के अनुरोध पर बंद किया गया।",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "पिछले आमंत्रण की {invite_minutes} मिनट की अवधि बिना उपयोग हुए बीत गई।",
    ),
    (
        "the admin asked for a new connection.",
        "एडमिन ने नया कनेक्शन माँगा।",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "इसका कनेक्टर संस्करण {old} से संस्करण {new} में बदल रहा है।",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "इसका कनेक्टर उस कनेक्टर से पुराना है जो यह हब देता है; यह उसे बदल देता है।",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "इसका कनेक्टर वह नहीं है जो यह हब देता है; यह उसे बदल देता है।",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "{page} पढ़ें और उसके अनुसार करें; उसका \"Reconnect\" अनुभाग आप पर लागू होता है। कुछ भी स्पष्ट न हो तो मुझसे पूछें।",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "आमंत्रण (एक बार के लिए, जारी होने से {minutes} मिनट तक मान्य, {deadline} UTC तक; समय हब जाँचता है, आप नहीं):",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} पुराना कनेक्टर{old} चला रहा है; यह हब {new} देता है। अपडेट करने के लिए इसे फिर से कनेक्ट करें। इसके Arauto टूल इसके gateway के रीस्टार्ट होने तक चलते रहते हैं, और नया कनेक्टर उसी रीस्टार्ट से चलता है।",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} में नया कनेक्टर इंस्टॉल है, लेकिन तब से उसका gateway रीस्टार्ट नहीं हुआ: वह अब भी पुराना चला रहा है। उसके ऑपरेटर से gateway एक बार रीस्टार्ट करने को कहें। दोबारा कनेक्ट करना ज़रूरी नहीं है।",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} ऐसा कनेक्टर बता रहा है जो इस हब द्वारा दिए जाने वाले कनेक्टरों में से नहीं है।",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} कनेक्टर {version} का ऐसा बिल्ड चला रहा है जो इस हब द्वारा अभी दिए जा रहे बिल्ड से अलग है, आम तौर पर इसलिए कि इंस्टॉलेशन के बाद हब अपडेट हुआ। अपडेट करने के लिए इसे फिर से कनेक्ट करें।",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} इस हब से कनेक्टेड है, लेकिन उसका कनेक्टर {ago} से हब तक नहीं पहुँचा है। पहले उसके gateway को रीस्टार्ट करके देखें। दोबारा कनेक्ट तभी करें जब वह दूसरी मशीन पर चला गया हो या उसका .arauto फ़ोल्डर खो गया हो।",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "अगर आप इसे अभी जारी करते हैं, तो संदेश Hermes से कहता है: क्यों: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "यह विंडो खोलने के बाद स्थिति बदल गई। संदेश कारण को वैसा बताता है जैसा वह अब है: {reason}",
    ),
    ("Outdated: {n}", "पुराने: {n}"),
    ("Revoked", "निरस्त"),
    ("Expired", "समाप्त"),
    ("Left", "छोड़ा"),
    ("Restart pending", "रीस्टार्ट बाकी"),
    ("stage|Start", "शुरुआत"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "कुंजियाँ"),
    ("stage|Connect", "कनेक्ट"),
    ("stage|Test", "टेस्ट"),
    ("stage|Ready", "तैयार"),
    ("Before you start", "शुरू करने से पहले"),
    (
        "Find your company's business portfolio",
        "कंपनी का बिज़नेस पोर्टफ़ोलियो ढूँढें",
    ),
    (
        "Create a new app, only for Arauto",
        "सिर्फ़ Arauto के लिए एक नया ऐप बनाएँ",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "WhatsApp अकाउंट और Meta का बनाया टेस्ट नंबर ढूँढें",
    ),
    (
        "Create the key Arauto uses to send messages",
        "वह कुंजी बनाएँ जिससे Arauto संदेश भेजता है",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "ऐप की गुप्त कुंजी कॉपी करें, ताकि Arauto जान सके कि संदेश Meta से आ रहे हैं",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "टेम्पलेट बनाने वाले सिस्टम के लिए अलग कुंजी बनाएँ",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Meta को Arauto से जोड़ें, ताकि संदेश पहुँचें",
    ),
    (
        "Send a test message and answer it",
        "एक टेस्ट संदेश भेजें और उसका जवाब दें",
    ),
    (
        "Add a payment method to the account",
        "अकाउंट में भुगतान का तरीका जोड़ें",
    ),
    (
        "Publish the app, so real messages arrive",
        "ऐप को पब्लिश करें, ताकि असली संदेश पहुँचें",
    ),
    ("Choose the name people will see", "वह नाम चुनें जो लोग देखेंगे"),
    (
        "Check that your company is verified by Meta",
        "जाँचें कि आपकी कंपनी Meta से सत्यापित है",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "जाँचें कि सब कुछ तैयार है, और बदलाव की पुष्टि करें",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "फ़ोन पर WhatsApp अकाउंट डिलीट करें",
    ),
    ("Add the number in Meta", "Meta में नंबर जोड़ें"),
    (
        "Register the number for Arauto",
        "Arauto के लिए नंबर रजिस्टर करें",
    ),
    ("A real message both ways", "दोनों दिशाओं में एक असली संदेश"),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "हब में कुछ विफल हो गया। हब का लॉग देखें, फिर दोबारा कोशिश करें।",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "पहले बॉक्स पर निशान लगाएँ। कुछ भी सेव नहीं हुआ।",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto यह Meta के साथ पहले ही जाँच चुका है: निशान उसकी जाँच की जगह नहीं लेता।",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "आपने कहा कि यह हो गया है। Arauto इसे जाँच नहीं सकता।",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "मैसेजिंग अकाउंट इसी बिज़नेस पोर्टफ़ोलियो का है।",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "यह मैसेजिंग अकाउंट किसी दूसरे बिज़नेस पोर्टफ़ोलियो का है: मिशन 1 या 3 जाँचें।",
    ),
    ("Found: the app {name}.", "मिला: ऐप {name}।"),
    (
        "Meta accepted the app secret.",
        "Meta ने ऐप की गुप्त कुंजी स्वीकार कर ली।",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta ने कुंजी स्वीकार कर ली: यह कभी समाप्त नहीं होती और इसमें Arauto की ज़रूरत की दोनों अनुमतियाँ हैं।",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta ने कुंजी स्वीकार कर ली। इसमें business_management की अनुमति भी है, जिसकी Arauto को ज़रूरत नहीं: आप इसे उसके बिना दोबारा बना सकते हैं।",
    ),
    (
        "Found: the Messaging account {name}.",
        "मिला: मैसेजिंग अकाउंट {name}।",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "मिला: {digits} पर खत्म होने वाला नंबर, नाम {name}।",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta ने Arauto का पता सत्यापित कर लिया।",
    ),
    (
        "The app receives the events of this Messaging account.",
        "ऐप को इस मैसेजिंग अकाउंट की इवेंट मिलती हैं।",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto को Meta से हस्ताक्षरित इवेंट मिला: ऐप की गुप्त कुंजी और पता काम कर रहे हैं।",
    ),
    (
        "The display name is set ({status}).",
        "डिस्प्ले नाम सेट है ({status})।",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "डिस्प्ले नाम सेट है और Meta ने उसे अभी मंज़ूर नहीं किया ({status})। आप आगे बढ़ सकते हैं: Meta उसे बाद में जाँचेगा।",
    ),
    ("The business is verified.", "कंपनी सत्यापित है।"),
    ("Paste the {field} first.", "पहले {field} फ़ील्ड पेस्ट करें।"),
    (
        "Checked after the step \"{step}\".",
        "\"{step}\" चरण के बाद जाँचा गया।",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta यह Arauto को नहीं दिखाता। पूरा होने पर निशान लगाएँ।",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto को अभी तक कोई हस्ताक्षरित इवेंट नहीं मिला। Meta की वेबहुक सेटिंग में messages फ़ील्ड के बगल में Test दबाएँ।",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "ID में सिर्फ़ अंक होते हैं। उसे Meta की स्क्रीन से दोबारा कॉपी करें।",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "यह कुंजी जैसा लगता है, ID जैसा नहीं। इसे मिटाएँ और सिर्फ़ {field} फ़ील्ड में पेस्ट करें।",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "यह ID जैसा लगता है, कुंजी जैसा नहीं। इसे {field} फ़ील्ड में पेस्ट करें।",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "यह Meta की एक्सेस कुंजी जैसा नहीं लगता। पूरी कुंजी दोबारा कॉपी करें।",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "यह ऐप की गुप्त कुंजी जैसा नहीं लगता। इसे ऐप की बेसिक सेटिंग से दोबारा कॉपी करें।",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "एक ही ID दो फ़ील्ड में है। हर फ़ील्ड में उसकी अपनी ID जाती है: {field} फ़ील्ड जाँचें।",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta ने ऐप ID और ऐप की गुप्त कुंजी को साथ में अस्वीकार कर दिया। गुप्त कुंजी को ऐप की बेसिक सेटिंग से दोबारा कॉपी करें और ऐप ID जाँचें।",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta ने कुंजी अस्वीकार कर दी: वह रद्द हो गई है, समाप्त हो गई है या पूरी कॉपी नहीं हुई। सिस्टम यूज़र के लिए नई कुंजी बनाएँ और दोबारा पेस्ट करें।",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "यह अस्थायी कुंजी है: यह जल्दी ही काम करना बंद कर देगी। सिस्टम यूज़र की कुंजी बनाएँ और समाप्ति Never पर रखें।",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "यह कुंजी किसी सिस्टम यूज़र की नहीं है। कुंजी सिस्टम यूज़र की स्क्रीन में बनाएँ।",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "यह कुंजी किसी दूसरे ऐप के लिए बनी थी। इसे दोबारा बनाएँ और ऐप ID वाला ऐप चुनें।",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "यह कुंजी संदेश नहीं भेज सकती। whatsapp_business_messaging अनुमति पर निशान लगाएँ और कुंजी दोबारा बनाएँ।",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "यह कुंजी अकाउंट नहीं पढ़ सकती। whatsapp_business_management अनुमति पर निशान लगाएँ और कुंजी दोबारा बनाएँ।",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta कहता है कि इसके लिए कुंजी में कोई अनुमति नहीं है। जाँचें कि सिस्टम यूज़र के पास ऐप और दोनों अकाउंट हैं, फिर कुंजी दोबारा बनाएँ।",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta इस ID को नहीं जानता, या कुंजी इसे देख नहीं सकती: जाँचें कि आपने {field} फ़ील्ड कॉपी किया है।",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "सिस्टम यूज़र के पास WhatsApp अकाउंट की पहुँच नहीं है: बिज़नेस सेटिंग में उसे WhatsApp अकाउंट और मैसेजिंग अकाउंट दोनों दें, फिर दोबारा जाँचें।",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "यह फ़ोन नंबर ID इस मैसेजिंग अकाउंट में नहीं है। फ़ोन नंबर ID उसी API Setup स्क्रीन से कॉपी करें।",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta ने अभी Arauto का पता सत्यापित नहीं किया। पता जाँचें, नया सत्यापन मान बनाएँ (यह {minutes} मिनट चलता है), उसे पेस्ट करें और Meta में Verify and save दबाएँ।",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "ऐप को अभी इस मैसेजिंग अकाउंट की इवेंट नहीं मिल रही हैं। \"ऐप को सब्सक्राइब करें\" दबाएँ।",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta ने डिस्प्ले नाम अस्वीकार कर दिया। WhatsApp Manager में कोई दूसरा नाम चुनें।",
    ),
    (
        "The business is not verified yet ({status}).",
        "कंपनी अभी सत्यापित नहीं है ({status})।",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta अभी नीति के कारण इसे रोक रहा है। Meta की बिज़नेस सेटिंग में अकाउंट के अलर्ट देखें।",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta ने Arauto से इंतज़ार करने को कहा। कुछ मिनट बाद दोबारा कोशिश करें।",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta को जवाब देने में समस्या हुई। कुछ मिनट बाद दोबारा कोशिश करें।",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta ने इसे अस्वीकार कर दिया (कोड {code})।",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto Meta तक नहीं पहुँच सका। सर्वर का इंटरनेट कनेक्शन जाँचें और दोबारा कोशिश करें।",
    ),
    ("Meta found the app.", "Meta को ऐप मिल गया।"),
    (
        "Meta found the Messaging account.",
        "Meta को मैसेजिंग अकाउंट मिल गया।",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta को मैसेजिंग अकाउंट में फ़ोन नंबर मिल गया।",
    ),
    ("The display name is set.", "डिस्प्ले नाम सेट है।"),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "डिस्प्ले नाम सेट है और Meta ने उसे अभी मंज़ूर नहीं किया। आप आगे बढ़ सकते हैं: Meta उसे बाद में जाँचेगा।",
    ),
    (
        "The business is not verified yet.",
        "कंपनी अभी सत्यापित नहीं है।",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta ने इसे अस्वीकार कर दिया। थोड़ी देर बाद दोबारा जाँचें।",
    ),
    (
        "Checked after an earlier mission.",
        "पिछले मिशन के बाद जाँचा गया।",
    ),
    ("Business portfolio ID", "बिज़नेस पोर्टफ़ोलियो ID"),
    ("App ID", "ऐप ID"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "मैसेजिंग अकाउंट ID (पहले WhatsApp Business अकाउंट ID)",
    ),
    ("Phone number ID", "फ़ोन नंबर ID"),
    ("The business portfolio", "बिज़नेस पोर्टफ़ोलियो"),
    ("The app", "ऐप"),
    ("The app secret", "ऐप की गुप्त कुंजी"),
    ("The access key of Arauto", "Arauto की एक्सेस कुंजी"),
    ("The Messaging account", "मैसेजिंग अकाउंट"),
    ("The phone number", "फ़ोन नंबर"),
    ("The separate key for templates", "टेम्पलेट के लिए अलग कुंजी"),
    ("The webhook address", "वेबहुक का पता"),
    (
        "The app receives the account's events",
        "ऐप को अकाउंट की इवेंट मिलती हैं",
    ),
    ("A signed test event", "एक हस्ताक्षरित टेस्ट इवेंट"),
    ("A payment method", "भुगतान का तरीका"),
    ("The display name", "डिस्प्ले नाम"),
    ("The app in Live mode", "Live मोड में ऐप"),
    ("The business verification", "कंपनी का सत्यापन"),
    ("Meta access token", "Meta एक्सेस टोकन"),
    ("App secret", "ऐप की गुप्त कुंजी"),
    ("ID", "ID"),
    ("an earlier mission", "पिछला मिशन"),
    ("Where", "कहाँ"),
    ("(opens Meta in a new tab)", "(Meta को नए टैब में खोलता है)"),
    ("What to copy", "क्या कॉपी करें"),
    ("This screen looks different?", "यह स्क्रीन अलग दिख रही है?"),
    ("What it is", "यह क्या है"),
    ("What it looks like", "यह कैसा दिखता है"),
    ("Meta's page", "Meta का पेज"),
    ("Read it at Meta", "Meta पर पढ़ें"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta समय-समय पर अपनी स्क्रीन बदलता रहता है। मान हर जगह एक ही है: उसे पेस्ट करें और जाँचें बता देगा कि वह सही है या नहीं।",
    ),
    ("Screens checked on", "स्क्रीन जाँची गईं"),
    ("Meta's page for this step", "इस चरण के लिए Meta का पेज"),
    ("on Meta:", "Meta पर:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} सेट किया गया {set} · Meta ने स्वीकार किया {ok}",
    ),
    ("{label} set {set}", "{label} सेट किया गया {set}"),
    ("Replace", "बदलें"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto इसे दोबारा कभी नहीं दिखाता, आपको भी नहीं।",
    ),
    ("Save and check", "सेव करें और जाँचें"),
    ("Paste it only here.", "इसे सिर्फ़ यहीं पेस्ट करें।"),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "इसे चैट या ईमेल में न भेजें। Arauto इसे सील करके रखता है और दोबारा कभी नहीं दिखाता।",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "सेव हो गया। मिशन 4 के बाद कुंजी के साथ जाँचा गया।",
    ),
    ("Paste them in Arauto", "इन्हें Arauto में पेस्ट करें"),
    ("Paste it in Arauto", "इसे Arauto में पेस्ट करें"),
    ("Check with Meta", "Meta से जाँचें"),
    ("You need", "आपको चाहिए"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Meta (Facebook) पर आपकी कंपनी के बिज़नेस पोर्टफ़ोलियो की एडमिन पहुँच।",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "एक कंप्यूटर: Meta की स्क्रीन उस पर आसान होती हैं।",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "आपका अपना फ़ोन, टेस्ट संदेश के लिए (मिशन 8)।",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "आप किसी भी मिशन पर रुक सकते हैं। Arauto आपका किया हुआ रखता है, और आप या कोई दूसरा एडमिन पहले अधूरे मिशन से आगे बढ़ सकता है।",
    ),
    ("Only digits, about 15 of them.", "सिर्फ़ अंक, लगभग 15।"),
    ("Open Business info", "कंपनी की जानकारी खोलें"),
    (
        "Sign in with the account that is admin of the company.",
        "उस अकाउंट से साइन इन करें जो कंपनी का एडमिन है।",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "बाईं ओर के मेनू में: {a} → {b}।",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Meta पर फ़ील्ड"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "स्क्रीन पर कहाँ है"),
    (
        "Under the company name, at the top of the page.",
        "कंपनी के नाम के नीचे, पेज के ऊपर।",
    ),
    ("Looks like", "यह कैसा दिखता है"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "वह नंबर जो Meta आपकी कंपनी के अकाउंट को देता है। आपका ऐप और आपके WhatsApp नंबर उसी के हैं।",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "सिर्फ़ अंक। \"Business portfolio ID\" शब्दों के साथ दिखता है।",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "नया ऐप बनाएँ, चाहे आपकी कंपनी के पास पहले से एक हो। एक ऐप अपनी WhatsApp इवेंट सिर्फ़ एक पते पर भेजता है: किसी दूसरे सिस्टम के ऐप को Arauto की ओर मोड़ने से वह सिस्टम कट जाएगा।",
    ),
    ("Open Create app", "ऐप बनाएँ खोलें"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}: {b} चुनें। {c}।"),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: अपनी कंपनी का पोर्टफ़ोलियो चुनें (मिशन 1 वाला)। {b}।",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: Meta कंपनी का सत्यापन और App Review की सूची दिखाता है। अपना नंबर इस्तेमाल करने के लिए आपको App Review भेजने की ज़रूरत नहीं। {b}।",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}।"),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, ऊपर का पहला फ़ील्ड।",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "आपके अभी बनाए ऐप का नंबर। Arauto इसी ऐप के नाम पर Meta से बात करता है।",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "सिर्फ़ अंक। My Apps में ऐप के कार्ड पर भी \"App ID\" के रूप में दिखता है।",
    ),
    ("Open the app's API Setup", "ऐप का API Setup खोलें"),
    ("In the app: {a} → {b} → {c}.", "ऐप में: {a} → {b} → {c}।"),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "अगर Meta अकाउंट माँगे, तो {a} में अपनी कंपनी का अकाउंट चुनें।",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "{a} को अभी छोड़ दें: वह कुंजी एक दिन चलती है। सही कुंजी मिशन 4 में आती है।",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "Meta पर पहला मान"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "(पहले WhatsApp Business अकाउंट ID)",
    ),
    ("2nd value on Meta", "Meta पर दूसरा मान"),
    (
        "{a}, under the test number in {b}",
        "{a}, {b} में टेस्ट नंबर के नीचे",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "दोनों में सिर्फ़ अंक हैं। ये अलग-अलग नंबर हैं: इन्हें आपस में न बदलें।",
    ),
    ("Messaging account ID", "मैसेजिंग अकाउंट ID"),
    ("Test number's phone number ID", "टेस्ट नंबर की फ़ोन नंबर ID"),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "वह अकाउंट जिसमें आपके WhatsApp नंबर रहते हैं, और वह टेस्ट नंबर जो Meta हर नए ऐप को मुफ़्त देता है।",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "दो अलग-अलग नंबर, सिर्फ़ अंक, दोनों API Setup पेज पर।",
    ),
    ("Open System users", "सिस्टम यूज़र खोलें"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: उसका नाम {name} रखें, भूमिका {d}।",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "उसे चुनें → {a}: मिशन 2 का ऐप {b} के साथ; फिर दोनों अकाउंट, हर एक {c} के साथ: एक {d} में और एक {e} में।",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: ऐप चुनें; समाप्ति Never; {send} और {manage} पर निशान लगाएँ। {a}।",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Meta पर मान"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "वह कुंजी जो Meta Generate token के तुरंत बाद विंडो में सिर्फ़ एक बार दिखाता है।",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "अक्षरों और अंकों का लंबा टेक्स्ट, सैकड़ों वर्ण।",
    ),
    ("the key from Generate token", "Generate token से मिली कुंजी"),
    ("Mission {n}:", "मिशन {n}:"),
    ("Check again", "दोबारा जाँचें"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "\"सिस्टम यूज़र\" की स्थायी कुंजी: आपकी कंपनी का एक यूज़र जो इंसान नहीं, एक प्रोग्राम है।",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "एक लंबा टेक्स्ट। API Setup पेज की कुंजी अलग और अस्थायी होती है।",
    ),
    ("Open the app's Basic settings", "ऐप की बेसिक सेटिंग खोलें"),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}। Meta आपका Facebook पासवर्ड माँगता है।",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "App ID के बगल में, Basic के ऊपर।",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 अक्षर और अंक (0–9, a–f)।",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta Arauto को भेजे हर संदेश पर इस गुप्त कुंजी से हस्ताक्षर करता है। Arauto उन सबको ठुकरा देता है जिन पर यह हस्ताक्षर नहीं होता।",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 वर्ण, Show दबाने तक छिपे रहते हैं।",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: दूसरा सिस्टम यूज़र, दूसरे नाम के साथ।",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "वह कुंजी उस सिस्टम की टीम को उसी तरीके से दें जैसा वे कहें। उसे कभी Arauto में पेस्ट न करें।",
    ),
    ("When it is done", "पूरा होने पर"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto यह कुंजी नहीं देख सकता: वह सिर्फ़ आपका निशान रखता है।",
    ),
    ("Copy", "कॉपी करें"),
    ("Open the app's Configuration", "ऐप का Configuration खोलें"),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}।"),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "नीचे के दोनों मान {a} और {b} में पेस्ट करें, फिर {c}।",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "दिखने वाली सूची में {field} को सब्सक्राइब करें, फिर उसकी पंक्ति में {a} दबाएँ।",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "Meta में कॉपी करें"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "हब के पास अभी Meta के लिए कोई पता नहीं है। जिसने Arauto इंस्टॉल किया है, वह हब के सर्वर पर ARAUTO_LISTEN_WEBHOOK और ARAUTO_WEBHOOK_URL सेट करे।",
    ),
    (
        "The verify value works for {left} more, once.",
        "सत्यापन मान {left} और चलेगा, सिर्फ़ एक बार।",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "एक सत्यापन मान बना है और सिर्फ़ एक बार दिखता है। अगर आपने उसे Meta में पेस्ट नहीं किया, तो दूसरा बनाएँ।",
    ),
    ("Make a verify value", "सत्यापन मान बनाएँ"),
    (
        "Waiting for Meta to check the address…",
        "Meta के पता जाँचने की प्रतीक्षा…",
    ),
    (
        "The app does not receive the account's events yet.",
        "ऐप को अभी अकाउंट की इवेंट नहीं मिल रही हैं।",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Meta के टेस्ट इवेंट की प्रतीक्षा (ऊपर चरण 3)।",
    ),
    ("Subscribe the app", "ऐप को सब्सक्राइब करें"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "वेबहुक वह पता है जहाँ Meta लोगों के आपके नंबर पर भेजे संदेश और Arauto के भेजे संदेशों की डिलीवरी की खबरें पहुँचाता है।",
    ),
    (
        "An https address of your hub, and the field messages.",
        "आपके हब का https पता, और messages फ़ील्ड।",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta बातचीत शुरू करने वाले संदेशों के पैसे लेता है। भुगतान के तरीके के बिना Meta उन्हें ठुकरा देता है।",
    ),
    (
        "Open the accounts in Business settings",
        "बिज़नेस सेटिंग में अकाउंट खोलें",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → मिशन 3 का अकाउंट।",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "दाईं ओर के पैनल में: {a} → {b}।",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    ("I added a payment method", "मैंने भुगतान का तरीका जोड़ दिया"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto इसे Meta से नहीं पढ़ सकता: वह सिर्फ़ आपका निशान रखता है।",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "भुगतान का तरीका मैसेजिंग अकाउंट का होता है, आपके विज्ञापनों का नहीं।",
    ),
    (
        "A card or another method, in the account's panel.",
        "कार्ड या कोई और तरीका, अकाउंट के पैनल में।",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "जब तक ऐप डेवलपमेंट में है, Meta का टेस्ट काम करता है, लेकिन कुछ असली संदेश Arauto तक नहीं पहुँचते। अपना ऐप पब्लिश करने के लिए Meta की समीक्षा नहीं चाहिए।",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: {c} (आपकी कंपनी का प्राइवेसी पेज) और {d} भरें। {e}।",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "पूरा तब होता है जब {a} ऐप को {b} के साथ दिखाए।",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "ऐप पब्लिश हो गया है (Mode: Live)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto इसे Meta से नहीं पढ़ सकता। आख़िरी मिशन में पहला असली संदेश इसे साबित करता है।",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "डेवलपमेंट में ऐप सिर्फ़ उसे बनाने वालों के लिए होता है; पब्लिश होने पर वह असली लोगों को सेवा देता है।",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "My Apps में ऐप के कार्ड पर: \"Mode: Live\"।",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "कैंपेन का नंबर जोड़ते समय (मिशन 16) आप डिस्प्ले नाम लिखते हैं। उसे अभी चुनें, Meta के नियमों के अनुसार, ताकि Meta उसे स्वीकार करे।",
    ),
    ("Open Meta's name rules", "Meta के नाम के नियम खोलें"),
    (
        "The name must be your company's, or clearly tied to it.",
        "नाम आपकी कंपनी का होना चाहिए, या साफ़ तौर पर उससे जुड़ा हो।",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "बाद में बदलने के लिए: {a} → {b} → नंबर → {c} → {d} → {e}।",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "मैंने नाम चुन लिया"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto मिशन 16 के बाद Meta से नाम और समीक्षा पढ़ता है।",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "लोगों के फ़ोन पर चैट के ऊपर दिखने वाला नाम।",
    ),
    ("Your company's name.", "आपकी कंपनी का नाम।"),
    ("What Meta says", "Meta क्या कहता है"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "सत्यापित न होने पर भी आप आगे बढ़ सकते हैं: सत्यापित होने तक Meta आपको रोज़ 250 लोगों को लिखने देता है।",
    ),
    (
        "Open Authorizations and verifications",
        "Authorizations and verifications खोलें",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Meta के चरणों का पालन करें। Meta समीक्षा करता है; Arauto नतीजा पढ़ता है।",
    ),
    ("I sent it for verification", "मैंने इसे सत्यापन के लिए भेज दिया"),
    (
        "Arauto reads Meta's answer when you check again.",
        "जब आप दोबारा जाँचते हैं, Arauto Meta का जवाब पढ़ता है।",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "Meta की जाँच कि आपकी कंपनी मौजूद है। इससे बढ़ता है कि आप रोज़ कितने लोगों को लिख सकते हैं।",
    ),
    (
        "A status: verified, in review or not verified.",
        "एक स्थिति: सत्यापित, समीक्षा में, या सत्यापित नहीं।",
    ),
    ("Stages", "चरण"),
    ("Missions", "मिशन"),
    (
        "Mission {n}: {goal} · {state}",
        "मिशन {n}: {goal} · {state}",
    ),
    ("done", "हो गया"),
    ("current", "मौजूदा"),
    ("left", "बाकी"),
    ("Mission {n} of {all}", "{all} में से मिशन {n}"),
    ("{done} done · {left} left", "{done} हो गए · {left} बाकी"),
    ("Stop here", "यहीं रुकें"),
    ("Start", "शुरू करें"),
    ("See the list", "सूची देखें"),
    ("Next mission", "अगला मिशन"),
    (
        "The next mission opens when this one is done.",
        "यह मिशन पूरा होने पर अगला मिशन खुलेगा।",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "WhatsApp कनेक्ट करें (आधिकारिक · Meta)",
    ),
    (
        "Close: your progress is kept",
        "बंद करें: आपकी प्रगति सुरक्षित रहती है",
    ),
    ("Mission {n}", "मिशन {n}"),
    ("not set", "सेट नहीं"),
    ("Meta test number", "Meta का टेस्ट नंबर"),
    ("official · Meta", "आधिकारिक · Meta"),
    ("Setting up", "सेटअप हो रहा है"),
    ("Continue setup", "सेटअप जारी रखें"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta ने नहीं बताया कि यह एक्सेस टोकन कब समाप्त होगा: एक स्थायी टोकन बनाएँ (मिशन 4)।",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "ऐप को इस मैसेजिंग अकाउंट की इवेंट मिलती हैं। कोई दूसरा ऐप भी उन्हें पाता है: जाँचें कि Arauto का ऐप सिर्फ़ उसी का है और मिशन 2 में बना है।",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "ऐप को अभी इस मैसेजिंग अकाउंट की इवेंट नहीं मिल रही हैं, जबकि कोई दूसरा ऐप पा रहा है। जाँचें कि Arauto का ऐप सिर्फ़ उसी का है और मिशन 2 में बना है, फिर \"ऐप को सब्सक्राइब करें\" दबाएँ।",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "ऐप को मैसेजिंग अकाउंट पर सब्सक्राइब करें?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto Meta से कहता है कि इस मैसेजिंग अकाउंट की इवेंट मिशन 2 के ऐप को भेजे। इससे Meta में एक सेटिंग बदलती है; दूसरे ऐप को छुआ नहीं जाता।",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "कोई दूसरा ऐप पहले से इस मैसेजिंग अकाउंट की इवेंट पा रहा है। अगर वह किसी दूसरे सिस्टम का है, तो उसे रहने दें: वह उन्हें पाता रहेगा। Arauto को अपना ही ऐप इस्तेमाल करना चाहिए, वह वाला कभी नहीं।",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "मैं पुष्टि करता/करती हूँ: मिशन 2 के ऐप को इस मैसेजिंग अकाउंट पर सब्सक्राइब करें",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "पुष्टि के लिए बॉक्स पर निशान लगाएँ। Meta में कुछ नहीं बदला।",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "सिर्फ़ वही ऐप इस्तेमाल करें जो मिशन 2 में Arauto के लिए बनाया गया था। एक ऐप अपनी WhatsApp इवेंट सिर्फ़ एक पते पर भेजता है: किसी दूसरे सिस्टम के ऐप को Arauto की ओर मोड़ने से वह सिस्टम कट जाएगा।",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "आपका जवाब Arauto में पहुँच गया: Meta इस नंबर के संदेश हब तक पहुँचाता है।",
    ),
    ("A test message answered", "एक टेस्ट संदेश का जवाब मिला"),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Meta का टेस्ट नंबर सिर्फ़ अपनी टेस्ट सूची के फ़ोन पर लिखता है। API Setup में To के अंदर अपना फ़ोन जोड़ें, फिर दोबारा भेजें।",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: अपना फ़ोन जोड़ें। WhatsApp उस पर एक कोड भेजता है; कोड वहीं टाइप करें।",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "यहाँ वापस आएँ।"),
    ("Send from Arauto", "Arauto से भेजें"),
    (
        "Your phone (the one on Meta's test list)",
        "आपका फ़ोन (जो Meta की टेस्ट सूची में है)",
    ),
    ("Send test message", "टेस्ट संदेश भेजें"),
    (
        "Meta took the test message from its test number.",
        "Meta ने अपने टेस्ट नंबर से टेस्ट संदेश ले लिया।",
    ),
    (
        "Now answer it on your phone with any word.",
        "अब अपने फ़ोन पर किसी भी शब्द से इसका जवाब दें।",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "सब कुछ चल रहा है, इसका सबूत: Arauto भेजता है, Meta पहुँचाता है, आपका जवाब लौटता है।",
    ),
    (
        "A short message from Meta's test number.",
        "Meta के टेस्ट नंबर से एक छोटा संदेश।",
    ),
    ("Approved", "मंज़ूर"),
    (
        "Approved, but this version cannot send it",
        "मंज़ूर, लेकिन यह संस्करण इसे भेज नहीं सकता",
    ),
    ("Meta is reviewing", "Meta जाँच रहा है"),
    ("Rejected", "अस्वीकृत"),
    ("Paused", "रुका हुआ"),
    ("Disabled", "बंद"),
    (
        "Templates Meta has for this account",
        "इस अकाउंट के लिए Meta के पास मौजूद टेम्पलेट",
    ),
    ("Category", "श्रेणी"),
    (
        "The list was read from Meta {when}.",
        "सूची Meta से {when} पढ़ी गई थी।",
    ),
    ("Refresh from Meta", "Meta से ताज़ा करें"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta ने {name} अस्वीकार कर दिया। टेम्पलेट सिस्टम को इसे बदलकर दोबारा भेजना होगा।",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "अभी कोई मंज़ूर टेम्पलेट नहीं है। जब Meta एक मंज़ूर करेगा, अगला मिशन खुलेगा।",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "एक तय संदेश जिसे Meta पहले से मंज़ूर करता है। बातचीत सिर्फ़ टेम्पलेट से शुरू हो सकती है।",
    ),
    (
        "A name, a language and a state.",
        "एक नाम, एक भाषा और एक स्थिति।",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "कुंजियाँ और ऐप की गुप्त कुंजी Meta ने स्वीकार कर लीं (मिशन 4 और 5)।",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "वेबहुक जुड़ा और जाँचा गया (मिशन 7)।",
    ),
    (
        "Test message sent and answered (mission 8).",
        "टेस्ट संदेश भेजा गया और उसका जवाब मिला (मिशन 8)।",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "भुगतान का तरीका: आपने कहा कि यह हो गया (मिशन 9)।",
    ),
    (
        "App published: you said it is done (mission 10).",
        "ऐप पब्लिश हो गया: आपने कहा कि यह हो गया (मिशन 10)।",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "हरा: Arauto ने इसे Meta पर देखा। घेरा: आपने कहा कि यह हो गया। एम्बर: एक सूचना, यह आपको रोकती नहीं।",
    ),
    (
        "Move {alias} to the official API?",
        "{alias} को आधिकारिक API पर ले जाएँ?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "नंबर {alias} WhatsApp ऐप और WAHA से हट जाता है:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "आप फ़ोन पर उसका WhatsApp अकाउंट डिलीट करते हैं। फ़ोन और WAHA में उसका इतिहास खो जाता है।",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA उसे चलाना बंद कर देता है। पहुँच वाले Hermes अंत तक कुछ न भेजें।",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "बना रहता है: उपनाम, पहुँच, हर संपर्क का Hermes सेशन। नहीं रहता: ग्रुप।",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "इस नंबर से भेजने वाले Hermes रुक गए हैं, और कोई बातचीत के बीच में नहीं है",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "पुष्टि के लिए बॉक्स पर निशान लगाएँ। कुछ नहीं बदला।",
    ),
    ("Type the alias to confirm:", "पुष्टि के लिए उपनाम टाइप करें:"),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "टाइप किया गया उपनाम इस नंबर का उपनाम नहीं है। कुछ नहीं बदला।",
    ),
    ("Move the number", "नंबर बदलें"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "जिस नंबर को ले जाना है उसे चुनें। वह WhatsApp ऐप और WAHA से हटकर Meta पर आता है। उसका उपनाम, उसकी पहुँच और हर संपर्क का Hermes सेशन बने रहते हैं।",
    ),
    ("Numbers of WAHA", "WAHA के नंबर"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "ले जाने के लिए WAHA का कोई नंबर नहीं है। पहले WhatsApp कनेक्ट करें (WAHA) से एक जोड़ें और पेयर करें।",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "नंबर {alias} WhatsApp ऐप और WAHA से हटकर Meta पर आता है। इससे पहले:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} इस हब का WAHA नंबर नहीं है।",
    ),
    ("Start the move", "बदलाव शुरू करें"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "एक नंबर WhatsApp ऐप पर हो सकता है या Meta के प्लेटफ़ॉर्म पर, दोनों पर नहीं।",
    ),
    ("The list above, all green.", "ऊपर की सूची, पूरी हरी।"),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "{alias} के फ़ोन पर। फ़ोन पर उसकी चैट का इतिहास खो जाता है। मिशन 17 तक नंबर पर भेजे गए संदेश Meta पर इंतज़ार करते हैं।",
    ),
    ("On the phone", "फ़ोन पर"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "WhatsApp (या WhatsApp Business) खोलें।",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    ("Type the number and confirm.", "नंबर टाइप करें और पुष्टि करें।"),
    ("Then", "फिर"),
    (
        "I deleted the WhatsApp account",
        "मैंने WhatsApp अकाउंट डिलीट कर दिया",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto फ़ोन नहीं देख सकता: वह सिर्फ़ आपका निशान रखता है।",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "नंबर के खाली होने में Meta को कुछ मिनट लगते हैं। इंतज़ार करें:",
    ),
    ("Time left: {left}", "बचा समय: {left}"),
    ("The number should be free now.", "नंबर अब खाली होना चाहिए।"),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta ऐसे नंबर को ठुकरा देता है जो अब भी किसी WhatsApp ऐप पर है।",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "WhatsApp के अपने मेनू, फ़ोन पर। ये फ़ोन और संस्करण के हिसाब से अलग हो सकते हैं।",
    ),
    ("Send code by SMS", "कोड SMS से भेजें"),
    ("Send code by call", "कोड कॉल से भेजें"),
    ("Code Meta sent to the phone", "वह कोड जो Meta ने फ़ोन पर भेजा"),
    ("Verify", "सत्यापित करें"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "WhatsApp Manager में Phone numbers खोलें",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}।"),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "मिशन 11 का डिस्प्ले नाम टाइप करें, फिर नंबर। Meta फ़ोन पर SMS या कॉल से कोड भेजता है: उसे वहीं टाइप करें।",
    ),
    (
        "Open the new number and copy its {a}.",
        "नया नंबर खोलें और उसकी {a} कॉपी करें।",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "{alias} का नंबर मिल गया: उसका कोड सत्यापित है।",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta ने डिस्प्ले नाम अभी सत्यापित नहीं किया; आप आगे बढ़ सकते हैं।",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "{alias} जैसा ही फ़ोन। इसके बाद Arauto इसे रजिस्टर करता है।",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta ने डिस्प्ले नाम अस्वीकार कर दिया (DECLINED)। उसे बदलें (मिशन 11), फिर दोबारा जाँचें।",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Meta जो नंबर दिखा रहा है वह {alias} के नंबर से अलग है।",
    ),
    ("This id", "यह ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "सही नंबर की ID कॉपी करें, या Meta में सही नंबर जोड़ें।",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta ने अभी यह सत्यापित नहीं किया कि यह नंबर आपका है।",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta ने कोड फ़ोन पर भेज दिया। उसे नीचे टाइप करें।",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta ने कोड अस्वीकार कर दिया (कोड {code})। उसे जाँचें, या दूसरा माँगें।",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "Meta के अंदर आपके फ़ोन का नंबर। यह फ़ोन से अलग है।",
    ),
    ("Digits only, about 15.", "सिर्फ़ अंक, लगभग 15।"),
    ("Registered", "रजिस्टर हो गया"),
    (
        "Registered on Meta's platform.",
        "Meta के प्लेटफ़ॉर्म पर रजिस्टर हो गया।",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} अब आधिकारिक है: वही उपनाम और वही पहुँच।",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "{alias} का WAHA सेशन रोक दिया गया। उसका इतिहास WAHA में रहता है।",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "{alias} का WAHA सेशन लॉग आउट करके हटा दिया गया।",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA ने जवाब नहीं दिया। हब चलाने वाले से कहें कि {alias} का WAHA सेशन हाथ से रोक दें।",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "जब Meta बाद में डिस्प्ले नाम मंज़ूर करे, तो उसी PIN से दोबारा रजिस्टर करें, ताकि लोग नाम देख सकें। PIN को Arauto के बाहर रखें: Arauto उसे नहीं रखता।",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta ने रजिस्ट्रेशन अस्वीकार कर दिया (कोड {code})। कुछ नहीं बदला गया।",
    ),
    ("The way back", "वापसी का रास्ता"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} अब भी WAHA पर है, जैसा था। उसका उपनाम और पहुँच पहले जैसी हैं।",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "फ़ोन पर WhatsApp दोबारा इंस्टॉल करें और नंबर सत्यापित करें।",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "WhatsApps में, {alias} की पंक्ति पर: कार्रवाइयाँ → फिर से पेयर करें।",
    ),
    ("Two-step PIN", "दो-चरणीय PIN"),
    ("PIN (6 digits)", "PIN (6 अंक)"),
    ("Register the number", "नंबर रजिस्टर करें"),
    (
        "Also delete the WAHA session of this number with its history",
        "इस नंबर का WAHA सेशन भी उसके इतिहास सहित हटाएँ",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "निशान न लगाएँ तो WAHA सिर्फ़ सेशन रोकता है और उसका इतिहास रखता है।",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "अगर नंबर में पहले से दो-चरणीय PIN है, तो वही टाइप करें। अगर नहीं, तो 6 अंक चुनें: वही उसका PIN बन जाएँगे। उन्हें Arauto के बाहर रखें: दोबारा रजिस्टर करने के लिए Meta उन्हें माँगता है। Arauto उन्हें नहीं रखता।",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "रजिस्टर करने से नंबर Meta के प्लेटफ़ॉर्म पर Arauto के लिए चालू हो जाता है।",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "यह Arauto करता है; Meta में इसके लिए कोई बटन नहीं है।",
    ),
    ("{alias} is official", "{alias} आधिकारिक है"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "आपका संदेश पहुँचा और Arauto का जवाब आप तक आया। पहुँच वाले Hermes इसे पहले की तरह इस्तेमाल करते हैं।",
    ),
    ("1. From your phone", "1. आपके फ़ोन से"),
    (
        "Write any word to {alias} on WhatsApp.",
        "WhatsApp पर {alias} को कोई भी शब्द लिखें।",
    ),
    (
        "Your message arrived, signed by Meta.",
        "आपका संदेश पहुँच गया, Meta के हस्ताक्षर के साथ।",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "अभी कुछ नहीं पहुँचा। जाँचें कि ऐप पब्लिश है (मिशन 10), फिर दोबारा लिखें।",
    ),
    ("Waiting for your message…", "आपके संदेश की प्रतीक्षा…"),
    ("2. Arauto answers", "2. Arauto जवाब देता है"),
    ("Send an answer", "जवाब भेजें"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "यह फ़ोन नंबर नहीं है। इसे देश के कोड के साथ टाइप करें, + के बाद सिर्फ़ अंक।",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "PIN में 6 अंक होते हैं। कुछ नहीं भेजा गया।",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "कोड में 6 अंक होते हैं। कुछ नहीं भेजा गया।",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "यह इस हब का WAHA नंबर नहीं है। कुछ नहीं बदला।",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "यह फ़ोन नंबर ID इस हब के किसी दूसरे नंबर की है। कुछ नहीं बदला।",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "उस संदेश की चैट अब हब में नहीं है। कुछ नहीं भेजा गया।",
    ),
    ("Restricted number", "प्रतिबंधित नंबर"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta ने किसी आधिकारिक नंबर या उसके अकाउंट पर प्रतिबंध लगा दिया: जब तक Meta हटाए, वह भेज नहीं सकता। Meta की Business settings में अकाउंट के अलर्ट देखें।",
    ),
    ("Meta keys", "Meta की कुंजियाँ"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta ने आधिकारिक इंजन की कुंजियाँ अस्वीकार कर दीं। उन्हें आधिकारिक इंजन की सेटअप गाइड के मिशन 4 और 5 में बदलें।",
    ),
    ("Payment", "भुगतान"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta ने अकाउंट की भुगतान समस्या के कारण एक भेजना अस्वीकार कर दिया। आधिकारिक इंजन की सेटअप गाइड के मिशन 9 में भुगतान का तरीका जाँचें।",
    ),
    ("Not registered", "रजिस्टर नहीं"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta कहता है कि एक आधिकारिक नंबर Cloud API पर रजिस्टर नहीं है। उसे दोबारा रजिस्टर करें: Arauto एक बार फिर PIN माँगता है।",
    ),
    ("Restricted", "प्रतिबंधित"),
    ("Keys refused", "कुंजियाँ अस्वीकृत"),
    ("Payment problem", "भुगतान की समस्या"),
    ("Quality high", "गुणवत्ता ऊँची"),
    ("Quality medium", "गुणवत्ता मध्यम"),
    ("Quality low", "गुणवत्ता कम"),
    ("Quality not rated", "गुणवत्ता का आकलन नहीं"),
    ("limit 250 people a day, shared", "सीमा रोज़ 250 लोग, साझा"),
    (
        "limit 2,000 people a day, shared",
        "सीमा रोज़ 2,000 लोग, साझा",
    ),
    (
        "limit 10,000 people a day, shared",
        "सीमा रोज़ 10,000 लोग, साझा",
    ),
    (
        "limit 100,000 people a day, shared",
        "सीमा रोज़ 1,00,000 लोग, साझा",
    ),
    ("no limit on people a day", "रोज़ लोगों की कोई सीमा नहीं"),
    ("name approved", "नाम मंज़ूर"),
    ("name declined", "नाम अस्वीकृत"),
    ("name in review", "नाम समीक्षा में"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "वही उपनाम और पहुँच; नंबर फ़ोन ऐप और WAHA से हट जाता है। आधिकारिक गाइड को उसके आख़िरी चरण पर खोलता है।",
    ),
    ("Move to the official API", "आधिकारिक API पर ले जाएँ"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp ने {alias} पर प्रतिबंध लगा दिया: वह अभी भेज नहीं सकता।",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta ने {alias} की कुंजियाँ अस्वीकार कर दीं। उन्हें बदलें।",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta ने अकाउंट की भुगतान समस्या के कारण {alias} से एक भेजना अस्वीकार कर दिया। भुगतान का तरीका जाँचें (मिशन 9)।",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} Cloud API पर रजिस्टर नहीं है। उसे दोबारा रजिस्टर करें: Arauto एक बार फिर PIN माँगता है।",
    ),
    ("High", "ऊँची"),
    ("Medium", "मध्यम"),
    ("Low", "कम"),
    ("Unknown", "अज्ञात"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "रोज़ 250 लोग, इस बिज़नेस पोर्टफ़ोलियो के सभी नंबरों में साझा",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "रोज़ 2,000 लोग, इस बिज़नेस पोर्टफ़ोलियो के सभी नंबरों में साझा",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "रोज़ 10,000 लोग, इस बिज़नेस पोर्टफ़ोलियो के सभी नंबरों में साझा",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "रोज़ 1,00,000 लोग, इस बिज़नेस पोर्टफ़ोलियो के सभी नंबरों में साझा",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "रोज़ लोगों की कोई सीमा नहीं, इस बिज़नेस पोर्टफ़ोलियो के सभी नंबरों में साझा",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta ने इस नंबर की कुंजियाँ अस्वीकार कर दीं। नीचे कुंजियाँ बदलें इस्तेमाल करें।",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta कहता है कि यह नंबर Cloud API पर रजिस्टर नहीं है। नीचे फिर से रजिस्टर करें इस्तेमाल करें।",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta ने अकाउंट की भुगतान समस्या के कारण एक भेजना अस्वीकार कर दिया। भुगतान का तरीका जाँचें (सेटअप गाइड का मिशन 9)।",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp ने इस नंबर पर प्रतिबंध लगा दिया: वह अभी भेज नहीं सकता। Meta की Business settings में अकाउंट के अलर्ट देखें।",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta ने रजिस्ट्रेशन अस्वीकार कर दिया (कोड {code})। नंबर जैसा था वैसा ही रहता है।",
    ),
    (
        "Registered again. The number answers as before.",
        "दोबारा रजिस्टर हो गया। नंबर पहले की तरह जवाब देता है।",
    ),
    (
        "The templates were read from Meta.",
        "टेम्पलेट Meta से पढ़ लिए गए।",
    ),
    ("Quality", "गुणवत्ता"),
    ("Messaging limit", "संदेश सीमा"),
    ("Not read from Meta yet", "अभी Meta से पढ़ा नहीं गया"),
    ("Display name", "डिस्प्ले नाम"),
    ("Declined", "अस्वीकृत"),
    ("In review", "समीक्षा में"),
    ("Templates", "टेम्पलेट"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "अभी कोई टेम्पलेट नहीं है। सूची पढ़ने के लिए Meta से ताज़ा करें दबाएँ।",
    ),
    ("Header", "हेडर"),
    ("Values", "मान"),
    ("text", "टेक्स्ट"),
    ("image", "इमेज"),
    ("not supported", "समर्थित नहीं"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "टेम्पलेट Meta के टूल में बनते हैं। सिर्फ़ मंज़ूर वाले भेजे जा सकते हैं।",
    ),
    ("Replace keys", "कुंजियाँ बदलें"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "खाली फ़ील्ड के साथ मिशन 4 खोलता है। मिशन 5 ऐप की गुप्त कुंजी के लिए यही करता है।",
    ),
    ("Setup guide", "सेटअप गाइड"),
    ("Register again", "फिर से रजिस्टर करें"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "नया डिस्प्ले नाम मंज़ूर होने के बाद Meta यह माँगता है: PIN दोबारा टाइप करें, वही जो पहले था। Arauto उसे नहीं रखता।",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "WhatsApp की ये कमांड चैट बदलाव के साथ खत्म हो जाती हैं, और Arauto इन्हें सुरक्षित रखना बंद कर देता है:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: उसका अपना WhatsApp इसी नंबर पर चलता है। उसे कौन आदेश देता है, इसका रिकॉर्ड हटा दिया जाता है; इसके बाद वह दूसरे Hermes से नोट्स के ज़रिए आदेश लेता है।",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: यह नंबर उसे WhatsApp पर आदेश देता है। यह नंबर उसके रिकॉर्ड से हट जाता है।",
    ),
    ("Template", "टेम्पलेट"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta ने {alias} को जो गुणवत्ता दी है वह घटकर कम हो गई। Meta इस पर प्रतिबंध लगा सकता है: ऐसे संदेश कम भेजें जिनकी लोग उम्मीद नहीं करते।",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Meta ने एक आधिकारिक नंबर को जो गुणवत्ता दी है वह घटकर कम हो गई। Meta इस पर प्रतिबंध लगा सकता है: ऐसे संदेश कम भेजें जिनकी लोग उम्मीद नहीं करते।",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "Meta ने {alias} को जो गुणवत्ता दी है वह घटकर मध्यम हो गई। ऐसे संदेश कम भेजें जिनकी लोग उम्मीद नहीं करते।",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "Meta ने एक आधिकारिक नंबर को जो गुणवत्ता दी है वह घटकर मध्यम हो गई। ऐसे संदेश कम भेजें जिनकी लोग उम्मीद नहीं करते।",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta ने टेम्पलेट {template} को रोक दिया: जब तक Meta रोक नहीं हटाता, इसे भेजा नहीं जा सकता। इसे आधिकारिक नंबर की कार्रवाइयाँ में देखें।",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta ने टेम्पलेट {template} को बंद कर दिया: इसे अब भेजा नहीं जा सकता। इसे आधिकारिक नंबर की कार्रवाइयाँ में देखें।",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta ने आधिकारिक नंबरों के एक टेम्पलेट को रोक दिया या बंद कर दिया। इसे आधिकारिक नंबर की कार्रवाइयाँ में देखें।",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "नंबर {alias} ({phone}) WhatsApp ऐप और WAHA से हटकर Meta पर आता है। इससे पहले:",
    ),
    ("Keys", "कुंजियाँ"),
    (
        "Set {set} · Meta accepted them {ok}",
        "{set} को सेट की गईं · Meta ने {ok} को स्वीकार किया",
    ),
    ("Set {set}", "{set} को सेट की गईं"),
    ("Not set", "सेट नहीं"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta ने {alias} की कुंजियाँ अस्वीकार कर दीं। उन्हें उसकी कार्रवाइयाँ में, कुंजियाँ बदलें से बदलें।",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta कहता है कि {alias} Cloud API पर रजिस्टर नहीं है। उसे उसकी कार्रवाइयाँ में, फिर से रजिस्टर करें से दोबारा रजिस्टर करें।",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta ने अकाउंट की भुगतान समस्या के कारण {alias} से एक भेजना अस्वीकार कर दिया। सेटअप गाइड के मिशन 9 में भुगतान का तरीका जाँचें।",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp ने {alias} पर प्रतिबंध लगा दिया: वह अभी भेज नहीं सकता। Meta की Business settings में अकाउंट के अलर्ट देखें।",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} {hermes} के लिए आदेश लेता है। इसे आधिकारिक API पर ले जाने से पहले जनता के लिए सेवा पर सेट करें। कुछ नहीं बदला।",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "{number} से आदेश पाने के लिए {hermes} को फिर से जोड़ें: उसका कनेक्टर इस तरह के नंबर से पुराना है।",
    ),
    ("Public service", "जनता के लिए सेवा"),
    ("Orders for {hermes}", "{hermes} के लिए आदेश"),
    ("Orders: no Hermes", "आदेश: कोई Hermes नहीं"),
    (
        "No telephone: nothing here is an order",
        "कोई फ़ोन नहीं: यहाँ कुछ भी आदेश नहीं है",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "यह नंबर किसी दूसरे Hermes के लिए आदेश लेता है: केवल वही Hermes इस तक पहुँच रख सकता है। पहले इसे जनता के लिए सेवा पर सेट करें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} Arauto के ज़रिए {hermes} के लिए आदेश लेता है, इसलिए यह इस रिकॉर्ड में नहीं हो सकता। कुछ नहीं बदला।",
    ),
    ("Numbers and roles", "नंबर और भूमिकाएँ"),
    ("Role of {alias}", "{alias} की भूमिका"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "यहाँ कोई भी लिख सकता है। लोग जो लिखते हैं वह डेटा है, कभी आदेश नहीं।",
    ),
    ("Orders for one Hermes", "एक Hermes के लिए आदेश"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "केवल सूची के फ़ोन आदेश देते हैं। बाकी किसी को जवाब नहीं मिलता और कोई नहीं जागता।",
    ),
    ("Telephones that may give orders", "जो फ़ोन आदेश दे सकते हैं"),
    (
        "One per line, with + and the country code. At most 16.",
        "हर पंक्ति में एक, + और देश कोड के साथ। अधिकतम 16।",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "अभी कोई फ़ोन नहीं: इस नंबर पर कुछ भी आदेश नहीं होगा।",
    ),
    ("{n} of 16: remove {k}.", "16 में से {n}: {k} हटाएँ।"),
    ("16 of 16: the list is full.", "16 में से 16: सूची भर गई है।"),
    ("{n} of 16", "16 में से {n}"),
    (
        "is not a telephone: start with + and the country code.",
        "फ़ोन नहीं है: + और देश कोड से शुरू करें।",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "अब से {alias} पर हर संदेश फिर से डेटा होगा, और उसकी फ़ोन सूची मिटा दी जाएगी। {hermes} में पहले से मौजूद आदेशों की बातचीत वहीं रहेगी।",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "क्या {alias} को {hermes} के लिए आदेश लेने वाला बनाएँ?",
    ),
    ("Telephones on the list", "सूची में फ़ोन"),
    ("none yet", "अभी कोई नहीं"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "इस सूची के किसी फ़ोन का हर संदेश {hermes} के लिए आदेश बन जाता है, जो अपने पास मौजूद औज़ारों से उस पर काम करता है। गलत फ़ोन किसी अजनबी को आदेश देने का अधिकार दे देता है। जब तक यह नंबर आदेश लेता है, केवल {hermes} इसका उपयोग कर सकता है।",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "अगर {hermes} का इस नंबर पर अपना WhatsApp लिंक भी है, तो उसे बंद करें: हर संदेश {hermes} को दो बार जगाएगा। Arauto इसे जाँच नहीं सकता।",
    ),
    ("Yes, take orders for {hermes}", "हाँ, {hermes} के लिए आदेश लें"),
    ("Refused", "अस्वीकृत"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "केवल WAHA पर मौजूद नंबर आदेश ले सकता है। आधिकारिक API वाला नंबर जनता की सेवा करता है। कुछ नहीं बदला।",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} के पास भी {alias} तक पहुँच है। आदेश लेने वाला नंबर केवल एक Hermes का होता है: पहले वह पहुँच हटाएँ। कुछ नहीं बदला।",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{alias} पर आदेश लेने के लिए {hermes} को पढ़ना, भेजना और जगाया जाना चाहिए। कमी: {verbs}। कुछ नहीं बदला।",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} {hermes} के WhatsApp आदेश रिकॉर्ड में है (कार्रवाई आदेश)। उस रिकॉर्ड का नंबर Arauto के ज़रिए आदेश नहीं ले सकता: पहले उसे वहाँ से हटाएँ। कुछ नहीं बदला।",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "वह Hermes चुनें जो आदेश लेता है। कुछ नहीं बदला।",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "सहेजा गया। {alias} {hermes} के लिए आदेश लेता है। सूची में फ़ोन: {n}।",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "सहेजा गया। {alias} जनता की सेवा करता है: हर संदेश फिर से डेटा है, और सूची मिटा दी गई।",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} आदेश लेता है, पर अभी उसका कोई Hermes नहीं है। इसे आधिकारिक API पर ले जाने से पहले जनता के लिए सेवा पर सेट करें। कुछ नहीं बदला।",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} आदेश लेता है, पर अभी उसका कोई Hermes नहीं है, इसलिए यह इस रिकॉर्ड में नहीं हो सकता। कुछ नहीं बदला।",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "इस सूची के किसी भी फ़ोन से आया हर संदेश {hermes} के लिए एक आदेश बन जाता है, जो अपने पास मौजूद टूल से उस पर काम करता है। इस नंबर पर लिखने वाले बाकी सभी लोगों को वही Hermes आम जनता की तरह जवाब देता है। गलत फ़ोन किसी अजनबी को आदेश देने देता है। जब तक यह नंबर आदेश लेता है, तब तक इसे सिर्फ़ {hermes} इस्तेमाल कर सकता है।",
    ),
    (
        "Public service and orders for {hermes}",
        "आम जनता की सेवा और {hermes} के लिए आदेश",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "सूची के फ़ोन आदेश देते हैं, हर एक अपनी बातचीत में। बाकी सभी को आम जनता की तरह जवाब मिलता है, और सूची के उस व्यक्ति को भी, जिसका फ़ोन नंबर WhatsApp नहीं बताता।",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "एआई एजेंट टैब में {hermes} को आदेश देने वाले फ़ोन से भरी गई है। उन्हें जाँच लें: अब से यह सूची अलग है।",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto इन बातचीतों में {hermes} को नहीं जगाता: इनका जवाब उसका अपना चैनल देता है। अपवाद वह संदेश है जिसका फ़ोन नंबर पता नहीं: वह फिर भी {hermes} को जगाता है, डेटा के रूप में।",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "किसी के लिए भी आम जनता की सेवा, सूची के फ़ोन से एक Hermes के लिए आदेश, या दोनों।",
    ),
    (
        "Public service and orders for one Hermes",
        "आम जनता की सेवा और एक Hermes के लिए आदेश",
    ),
    (
        "Public service and orders: no Hermes",
        "आम जनता की सेवा और आदेश: कोई Hermes नहीं",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "क्या {alias} को आम जनता की सेवा करने और {hermes} के लिए आदेश लेने वाला बनाएँ?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "हाँ, आम जनता की सेवा करें और {hermes} के लिए आदेश लें",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "सहेजा गया। {alias} आम जनता की सेवा करता है और {hermes} के लिए आदेश लेता है। सूची में फ़ोन: {n}।",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "अब से {alias} पर सिर्फ़ सूची के फ़ोन को जवाब मिलेगा। बाकी किसी को जवाब नहीं मिलता और वह किसी को नहीं जगाता।",
    ),
    (
        "Show steps in the order chats",
        "आदेश वाली बातचीत में चरण दिखाएँ",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "जब {hermes} किसी आदेश पर काम करता है, तो आदेश देने वाला उसी बातचीत में हर उस टूल का नाम देखता है जिसे वह शुरू करता है। कोई चरण छूट सकता है। आम जनता इन्हें कभी नहीं देखती।",
    ),
    ("Shows steps", "चरण दिखाता है"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "सिर्फ़ आदेश लेने वाला नंबर ही चरण दिखा सकता है। कुछ नहीं बदला गया।",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "{number} पर चरण दिखाने के लिए {hermes} को फिर से कनेक्ट करें: उसका कनेक्टर इस विकल्प से पुराना है।",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "आपके यह विंडो खोलने के बाद {alias} बदल गया। कुछ भी सहेजा नहीं गया। विंडो अब वही दिखा रही है जो सहेजा हुआ है: अपना बदलाव फिर से करें।",
    ),
    ("stage|Number", "नंबर"),
    ("Have a template approved", "टेम्पलेट मंज़ूर करवाएँ"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "यह बिज़नेस पोर्टफ़ोलियो पहले से अकाउंट {account} है। अकाउंट {account} का इस्तेमाल करें, या कोई दूसरा पोर्टफ़ोलियो चुनें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "यह ऐप पहले से अकाउंट {account} का है। इस अकाउंट के लिए नया ऐप बनाएँ (मिशन 2): एक ऐप अपनी WhatsApp इवेंट सिर्फ़ एक पते पर भेजता है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "यह मैसेजिंग अकाउंट पहले से अकाउंट {account} का है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "यह टेस्ट नंबर पहले से अकाउंट {account} का है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर, अधिकतम 32, किसी अक्षर या अंक से शुरू।",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "सिर्फ़ छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर का इस्तेमाल करें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto आपको छोटे मिशनों में Meta के ज़रिए ले जाता है: अकाउंट सेट करने के लिए 13, फिर नंबर जोड़ने के लिए 4 या 5। हर मिशन Meta की सटीक स्क्रीन खोलता है, बताता है कि क्या कॉपी करना है और कहाँ पेस्ट करना है, और तुरंत जाँच लेता है।",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "सिर्फ़ आख़िरी चरण के लिए: नए नंबर का फ़ोन, या उस नंबर का फ़ोन जिसे आप बदलने वाले हैं।",
    ),
    ("Name this account", "इस अकाउंट को नाम दें"),
    ("Account name", "अकाउंट का नाम"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "नाम {name} किसी दूसरे अकाउंट में पहले से इस्तेमाल हो रहा है। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "Saved. This account is called {name}.",
        "सहेजा गया। इस अकाउंट का नाम {name} है।",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: एक नाम (जैसे “Arauto {account}”) और अपना ईमेल लिखें। {b}।",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "यह कुंजी Arauto के लिए नहीं है। Arauto सिर्फ़ टेम्पलेट भेजता है; उन्हें आपका कोई दूसरा सिस्टम बना सकता है, और उसे अपनी कुंजी चाहिए। Arauto में उसके लिए कोई फ़ील्ड नहीं है। अगर इस अकाउंट के लिए कोई दूसरा सिस्टम टेम्पलेट नहीं बनाता, तो इस पर निशान लगाएँ और आगे बढ़ें।",
    ),
    ("{a}: only {manage}.", "{a}: सिर्फ़ {manage}।"),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "मैंने इसे बनाया और टेम्पलेट सिस्टम की टीम को दे दिया, या कोई दूसरा सिस्टम टेम्पलेट नहीं बनाता",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "WhatsApp Manager में टेम्पलेट बनाएँ। Meta उसकी समीक्षा करता है। Arauto सिर्फ़ Meta से सूची पढ़ता है और मंज़ूर टेम्पलेट भेजता है।",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "अभी कोई टेम्पलेट नहीं है। WhatsApp Manager में बनाने पर वह यहाँ दिखेगा।",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "डिस्प्ले नाम: Meta ने अभी सत्यापित नहीं किया; आप आगे बढ़ सकते हैं (मिशन 11)।",
    ),
    ("Template approved (mission 13).", "टेम्पलेट मंज़ूर (मिशन 13)।"),
    ("Choose how to add the number", "नंबर जोड़ने का तरीका चुनें"),
    ("Ready, and name the number", "तैयार, और नंबर को नाम दें"),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "अकाउंट सेट करने के लिए 13 मिशन, फिर नंबर जोड़ने के लिए 4 या 5",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{all} में से {done} हो गए · नंबर जोड़ने का तरीका चुनें",
    ),
    ("{done} done · 1 left", "{done} हो गए · 1 बाकी"),
    (
        "The next mission opens when the name is saved.",
        "नाम सहेजे जाने पर अगला मिशन खुलेगा।",
    ),
    ("Choose one to go on.", "आगे बढ़ने के लिए एक चुनें।"),
    ("Official account · {name}", "आधिकारिक अकाउंट · {name}"),
    ("Official account", "आधिकारिक अकाउंट"),
    ("Meta account", "Meta अकाउंट"),
    (
        "The 17 missions and what Meta says now.",
        "17 मिशन और Meta अभी क्या कहता है।",
    ),
    ("A new number", "एक नया नंबर"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "ऐसा फ़ोन नंबर जो किसी भी फ़ोन पर WhatsApp में नहीं है, या जिसे आप उससे हटा सकते हैं।",
    ),
    ("Move a number from WAHA", "WAHA से एक नंबर बदलें"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "नंबर WAHA और फ़ोन के WhatsApp ऐप से हट जाता है; उसकी पुरानी बातचीत पीछे रह जाती है।",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "अकाउंट {name} तैयार है। अब वह नंबर जोड़ें जिस पर लोग लिखेंगे।",
    ),
    ("How do you add the number?", "आप नंबर कैसे जोड़ना चाहते हैं?"),
    (
        "Next: 5 missions to move the number.",
        "आगे: नंबर बदलने के लिए 5 मिशन।",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "अकाउंट {name} नंबर के लिए तैयार है। उससे पहले:",
    ),
    ("Name the number", "नंबर को नाम दें"),
    ("Alias of the new number", "नए नंबर का उपनाम"),
    (
        "Saved. The number will be called {alias}.",
        "सहेजा गया। नंबर का नाम {alias} होगा।",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto कोड को एक बार इस्तेमाल करता है और उसे कहीं नहीं रखता।",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "{alias} का नंबर मिल गया: {phone}।",
    ),
    ("Found the number of {alias}.", "{alias} का नंबर मिल गया।"),
    (
        "Next, Arauto registers it.",
        "इसके बाद Arauto इसे रजिस्टर करता है।",
    ),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta ने रजिस्ट्रेशन अस्वीकार कर दिया (कोड {code})। 6 अंक जाँचें और दोबारा रजिस्टर करें। कुछ भी सहेजा नहीं गया।",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} अकाउंट {account} पर है: यह उसकी कुंजियों और उसके टेम्पलेट का इस्तेमाल करता है।",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "जब Meta बाद में डिस्प्ले नाम मंज़ूर करेगा, तो Arauto अलर्ट में बताएगा: उसी PIN से दोबारा रजिस्टर करें, ताकि लोग नाम देख सकें।",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "आपका संदेश पहुँचा और Arauto का जवाब आप तक आया। नंबर सूची में आधिकारिक · Meta · {account}, कनेक्टेड के रूप में है, और अभी किसी Hermes की पहुँच नहीं है।",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "WhatsApp पर {alias} ({phone}) को कोई भी शब्द लिखें।",
    ),
    ("Ready", "तैयार"),
    ("Removed the account {name}.", "अकाउंट {name} हटा दिया गया।"),
    ("1 number", "1 नंबर"),
    ("{n} numbers", "{n} नंबर"),
    ("Official accounts", "आधिकारिक अकाउंट"),
    ("Account", "अकाउंट"),
    ("Add a number", "नंबर जोड़ें"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "हर अकाउंट का अपना बिज़नेस पोर्टफ़ोलियो, ऐप, कुंजियाँ और वेबहुक का पता होता है। एक नंबर सिर्फ़ अपने अकाउंट की कुंजियों का इस्तेमाल करता है।",
    ),
    ("Set up another Meta account", "एक और Meta अकाउंट सेट करें"),
    ("{n} of {all}", "{all} में से {n}"),
    ("Official account · Meta", "आधिकारिक अकाउंट · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "इस अकाउंट का मिशन 4 खाली फ़ील्ड के साथ खोलता है।",
    ),
    (
        "The missions of this account and what Meta says now.",
        "इस अकाउंट के मिशन और Meta अभी क्या कहता है।",
    ),
    ("Remove account", "अकाउंट हटाएँ"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "पहले इसके नंबर हटाएँ: {name} में 1 नंबर है।",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "पहले इसके नंबर हटाएँ: {name} में {n} नंबर हैं।",
    ),
    (
        "Asks you to type the account name.",
        "आपसे अकाउंट का नाम टाइप करवाता है।",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "हटाया गया एक नंबर अब भी इस अकाउंट का नाम रखता है, इसलिए इसे हटाया नहीं जा सकता। कुछ नहीं बदला।",
    ),
    ("Remove the account {name}?", "अकाउंट {name} हटाएँ?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "इसकी कुंजियाँ और ऐप की गुप्त कुंजी Arauto से मिटा दी जाती हैं। Meta में पोर्टफ़ोलियो, ऐप और मैसेजिंग अकाउंट बने रहते हैं: चाहें तो उन्हें वहाँ डिलीट करें।",
    ),
    (
        "Type the account name to confirm",
        "पुष्टि के लिए अकाउंट का नाम टाइप करें",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "टाइप किया गया नाम इस अकाउंट का नाम नहीं है। कुछ नहीं बदला।",
    ),
    ("official · Meta · {account}", "आधिकारिक · Meta · {account}"),
    ("1 ready", "1 तैयार"),
    ("{n} ready", "{n} तैयार"),
    ("1 setting up", "1 सेटअप हो रहा है"),
    ("{n} setting up", "{n} सेटअप हो रहे हैं"),
    ("1 with keys refused", "1 की कुंजियाँ अस्वीकृत"),
    ("{n} with keys refused", "{n} की कुंजियाँ अस्वीकृत"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta ने अकाउंट {account} की कुंजियाँ अस्वीकार कर दीं (मिशन 4)।",
    ),
    ("AI agents", "एआई एजेंट"),
    ("Your [AI agents]", "आपके [एआई एजेंट]"),
    ("Connect an agent", "एजेंट जोड़ें"),
    ("Agent", "एजेंट"),
    ("Connection", "कनेक्शन"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "अभी कोई एजेंट नहीं है। पहला एजेंट \"एजेंट जोड़ें\" बटन से जोड़ें।",
    ),
    ("OAuth sign-in · {platform}", "OAuth साइन-इन · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "\"नंबर\" वे हैं जिन तक एजेंट पहुँचता है। Hermes या OpenClaw के लिए कनेक्शन वह कनेक्टर है जिसे उसके डिवाइस ने बताया: उसकी पुष्टि नहीं होती। दूसरे प्लेटफ़ॉर्म के एजेंट का कोई कनेक्टर नहीं होता: वह OAuth से साइन इन करता है, जिसे आप मंज़ूर करते हैं।",
    ),
    ("Continue sign-in", "साइन-इन जारी रखें"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "कनेक्टर चलने पर इस स्वीकृति की पुष्टि करता है। अगर {who} ने कहा कि उसका प्रोग्राम बदला गया या कुंजी बनी, तो उसका gateway एक बार रीस्टार्ट करना होगा। दूसरा आमंत्रण जारी करने से यह स्वीकृति रद्द हो जाती है।",
    ),
    (
        "You give the {who} a name here.",
        "आप यहाँ {who} को एक नाम देते हैं।",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "हब एक आमंत्रण बनाता है और उसके साथ एक संदेश लिखता है, जिसे आप उस OpenClaw को ऐसी चैट में भेजते हैं जहाँ आप उसे आदेश देते हैं, और कहीं नहीं।",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "{who} इस हब से कनेक्टर डाउनलोड करता है और 6 अंकों के सत्यापन कोड के साथ जवाब देता है।",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "आप कोड यहाँ लिखते हैं और स्वीकृत करते हैं। बस: उसका कनेक्टर पुष्टि करते ही {who} कनेक्टेड दिखने लगता है।",
    ),
    (
        "What name will this {who} have in the panel?",
        "पैनल में इस {who} का नाम क्या होगा?",
    ),
    ("Name of the {who}", "{who} का नाम"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "{who} यह समय-सीमा UTC में पढ़ता है: {utc}।",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "संदेश {who} को इस हब से कनेक्टर डाउनलोड करने को कहता है, और डाउनलोड फ़ोल्डर खाली है। कुछ भी जारी नहीं हुआ। {name} का आमंत्रण हब के सर्वर पर {command} कमांड से जारी करें।",
    ),
    ("Waiting for the {who} {name}", "{who} {name} की प्रतीक्षा में"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "हर चरण तभी जलता है जब हब उसे सचमुच देखता है। अगर {who} कमांड चलाने के लिए स्वीकृति माँगे, तो स्वीकृति आप ही देते हैं, कमांड चैनल में।",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "इस आमंत्रण का संदेश दोबारा नहीं दिखाया जा सकता। अगर वह {who} तक नहीं पहुँचा, तो दूसरा आमंत्रण जारी करें: तब यह वाला काम करना बंद कर देगा।",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "हो सकता है {who} कमांड चलाने के लिए आपकी स्वीकृति का इंतज़ार कर रहा हो, कमांड चैनल में।",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "हो सकता है {who} इस हब तक न पहुँच पा रहा हो: जाँचें कि उसकी मशीन हब के पते तक पहुँचती है।",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "हो सकता है संदेश किसी दूसरी चैट में चला गया हो: वह केवल इस {who} के कमांड चैनल में काम करता है।",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "मशीन \"{host}\" · सिस्टम \"{os}\" · {who} \"{version}\" (सत्यापित नहीं)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "अगर {who} बंद था और फिर भी इस्तेमाल हुआ, तो किसी ने कॉपी इस्तेमाल की।",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "वह कोड लिखें जो {who} ने कमांड चैनल में जवाब में दिया। पैनल यह कोड कभी नहीं दिखाता।",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "आमंत्रण की समय-सीमा खत्म हो गई, वह रद्द कर दिया गया, या अनुरोध पहले ही निपटाया जा चुका है। अगर {who} ने कोई कोड नहीं दिया, तो स्वीकृत न करें; अगर उसने AR-102 दिया, तो किसी दूसरे डिवाइस ने आमंत्रण इस्तेमाल किया। कनेक्ट करने के लिए दूसरा आमंत्रण जारी करें।",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "कॉपी करने के बाद इसे {who} {name} के कमांड चैनल में पेस्ट करें। और कहीं नहीं।",
    ),
    (
        "Let's connect your first {who}",
        "आइए आपका पहला {who} कनेक्ट करें",
    ),
    ("Connect {who}", "{who} कनेक्ट करें"),
    ("Waiting for sign-in", "साइन-इन की प्रतीक्षा"),
    ("Sign-in revoked", "साइन-इन रद्द"),
    ("Sign-in closed", "साइन-इन बंद"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} की नई नोट्स की कोई सदस्यता नहीं है: उसके लिए नोट तब तक रुकी रहती है जब तक वह हब को कॉल न करे। {platform} पर {name} से सदस्यता लेने को कहें।",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "शीर्षक में 1 से 60 अक्षर होते हैं, एक ही पंक्ति में।",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "विशेषज्ञता में 1 से 120 अक्षर होते हैं, एक ही पंक्ति में।",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} पहले से किसी एजेंट का नाम है। कोई दूसरा चुनें।",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "आपके सर्वर पर चलता है। उसके कमांड चैनल में एक आमंत्रण और एक कोड जो आप यहाँ लिखते हैं।",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "आपके सर्वर पर OpenClaw गेटवे के बगल में चलता है। वही कनेक्टर: एक आमंत्रण और एक कोड जो आप यहाँ लिखते हैं।",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "ChatGPT पर चलता है। आप वहाँ इस हब का पता जोड़ते हैं और साइन-इन यहाँ मंज़ूर करते हैं। सदस्यता लेने के बाद नई नोट उसे जगा देती है।",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "xAI के क्लाउड पर चलता है। आप बॉट में इस हब का पता जोड़ते हैं और साइन-इन यहाँ मंज़ूर करते हैं। वह हब को कॉल करते समय अपनी नोट्स पढ़ता है: अभी कुछ उसे जगाता नहीं।",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Anthropic के क्लाउड पर चलता है। आप Claude में इस हब का पता कनेक्टर के रूप में जोड़ते हैं और साइन-इन यहाँ मंज़ूर करते हैं। वह हब को कॉल करते समय अपनी नोट्स पढ़ता है: अभी कुछ उसे जगाता नहीं।",
    ),
    ("Sign-in", "साइन-इन"),
    ("Which kind of agent?", "किस प्रकार का एजेंट?"),
    (
        "On your server · with the connector",
        "आपके सर्वर पर · कनेक्टर के साथ",
    ),
    (
        "On another platform · with OAuth sign-in",
        "दूसरे प्लेटफ़ॉर्म पर · OAuth साइन-इन के साथ",
    ),
    ("Not available yet", "अभी उपलब्ध नहीं"),
    (
        "You give the agent a name, a title and a specialty here.",
        "यहाँ आप एजेंट को एक नाम, एक शीर्षक और एक विशेषज्ञता देते हैं।",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "{platform} पर आप इस हब का पता जोड़ते हैं और साइन-इन शुरू करते हैं।",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} इस हब का एक पेज खोलता है: वहाँ आप इस एजेंट को चुनते हैं और अपनी पासकी से मंज़ूर करते हैं।",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "हो गया: एजेंट जुड़ा हुआ दिखता है। इस संस्करण में उसके पास कोई WhatsApp नंबर नहीं है।",
    ),
    ("Name of the agent", "एजेंट का नाम"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "छोटे अक्षर, अंक, हाइफ़न और अंडरस्कोर, अधिकतम 32 अक्षर, शुरुआत अक्षर या अंक से। यह बाद में नहीं बदलता।",
    ),
    ("Title", "शीर्षक"),
    ("Specialty", "विशेषज्ञता"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "शीर्षक और विशेषज्ञता डायरेक्टरी में दूसरे एजेंटों को दिखती है।",
    ),
    ("Create the line", "पंक्ति बनाएँ"),
    ("Open the org chart", "संगठन चार्ट खोलें"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "{name} का साइन-इन खुलने के 30 मिनट बाद बंद हो जाता है। उसकी पंक्ति से जारी रखें।",
    ),
    ("{name} is connected.", "{name} जुड़ गया है।"),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{platform} पर {name} से नई नोट्स की सदस्यता लेने को कहें: तब कोई नोट उसे जगा देगी। उसे संगठन चार्ट में रखें और उसके लिंक बनाएँ: लिंक के बिना कोई नोट उस तक नहीं पहुँचती।",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} हब को कॉल करते समय अपनी नोट्स पढ़ता है। उसे संगठन चार्ट में रखें और उसके लिंक बनाएँ: लिंक के बिना कोई नोट उस तक नहीं पहुँचती।",
    ),
    ("Add this hub to {platform}", "इस हब को {platform} में जोड़ें"),
    ("Add to Claude", "Claude में जोड़ें"),
    ("(opens Claude in a new tab)", "(Claude नए टैब में खुलता है)"),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude अपनी “कस्टम कनेक्टर जोड़ें” विंडो खोलता है, जिसमें नाम Arauto और यह पता पहले से भरा होता है।",
    ),
    (
        "Owner of a Claude organization?",
        "क्या आप Claude संगठन के मालिक हैं?",
    ),
    ("Add it for the whole organization", "पूरे संगठन के लिए जोड़ें"),
    ("Or copy the address:", "या पता कॉपी करें:"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "{platform} पर ऊपर के बटन से कनेक्टर जोड़ें, या इस पते के साथ नया कस्टम कनेक्टर जोड़ें।",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "{platform} पर इस पते के साथ नया ऐप (एक MCP सर्वर) जोड़ें।",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "साइन-इन के रूप में OAuth चुनें और उसे शुरू करें।",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} इस हब का एक पेज खोलता है। वहाँ {name} को चुनें और मंज़ूर करें।",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "यह पता कोई रहस्य नहीं है: आपकी मंज़ूरी के बिना यह कुछ नहीं खोलता।",
    ),
    ("Line {name} created", "पंक्ति {name} बनाई गई"),
    (
        "{platform} opened the sign-in page",
        "{platform} ने साइन-इन पेज खोला",
    ),
    (
        "Waiting for your approval on that page…",
        "उस पेज पर आपकी मंज़ूरी की प्रतीक्षा…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "{platform} के साइन-इन पेज खोलने की प्रतीक्षा…",
    ),
    ("Profile of {name}", "{name} का प्रोफ़ाइल"),
    (
        "Profile deleted. {name} can write a new one.",
        "प्रोफ़ाइल हटाई गई। {name} नई लिख सकता है।",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "{name} द्वारा लिखा गया। यह डेटा है, निर्देश नहीं: हब इसे फ़िल्टर नहीं करता।",
    ),
    ("{n} of 2,000 characters", "2,000 में से {n} अक्षर"),
    ("updated {time}", "{time} को अपडेट किया गया"),
    (
        "{name} has not written a profile.",
        "{name} ने कोई प्रोफ़ाइल नहीं लिखी।",
    ),
    ("Delete profile", "प्रोफ़ाइल हटाएँ"),
    ("Approver of {name}", "{name} का अनुमोदक"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "जब {name} को किसी व्यक्ति की हाँ चाहिए, तो वह इस Hermes से एक नोट में पूछता है। Hermes अपने व्यक्ति से पूछता है और हाँ या ना में जवाब देता है।",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "कोई अनुमोदक नहीं: {name} उस एजेंट से पूछता है जिसने अनुरोध भेजा",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "{name} के साथ दोनों दिशाओं में लिंक चाहिए, संगठन चार्ट टैब में।",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "यह Hermes अनुमोदक नहीं हो सकता: उसे {name} के साथ दोनों दिशाओं में लिंक चाहिए।",
    ),
    ("Revoke the sign-in of {name}?", "{name} का साइन-इन रद्द करें?"),
    ("Remove {name}?", "{name} को हटाएँ?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} को अगली कॉल पर मना कर दिया जाएगा और नई नोट्स की सदस्यताएँ हटा दी जाएँगी। पंक्ति, उसके लिंक और उसकी नोट्स बनी रहती हैं; वापस आने के लिए उसके कार्यों से दोबारा साइन इन करें।",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} हब से हट जाता है: उसका साइन-इन, लिंक, अनुमोदक और प्रोफ़ाइल हटा दिए जाते हैं, और {platform} को अगली कॉल पर मना कर दिया जाता है।",
    ),
    ("Type the name to confirm", "पुष्टि के लिए नाम लिखें"),
    ("Revoke sign-in", "साइन-इन रद्द करें"),
    ("Removed {name}.", "{name} हटा दिया गया।"),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "{name} का साइन-इन रद्द किया गया। {platform} को अगली कॉल पर मना कर दिया जाएगा।",
    ),
    ("{n} characters", "{n} अक्षर"),
    ("Not placed yet", "अभी रखा नहीं गया"),
    ("Profile", "प्रोफ़ाइल"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "{name} ने निर्देशिका के लिए अपने बारे में जो लिखा। आप इसे पढ़ और हटा सकते हैं।",
    ),
    ("Approver", "अनुमोदक"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "वह Hermes जो किसी व्यक्ति से पूछता है जब {name} को हाँ चाहिए।",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "संगठन चार्ट टैब खोलता है, बिना बदलाव के: उसकी जगह और लिंक वहीं तय होते हैं।",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "इस हब का पता फिर दिखाता है और {platform} के साइन-इन की प्रतीक्षा करता है।",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} को अगली कॉल पर मना कर दिया जाएगा और सदस्यताएँ हटा दी जाएँगी। नाम पूछता है।",
    ),
    ("Sign in again", "फिर से साइन इन करें"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "{name} को उसके लिंक के साथ हब से हटाता है। नाम पूछता है।",
    ),
    ("signed in on {time}", "{time} को साइन इन किया"),
    ("Approve a sign-in", "साइन-इन मंज़ूर करें"),
    ("Asked by", "किसने माँगा"),
    ("Returns to", "यहाँ लौटता है"),
    ("Asked at", "माँगने का समय"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} एजेंट के रूप में साइन इन करना चाहता है",
    ),
    ("Which agent is it?", "यह कौन-सा एजेंट है?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · {time} से साइन-इन की प्रतीक्षा में",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "तभी मंज़ूर करें जब आपने यह साइन-इन अभी {platform} पर शुरू किया हो। {platform} अपने लिंक के भीतर {name} के रूप में नोट पढ़ेगा और भेजेगा।",
    ),
    ("Refuse", "अस्वीकार करें"),
    ("Sign in to the panel first", "पहले पैनल में साइन इन करें"),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "साइन-इन केवल passkey वाला एडमिन मंज़ूर करता है। साइन इन करें, यह पेज वापस आ जाएगा।",
    ),
    (
        "No agent is waiting for a sign-in",
        "कोई एजेंट साइन-इन की प्रतीक्षा में नहीं है",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "{name} का साइन-इन बंद हो गया: यह 30 मिनट तक खुला रहता है। एआई एजेंट टैब में, उसकी पंक्ति पर \"कार्रवाइयाँ\", फिर \"फिर से साइन इन करें\"। फिर {platform} पर साइन-इन दोबारा शुरू करें। किसी दूसरे एजेंट के लिए पहले उसकी लाइन बनाएँ।",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "पहले लाइन बनाएँ: एआई एजेंट टैब में \"एजेंट जोड़ें\", फिर {kind}। फिर {platform} पर साइन-इन दोबारा शुरू करें।",
    ),
    ("Open the panel", "पैनल खोलें"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "मंज़ूर: {name} साइन इन हो गया। {platform} अपने आप आगे बढ़ता है; आप यह पेज बंद कर सकते हैं।",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "अस्वीकृत। कुछ मंज़ूर नहीं हुआ; {platform} को अस्वीकार मिलता है। आप यह पेज बंद कर सकते हैं।",
    ),
    ("Unknown platform", "अज्ञात प्लेटफ़ॉर्म"),
    ("the platform", "प्लेटफ़ॉर्म"),
    ("the chosen agent", "चुना हुआ एजेंट"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "यह साइन-इन अनुरोध अब मान्य नहीं है। प्लेटफ़ॉर्म पर साइन-इन दोबारा शुरू करें।",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "वह एजेंट अब साइन-इन की प्रतीक्षा में नहीं है।",
    ),
    ("Set up note alerts", "नोट अलर्ट सेट करें"),
    ("Note alerts: off", "नोट अलर्ट: बंद"),
    ("Notes go to: {agent}", "नोट यहाँ जाते हैं: {agent}"),
    ("Note alerts", "नोट अलर्ट"),
    ("Choose again", "फिर से चुनें"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "नोट अलर्ट सेट नहीं हैं: OpenBot के हब को कॉल करने तक नोट थ्रेड में रुकता है।",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, जिस एजेंट को आपने चुना था, OpenBot की नई सूची में नहीं है। अब नोट {sender} को जाते हैं, जिसने सूची भेजी थी।",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "OpenBot रूटीन हटा दिया गया। डिलीवरी रुक गई है। किसी मौजूदा रूटीन का पता चिपकाएँ।",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot ने हस्ताक्षर अस्वीकार कर दिया। डिलीवरी रुक गई है। सीक्रेट बदलें।",
    ),
    ("Note alerts stopped", "नोट अलर्ट रुक गए"),
    ("Not set up", "सेट नहीं"),
    ("Off", "बंद"),
    ("Stopped", "रुके हुए"),
    ("On", "चालू"),
    ("No list yet", "अभी कोई सूची नहीं"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "नोट आने पर Arauto OpenBot के किस रूटीन को संदेश भेजता है, और उसकी हस्ताक्षर कुंजी।",
    ),
    ("Who receives the notes", "नोट कौन पाता है"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "वह OpenBot एजेंट जो नोट पाता है, OpenBot द्वारा भेजी गई सूची में से चुना गया।",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "OpenBot ने डायरेक्टरी के लिए अपने बारे में जो लिखा। आप इसे पढ़ और हटा सकते हैं।",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot का अगला कॉल अस्वीकार हो जाता है और उसके नोट अलर्ट रुक जाते हैं। नाम पूछता है।",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "इस लाइन को उसके लिंक, नोट अलर्ट और एजेंट सूची के साथ हब से हटाता है। नाम पूछता है।",
    ),
    ("AI agents on your computer", "आपके कंप्यूटर पर AI एजेंट"),
    (
        "On your computer · with OAuth sign-in",
        "आपके कंप्यूटर पर · OAuth साइन-इन के साथ",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "उसी कंप्यूटर पर स्वीकृत करें जिस पर OpenBot चलता है, फ़ोन या किसी दूसरे कंप्यूटर पर नहीं: साइन-इन वहीं लौटता है।",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "यहाँ आप इस लाइन का नाम रखते हैं, जैसे उस कंप्यूटर के नाम पर जिस पर OpenBot चलता है।",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "OpenBot में आप इस हब का पता MCP सर्वर के रूप में जोड़ते हैं।",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot आपके ब्राउज़र में इस हब का एक पेज खोलता है: वहाँ आप अपनी passkey से साइन-इन स्वीकृत करते हैं। यह उसी कंप्यूटर पर 127.0.0.1 पर लौटता है जिस पर OpenBot चलता है।",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "हो गया। फिर आप नोट अलर्ट सेट करते हैं और चुनते हैं कि कौन-सा OpenBot एजेंट नोट पाएगा।",
    ),
    ("Name of the line", "लाइन का नाम"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "साइन-इन खुलने के 30 मिनट बाद बंद हो जाता है। उसकी पंक्ति से आगे बढ़ें।",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "अब नोट अलर्ट सेट करें, ताकि नया नोट OpenBot तक पहुँचे। साइन-इन के बाद OpenBot अपने एजेंटों की सूची भेजता है: वहीं आप चुनते हैं कि कौन-सा नोट पाएगा।",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "OpenBot में Marketplace › Apps खोलें और इस पते के साथ एक MCP सर्वर जोड़ें।",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot साइन-इन के लिए आपका ब्राउज़र खोलता है। खुलने वाले पेज पर इसे स्वीकृत करें।",
    ),
    ("Line created", "लाइन बन गई"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot का अगला कॉल अस्वीकार हो जाता है और उसके नोट अलर्ट रुक जाते हैं। लाइन, उसके लिंक और नोट बने रहते हैं; वापस आने के लिए उसकी कार्रवाइयों से फिर साइन-इन करें।",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} हब छोड़ देता है: उसका साइन-इन, लिंक, नोट अलर्ट, एजेंट सूची और प्रोफ़ाइल हटा दिए जाते हैं, और OpenBot का अगला कॉल अस्वीकार हो जाता है।",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "{name} का साइन-इन रद्द किया गया। OpenBot का अगला कॉल अस्वीकार हो जाता है और उसके नोट अलर्ट रुक जाते हैं।",
    ),
    ("(this computer)", "(यह कंप्यूटर)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "केवल तभी स्वीकृत करें जब आपने अभी इसी कंप्यूटर पर OpenBot में यह साइन-इन शुरू किया हो।",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "यह पता सिर्फ़ Grok Bot ही नहीं, Cursor का कोई दूसरा एजेंट भी इस्तेमाल कर सकता है। तभी मंज़ूर करें जब आपने यह साइन-इन Grok Bot में शुरू किया हो।",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "यह पता OpenBot रूटीन का नहीं है। इसे OpenBot में रूटीन से कॉपी करें।",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "यह OpenBot रूटीन का हस्ताक्षर सीक्रेट नहीं है। इसे OpenBot में रूटीन से फिर कॉपी करें।",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot साइन-इन नहीं है। पहले उसका साइन-इन पूरा करें।",
    ),
    (
        "This line already holds the most note alerts it can.",
        "इस लाइन में पहले से अधिकतम संभव नोट अलर्ट हैं।",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot कहता है कि यह रूटीन मौजूद नहीं है।",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "उस कंप्यूटर पर OpenBot बंद है या व्यस्त है। उसे खोलें और फिर कोशिश करें।",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot ने जवाब नहीं दिया। फिर कोशिश करें।",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "OpenBot से पूछा गया। जवाब आने पर सूची बदल जाएगी।",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "वह एजेंट अब सूची में नहीं है। नीचे दिए एजेंटों में से कोई चुनें।",
    ),
    ("Note alerts · {name}", "नोट अलर्ट · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "नोट आने पर Arauto OpenBot के एक रूटीन को हस्ताक्षरित संदेश भेजता है।",
    ),
    ("Webhook address of the routine", "रूटीन का वेबहुक पता"),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "केवल वही पते स्वीकार किए जाते हैं जो https://signal.openbot.run/v1/webhooks/ से शुरू होते हैं।",
    ),
    (
        "Secret saved · never shown",
        "सीक्रेट सहेजा गया · कभी नहीं दिखाया जाता",
    ),
    ("Turn off note alerts", "नोट अलर्ट बंद करें"),
    (
        "Signing secret of the OpenBot routine",
        "OpenBot रूटीन का हस्ताक्षर सीक्रेट",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "OpenBot में रूटीन खोलें, उसका हस्ताक्षर सीक्रेट फिर से बनाएँ, कॉपी करें और यहाँ चिपकाएँ। Arauto इसे दोबारा कभी नहीं दिखाता।",
    ),
    ("Turn off note alerts?", "नोट अलर्ट बंद करें?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto OpenBot रूटीन को नोट संदेश भेजना बंद कर देता है। पता और कुंजी हटा दी जाती हैं। OpenBot के हब को कॉल करने तक नोट थ्रेड में रुके रहते हैं।",
    ),
    ("Turn off", "बंद करें"),
    ("Who receives the notes · {name}", "नोट कौन पाता है · {name}"),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, जिस एजेंट को आपने पहले चुना था, OpenBot की नई सूची में नहीं है। अब नोट {sender} को जाते हैं, जिसने सूची भेजी थी। चाहें तो नीचे से दूसरा चुनें।",
    ),
    (
        "OpenBot sends its list after signing in.",
        "साइन-इन के बाद OpenBot अपनी सूची भेजता है।",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "सूची मँगाने के लिए पहले नोट अलर्ट सेट करें।",
    ),
    ("List received {time}", "सूची मिली {time}"),
    ("Ask OpenBot for the list again", "OpenBot से सूची फिर मँगाएँ"),
    ("Search agents", "एजेंट खोजें"),
    ("Agent that receives the notes", "नोट पाने वाला एजेंट"),
    ("No agent matches", "कोई एजेंट मेल नहीं खाता"),
    ("Sent this list · default", "इस सूची को भेजा · डिफ़ॉल्ट"),
    (
        "Disconnected — needs a new pairing",
        "डिस्कनेक्टेड — नई पेयरिंग चाहिए",
    ),
    ("failed in the engine", "इंजन में विफल हुआ"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "नंबर में रीस्टार्ट करें इस्तेमाल करें; फिर से विफल हो तो फिर से पेयर करें इस्तेमाल करें।",
    ),
    ("needs a new pairing", "को नई पेयरिंग चाहिए"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "नंबर में फिर से पेयर करें इस्तेमाल करें, नंबर का फ़ोन पास रखकर।",
    ),
    ("cannot reconnect", "फिर से कनेक्ट नहीं हो पा रहा"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "हब खुद कोशिश करता रहता है; अगर वापस न आए, तो सर्वर पर इंजन जाँचें।",
    ),
    ("is stopped in the engine", "इंजन में रुका हुआ है"),
    ("was paired with another telephone", "किसी दूसरे फ़ोन से पेयर हुआ"),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "नंबर में नया फ़ोन पुष्टि करें या पेयरिंग रद्द करें।",
    ),
    ("is restricted by Meta", "Meta द्वारा प्रतिबंधित है"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Meta की Business settings में अकाउंट के अलर्ट देखें।",
    ),
    ("had its keys refused by Meta", "की कुंजियाँ Meta ने अस्वीकार कीं"),
    (
        "Replace them in its Actions, Replace keys.",
        "उन्हें इसकी कार्रवाइयाँ में, कुंजियाँ बदलें से बदलें।",
    ),
    (
        "has a payment problem at Meta",
        "में Meta पर भुगतान की समस्या है",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "सेटअप गाइड के मिशन 9 में भुगतान का तरीका जाँचें।",
    ),
    (
        "is not registered on the Cloud API",
        "Cloud API पर रजिस्टर नहीं है",
    ),
    (
        "Register it again in its Actions, Register again.",
        "इसे इसकी कार्रवाइयाँ में, फिर से रजिस्टर करें से फिर रजिस्टर करें।",
    ),
    ("{n} min", "{n} मिनट"),
    ("{n} h", "{n} घं."),
    ("{n} d", "{n} दिन"),
    ("Number down", "नंबर बंद"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {time} से {situation}। यह न संदेश पाता है न भेजता है। {action}",
    ),
    ("Number back", "नंबर वापस"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) {time} से फिर काम कर रहा है, {duration} बंद रहने के बाद।",
    ),
    ("Engine not answering", "इंजन जवाब नहीं दे रहा"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "WhatsApp Web इंजन {time} से जवाब नहीं दे रहा। इसके {n} नंबर न संदेश पाते हैं न भेजते हैं। सर्वर पर इंजन जाँचें।",
    ),
    ("Engine back", "इंजन वापस"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "WhatsApp Web इंजन {time} से फिर जवाब दे रहा है, {duration} बंद रहने के बाद।",
    ),
];
