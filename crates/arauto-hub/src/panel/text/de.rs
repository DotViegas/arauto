//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "Panel"),
    ("Language", "Sprache"),
    ("Change", "Übernehmen"),
    ("R", "L"),
    ("S", "S"),
    ("M", "Ä"),
    ("W", "G"),
    ("Waiting for the device…", "Warten auf das Gerät…"),
    ("Sign in with a passkey", "Mit Passkey anmelden"),
    ("Installation code", "Installationscode"),
    ("Continue", "Fortsetzen"),
    ("Sign out", "Abmelden"),
    ("Alerts", "Warnmeldungen"),
    ("Unknown devices", "Unbekannte Geräte"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "Anzahl: {n}. Sie haben einen gültigen Berechtigungsnachweis vorgelegt, den die Datenbank nicht erklärt. Der Weg zurück führt für jedes über eine neue Einladung. Anzeigen mit {command}.",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "Weitere Warnmeldungen: {n}. Alle anzeigen mit {command}.",
    ),
    ("Accesses", "Zugriffe"),
    ("none", "keine"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "Verbunden: {connected} · Wartend: {waiting} · Mit Warnmeldung: {stopped}",
    ),
    ("Connect Hermes", "Hermes verbinden"),
    ("State", "Status"),
    ("Numbers", "Nummern"),
    ("Connector", "Connector"),
    ("Seen", "Gesehen"),
    ("Actions", "Aktionen"),
    ("yes", "ja"),
    ("no", "nein"),
    ("Connect", "Verbinden"),
    ("Reconnect", "Neu verbinden"),
    ("Revoke", "Widerrufen"),
    ("Engine", "Engine"),
    (
        "There is no engine yet. Set it with {command}.",
        "Es gibt noch keine Engine. Legen Sie sie mit {command} fest.",
    ),
    ("Alias", "Alias"),
    ("Number", "Nummer"),
    ("Hermes with access", "Hermes mit Zugriff"),
    ("Last message", "Letzte Nachricht"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "Von der letzten Nachricht wird nur die Zeit gezeigt, nie der Inhalt. Das Panel listet auf, was über den Hub läuft: Andere verknüpfte Geräte derselben Nummer erscheinen nur auf dem Telefon.",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "Hermes in den Zeilen, Nummern in den Spalten. Klicken Sie auf eine Zelle, um sie zu ändern.",
    ),
    (
        "Connect a Hermes first.",
        "Verbinden Sie zuerst einen Hermes.",
    ),
    (
        "Add a WhatsApp first.",
        "Fügen Sie zuerst ein WhatsApp hinzu.",
    ),
    ("(accesses kept)", "(Zugriffe beibehalten)"),
    ("no access", "kein Zugriff"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} lesen · {s} senden · {m} ändern · {w} geweckt werden.",
    ),
    ("Saved: {what}", "Gespeichert: {what}"),
    (
        "Warnings that block nothing",
        "Hinweise, die nichts blockieren",
    ),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "Dieser Code hat nicht funktioniert. Verwenden Sie den neuesten: den aus dem letzten Block im Log oder einen, der auf dem Server des Hubs ausgestellt wurde.",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "Der Hub hat diesen Passkey nicht akzeptiert. Versuchen Sie es erneut.",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "Ihre Sitzung im Panel ist beendet. Geben Sie den neuesten Code ein, um dort weiterzumachen, wo Sie aufgehört haben.",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "Dieser Browser kann hier keinen Passkey verwenden. Öffnen Sie das Panel in einem aktuellen Browser, direkt unter seiner Adresse (nicht innerhalb einer anderen App).",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "Der Passkey wurde nicht erstellt: Die Anfrage wurde abgebrochen oder hat zu lange gedauert. Versuchen Sie es einfach noch einmal.",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "Es wurde kein Passkey verwendet. Falls er nicht auf diesem Gerät liegt, nutzen Sie das Gerät oder den Passwortmanager, in dem Sie ihn erstellt haben, oder öffnen Sie „Passkey verloren?“.",
    ),
    ("Passkey", "Passkey"),
    ("Check", "Prüfen"),
    (
        "Welcome to your Arauto hub",
        "Willkommen bei Ihrem Arauto-Hub",
    ),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "Richten wir Ihren ersten Zugang ein. Es sind drei kurze Schritte, und Sie machen das nur einmal.",
    ),
    (
        "Step 1 · Confirm it is you",
        "Schritt 1 · Bestätigen Sie, dass Sie es sind",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "Als der Hub gestartet ist, hat er einen Installationscode in sein eigenes Log geschrieben. Nur wer den Server betreut, sieht dieses Log: So erkennt der Hub, dass Sie es sind.",
    ),
    ("Where to find the code:", "Wo Sie den Code finden:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "Öffnen Sie in Easypanel den Dienst des Hubs und wechseln Sie zu Logs. (Mit Docker: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "Suchen Sie den Block ARAUTO FIRST ACCESS: Der neueste ist der letzte, ganz unten im Log. Kopieren Sie seinen Code.",
    ),
    ("Paste the code here:", "Fügen Sie den Code hier ein:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "Der Code läuft nicht ab und funktioniert nur einmal. Startet der Hub neu, schreibt er einen neuen: Verwenden Sie immer den neuesten.",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "Sie können das Log nicht öffnen? Führen Sie auf dem Server des Hubs {command} aus. Achtung: Dieser neue Code macht den Code im Log ungültig.",
    ),
    ("Good to have you back", "Schön, dass Sie wieder da sind"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "Melden Sie sich mit Ihrem Passkey an: Fingerabdruck, Gesicht oder PIN dieses Geräts oder Ihr Passwortmanager.",
    ),
    ("Lost your passkey?", "Passkey verloren?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "Kein Problem. Führen Sie auf dem Server des Hubs {command} aus. Der Befehl zeigt einen Code, der 10 Minuten gilt: Geben Sie ihn hier ein und erstellen Sie einen neuen Passkey.",
    ),
    (
        "Code accepted! Now, create your passkey",
        "Code akzeptiert! Erstellen Sie jetzt Ihren Passkey",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "Damit melden Sie sich ab jetzt am Panel an, ohne ein Passwort, das Sie sich merken müssen.",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "Der Passkey bleibt auf diesem Gerät oder in Ihrem Passwortmanager und wird mit Ihrem Fingerabdruck, Ihrem Gesicht oder der PIN des Geräts geöffnet. Der Hub bewahrt nur auf, was den Passkey prüft: Es gibt kein Passwort, das durchsickern könnte.",
    ),
    (
        "It will work at this address:",
        "Er funktioniert unter dieser Adresse:",
    ),
    ("Create my passkey", "Meinen Passkey erstellen"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "Wenn Sie einen Passwortmanager verwenden, kann der Passkey mit auf Ihre anderen Geräte wandern.",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "Diese Seite versehentlich verlassen? Geben Sie denselben Code noch einmal ein: Er wird erst verbraucht, wenn der Passkey erstellt wird.",
    ),
    ("Check the installation", "Installation prüfen"),
    ("Name", "Name"),
    ("Code", "Code"),
    ("Done", "Fertig"),
    ("Invite issued", "Einladung ausgestellt"),
    (
        "A device used the invite",
        "Ein Gerät hat die Einladung verwendet",
    ),
    (
        "Code checked and request approved",
        "Code geprüft und Anfrage genehmigt",
    ),
    (
        "The connector confirmed its first credential",
        "Der Connector hat seinen ersten Berechtigungsnachweis bestätigt",
    ),
    (
        "A device used the invite, from {address}",
        "Ein Gerät hat die Einladung verwendet, von {address}",
    ),
    ("waiting…", "wartet…"),
    (
        "Preparing a secure connection",
        "Sichere Verbindung wird vorbereitet",
    ),
    (
        "The hub drew the invite of {name}.",
        "Der Hub hat die Einladung für {name} erzeugt.",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "Einladung für {name} · noch {time} gültig · bis {deadline} · einmalig verwendbar",
    ),
    ("Copied", "Kopiert"),
    (
        "Click the block to copy it.",
        "Klicken Sie auf den Block, um ihn zu kopieren.",
    ),
    (
        "Select the whole text and copy it.",
        "Markieren Sie den gesamten Text und kopieren Sie ihn.",
    ),
    (
        "It only appears here, once.",
        "Er erscheint nur hier, ein einziges Mal.",
    ),
    (
        "The invite issued before was cancelled.",
        "Die zuvor ausgestellte Einladung wurde storniert.",
    ),
    (
        "The request that was in progress was closed.",
        "Die laufende Anfrage wurde geschlossen.",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "Das verwendete Gerät arbeitet weiter, bis das neue seinen ersten Berechtigungsnachweis bestätigt.",
    ),
    (
        "This hub has no connector to serve",
        "Dieser Hub hat keinen Connector zum Bereitstellen",
    ),
    (
        "A device used the invite of {name}",
        "Ein Gerät hat die Einladung für {name} verwendet",
    ),
    ("unknown", "unbekannt"),
    ("Seen by the hub", "Vom Hub gesehen"),
    ("address {address}, {when}", "Adresse {address}, {when}"),
    ("Said by the device", "Vom Gerät angegeben"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "Letzte Verwendung des aktuellen Geräts: {when}, von {address}. Erkennen Sie sie?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "Letzte Verwendung des aktuellen Geräts: {when}. Erkennen Sie sie?",
    ),
    ("I recognize it", "Ich erkenne sie"),
    ("I do not recognize it", "Ich erkenne sie nicht"),
    ("Verification code", "Prüfcode"),
    (
        "The request of {name} was denied",
        "Die Anfrage von {name} wurde abgelehnt",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "Der Code wurde zum fünften Mal falsch eingegeben. Stellen Sie zum Verbinden eine weitere Einladung aus.",
    ),
    (
        "The request of {name} expired",
        "Die Anfrage von {name} ist abgelaufen",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "Die 10 Minuten zum Eingeben des Codes sind vorbei. Stellen Sie zum Verbinden eine weitere Einladung aus.",
    ),
    (
        "The identity of {name} was copied",
        "Die Identität von {name} wurde kopiert",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "Vor der Genehmigung sind zwei Geräte mit derselben Identität aufgetreten, und die Anfrage wurde gestoppt. Stellen Sie zum Verbinden eine weitere Einladung aus.",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} hat keine Einladung und keine wartende Anfrage",
    ),
    ("{name} is connected", "{name} ist verbunden"),
    ("{name} was approved", "{name} wurde genehmigt"),
    (
        "What it may do on each number is in the Accesses tab.",
        "Was er auf jeder Nummer darf, steht im Tab „Zugriffe“.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "Sobald der Connector bestätigt, wird er als verbunden angezeigt. Die Zugriffe, die er bereits hatte, gelten wieder für dieses Gerät.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "Sobald der Connector bestätigt, wird er als verbunden angezeigt. Er hat noch keinen Zugriff auf eine Nummer.",
    ),
    (
        "The hub did not do what was asked",
        "Der Hub hat die Anforderung nicht ausgeführt",
    ),
    ("Issue invite", "Einladung ausstellen"),
    ("Cancel", "Abbrechen"),
    ("Next step", "Nächster Schritt"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "Die Einladung ist noch {time} gültig. Diese Ansicht aktualisiert sich von selbst.",
    ),
    ("Approve", "Genehmigen"),
    ("Deny", "Ablehnen"),
    (
        "Confirm within {time}.",
        "Bestätigen Sie innerhalb von {time}.",
    ),
    ("Issue another invite", "Weitere Einladung ausstellen"),
    ("Close", "Schließen"),
    ("See accesses", "Zugriffe anzeigen"),
    ("Finish", "Abschließen"),
    ("Copied to the clipboard.", "In die Zwischenablage kopiert."),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "Der Text ist markiert. Kopieren Sie ihn mit Strg+C.",
    ),
    ("Reconnect {name}", "{name} neu verbinden"),
    ("Connect {name}", "{name} verbinden"),
    ("Steps", "Schritte"),
    ("How it works:", "So funktioniert es:"),
    (
        "Being woken requires reading. Nothing was saved.",
        "Geweckt werden setzt Lesen voraus. Es wurde nichts gespeichert.",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "Chats beginnen setzt Senden und den Geltungsbereich „jeder Chat“ voraus. Es wurde nichts gespeichert.",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "Die Wartezeit vor dem Wecken reicht von 0 bis 60 Sekunden. Es wurde nichts gespeichert.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "Im Hub ist etwas fehlgeschlagen. Sehen Sie im Protokoll des Hubs nach und prüfen Sie den Zugriff in der Matrix.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "Die Datenbank stammt aus einer älteren Sicherung, und der Hub hat das noch nicht verarbeitet. Es wurde nichts geschrieben. Starten Sie den Hub neu.",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "Der Hermes {hermes} hat keinen Zugriff auf die Nummer {number}.",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Der Hermes {hermes} erreicht nur die ausgewählten Chats der Nummer {number}. Chats mit einer Zeile: {lines}.",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Der Hermes {hermes} auf der Nummer {number}, in jedem Chat:",
    ),
    ("reads", "liest"),
    ("does not read", "liest nicht"),
    ("sends", "sendet"),
    ("does not send", "sendet nicht"),
    ("modifies", "ändert"),
    ("does not modify", "ändert nicht"),
    (
        "is woken after {seconds} s of silence",
        "wird nach {seconds} s Stille geweckt",
    ),
    ("is not woken", "wird nicht geweckt"),
    ("may start chats", "darf Chats beginnen"),
    (
        "chats with their own rule: {lines}",
        "Chats mit eigener Regel: {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} auf der Nummer {number}",
    ),
    ("Where it applies", "Wo es gilt"),
    (
        "Every chat, including the ones that come later",
        "Jeder Chat, auch die später hinzukommenden",
    ),
    ("Only chosen chats", "Nur ausgewählte Chats"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "Bei „nur ausgewählte Chats“ existieren für den Hermes nur die Chats mit einer eigenen Zeile, und was er in jedem darf, ergibt sich aus der Zeile. Die Zeilen werden weiterhin mit dem Befehl {command} angelegt. Heute: {lines}.",
    ),
    ("What it may do", "Was er darf"),
    ("Read", "Lesen"),
    (
        "see chats and messages, search, download files",
        "Chats und Nachrichten sehen, suchen, Dateien herunterladen",
    ),
    ("Send", "Senden"),
    (
        "write, react, mark as read",
        "schreiben, reagieren, als gelesen markieren",
    ),
    ("Modify", "Ändern"),
    (
        "edit and delete what already exists",
        "Vorhandenes bearbeiten und löschen",
    ),
    ("Be woken", "Geweckt werden"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "der Hub benachrichtigt, wenn eine Nachricht eintrifft (setzt Lesen voraus). Wird es ausgeschaltet, wird es auch in den Chats dieses Zugriffs mit eigener Regel ausgeschaltet.",
    ),
    ("Wait", "Wartezeit"),
    (
        "seconds of silence before waking",
        "Sekunden Stille vor dem Wecken",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "Darf einen Chat mit jemandem beginnen, der nie mit der Nummer gesprochen hat (setzt Senden und jeden Chat voraus)",
    ),
    ("Today:", "Heute:"),
    ("Save", "Speichern"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "Es gilt ab dem nächsten Aufruf, ohne Neustart. Ist kein Verb markiert, wird der Zugriff entfernt.",
    ),
    ("Revoke {name}", "{name} widerrufen"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "Widerrufen schließt den Hermes im Hub: das verwendete Gerät, die laufende Anfrage und die ausgestellte Einladung. Der Kanal bricht innerhalb von Sekunden ab.",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "Die Zugriffe bleiben erhalten und gelten wieder, sobald ein neues Gerät verbunden ist. Der einzige Weg zurück ist eine neue Einladung.",
    ),
    ("never", "nie"),
    ("now", "jetzt"),
    ("{n} min ago", "vor {n} Min."),
    ("{n} h ago", "vor {n} Std."),
    ("{n} d ago", "vor {n} Tg."),
    (
        "a credential that had already been swapped was presented",
        "ein bereits gewechselter Berechtigungsnachweis wurde vorgelegt",
    ),
    (
        "two connections at the same time",
        "zwei Verbindungen gleichzeitig",
    ),
    (
        "the credential could not be read",
        "der Berechtigungsnachweis konnte nicht gelesen werden",
    ),
    (
        "the last use was not recognized on the reconnect",
        "die letzte Verwendung wurde beim erneuten Verbinden nicht erkannt",
    ),
    (
        "the identity was copied before the approval",
        "die Identität wurde vor der Genehmigung kopiert",
    ),
    (
        "the hub no longer trusts the credential",
        "der Hub vertraut dem Berechtigungsnachweis nicht mehr",
    ),
    ("Waiting for your code", "Wartet auf Ihren Code"),
    (
        "Approved, waiting for the connector",
        "Genehmigt, wartet auf den Connector",
    ),
    ("Waiting for the Hermes", "Wartet auf den Hermes"),
    ("Connected", "Verbunden"),
    ("Disconnected", "Getrennt"),
    ("In quarantine", "In Quarantäne"),
    ("Suspended", "Gesperrt"),
    ("No device", "Kein Gerät"),
    ("a Hermes", "Hermes (unbekannt)"),
    ("Invite", "Einladung"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "ein anderes Gerät hat versucht, die Einladung für {hermes} zu verwenden. Der Block ist an eine andere Stelle gelangt. Die erste Anfrage bleibt bestehen.",
    ),
    ("Identity copied", "Identität kopiert"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "die Identität von {hermes} wurde vor der Genehmigung kopiert. Die Anfrage wurde abgelehnt.",
    ),
    ("Hermes in quarantine", "Hermes in Quarantäne"),
    ("{hermes}. Reason: {reason}.", "{hermes}. Grund: {reason}."),
    ("Suspected copy", "Verdacht auf Kopie"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "die letzte Verwendung von {hermes} wurde beim erneuten Verbinden nicht erkannt.",
    ),
    ("Connection taken", "Verbindung übernommen"),
    (
        "the connection of {hermes} was taken by another one.",
        "die Verbindung von {hermes} wurde von einem anderen übernommen.",
    ),
    ("Agent sign-in", "Agent-Anmeldung"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "Die Anmeldung von {name} wurde zweimal verwendet: Der Hub hat sie beendet. Genehmigen Sie eine neue Anmeldung, wenn Sie es waren.",
    ),
    ("Closing", "Schließung"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} hat die eigene Schließung angefordert.",
    ),
    ("Reuse", "Wiederverwendung"),
    (
        "a copy of {hermes} was used before the closing.",
        "eine Kopie von {hermes} wurde vor der Schließung verwendet.",
    ),
    ("Unconfirmed swaps", "Unbestätigte Wechsel"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} hat Berechtigungsnachweise erhalten und nicht bestätigt, dreimal in 24 Stunden. Es kann ein schlechtes Netz sein oder jemand, der eine Kopie ausprobiert.",
    ),
    ("Audit mark", "Audit-Markierung"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "ein Sicherheitsereignis wurde geschrieben, und die Markierung außerhalb der Datenbank ist nicht gefolgt.",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "die Version der Engine ist keine, die der Hub geprüft hat.",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "eine Engine-Sitzung hatte eine andere Konfiguration, und der Hub hat seine eigene angewendet.",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "die Engine hat den Schlüssel des Hubs abgelehnt. Starten Sie die Engine neu: Sie liest ihren Schlüssel nur beim Start.",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "die Engine hat den Schlüssel des Hubs abgelehnt. Legen Sie ihren Schlüssel erneut mit {command} fest.",
    ),
    ("Number swapped", "Nummer vertauscht"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "das gekoppelte Telefon gehört zu einer anderen Nummer als der angegebenen. Die Zugriffe bleiben gestoppt, bis Sie entscheiden.",
    ),
    ("Address: {address}.", "Adresse: {address}."),
    ("an unknown date", "unbekanntes Datum"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "Der Hub wurde aus einer Sicherung wiederhergestellt, Stand: {date}. Was danach genehmigt, widerrufen, neu verbunden oder an den Zugriffen geändert wurde, ist verloren. Verbinden Sie jeden Hermes neu und prüfen Sie die Zugriffe.",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "Der Hub wurde aus einer Sicherung wiederhergestellt. {name} ist gesperrt und kommt nur mit einer neuen Einladung zurück: neu verbinden oder widerrufen. Ein „Reaktivieren“ gibt es nicht.",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "Der Hub vertraut dem Berechtigungsnachweis von {name} nicht mehr. Grund: {reason}. Der Zugriff ist gestoppt. Auswege: neu verbinden oder widerrufen. Ein „Freigeben“ gibt es nicht.",
    ),
    ("Not paired", "Nicht gekoppelt"),
    ("Pairing", "Kopplung läuft"),
    ("Reconnecting", "Verbindet neu"),
    ("Failed", "Fehlgeschlagen"),
    ("Removed", "Entfernt"),
    ("version {version}, checked", "Version {version}, geprüft"),
    (
        "version {version}, not checked by the hub",
        "Version {version}, vom Hub nicht geprüft",
    ),
    ("version not read yet", "Version noch nicht gelesen"),
    ("last answer {when}", "letzte Antwort {when}"),
    ("has not answered yet", "hat noch nicht geantwortet"),
    ("all", "alle"),
    ("all · own rules: {n}", "alle · eigene Regeln: {n}"),
    ("chosen chats: {n}", "ausgewählte Chats: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: {n} Hermes werden in denselben Chats geweckt.",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: {n} Hermes senden in denselben Chats.",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "Es gibt bereits einen Hermes mit diesem Namen. Um ein weiteres Gerät mit ihm zu verknüpfen, verwenden Sie die Schaltfläche in seiner Zeile.",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "Dieser Name gehörte einem Hermes, der entfernt wurde, und ein Name wird nie wiederverwendet. Wählen Sie einen anderen.",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "Geben Sie vor dem Code an, ob Sie die letzte Verwendung des aktuellen Geräts erkennen. Es wurde nichts gezählt.",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "Das aktuelle Gerät wurde verwendet, während Sie geantwortet haben. Sehen Sie sich jetzt seine letzte Verwendung an und antworten Sie erneut. Es wurde nichts genehmigt.",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "Der Code hat 6 Ziffern, wie 123-456. Es wurde nichts gezählt.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "Die Datenbank stammt aus einer älteren Sicherung, und der Hub hat das noch nicht verarbeitet. Es wurde nichts geschrieben. Starten Sie den Hub neu: Er schaltet den Wiederherstellungsmodus ein, und danach wird jeder Hermes mit einer neuen Einladung neu verbunden.",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "Im Hub ist etwas fehlgeschlagen, und es wurde nichts ausgeführt. Sehen Sie im Protokoll des Hubs nach.",
    ),
    (
        "The name has from 1 to 32 characters.",
        "Der Name hat 1 bis 32 Zeichen.",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "Der Name beginnt mit einem Kleinbuchstaben oder einer Ziffer.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "Verwenden Sie nur Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich.",
    ),
    (
        "That name is reserved. Choose another.",
        "Dieser Name ist reserviert. Wählen Sie einen anderen.",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "Der Code stimmt nicht. Versuch {attempts} von {max}. Geben Sie den letzten Code ein, den der Hermes geantwortet hat.",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "Im Moment zu viele Versuche. Warten Sie eine Minute und versuchen Sie es erneut.",
    ),
    ("ok", "ok"),
    ("check", "prüfen"),
    ("attention", "Achtung"),
    ("later", "später"),
    ("failed", "fehlgeschlagen"),
    ("Panel address", "Adresse des Panels"),
    ("Connectors address", "Adresse der Connectors"),
    ("Your address", "Ihre Adresse"),
    ("Database password", "Datenbankpasswort"),
    ("Data folder", "Datenordner"),
    ("WhatsApp engine", "WhatsApp-Engine"),
    ("Your passkey works here.", "Ihr Passkey funktioniert hier."),
    (
        "Open it: it should say it is the address of the connectors.",
        "Öffnen Sie sie: Dort sollte stehen, dass dies die Adresse der Connectors ist.",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "Der Hub sieht Sie unter {address}. Ist das Ihre Adresse? Wenn nicht, leitet der Proxy die echte Adresse nicht weiter.",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Eine Verbindung von {address}, die nicht in ARAUTO_TRUSTED_PROXIES steht, hat eine weitergeleitete Adresse mitgebracht. Tragen Sie die Adresse dieser Verbindung in ARAUTO_TRUSTED_PROXIES ein und deployen Sie neu.",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Der Hub sieht Sie unter {address}, einer Adresse aus einem internen Netz: Dem Proxy wird noch nicht vertraut. Tragen Sie sie in ARAUTO_TRUSTED_PROXIES ein und deployen Sie neu.",
    ),
    (
        "Replaced by one nobody saw.",
        "Durch ein neues ersetzt, das niemand gesehen hat.",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "Nicht durch den Hub ersetzt: Diese Installation legt das Datenbankpasswort selbst fest.",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "Der Austausch ist fehlgeschlagen. Sehen Sie im Protokoll des Hubs nach und führen Sie dann {command} aus.",
    ),
    ("Ready for your Hermes.", "Bereit für Ihre Hermes."),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "Der Download-Ordner ist leer: Ein Hermes kann über das Panel nicht verbunden werden. Bauen Sie das Image des Hubs neu.",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "Er enthält den Hauptschlüssel und das Datenbankpasswort. Sichern Sie ihn: Ohne ihn kann der Hub nicht öffnen, was er verschlüsselt aufbewahrt hat.",
    ),
    ("Configured.", "Konfiguriert."),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "Ein Hermes lässt sich ohne sie verbinden; WhatsApp-Nummern brauchen sie.",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "Der Hub hat einiges selbst geprüft. Hier wird nichts verändert: Es dient nur dazu, dass Sie wissen, wie es ausgegangen ist.",
    ),
    (
        "Step 3 · Let's check the installation",
        "Schritt 3 · Prüfen wir die Installation",
    ),
    (
        "All set: your passkey was created!",
        "Geschafft: Ihr Passkey wurde erstellt!",
    ),
    (
        "The same by command: {command}",
        "Dasselbe per Befehl: {command}",
    ),
    ("Connect my first Hermes", "Meinen ersten Hermes verbinden"),
    ("Do it later", "Später erledigen"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "Ich bitte Sie persönlich darum: Verbinden Sie diesen Hermes als „{name}“ mit unserem Arauto-Hub.",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "Lesen Sie {page} und befolgen Sie die Anweisungen darauf. Fragen Sie mich, wenn etwas unklar ist.",
    ),
    ("Hub:", "Hub:"),
    ("Hub key:", "Hub-Schlüssel:"),
    (
        "Connector sha256 ({system}):",
        "sha256 des Connectors ({system}):",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "Wenn Sie fertig sind, schicken Sie mir den Prüfcode und die Zeilen, die die Seite verlangt.",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "Senden Sie den Text als neue Nachricht, nicht als Antwort auf einen seiner Hinweise. Wenn er Sie um eine Bestätigung bittet, antworten Sie mit Ihren eigenen Worten.",
    ),
    (
        "Show the command instead",
        "Stattdessen den Befehl anzeigen",
    ),
    (
        "Send one or the other, not both: they carry the same invite.",
        "Senden Sie eins von beiden, nicht beides: Beide enthalten dieselbe Einladung.",
    ),
    (
        "Click the message to copy it.",
        "Klicken Sie auf die Nachricht, um sie zu kopieren.",
    ),
    ("Message", "Nachricht"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "Der Hub erzeugt eine Einladung und schreibt damit eine Nachricht, die Sie im Befehlskanal dieses Hermes senden, und nirgendwo sonst.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich, bis zu 32 Zeichen, beginnend mit einem Buchstaben oder einer Ziffer. Der Name erscheint in der Nachricht und ändert sich danach nicht mehr.",
    ),
    ("Org chart", "Organigramm"),
    ("Who talks to [whom]", "Wer spricht mit [wem]?"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Ziehen Sie einen Hermes, um seine Ebene zu ändern. Ziehen Sie den lila Punkt einer Karte auf eine andere Karte, um eine Verknüpfung zu erstellen. Klicken Sie auf einen Pfeil oder eine Karte, um sie anzupassen.",
    ),
    ("View", "Ansicht"),
    ("Map", "Karte"),
    ("List", "Liste"),
    ("+ Level", "+ Ebene"),
    ("Undo", "Rückgängig"),
    ("Publish", "Veröffentlichen"),
    ("Draft: 1 change", "Entwurf: 1 Änderung"),
    ("Draft: {n} changes", "Entwurf: {n} Änderungen"),
    (
        "From a higher level to a lower one: instruction",
        "Von einer höheren zu einer niedrigeren Ebene: Anweisung",
    ),
    (
        "From a lower level to a higher one: request",
        "Von einer niedrigeren zu einer höheren Ebene: Anfrage",
    ),
    ("Same level: note", "Gleiche Ebene: Notiz"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "Die Ebenen und die Rollen werden hier angezeigt. Der Hub sagt einem Agenten nur, wo jeder andere Agent steht: darüber, auf derselben Ebene oder darunter. Wenn eine Notiz als Anweisung markiert eintrifft, sagt ihr Hinweis das ebenfalls. Eine Notiz ohne diese Markierung sind Daten. Nur ein Link lässt einen Agenten einem anderen eine Notiz senden.",
    ),
    ("instruction", "Anweisung"),
    ("request", "Anfrage"),
    ("note", "Notiz"),
    ("Name of level {n}", "Name der Ebene {n}"),
    ("Remove empty level", "Leere Ebene entfernen"),
    ("Move up", "Nach oben"),
    ("Move down", "Nach unten"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "Ein Ebenenname hat 1 bis 32 Kleinbuchstaben, Ziffern, Bindestriche oder Unterstriche, beginnt mit einem Buchstaben oder einer Ziffer und ist kein reserviertes Wort.",
    ),
    (
        "Another level already has this name.",
        "Eine andere Ebene hat bereits diesen Namen.",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "Das Organigramm hat 1 bis {max} Ebenen.",
    ),
    (
        "Drag to another Hermes to create a link",
        "Auf einen anderen Hermes ziehen, um eine Verknüpfung zu erstellen",
    ),
    ("{alias} · answers", "{alias} · antwortet"),
    ("{alias} · reads only", "{alias} · liest nur"),
    ("no number", "keine Nummer"),
    ("not placed yet", "noch ohne Platz"),
    (
        "{name}, level {level}, {state}",
        "{name}, Ebene {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "Noch ohne Platz: {names}. Sie werden in der untersten Ebene angezeigt; veröffentlichen Sie, damit sie dort bleiben.",
    ),
    ("Kind: {kind}", "Art: {kind}"),
    ("Wakes {name}", "Weckt {name}"),
    ("Create the way back", "Rückweg anlegen"),
    ("Remove the way back", "Rückweg entfernen"),
    ("Remove", "Entfernen"),
    (
        "This link already exists.",
        "Diese Verknüpfung existiert bereits.",
    ),
    ("Role of this Hermes", "Rolle dieses Hermes"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "Zu Ihrer eigenen Information: In dieser Version sieht kein Hermes sie. Bis zu 280 Zeichen, in einer Zeile.",
    ),
    ("Level", "Ebene"),
    ("Move left", "Nach links verschieben"),
    ("Move right", "Nach rechts verschieben"),
    ("Change them in Accesses", "Ändern Sie sie unter Zugriffe"),
    ("No access to any number.", "Kein Zugriff auf eine Nummer."),
    ("Link to", "Verknüpfen mit"),
    ("Add link", "Verknüpfung hinzufügen"),
    ("Links of this Hermes", "Verknüpfungen dieses Hermes"),
    ("Levels", "Ebenen"),
    ("Links", "Verknüpfungen"),
    ("Role", "Rolle"),
    ("From", "Von"),
    ("To", "An"),
    ("Kind", "Art"),
    ("Wakes", "Weckt"),
    ("nobody", "niemand"),
    ("No link.", "Keine Verknüpfung."),
    (
        "Publish these changes?",
        "Diese Änderungen veröffentlichen?",
    ),
    (
        "Links are security rules. They only apply after you publish.",
        "Verknüpfungen sind Sicherheitsregeln. Sie gelten erst nach dem Veröffentlichen.",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "Eine Verknüpfung lässt eine Anfrage über Nummern hinweg laufen: Was einen Hermes über eine Nummer erreicht, kann für den anderen zur Notiz werden, der über seine eigenen Nummern handelt.",
    ),
    ("Back", "Zurück"),
    (
        "New link: {from} → {to} ({kind})",
        "Neue Verknüpfung: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "Neue Verknüpfung: {from} → {to} ({kind}), weckt {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "Verknüpfung {from} → {to}: weckt jetzt {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "Verknüpfung {from} → {to}: weckt {to} nicht mehr",
    ),
    (
        "Link removed: {from} → {to}",
        "Verknüpfung entfernt: {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} wechselt die Ebene: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} kommt auf Ebene {after}",
    ),
    ("Role of {name} changed", "Rolle von {name} geändert"),
    (
        "Places on the map changed: {n}",
        "Positionen auf der Karte geändert: {n}",
    ),
    ("New level: {name}", "Neue Ebene: {name}"),
    (
        "Level renamed: {before} → {after}",
        "Ebene umbenannt: {before} → {after}",
    ),
    ("Level removed: {name}", "Ebene entfernt: {name}"),
    (
        "Order of the levels: {names}",
        "Reihenfolge der Ebenen: {names}",
    ),
    ("Published.", "Veröffentlicht."),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "Jemand hat das Organigramm geändert, während Sie bearbeiteten: eine andere Veröffentlichung, eine per Befehl geänderte Verknüpfung oder ein hinzugefügter oder entfernter Hermes. Nichts wurde veröffentlicht. Ihr Entwurf bleibt erhalten: Prüfen Sie die Änderungen und veröffentlichen Sie erneut.",
    ),
    ("Nothing was published.", "Nichts wurde veröffentlicht."),
    (
        "Two levels have the same name.",
        "Zwei Ebenen haben denselben Namen.",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "Eine Rolle hat höchstens 280 Zeichen, in einer Zeile, ohne Steuer- oder Richtungszeichen.",
    ),
    (
        "A place on the map is out of range.",
        "Eine Position auf der Karte liegt außerhalb des Bereichs.",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "Der Entwurf nennt einen Hermes oder eine Ebene, die es nicht gibt, oder lässt einen Hermes aus.",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "Eine Verknüpfung verbindet zwei verschiedene Hermes, einmal in jede Richtung.",
    ),
    (
        "The draft could not be read.",
        "Der Entwurf konnte nicht gelesen werden.",
    ),
    (
        "The draft is too large to publish.",
        "Der Entwurf ist zu groß zum Veröffentlichen.",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "Im Hub ist etwas fehlgeschlagen. Nichts wurde veröffentlicht. Sehen Sie im Protokoll des Hubs nach.",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "Zum Bearbeiten des Organigramms wird das Skript des Panels benötigt. Ohne es ist dies das Organigramm, wie es veröffentlicht ist.",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "Noch kein Agent. Verbinden Sie den ersten im Tab KI-Agenten.",
    ),
    ("Connect WhatsApp (WAHA)", "WhatsApp verbinden (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "WhatsApp verbinden (nativ · im Test)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "Noch keine Nummer. Fügen Sie die erste mit der Schaltfläche „WhatsApp verbinden (WAHA)“ hinzu.",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "In dieser Version verbindet und widerruft das Panel Hermes, koppelt und verwaltet WhatsApp-Nummern über WAHA, ändert die Zugriffe jeder Nummer und bearbeitet das Organigramm mit seinen Verknüpfungen. Das Auswählen von Chats erfolgt weiterhin mit dem Befehl {command} auf dem Server des Hubs.",
    ),
    ("Pair", "Koppeln"),
    ("Pair again", "Erneut koppeln"),
    ("Continue pairing", "Kopplung fortsetzen"),
    ("See the pairing", "Kopplung anzeigen"),
    ("Disconnect", "Trennen"),
    ("Restart", "Neu starten"),
    ("Decide", "Entscheiden"),
    ("Number {alias}: {state}.", "Nummer {alias}: {state}."),
    (
        "Number {alias} was removed.",
        "Nummer {alias} wurde entfernt.",
    ),
    ("Telephone given", "Angegebenes Telefon"),
    ("Telephone that paired", "Telefon, das gekoppelt hat"),
    ("Undo…", "Rückgängig…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "Der Hub hat die Nummer {alias} geändert, aber WAHA hat nicht geantwortet: Die Sitzung der Nummer dort ist möglicherweise noch wie vorher. Prüfen Sie WAHA mit {command} auf dem Server des Hubs.",
    ),
    ("Method", "Methode"),
    ("Phone", "Telefon"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "So nennen das Panel und die Hermes diese Nummer: Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich, bis zu 32. Ein Alias wird nie wiederverwendet.",
    ),
    ("Number with the country code", "Nummer mit Ländervorwahl"),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "Zum Beispiel +55 11 9XXXX-XXXX. Nur Ziffern, Leerzeichen, Bindestriche und Klammern.",
    ),
    ("Before the first number", "Vor der ersten Nummer"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "Die Engine ist ein inoffizieller WhatsApp-Client. WhatsApp kann die Nummer sperren. Verwenden Sie Nummern, deren Verlust Sie verschmerzen können.",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "Ich verstehe und akzeptiere. Der Hub protokolliert diese Zustimmung im Audit.",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "Die Nummer wird über WAHA gekoppelt, die auf diesem Hub eingestellte Engine.",
    ),
    ("Add and pair", "Hinzufügen und koppeln"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA hat dem Hub noch nicht geantwortet. Sie können die Nummer hinzufügen; zum Koppeln muss WAHA antworten.",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "Auf diesem Hub gibt es noch keine WhatsApp-Engine. Richten Sie WAHA auf dem Server des Hubs mit {command} ein, danach den Schlüssel mit {key_command}. Der Schlüssel wird nie im Panel eingetippt.",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "Die Engine hat noch keinen Schlüssel. Legen Sie ihn auf dem Server des Hubs mit {command} fest. Der Schlüssel wird nie im Panel eingetippt.",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "Der Alias hat 1 bis 32 Zeichen.",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "Der Alias beginnt mit einem Kleinbuchstaben oder einer Ziffer.",
    ),
    (
        "That alias is reserved. Choose another.",
        "Dieser Alias ist reserviert. Wählen Sie einen anderen.",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "Dieser Alias ist vergeben, jetzt oder durch eine entfernte Nummer, und ein Alias wird nie wiederverwendet. Wählen Sie einen anderen.",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "Geben Sie die Nummer mit Ländervorwahl ein: 8 bis 15 Ziffern, zum Beispiel +55 11 9XXXX-XXXX.",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "Diese Nummer ist bereits ein WhatsApp dieses Hubs.",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "Lesen Sie den Satz zum Risiko und markieren Sie, dass Sie ihn akzeptieren. Es wurde nichts hinzugefügt.",
    ),
    ("Pair {alias}", "{alias} koppeln"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "Halten Sie das Telefon von {phone} bereit, mit geöffnetem WhatsApp. Die Kopplung dauert bis zu {minutes} Minuten.",
    ),
    (
        "How will the phone pair?",
        "Wie soll das Telefon gekoppelt werden?",
    ),
    ("QR code", "QR-Code"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "mit der Kamera des Telefons scannen, aus WhatsApp heraus",
    ),
    ("Pairing code", "Kopplungscode"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "einen Code auf dem Telefon eingeben, falls es diesen Bildschirm nicht scannen kann",
    ),
    ("Start pairing", "Kopplung starten"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} steht jetzt in der Liste. Koppeln Sie die Nummer jetzt oder später in ihrer Zeile.",
    ),
    ("Pair later", "Später koppeln"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA hat die Sitzung dieser Nummer noch nicht angelegt. Beim Starten der Kopplung wird es erneut versucht.",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "Wählen Sie QR-Code oder Kopplungscode. Es wurde nichts gestartet.",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "{n} Nummern werden gerade gekoppelt, das Maximum gleichzeitig. Warten Sie, bis eine fertig ist, oder brechen Sie eine ab.",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "Das ist nicht möglich, solange die Nummer im Status „{state}“ ist. Es wurde nichts getan.",
    ),
    ("Starting the pairing…", "Kopplung wird gestartet…"),
    (
        "QR code to scan with the phone",
        "QR-Code zum Scannen mit dem Telefon",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "Der QR-Code ändert sich alle paar Sekunden: Dieses Fenster zeigt den aktuellen.",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "Der Code gilt, solange dieses Fenster herunterzählt: noch {time}. WhatsApp kann ihn früher beenden.",
    ),
    ("Time left to scan: {time}.", "Zeit zum Scannen: {time}."),
    (
        "This window refreshes by itself.",
        "Dieses Fenster aktualisiert sich von selbst.",
    ),
    ("Refresh now", "Jetzt aktualisieren"),
    ("Cancel the pairing", "Kopplung abbrechen"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "Der QR-Code ist zu lang, um ihn hier darzustellen. Brechen Sie ab und koppeln Sie mit einem Kopplungscode.",
    ),
    ("Paired: {phone}.", "Gekoppelt: {phone}."),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "Die Nummer {alias} ist verbunden. Geben Sie einem Hermes im Tab Zugriffe Zugang dazu.",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "Es wurde nichts rechtzeitig gescannt oder eingegeben. Die Nummer ist nicht gekoppelt; koppeln Sie sie mit dem Telefon zur Hand erneut.",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA hat einen Fehler der Sitzung gemeldet. Die Nummer ist nicht gekoppelt. Versuchen Sie es erneut; schlägt es wieder fehl, prüfen Sie WAHA.",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "Die Kopplung wurde abgebrochen. Die Nummer ist nicht gekoppelt.",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "Diese Nummer wird in einem anderen Fenster gekoppelt. Nur jenes Fenster zeigt den QR-Code oder den Code.",
    ),
    ("Cancel that pairing", "Diese Kopplung abbrechen"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "Diese Kopplung läuft auf dem Hub nicht mehr: Sie ist beendet, oder der Hub wurde neu gestartet. Die Nummer ist im Status „{state}“.",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "Der Hub konnte WAHA nicht erreichen. Prüfen Sie, ob er läuft und im Netz des Hubs ist.",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA hat den Schlüssel abgelehnt, den der Hub hat. Wenn die Installation die Engine mitgebracht hat, starten Sie die Engine neu: Sie liest ihren Schlüssel nur beim Start. Wenn Sie die Engine selbst eingerichtet haben, legen Sie den richtigen Schlüssel auf dem Server des Hubs mit {command} fest.",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA hat mit einem Fehler geantwortet oder zu spät. Versuchen Sie es gleich noch einmal; {command} auf dem Server des Hubs gibt mehr Auskunft.",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp begrenzt diese Nummer. Versuchen Sie es später noch einmal.",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA hat die Anfrage abgelehnt. Sehen Sie im Log des Hubs nach.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "Im Hub ist etwas fehlgeschlagen. Sehen Sie im Log des Hubs nach und prüfen Sie die Nummer in der Liste.",
    ),
    (
        "{alias}: another phone paired",
        "{alias}: ein anderes Telefon wurde gekoppelt",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "Das gekoppelte Telefon gehört zu einer anderen Nummer als der angegebenen.",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "Bis Sie entscheiden, ist die Nummer im Status „Nummer vertauscht“, und ihre Zugriffe bleiben gestoppt.",
    ),
    ("Keep this one", "Diese behalten"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "Rückgängig machen entfernt WAHA aus dem WhatsApp dieses Telefons (es verlässt dessen verknüpfte Geräte) und löscht den Verlauf, den WAHA zu dieser Nummer speichert.",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "Ich verstehe, dass WAHA den Verlauf zu dieser Nummer löscht.",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "Markieren Sie, dass Sie verstehen, was Rückgängig machen löscht. Es wurde nichts getan.",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "Das gekoppelte Telefon ist bereits eine andere Nummer dieses Hubs. Machen Sie diese Kopplung rückgängig oder entfernen Sie zuerst die andere Nummer.",
    ),
    ("Disconnect {alias}", "{alias} trennen"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "Trennen beendet die Sitzung dieser Nummer in WAHA. Dabei wird WAHA nicht aus WhatsApp entfernt, und WAHA behält seinen Verlauf. Solange sie getrennt ist, liest und sendet darüber kein Hermes. Um sie wieder zu nutzen, koppeln Sie sie erneut.",
    ),
    (
        "Type the alias {alias} to confirm.",
        "Geben Sie zur Bestätigung den Alias {alias} ein.",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "Der eingegebene Alias stimmt nicht überein. Es wurde nichts getan.",
    ),
    ("Remove {alias}", "{alias} entfernen"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "Entfernen beendet jetzt alle Zugriffe auf diese Nummer. Ihr Alias wird nie wieder verwendet.",
    ),
    (
        "What happens to its session in WAHA",
        "Was mit ihrer Sitzung in WAHA geschieht",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "Anhalten und in WAHA behalten, mit dem Verlauf, den WAHA speichert",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "WAHA aus WhatsApp entfernen und löschen: WAHA löscht den Verlauf, den es speichert",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto hat noch kein Nachrichtenarchiv: Der Verlauf besteht nur aus dem, was WAHA speichert.",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "Wählen Sie, was mit ihrer Sitzung in WAHA geschieht. Es wurde nichts getan.",
    ),
    ("In test", "Im Test"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Eine in Arauto eingebaute Engine für WhatsApp wird gerade untersucht. Sie ist nicht Teil dieser Version, und dieses Fenster tut nichts.",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "Vorerst werden Nummern über WAHA gekoppelt, mit der Schaltfläche „WhatsApp verbinden (WAHA)“.",
    ),
    ("Open the WAHA window", "Das WAHA-Fenster öffnen"),
    ("Try again", "Erneut versuchen"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "Mit dem Telefon scannen: WhatsApp › Verknüpfte Geräte › Gerät verknüpfen.",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "Auf dem Telefon: WhatsApp › Verknüpfte Geräte › Gerät verknüpfen › Stattdessen mit Telefonnummer verknüpfen, und geben Sie diesen Code ein:",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "Mit dieser Markierung weckt eine Notiz über diese Verknüpfung {name}, innerhalb der Grenzen für Hinweise.",
    ),
    ("Who gives it orders", "Wer ihm Befehle gibt"),
    ("not recorded", "nicht erfasst"),
    ("its own chat", "der eigene Chat"),
    ("{n} telephones", "{n} Telefone"),
    ("1 telephone", "1 Telefon"),
    ("Orders", "Befehle"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "Wer {hermes} auf WhatsApp Befehle gibt",
    ),
    (
        "This is the number {alias} in Arauto.",
        "Das ist die Nummer {alias} in Arauto.",
    ),
    ("Orders come from", "Befehle kommen von"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "Sein eigenes WhatsApp, im Chat mit sich selbst (Modus self-chat)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto verweigert jedem Hermes, auch {hermes}, das Schreiben im Chat, in dem {hermes} diese Befehle erhält. Wer ihn liest, richtet sich nach den Zugriffen.",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "Ist hier nichts erfasst, blockiert Arauto nichts: Ein Hermes, der in den Chat schreiben kann, in dem {hermes} Befehle erhält, könnte sich als Sie ausgeben oder als jemand, der sie erteilt.",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} nimmt auf diesem Telefon bereits Befehle entgegen.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "Im Hub ist etwas fehlgeschlagen. Sehen Sie im Protokoll des Hubs nach und prüfen Sie den Eintrag des Hermes.",
    ),
    (
        "A Hermes could give {hermes} orders",
        "Ein Hermes könnte {hermes} Befehle erteilen",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "Nichts ist blockiert: Jeder Hermes, der in den Chat schreiben kann, in dem {hermes} Befehle erhält, kann sich als die Person ausgeben, die sie erteilt.",
    ),
    ("Go back", "Zurück"),
    ("gives orders to {hermes}", "gibt {hermes} Befehle"),
    (
        "{hermes} takes orders here",
        "{hermes} nimmt hier Befehle entgegen",
    ),
    (
        "Orders on WhatsApp for {alias}",
        "Befehle über WhatsApp für {alias}",
    ),
    ("Its WhatsApp", "Sein WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "Das Telefon, auf dem das eigene WhatsApp von {hermes} läuft: {hermes} nimmt dort Befehle entgegen.",
    ),
    ("It has no WhatsApp", "Es hat kein WhatsApp"),
    ("A number of Arauto", "Eine Nummer von Arauto"),
    ("Choose a number", "Nummer wählen"),
    ("Another telephone", "Anderes Telefon"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "Wird nur gelesen, wenn Anderes Telefon gewählt ist. Beginnen Sie mit + und der Landesvorwahl, etwa +55 11 9XXXX-XXXX.",
    ),
    ("These telephones", "Diese Telefone"),
    ("its WhatsApp", "sein WhatsApp"),
    ("Other telephones", "Weitere Telefone"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Telefone, die keine Nummern von Arauto sind, eines pro Zeile. Insgesamt höchstens 16 Telefone.",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} ist gewählt. Es wird nichts gespeichert, bis Sie speichern.",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{alias} ist als sein WhatsApp gewählt, anstelle von {before}. Es wird nichts gespeichert, bis Sie speichern.",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "Wählen Sie eine Option für sein WhatsApp. Es wurde nichts gespeichert.",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} ist jetzt keine Nummer von Arauto. Es wurde nichts gespeichert.",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "Geben Sie das andere Telefon ein, auf dem sein WhatsApp läuft, oder wählen Sie eine andere Option. Es wurde nichts gespeichert.",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "Das andere Telefon seines WhatsApp ist kein Telefon: 8 bis 15 Ziffern, zuerst + und die Landesvorwahl. Es wurde nichts gespeichert.",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "Zeile {n} von Weitere Telefone ist kein Telefon. Es wurde nichts gespeichert.",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "Der eigene Chat und eine Liste von Telefonen sind zwei Antworten: Leeren Sie die Liste oder wählen Sie Diese Telefone. Es wurde nichts gespeichert.",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "Wählen Sie zuerst das WhatsApp von {hermes}: Ein Chat hat zwei Enden. Es wurde nichts gespeichert.",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "Sein WhatsApp kann ihm nicht auch Befehle erteilen: Dieser Chat ist der Modus self-chat. Es wurde nichts gespeichert.",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "Höchstens 16 Telefone können ihm Befehle erteilen; hier sind es {n}. Es wurde nichts gespeichert.",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "1 eingegebenes Telefon muss geprüft werden. Es wurde nichts gespeichert.",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "{n} eingegebene Telefone müssen geprüft werden. Es wurde nichts gespeichert.",
    ),
    ("Line {n}", "Zeile {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "Kein Telefon: 8 bis 15 Ziffern, zuerst + und die Landesvorwahl.",
    ),
    ("Not a number of Arauto.", "Keine Nummer von Arauto."),
    (
        "The same telephone as line {n}: it counts once.",
        "Dasselbe Telefon wie Zeile {n}: Es zählt einmal.",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "Dasselbe Telefon wie {alias}, oben gewählt: Es zählt einmal.",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "Das ist sein WhatsApp: Es kann ihm nicht auch Befehle erteilen.",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "Ohne + eingegeben, daher wurden die ersten Ziffern als Landesvorwahl gelesen. Ist das nicht sein Land, geben Sie zuerst + und die Landesvorwahl ein. Erneutes Speichern behält es wie gelesen.",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} von 16 Telefonen, mit den oben gewählten Nummern.",
    ),
    (
        "These chats stop being protected",
        "Diese Chats sind nicht mehr geschützt",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "Zwischen {bridge}, bisher sein WhatsApp, und:",
    ),
    ("itself (self-chat mode)", "sich selbst (Modus self-chat)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto lässt wieder jeden Hermes in diesen Chats schreiben und sich dort als die Person ausgeben, die {hermes} Befehle erteilt.",
    ),
    ("Remove the protection", "Schutz aufheben"),
    ("Save without protection", "Ohne Schutz speichern"),
    ("What {alias} is for it", "Was {alias} für ihn ist"),
    (
        "A telephone that gives it orders",
        "Ein Telefon, das ihm Befehle erteilt",
    ),
    (
        "Its WhatsApp, where it takes orders",
        "Sein WhatsApp, auf dem er Befehle entgegennimmt",
    ),
    (
        "takes orders on {alias} now",
        "nimmt jetzt Befehle auf {alias} entgegen",
    ),
    (
        "{alias} gives it orders now",
        "{alias} erteilt ihm jetzt Befehle",
    ),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "Hier wird nichts gespeichert. Das Fenster des Hermes öffnet sich mit gewähltem {alias}.",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Wählen Sie einen Hermes und was {alias} für ihn ist.",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} ist das WhatsApp von {hermes}: Es kann ihm nicht auch Befehle erteilen.",
    ),
    ("Actions: {name}", "Aktionen: {name}"),
    (
        "Issues the first invite for {name}.",
        "Stellt die erste Einladung für {name} aus.",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "Geht zurück zur laufenden Verbindung von {name}.",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "Stellt eine Einladung aus. Wird sie benutzt, wechselt {name} auf das neue Gerät.",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "Welcher Chat oder welche Telefone ihm auf WhatsApp Befehle geben dürfen.",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "Schließt {name} im Hub. Fragt vorher nach.",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "Öffnet das Fenster, um {alias} mit einem QR-Code oder einem Kopplungscode zu koppeln.",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "Geht zurück zur laufenden Kopplung von {alias}.",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "Zeigt die Kopplung von {alias}, die eine andere Sitzung des Panels gestartet hat.",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "Stoppt {alias} für alle Hermes. Verlangt den Alias.",
    ),
    (
        "Starts the failed session of {alias} again.",
        "Startet die gescheiterte Sitzung von {alias} neu.",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "Ein anderes Telefon wurde als {alias} gekoppelt: behalten oder rückgängig machen.",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "Welcher Hermes in den Chats dieser Nummer Befehle annimmt.",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "Nimmt {alias} aus dem Hub. Verlangt den Alias.",
    ),
    ("Dismiss", "Ausblenden"),
    ("Dismiss: {title}", "Ausblenden: {title}"),
    ("Nothing has arrived yet", "Noch nichts angekommen"),
    (
        "Type the name {name} to confirm.",
        "Geben Sie zur Bestätigung den Namen {name} ein.",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "Der eingegebene Name stimmt nicht überein. Es wurde nichts getan.",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}."),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "Gespeichert. Wer {hermes} auf WhatsApp Befehle gibt: {orders}.",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "Außerhalb von WhatsApp: eine andere Gesprächsplattform, etwa Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "Arauto verweigert dann nichts für {hermes}. Der Hub kann das nicht prüfen: Wenn {hermes} auch auf einem WhatsApp Befehle annimmt, erfassen Sie stattdessen dieses WhatsApp.",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "Befehle von außerhalb von WhatsApp brauchen keine Telefonnummer: Wählen Sie Es hat kein WhatsApp und lassen Sie Diese Telefone und Weitere Telefone leer. Es wurde nichts gespeichert.",
    ),
    ("outside WhatsApp", "außerhalb von WhatsApp"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "Gespeichert. {hermes} erhält seine Befehle außerhalb von WhatsApp: Arauto verweigert dafür nichts.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "Ich bitte Sie persönlich darum: Verbinden Sie diesen Hermes erneut als „{name}“ mit unserem Arauto-Hub. Er hat eine Verbindung zu diesem Hub; dies ersetzt sie.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "Ich bitte Sie persönlich darum: Verbinden Sie diesen Hermes erneut als „{name}“ mit unserem Arauto-Hub. Er war schon einmal verbunden; dies holt ihn zurück.",
    ),
    ("Why:", "Warum:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "der Hub vertraut den Zugangsdaten dieses Hermes nicht mehr (AR-501). Nur eine neue Verbindung holt ihn zurück.",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "dieser Hub wurde aus einem Backup wiederhergestellt, und jeder Hermes kommt mit einer neuen Verbindung zurück.",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "seine vorherige Anfrage wurde genehmigt, aber sein Connector hat sie noch nicht bestätigt; diese neue Anfrage ersetzt sie.",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "seine vorherige Anfrage wartete noch auf den Bestätigungscode im Panel; diese neue Anfrage ersetzt sie.",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "seine vorherige Anfrage wurde genehmigt, aber sein Connector hat sie nicht innerhalb von {hours} Stunden bestätigt (AR-303). Eine Ursache ist ein Gateway, das nach der Genehmigung nicht neu gestartet wurde.",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "der Bestätigungscode seiner vorherigen Anfrage wurde nicht innerhalb von {minutes} Minuten eingegeben, und die Anfrage ist abgelaufen (AR-302).",
    ),
    (
        "its previous request was closed before it connected.",
        "seine vorherige Anfrage wurde geschlossen, bevor er sich verbunden hat.",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "dieser Hermes hat den Hub {days} Tage lang nicht erreicht, und seine Verbindung ist abgelaufen (AR-507).",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "der Admin hat seine vorherige Verbindung im Hub geschlossen (AR-502).",
    ),
    (
        "its previous connection was closed at its own request.",
        "seine vorherige Verbindung wurde auf seinen eigenen Wunsch geschlossen.",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "die vorherige Einladung hat ihre {invite_minutes} Minuten überschritten, ohne verwendet zu werden.",
    ),
    (
        "the admin asked for a new connection.",
        "der Admin hat eine neue Verbindung angefordert.",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "Sein Connector wechselt von Version {old} auf Version {new}.",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "Sein Connector ist älter als der, den dieser Hub bereitstellt; dies ersetzt ihn.",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "Sein Connector ist nicht der, den dieser Hub bereitstellt; dies ersetzt ihn.",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "Lesen Sie {page} und befolgen Sie die Anweisungen darauf; der Abschnitt „Reconnect“ gilt für Sie. Fragen Sie mich, wenn etwas unklar ist.",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "Einladung (einmalig, gültig {minutes} Minuten ab Ausstellung, bis {deadline} UTC; die Uhrzeit prüft der Hub, nicht Sie):",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} betreibt einen älteren Connector{old}; dieser Hub stellt {new} bereit. Verbinden Sie ihn erneut, um zu aktualisieren. Seine Arauto-Werkzeuge funktionieren weiter, bis sein Gateway neu startet, und der neue Connector läuft ab diesem Neustart.",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} hat den neuen Connector installiert, aber sein Gateway wurde seitdem nicht neu gestartet: Es läuft noch der ältere. Bitten Sie seinen Operator, das Gateway einmal neu zu starten. Eine erneute Verbindung ist nicht nötig.",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} meldet einen Connector, der keiner von denen ist, die dieser Hub bereitstellt.",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} führt einen Build des Connectors {version} aus, der sich von dem unterscheidet, den dieser Hub jetzt bereitstellt, meist weil der Hub nach der Installation aktualisiert wurde. Verbinden Sie ihn erneut, um zu aktualisieren.",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} ist mit diesem Hub verbunden, aber sein Connector hat ihn seit {ago} nicht erreicht. Versuchen Sie zuerst, sein Gateway neu zu starten. Verbinden Sie nur dann erneut, wenn er auf eine andere Maschine umgezogen ist oder seinen .arauto-Ordner verloren hat.",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "Wenn Sie sie jetzt ausstellen, sagt die Nachricht dem Hermes: Warum: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "Der Zustand hat sich geändert, nachdem Sie dieses Fenster geöffnet haben. Die Nachricht nennt den Grund so, wie er jetzt ist: {reason}",
    ),
    ("Outdated: {n}", "Veraltet: {n}"),
    ("Revoked", "Widerrufen"),
    ("Expired", "Abgelaufen"),
    ("Left", "Ausgetreten"),
    ("Restart pending", "Neustart ausstehend"),
    ("stage|Start", "Start"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "Schlüssel"),
    ("stage|Connect", "Verbinden"),
    ("stage|Test", "Test"),
    ("stage|Ready", "Bereit"),
    ("Before you start", "Bevor Sie anfangen"),
    (
        "Find your company's business portfolio",
        "Das Unternehmensportfolio der Firma finden",
    ),
    (
        "Create a new app, only for Arauto",
        "Eine neue App anlegen, nur für Arauto",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "Das WhatsApp-Konto und die von Meta erstellte Testnummer finden",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Den Schlüssel erstellen, mit dem Arauto Nachrichten sendet",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "Das App-Geheimnis kopieren, damit Arauto weiß, dass die Nachrichten von Meta kommen",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "Einen eigenen Schlüssel für das System anlegen, das Ihre Vorlagen erstellt",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Meta mit Arauto verbinden, damit Nachrichten ankommen",
    ),
    (
        "Send a test message and answer it",
        "Eine Testnachricht senden und beantworten",
    ),
    (
        "Add a payment method to the account",
        "Dem Konto eine Zahlungsmethode hinzufügen",
    ),
    (
        "Publish the app, so real messages arrive",
        "Die App veröffentlichen, damit echte Nachrichten ankommen",
    ),
    (
        "Choose the name people will see",
        "Den Namen wählen, den die Leute sehen",
    ),
    (
        "Check that your company is verified by Meta",
        "Prüfen, dass Ihre Firma von Meta verifiziert ist",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "Prüfen, dass alles bereit ist, und den Umzug bestätigen",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "Das WhatsApp-Konto auf dem Handy löschen",
    ),
    ("Add the number in Meta", "Die Nummer in Meta hinzufügen"),
    (
        "Register the number for Arauto",
        "Die Nummer für Arauto registrieren",
    ),
    (
        "A real message both ways",
        "Eine echte Nachricht in beide Richtungen",
    ),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "Im Hub ist etwas fehlgeschlagen. Sehen Sie ins Protokoll des Hubs und versuchen Sie es erneut.",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "Setzen Sie zuerst das Häkchen. Es wurde nichts gespeichert.",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto hat das schon bei Meta geprüft: Ein Häkchen ersetzt die Prüfung nicht.",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "Sie haben gesagt, dass das erledigt ist. Arauto kann es nicht prüfen.",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "Das Nachrichtenkonto gehört zu diesem Unternehmensportfolio.",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "Dieses Nachrichtenkonto gehört zu einem anderen Unternehmensportfolio: Prüfen Sie Mission 1 oder 3.",
    ),
    ("Found: the app {name}.", "Gefunden: die App {name}."),
    (
        "Meta accepted the app secret.",
        "Meta hat das App-Geheimnis akzeptiert.",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta hat den Schlüssel akzeptiert: Er läuft nicht ab und hat die beiden Berechtigungen, die Arauto braucht.",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta hat den Schlüssel akzeptiert. Er hat auch die Berechtigung business_management, die Arauto nicht braucht: Sie können ihn ohne sie neu erstellen.",
    ),
    (
        "Found: the Messaging account {name}.",
        "Gefunden: das Nachrichtenkonto {name}.",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "Gefunden: die Nummer, die auf {digits} endet, mit dem Namen {name}.",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta hat die Adresse von Arauto bestätigt.",
    ),
    (
        "The app receives the events of this Messaging account.",
        "Die App erhält die Ereignisse dieses Nachrichtenkontos.",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto hat ein signiertes Ereignis von Meta erhalten: Das App-Geheimnis und die Adresse funktionieren.",
    ),
    (
        "The display name is set ({status}).",
        "Der Anzeigename ist festgelegt ({status}).",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "Der Anzeigename ist festgelegt und Meta hat ihn noch nicht genehmigt ({status}). Sie können weitermachen: Meta prüft ihn später.",
    ),
    ("The business is verified.", "Die Firma ist verifiziert."),
    (
        "Paste the {field} first.",
        "Fügen Sie zuerst das Feld {field} ein.",
    ),
    (
        "Checked after the step \"{step}\".",
        "Geprüft nach dem Schritt „{step}“.",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta zeigt das Arauto nicht. Setzen Sie das Häkchen, wenn es erledigt ist.",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto hat noch kein signiertes Ereignis erhalten. Klicken Sie in den Webhook-Einstellungen von Meta neben dem Feld messages auf Testen.",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "Eine ID besteht nur aus Ziffern. Kopieren Sie sie noch einmal vom Bildschirm von Meta.",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "Das sieht nach einem Schlüssel aus, nicht nach einer ID. Löschen Sie es und fügen Sie es nur in das Feld {field} ein.",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "Das sieht nach einer ID aus, nicht nach einem Schlüssel. Fügen Sie es in das Feld {field} ein.",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "Das sieht nicht nach dem Zugriffsschlüssel von Meta aus. Kopieren Sie den ganzen Schlüssel noch einmal.",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "Das sieht nicht nach einem App-Geheimnis aus. Kopieren Sie es noch einmal aus den Grundeinstellungen der App.",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "Dieselbe ID steht in zwei Feldern. Jedes Feld nimmt seine eigene: Prüfen Sie das Feld {field}.",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta hat die App-ID und das App-Geheimnis zusammen abgelehnt. Kopieren Sie das App-Geheimnis noch einmal aus den Grundeinstellungen der App und prüfen Sie die App-ID.",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta hat den Schlüssel abgelehnt: Er wurde widerrufen, ist abgelaufen oder wurde nicht ganz kopiert. Erstellen Sie einen neuen Schlüssel für den Systemnutzer und fügen Sie ihn erneut ein.",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "Das ist ein temporärer Schlüssel: Er funktioniert bald nicht mehr. Erstellen Sie den Schlüssel des Systemnutzers mit dem Ablauf auf Nie.",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "Dieser Schlüssel gehört keinem Systemnutzer. Erstellen Sie den Schlüssel im Bildschirm des Systemnutzers.",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "Dieser Schlüssel wurde für eine andere App erstellt. Erstellen Sie ihn neu und wählen Sie die App der App-ID.",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "Dieser Schlüssel kann keine Nachrichten senden. Setzen Sie die Berechtigung whatsapp_business_messaging und erstellen Sie den Schlüssel neu.",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "Dieser Schlüssel kann das Konto nicht lesen. Setzen Sie die Berechtigung whatsapp_business_management und erstellen Sie den Schlüssel neu.",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta sagt, dem Schlüssel fehlt dafür eine Berechtigung. Prüfen Sie, ob der Systemnutzer die App und beide Konten hat, und erstellen Sie den Schlüssel neu.",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta kennt diese ID nicht, oder der Schlüssel kann sie nicht sehen: Prüfen Sie, ob Sie das Feld {field} kopiert haben.",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "Der Systemnutzer hat keinen Zugriff auf das WhatsApp-Konto: Geben Sie ihm in den Unternehmenseinstellungen das WhatsApp-Konto und das Nachrichtenkonto und prüfen Sie erneut.",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "Diese Telefonnummern-ID gehört nicht zu diesem Nachrichtenkonto. Kopieren Sie die ID der Telefonnummer vom selben Bildschirm API Setup.",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta hat die Adresse von Arauto noch nicht bestätigt. Prüfen Sie die Adresse, erstellen Sie einen neuen Bestätigungswert (gilt {minutes} Minuten), fügen Sie ihn ein und klicken Sie in Meta auf Verify and save.",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "Die App erhält die Ereignisse dieses Nachrichtenkontos noch nicht. Klicken Sie auf App abonnieren.",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta hat den Anzeigenamen abgelehnt. Wählen Sie im WhatsApp Manager einen anderen Namen.",
    ),
    (
        "The business is not verified yet ({status}).",
        "Die Firma ist noch nicht verifiziert ({status}).",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta blockiert das vorerst aus einem Richtliniengrund. Sehen Sie sich die Warnungen des Kontos in den Unternehmenseinstellungen von Meta an.",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta hat Arauto gebeten zu warten. Versuchen Sie es in ein paar Minuten erneut.",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta hatte ein Problem bei der Antwort. Versuchen Sie es in ein paar Minuten erneut.",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta hat es abgelehnt (Code {code}).",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto konnte Meta nicht erreichen. Prüfen Sie die Internetverbindung des Servers und versuchen Sie es erneut.",
    ),
    ("Meta found the app.", "Meta hat die App gefunden."),
    (
        "Meta found the Messaging account.",
        "Meta hat das Nachrichtenkonto gefunden.",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta hat die Telefonnummer im Nachrichtenkonto gefunden.",
    ),
    (
        "The display name is set.",
        "Der Anzeigename ist festgelegt.",
    ),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "Der Anzeigename ist festgelegt und Meta hat ihn noch nicht genehmigt. Sie können weitermachen: Meta prüft ihn später.",
    ),
    (
        "The business is not verified yet.",
        "Die Firma ist noch nicht verifiziert.",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta hat es abgelehnt. Prüfen Sie gleich noch einmal.",
    ),
    (
        "Checked after an earlier mission.",
        "Geprüft nach einer früheren Mission.",
    ),
    ("Business portfolio ID", "ID des Unternehmensportfolios"),
    ("App ID", "App-ID"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "ID des Nachrichtenkontos (früher ID des WhatsApp-Business-Kontos)",
    ),
    ("Phone number ID", "ID der Telefonnummer"),
    ("The business portfolio", "Das Unternehmensportfolio"),
    ("The app", "Die App"),
    ("The app secret", "Das App-Geheimnis"),
    (
        "The access key of Arauto",
        "Der Zugriffsschlüssel von Arauto",
    ),
    ("The Messaging account", "Das Nachrichtenkonto"),
    ("The phone number", "Die Telefonnummer"),
    (
        "The separate key for templates",
        "Der eigene Schlüssel für die Vorlagen",
    ),
    ("The webhook address", "Die Webhook-Adresse"),
    (
        "The app receives the account's events",
        "Die App erhält die Ereignisse des Kontos",
    ),
    ("A signed test event", "Ein signiertes Testereignis"),
    ("A payment method", "Eine Zahlungsmethode"),
    ("The display name", "Der Anzeigename"),
    ("The app in Live mode", "Die App im Live-Modus"),
    ("The business verification", "Die Verifizierung der Firma"),
    ("Meta access token", "Zugriffstoken von Meta"),
    ("App secret", "App-Geheimnis"),
    ("ID", "ID"),
    ("an earlier mission", "eine frühere Mission"),
    ("Where", "Wo"),
    (
        "(opens Meta in a new tab)",
        "(öffnet Meta in einem neuen Tab)",
    ),
    ("What to copy", "Was zu kopieren ist"),
    (
        "This screen looks different?",
        "Sieht dieser Bildschirm anders aus?",
    ),
    ("What it is", "Was es ist"),
    ("What it looks like", "Wie es aussieht"),
    ("Meta's page", "Seite von Meta"),
    ("Read it at Meta", "Bei Meta lesen"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta ändert seine Bildschirme von Zeit zu Zeit. Der Wert ist überall derselbe: Fügen Sie ihn ein, und Prüfen sagt Ihnen, ob er stimmt.",
    ),
    ("Screens checked on", "Bildschirme geprüft am"),
    (
        "Meta's page for this step",
        "Seite von Meta für diesen Schritt",
    ),
    ("on Meta:", "bei Meta:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} festgelegt am {set} · von Meta akzeptiert am {ok}",
    ),
    ("{label} set {set}", "{label} festgelegt am {set}"),
    ("Replace", "Ersetzen"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto zeigt ihn nie wieder an, auch Ihnen nicht.",
    ),
    ("Save and check", "Speichern und prüfen"),
    ("Paste it only here.", "Fügen Sie ihn nur hier ein."),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "Senden Sie ihn nicht per Chat oder E-Mail. Arauto bewahrt ihn versiegelt auf und zeigt ihn nie wieder an.",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "Gespeichert. Geprüft nach Mission 4, mit dem Schlüssel.",
    ),
    ("Paste them in Arauto", "Fügen Sie sie in Arauto ein"),
    ("Paste it in Arauto", "Fügen Sie ihn in Arauto ein"),
    ("Check with Meta", "Mit Meta prüfen"),
    ("You need", "Sie brauchen"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Administratorzugriff auf das Unternehmensportfolio Ihrer Firma bei Meta (Facebook).",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "Einen Computer: Die Bildschirme von Meta sind dort einfacher.",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "Ihr eigenes Handy, für die Testnachricht (Mission 8).",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "Sie können bei jeder Mission aufhören. Arauto behält, was Sie getan haben, und Sie oder ein anderer Admin machen bei der ersten nicht erledigten Mission weiter.",
    ),
    ("Only digits, about 15 of them.", "Nur Ziffern, etwa 15."),
    ("Open Business info", "Unternehmensinfos öffnen"),
    (
        "Sign in with the account that is admin of the company.",
        "Melden Sie sich mit dem Konto an, das Admin der Firma ist.",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "Im Menü links: {a} → {b}.",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Feld bei Meta"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "Wo es auf dem Bildschirm steht"),
    (
        "Under the company name, at the top of the page.",
        "Unter dem Namen der Firma, oben auf der Seite.",
    ),
    ("Looks like", "Wie es aussieht"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "Die Nummer, die Meta dem Konto Ihrer Firma gibt. Ihre App und Ihre WhatsApp-Nummern gehören dazu.",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "Nur Ziffern. Angezeigt mit den Worten „Business portfolio ID“.",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "Legen Sie eine neue App an, auch wenn Ihre Firma schon eine hat. Eine App sendet ihre WhatsApp-Ereignisse nur an eine Adresse: Würden Sie die App eines anderen Systems auf Arauto richten, wäre dieses System abgeschnitten.",
    ),
    ("Open Create app", "App erstellen öffnen"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}: Wählen Sie {b}. {c}."),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: Wählen Sie das Portfolio Ihrer Firma (das aus Mission 1). {b}.",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: Meta listet die Firmenverifizierung und App Review auf. Sie müssen App Review nicht einreichen, um Ihre eigene Nummer zu nutzen. {b}.",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}."),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, erstes Feld oben.",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "Die Nummer der App, die Sie gerade angelegt haben. Arauto spricht im Namen dieser App mit Meta.",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "Nur Ziffern. Steht auch auf der Karte der App in My Apps, als „App ID“.",
    ),
    ("Open the app's API Setup", "API Setup der App öffnen"),
    (
        "In the app: {a} → {b} → {c}.",
        "In der App: {a} → {b} → {c}.",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Wenn Meta nach einem Konto fragt, wählen Sie das Konto Ihrer Firma in {a}.",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "Lassen Sie {a} vorerst weg: Dieser Schlüssel gilt einen Tag. Der richtige Schlüssel kommt in Mission 4.",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "1. Wert bei Meta"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "(früher ID des WhatsApp-Business-Kontos)",
    ),
    ("2nd value on Meta", "2. Wert bei Meta"),
    (
        "{a}, under the test number in {b}",
        "{a}, unter der Testnummer in {b}",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "Beide bestehen nur aus Ziffern. Es sind verschiedene Nummern: Vertauschen Sie sie nicht.",
    ),
    ("Messaging account ID", "ID des Nachrichtenkontos"),
    (
        "Test number's phone number ID",
        "ID der Telefonnummer der Testnummer",
    ),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "Das Konto, das Ihre WhatsApp-Nummern enthält, und die Testnummer, die Meta jeder neuen App kostenlos gibt.",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "Zwei verschiedene Nummern, nur Ziffern, beide auf der Seite API Setup.",
    ),
    ("Open System users", "Systemnutzer öffnen"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: Geben Sie ihm den Namen {name}, Rolle {d}.",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "Wählen Sie ihn aus → {a}: die App aus Mission 2 mit {b}; dann beide Konten, jedes mit {c}: das unter {d} und das unter {e}.",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: Wählen Sie die App; Ablauf Never; setzen Sie {send} und {manage}. {a}.",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Wert bei Meta"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "Der Schlüssel, den Meta nur einmal im Fenster zeigt, direkt nach Generate token.",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "Ein langer Text aus Buchstaben und Ziffern, Hunderte Zeichen.",
    ),
    (
        "the key from Generate token",
        "der Schlüssel aus Generate token",
    ),
    ("Mission {n}:", "Mission {n}:"),
    ("Check again", "Erneut prüfen"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "Ein dauerhafter Schlüssel eines „Systemnutzers“: ein Nutzer Ihrer Firma, der ein Programm ist, keine Person.",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "Ein langer Text. Der Schlüssel der Seite API Setup ist ein anderer, temporärer.",
    ),
    (
        "Open the app's Basic settings",
        "Die Grundeinstellungen der App öffnen",
    ),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}. Meta fragt nach Ihrem Facebook-Passwort.",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "Neben App ID, oben in Basic.",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 Buchstaben und Ziffern (0–9, a–f).",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta signiert jede Nachricht, die es an Arauto sendet, mit diesem Geheimnis. Arauto lehnt alles ab, was nicht damit signiert ist.",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 Zeichen, verborgen, bis Sie auf Anzeigen klicken.",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: ein anderer Systemnutzer, mit einem anderen Namen.",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "Geben Sie diesen Schlüssel dem Team dieses Systems, so wie es ihn verlangt. Fügen Sie ihn nie in Arauto ein.",
    ),
    ("When it is done", "Wenn es erledigt ist"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto kann diesen Schlüssel nicht sehen: Es behält nur Ihr Häkchen.",
    ),
    ("Copy", "Kopieren"),
    (
        "Open the app's Configuration",
        "Die Konfiguration der App öffnen",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}."),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "Fügen Sie die beiden Werte unten in {a} und {b} ein, dann {c}.",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "Abonnieren Sie in der Liste, die erscheint, {field} und klicken Sie dann in seiner Zeile auf {a}.",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "In Meta kopieren"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "Der Hub hat noch keine Adresse für Meta. Wer Arauto installiert hat, setzt ARAUTO_LISTEN_WEBHOOK und ARAUTO_WEBHOOK_URL auf dem Server des Hubs.",
    ),
    (
        "The verify value works for {left} more, once.",
        "Der Bestätigungswert gilt noch {left}, einmal.",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "Ein Bestätigungswert wurde erstellt und wird nur einmal angezeigt. Wenn Sie ihn nicht in Meta eingefügt haben, erstellen Sie einen neuen.",
    ),
    ("Make a verify value", "Bestätigungswert erstellen"),
    (
        "Waiting for Meta to check the address…",
        "Es wird gewartet, bis Meta die Adresse prüft…",
    ),
    (
        "The app does not receive the account's events yet.",
        "Die App erhält die Ereignisse des Kontos noch nicht.",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Es wird auf das Testereignis von Meta gewartet (Schritt 3 oben).",
    ),
    ("Subscribe the app", "App abonnieren"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "Der Webhook ist die Adresse, an die Meta die Nachrichten zustellt, die Leute an Ihre Nummer senden, sowie die Zustellmeldungen zu dem, was Arauto sendet.",
    ),
    (
        "An https address of your hub, and the field messages.",
        "Eine https-Adresse Ihres Hubs und das Feld messages.",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta berechnet Nachrichten, die eine Unterhaltung beginnen. Ohne Zahlungsmethode lehnt Meta sie ab.",
    ),
    (
        "Open the accounts in Business settings",
        "Die Konten in den Unternehmenseinstellungen öffnen",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → das Konto aus Mission 3.",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "Im Bereich rechts: {a} → {b}.",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    (
        "I added a payment method",
        "Ich habe eine Zahlungsmethode hinzugefügt",
    ),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto kann das nicht bei Meta lesen: Es behält Ihr Häkchen.",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "Die Zahlungsmethode gehört zum Nachrichtenkonto, nicht zu Ihren Anzeigen.",
    ),
    (
        "A card or another method, in the account's panel.",
        "Eine Karte oder eine andere Methode, im Bereich des Kontos.",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "Solange die App in Entwicklung ist, funktioniert der Test von Meta, aber manche echten Nachrichten erreichen Arauto nicht. Das Veröffentlichen Ihrer eigenen App braucht keine Prüfung durch Meta.",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: Füllen Sie {c} (die Datenschutzseite Ihrer Firma) und {d} aus. {e}.",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "Fertig, wenn {a} die App mit {b} zeigt.",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "Die App ist veröffentlicht (Mode: Live)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto kann das nicht bei Meta lesen. Die erste echte Nachricht, in der letzten Mission, beweist es.",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "In Entwicklung ist eine App nur für ihre Ersteller; veröffentlicht bedient sie echte Menschen.",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "Auf der Karte der App in My Apps: „Mode: Live“.",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "Sie geben den Anzeigenamen ein, wenn Sie die Nummer der Kampagne hinzufügen (Mission 16). Wählen Sie ihn jetzt, nach den Regeln von Meta, damit Meta ihn akzeptiert.",
    ),
    ("Open Meta's name rules", "Die Namensregeln von Meta öffnen"),
    (
        "The name must be your company's, or clearly tied to it.",
        "Der Name muss der Ihrer Firma sein oder klar damit verbunden.",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "Später, um ihn zu ändern: {a} → {b} → die Nummer → {c} → {d} → {e}.",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "Ich habe den Namen gewählt"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto liest den Namen und die Prüfung von Meta nach Mission 16.",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "Der Name oben im Chat auf dem Handy der Leute.",
    ),
    ("Your company's name.", "Der Name Ihrer Firma."),
    ("What Meta says", "Was Meta sagt"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "Nicht verifiziert, Sie können weitermachen: Bis zur Verifizierung lässt Meta Sie an 250 Personen pro Tag schreiben.",
    ),
    (
        "Open Authorizations and verifications",
        "Authorizations and verifications öffnen",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Folgen Sie den Schritten von Meta. Meta prüft es; Arauto liest das Ergebnis.",
    ),
    (
        "I sent it for verification",
        "Ich habe es zur Verifizierung gesendet",
    ),
    (
        "Arauto reads Meta's answer when you check again.",
        "Arauto liest die Antwort von Meta, wenn Sie erneut prüfen.",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "Die Prüfung von Meta, dass Ihre Firma existiert. Sie erhöht, an wie viele Personen Sie pro Tag schreiben können.",
    ),
    (
        "A status: verified, in review or not verified.",
        "Ein Status: verifiziert, in Prüfung oder nicht verifiziert.",
    ),
    ("Stages", "Etappen"),
    ("Missions", "Missionen"),
    (
        "Mission {n}: {goal} · {state}",
        "Mission {n}: {goal} · {state}",
    ),
    ("done", "erledigt"),
    ("current", "aktuell"),
    ("left", "offen"),
    ("Mission {n} of {all}", "Mission {n} von {all}"),
    (
        "{done} done · {left} left",
        "{done} erledigt · {left} offen",
    ),
    ("Stop here", "Hier anhalten"),
    ("Start", "Starten"),
    ("See the list", "Liste ansehen"),
    ("Next mission", "Nächste Mission"),
    (
        "The next mission opens when this one is done.",
        "Die nächste Mission öffnet sich, wenn diese erledigt ist.",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "WhatsApp verbinden (offiziell · Meta)",
    ),
    (
        "Close: your progress is kept",
        "Schließen: Ihr Fortschritt bleibt erhalten",
    ),
    ("Mission {n}", "Mission {n}"),
    ("not set", "nicht festgelegt"),
    ("Meta test number", "Testnummer von Meta"),
    ("official · Meta", "offiziell · Meta"),
    ("Setting up", "In Einrichtung"),
    ("Continue setup", "Einrichtung fortsetzen"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta hat nicht gesagt, wann dieses Zugriffstoken abläuft: Erstellen Sie ein dauerhaftes Token (Mission 4).",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "Die App erhält die Ereignisse dieses Nachrichtenkontos. Eine andere App erhält sie ebenfalls: Prüfen Sie, ob die App von Arauto nur ihm gehört und in Mission 2 erstellt wurde.",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "Die App erhält die Ereignisse dieses Nachrichtenkontos noch nicht, eine andere App aber schon. Prüfen Sie, ob die App von Arauto nur ihm gehört und in Mission 2 erstellt wurde, und klicken Sie dann auf App abonnieren.",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "App für das Nachrichtenkonto abonnieren?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto bittet Meta, die Ereignisse dieses Nachrichtenkontos an die App aus Mission 2 zu senden. Das ändert eine Einstellung bei Meta; andere Apps bleiben unberührt.",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "Eine andere App erhält die Ereignisse dieses Nachrichtenkontos bereits. Gehört sie einem anderen System, lassen Sie sie unverändert: Sie erhält sie weiter. Arauto muss seine eigene App verwenden, nie diese.",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "Ich bestätige: die App aus Mission 2 für dieses Nachrichtenkonto abonnieren",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "Setzen Sie zur Bestätigung das Häkchen. Bei Meta wurde nichts geändert.",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "Verwenden Sie nur die in Mission 2 für Arauto erstellte App. Eine App sendet ihre WhatsApp-Ereignisse nur an eine Adresse: Würden Sie die App eines anderen Systems auf Arauto richten, wäre dieses System abgeschnitten.",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "Ihre Antwort ist in Arauto angekommen: Meta liefert die Nachrichten dieser Nummer an den Hub.",
    ),
    ("A test message answered", "Eine beantwortete Testnachricht"),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Die Testnummer von Meta schreibt nur an Handys auf ihrer Testliste. Fügen Sie Ihr Handy unter To auf API Setup hinzu und senden Sie erneut.",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: Fügen Sie Ihr eigenes Handy hinzu. WhatsApp sendet ihm einen Code; geben Sie den Code dort ein.",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "Kommen Sie hierher zurück."),
    ("Send from Arauto", "Von Arauto senden"),
    (
        "Your phone (the one on Meta's test list)",
        "Ihr Handy (das auf der Testliste von Meta)",
    ),
    ("Send test message", "Testnachricht senden"),
    (
        "Meta took the test message from its test number.",
        "Meta hat die Testnachricht von ihrer Testnummer übernommen.",
    ),
    (
        "Now answer it on your phone with any word.",
        "Antworten Sie jetzt auf Ihrem Handy mit einem beliebigen Wort.",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "Der Beweis, dass alles funktioniert: Arauto sendet, Meta liefert, Ihre Antwort kommt zurück.",
    ),
    (
        "A short message from Meta's test number.",
        "Eine kurze Nachricht von der Testnummer von Meta.",
    ),
    ("Approved", "Genehmigt"),
    (
        "Approved, but this version cannot send it",
        "Genehmigt, aber diese Version kann sie nicht senden",
    ),
    ("Meta is reviewing", "Meta prüft sie"),
    ("Rejected", "Abgelehnt"),
    ("Paused", "Pausiert"),
    ("Disabled", "Deaktiviert"),
    (
        "Templates Meta has for this account",
        "Vorlagen, die Meta für dieses Konto hat",
    ),
    ("Category", "Kategorie"),
    (
        "The list was read from Meta {when}.",
        "Die Liste wurde {when} bei Meta gelesen.",
    ),
    ("Refresh from Meta", "Von Meta aktualisieren"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta hat {name} abgelehnt. Das Vorlagensystem muss sie ändern und erneut senden.",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "Noch keine genehmigte Vorlage. Die nächste Mission öffnet sich, wenn Meta eine genehmigt.",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Eine feste Nachricht, die Meta vorab genehmigt. Nur Vorlagen dürfen eine Unterhaltung beginnen.",
    ),
    (
        "A name, a language and a state.",
        "Ein Name, eine Sprache und ein Status.",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Schlüssel und App-Geheimnis von Meta akzeptiert (Missionen 4 und 5).",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook verbunden und getestet (Mission 7).",
    ),
    (
        "Test message sent and answered (mission 8).",
        "Testnachricht gesendet und beantwortet (Mission 8).",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "Zahlungsmethode: Sie haben gesagt, dass es erledigt ist (Mission 9).",
    ),
    (
        "App published: you said it is done (mission 10).",
        "App veröffentlicht: Sie haben gesagt, dass es erledigt ist (Mission 10).",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "Grün: Arauto hat es bei Meta gesehen. Ring: Sie haben gesagt, dass es erledigt ist. Bernstein: ein Hinweis, der Sie nicht aufhält.",
    ),
    (
        "Move {alias} to the official API?",
        "{alias} zur offiziellen API umziehen?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "Die Nummer {alias} verlässt die WhatsApp-App und WAHA:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "Sie löschen ihr WhatsApp-Konto auf dem Handy. Ihr Verlauf auf dem Handy und in WAHA geht verloren.",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA bedient sie nicht mehr. Die Hermes mit Zugriff dürfen bis zum Ende nicht senden.",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "Bleibt erhalten: der Alias, die Zugriffe, die Hermes-Sitzung jedes Kontakts. Bleibt nicht erhalten: Gruppen.",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "Die Hermes, die über diese Nummer senden, sind angehalten, und niemand ist mitten in einer Unterhaltung",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "Setzen Sie das Häkchen zur Bestätigung. Es wurde nichts geändert.",
    ),
    (
        "Type the alias to confirm:",
        "Geben Sie zur Bestätigung den Alias ein:",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "Der eingegebene Alias ist nicht der Alias dieser Nummer. Es wurde nichts geändert.",
    ),
    ("Move the number", "Die Nummer umziehen"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "Wählen Sie die Nummer, die umziehen soll. Sie verlässt die WhatsApp-App und WAHA und kommt zu Meta. Ihr Alias, ihre Zugriffe und die Hermes-Sitzung jedes Kontakts bleiben.",
    ),
    ("Numbers of WAHA", "WAHA-Nummern"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "Keine WAHA-Nummer zum Umziehen. Fügen Sie zuerst eine hinzu und koppeln Sie sie mit WhatsApp verbinden (WAHA).",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Die Nummer {alias} verlässt die WhatsApp-App und WAHA und kommt zu Meta. Davor:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} ist keine WAHA-Nummer dieses Hubs.",
    ),
    ("Start the move", "Umzug starten"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "Eine Nummer kann in der WhatsApp-App oder auf der Plattform von Meta sein, nicht in beiden.",
    ),
    (
        "The list above, all green.",
        "Die Liste oben, ganz in Grün.",
    ),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "Auf dem Handy von {alias}. Der Chatverlauf auf dem Handy geht verloren. Nachrichten, die bis Mission 17 an die Nummer gesendet werden, warten bei Meta.",
    ),
    ("On the phone", "Auf dem Handy"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "Öffnen Sie WhatsApp (oder WhatsApp Business).",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    (
        "Type the number and confirm.",
        "Geben Sie die Nummer ein und bestätigen Sie.",
    ),
    ("Then", "Danach"),
    (
        "I deleted the WhatsApp account",
        "Ich habe das WhatsApp-Konto gelöscht",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto kann das Handy nicht sehen: Es behält Ihr Häkchen.",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "Meta braucht einige Minuten, bis die Nummer frei ist. Warten Sie:",
    ),
    ("Time left: {left}", "Verbleibende Zeit: {left}"),
    (
        "The number should be free now.",
        "Die Nummer sollte jetzt frei sein.",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta lehnt eine Nummer ab, die noch in einer WhatsApp-App ist.",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "Die eigenen Menüs von WhatsApp, auf dem Handy. Sie können je nach Handy und Version abweichen.",
    ),
    ("Send code by SMS", "Code per SMS senden"),
    ("Send code by call", "Code per Anruf senden"),
    (
        "Code Meta sent to the phone",
        "Code, den Meta an das Handy gesendet hat",
    ),
    ("Verify", "Prüfen"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "Öffnen Sie Phone numbers im WhatsApp Manager",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}."),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "Geben Sie den Anzeigenamen aus Mission 11 ein, dann die Nummer. Meta sendet einen Code per SMS oder Anruf an das Handy: Geben Sie ihn dort ein.",
    ),
    (
        "Open the new number and copy its {a}.",
        "Öffnen Sie die neue Nummer und kopieren Sie ihre {a}.",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "Nummer von {alias} gefunden: Ihr Code ist verifiziert.",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta hat den Anzeigenamen noch nicht verifiziert; Sie können weitermachen.",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "Dasselbe Telefon wie {alias}. Als Nächstes registriert Arauto sie.",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta hat den Anzeigenamen abgelehnt (DECLINED). Ändern Sie ihn (Mission 11) und prüfen Sie erneut.",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Die Nummer, die Meta zeigt, ist eine andere als die von {alias}.",
    ),
    ("This id", "Diese ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "Kopieren Sie die ID der richtigen Nummer, oder fügen Sie die richtige Nummer bei Meta hinzu.",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta hat noch nicht verifiziert, dass diese Nummer Ihnen gehört.",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta hat den Code an das Handy gesendet. Geben Sie ihn unten ein.",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta hat den Code abgelehnt (Code {code}). Prüfen Sie ihn oder fordern Sie einen neuen an.",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "Die Nummer Ihres Telefons innerhalb von Meta. Nicht dasselbe wie das Telefon selbst.",
    ),
    ("Digits only, about 15.", "Nur Ziffern, etwa 15."),
    ("Registered", "Registriert"),
    (
        "Registered on Meta's platform.",
        "Auf der Plattform von Meta registriert.",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} ist jetzt offiziell: gleicher Alias und gleiche Zugriffe.",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "Die WAHA-Sitzung von {alias} wurde angehalten. Ihr Verlauf bleibt in WAHA.",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "Die WAHA-Sitzung von {alias} wurde abgemeldet und gelöscht.",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA hat nicht geantwortet. Bitten Sie die Person, die den Hub betreibt, die WAHA-Sitzung von {alias} von Hand anzuhalten.",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "Wenn Meta den Anzeigenamen später genehmigt, registrieren Sie mit derselben PIN erneut, damit die Leute den Namen sehen. Bewahren Sie die PIN außerhalb von Arauto auf: Arauto speichert sie nicht.",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta hat die Registrierung abgelehnt (Code {code}). Es wurde nichts umgezogen.",
    ),
    ("The way back", "Der Weg zurück"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} ist weiterhin auf WAHA, wie zuvor. Alias und Zugriffe sind wie vorher.",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "Installieren Sie WhatsApp erneut auf dem Handy und verifizieren Sie die Nummer.",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "Unter WhatsApps, in der Zeile {alias}: Aktionen → Erneut koppeln.",
    ),
    ("Two-step PIN", "Zwei-Schritte-PIN"),
    ("PIN (6 digits)", "PIN (6 Ziffern)"),
    ("Register the number", "Nummer registrieren"),
    (
        "Also delete the WAHA session of this number with its history",
        "Auch die WAHA-Sitzung dieser Nummer mit ihrem Verlauf löschen",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "Ohne Häkchen hält WAHA die Sitzung nur an und behält ihren Verlauf.",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "Wenn die Nummer schon eine Zwei-Schritte-PIN hat, geben Sie sie ein. Wenn nicht, wählen Sie 6 Ziffern: Sie werden zu ihrer PIN. Bewahren Sie sie außerhalb von Arauto auf: Meta verlangt sie für eine erneute Registrierung. Arauto speichert sie nicht.",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "Das Registrieren schaltet die Nummer auf der Plattform von Meta für Arauto frei.",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "Arauto erledigt das; Meta hat dafür keine Schaltfläche.",
    ),
    ("{alias} is official", "{alias} ist offiziell"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "Ihre Nachricht ist angekommen und die Antwort von Arauto hat Sie erreicht. Die Hermes mit Zugriff nutzen sie wie zuvor.",
    ),
    ("1. From your phone", "1. Von Ihrem Handy"),
    (
        "Write any word to {alias} on WhatsApp.",
        "Schreiben Sie ein beliebiges Wort an {alias} auf WhatsApp.",
    ),
    (
        "Your message arrived, signed by Meta.",
        "Ihre Nachricht ist angekommen, von Meta signiert.",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "Es ist noch nichts angekommen. Prüfen Sie, ob die App veröffentlicht ist (Mission 10), und schreiben Sie erneut.",
    ),
    ("Waiting for your message…", "Warten auf Ihre Nachricht…"),
    ("2. Arauto answers", "2. Arauto antwortet"),
    ("Send an answer", "Eine Antwort senden"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "Das ist keine Telefonnummer. Geben Sie sie mit der Landesvorwahl ein, nach dem + nur Ziffern.",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "Die PIN hat 6 Ziffern. Es wurde nichts gesendet.",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "Der Code hat 6 Ziffern. Es wurde nichts gesendet.",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "Das ist keine WAHA-Nummer dieses Hubs. Es wurde nichts geändert.",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "Diese Telefonnummern-ID gehört bereits zu einer anderen Nummer des Hubs. Es wurde nichts geändert.",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "Der Chat dieser Nachricht ist nicht mehr im Hub. Es wurde nichts gesendet.",
    ),
    ("Restricted number", "Eingeschränkte Nummer"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta hat eine offizielle Nummer oder ihr Konto eingeschränkt: Sie kann nicht senden, bis Meta die Einschränkung aufhebt. Sehen Sie sich die Warnungen des Kontos in den Business settings von Meta an.",
    ),
    ("Meta keys", "Meta-Schlüssel"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta hat die Schlüssel der offiziellen Engine abgelehnt. Ersetzen Sie sie in der Einrichtungsanleitung der offiziellen Engine, Missionen 4 und 5.",
    ),
    ("Payment", "Zahlung"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta hat einen Versand wegen eines Zahlungsproblems des Kontos abgelehnt. Prüfen Sie die Zahlungsmethode in der Einrichtungsanleitung der offiziellen Engine, Mission 9.",
    ),
    ("Not registered", "Nicht registriert"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta meldet, dass eine offizielle Nummer nicht in der Cloud API registriert ist. Registrieren Sie sie erneut: Arauto fragt noch einmal nach der PIN.",
    ),
    ("Restricted", "Eingeschränkt"),
    ("Keys refused", "Schlüssel abgelehnt"),
    ("Payment problem", "Zahlungsproblem"),
    ("Quality high", "Qualität hoch"),
    ("Quality medium", "Qualität mittel"),
    ("Quality low", "Qualität niedrig"),
    ("Quality not rated", "Qualität nicht bewertet"),
    (
        "limit 250 people a day, shared",
        "Limit 250 Personen pro Tag, geteilt",
    ),
    (
        "limit 2,000 people a day, shared",
        "Limit 2.000 Personen pro Tag, geteilt",
    ),
    (
        "limit 10,000 people a day, shared",
        "Limit 10.000 Personen pro Tag, geteilt",
    ),
    (
        "limit 100,000 people a day, shared",
        "Limit 100.000 Personen pro Tag, geteilt",
    ),
    (
        "no limit on people a day",
        "kein Limit für Personen pro Tag",
    ),
    ("name approved", "Name genehmigt"),
    ("name declined", "Name abgelehnt"),
    ("name in review", "Name in Prüfung"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "Gleicher Alias und gleiche Zugriffe; die Nummer verlässt die Handy-App und WAHA. Öffnet die offizielle Anleitung in ihrer letzten Etappe.",
    ),
    ("Move to the official API", "Zur offiziellen API umziehen"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp hat {alias} eingeschränkt: Sie kann jetzt nicht senden.",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta hat die Schlüssel von {alias} abgelehnt. Ersetzen Sie sie.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta hat einen Versand von {alias} wegen eines Zahlungsproblems des Kontos abgelehnt. Prüfen Sie die Zahlungsmethode (Mission 9).",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} ist nicht in der Cloud API registriert. Registrieren Sie sie erneut: Arauto fragt noch einmal nach der PIN.",
    ),
    ("High", "Hoch"),
    ("Medium", "Mittel"),
    ("Low", "Niedrig"),
    ("Unknown", "Unbekannt"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "250 Personen pro Tag, geteilt von allen Nummern dieses Unternehmensportfolios",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "2.000 Personen pro Tag, geteilt von allen Nummern dieses Unternehmensportfolios",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "10.000 Personen pro Tag, geteilt von allen Nummern dieses Unternehmensportfolios",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "100.000 Personen pro Tag, geteilt von allen Nummern dieses Unternehmensportfolios",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "Kein Limit für Personen pro Tag, geteilt von allen Nummern dieses Unternehmensportfolios",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta hat die Schlüssel dieser Nummer abgelehnt. Verwenden Sie unten Schlüssel ersetzen.",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta meldet, dass diese Nummer nicht in der Cloud API registriert ist. Verwenden Sie unten Erneut registrieren.",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta hat einen Versand wegen eines Zahlungsproblems des Kontos abgelehnt. Prüfen Sie die Zahlungsmethode (Mission 9 der Einrichtungsanleitung).",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp hat diese Nummer eingeschränkt: Sie kann jetzt nicht senden. Sehen Sie sich die Warnungen des Kontos in den Business settings von Meta an.",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta hat die Registrierung abgelehnt (Code {code}). Die Nummer bleibt, wie sie war.",
    ),
    (
        "Registered again. The number answers as before.",
        "Erneut registriert. Die Nummer antwortet wie zuvor.",
    ),
    (
        "The templates were read from Meta.",
        "Die Vorlagen wurden bei Meta gelesen.",
    ),
    ("Quality", "Qualität"),
    ("Messaging limit", "Nachrichtenlimit"),
    ("Not read from Meta yet", "Noch nicht bei Meta gelesen"),
    ("Display name", "Anzeigename"),
    ("Declined", "Abgelehnt"),
    ("In review", "In Prüfung"),
    ("Templates", "Vorlagen"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "Noch keine Vorlage. Drücken Sie Von Meta aktualisieren, um die Liste zu lesen.",
    ),
    ("Header", "Kopfzeile"),
    ("Values", "Werte"),
    ("text", "Text"),
    ("image", "Bild"),
    ("not supported", "nicht unterstützt"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "Vorlagen werden in den Werkzeugen von Meta erstellt. Nur genehmigte können gesendet werden.",
    ),
    ("Replace keys", "Schlüssel ersetzen"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "Öffnet Mission 4 mit leerem Feld. Mission 5 macht dasselbe für das App-Geheimnis.",
    ),
    ("Setup guide", "Einrichtungsanleitung"),
    ("Register again", "Erneut registrieren"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "Meta verlangt das, nachdem ein neuer Anzeigename genehmigt wurde: Geben Sie die PIN erneut ein, dieselbe wie zuvor. Arauto speichert sie nicht.",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "Diese WhatsApp-Befehls-Chats enden mit dem Umzug, und Arauto schützt sie nicht mehr:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: Sein eigenes WhatsApp läuft auf dieser Nummer. Sein Eintrag, wer ihm Befehle gibt, wird entfernt; danach erhält er Befehle von einem anderen Hermes per Notizen.",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: Diese Nummer gibt ihm Befehle über WhatsApp. Diese Nummer verschwindet aus seinem Eintrag.",
    ),
    ("Template", "Vorlage"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Die Qualität, die Meta {alias} gibt, ist auf niedrig gesunken. Meta kann sie einschränken: Senden Sie weniger Nachrichten, die die Leute nicht erwarten.",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Die Qualität, die Meta einer offiziellen Nummer gibt, ist auf niedrig gesunken. Meta kann sie einschränken: Senden Sie weniger Nachrichten, die die Leute nicht erwarten.",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "Die Qualität, die Meta {alias} gibt, ist auf mittel gesunken. Senden Sie weniger Nachrichten, die die Leute nicht erwarten.",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "Die Qualität, die Meta einer offiziellen Nummer gibt, ist auf mittel gesunken. Senden Sie weniger Nachrichten, die die Leute nicht erwarten.",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta hat die Vorlage {template} pausiert: Sie kann erst wieder gesendet werden, wenn Meta die Pause aufhebt. Sehen Sie sie in den Aktionen einer offiziellen Nummer.",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta hat die Vorlage {template} deaktiviert: Sie kann nicht mehr gesendet werden. Sehen Sie sie in den Aktionen einer offiziellen Nummer.",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta hat eine Vorlage der offiziellen Nummern pausiert oder deaktiviert. Sehen Sie sie in den Aktionen einer offiziellen Nummer.",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Die Nummer {alias} ({phone}) verlässt die WhatsApp-App und WAHA und kommt zu Meta. Davor:",
    ),
    ("Keys", "Schlüssel"),
    (
        "Set {set} · Meta accepted them {ok}",
        "Festgelegt {set} · von Meta akzeptiert {ok}",
    ),
    ("Set {set}", "Festgelegt {set}"),
    ("Not set", "Nicht festgelegt"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta hat die Schlüssel von {alias} abgelehnt. Ersetzen Sie sie in den Aktionen unter Schlüssel ersetzen.",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta meldet, dass {alias} nicht in der Cloud API registriert ist. Registrieren Sie sie erneut in den Aktionen unter Erneut registrieren.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta hat einen Versand von {alias} wegen eines Zahlungsproblems des Kontos abgelehnt. Prüfen Sie die Zahlungsmethode in Mission 9 der Einrichtungsanleitung.",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp hat {alias} eingeschränkt: Sie kann jetzt nicht senden. Sehen Sie sich die Warnungen des Kontos in den Business settings von Meta an.",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} nimmt Befehle für {hermes} entgegen. Stellen Sie es auf Service für die Öffentlichkeit um, bevor Sie es auf die offizielle API umziehen. Es wurde nichts geändert.",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "Verbinden Sie {hermes} neu, um Befehle von {number} zu empfangen: Sein Connector ist älter als diese Art von Nummer.",
    ),
    ("Public service", "Service für die Öffentlichkeit"),
    ("Orders for {hermes}", "Befehle für {hermes}"),
    ("Orders: no Hermes", "Befehle: kein Hermes"),
    (
        "No telephone: nothing here is an order",
        "Keine Telefonnummer: nichts hier ist ein Befehl",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "Diese Nummer nimmt Befehle für einen anderen Hermes entgegen: Nur dieser Hermes darf Zugriff darauf haben. Stellen Sie sie zuerst auf Service für die Öffentlichkeit um. Es wurde nichts gespeichert.",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} nimmt über Arauto Befehle für {hermes} entgegen und kann deshalb nicht in diesem Eintrag stehen. Es wurde nichts geändert.",
    ),
    ("Numbers and roles", "Nummern und Rollen"),
    ("Role of {alias}", "Rolle von {alias}"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "Hier kann jeder schreiben. Was Leute schreiben, sind Daten, niemals ein Befehl.",
    ),
    ("Orders for one Hermes", "Befehle für einen Hermes"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "Nur die Telefonnummern auf der Liste geben Befehle. Alle anderen erhalten keine Antwort und wecken niemanden.",
    ),
    (
        "Telephones that may give orders",
        "Telefonnummern, die Befehle geben dürfen",
    ),
    (
        "One per line, with + and the country code. At most 16.",
        "Eine pro Zeile, mit + und der Landesvorwahl. Höchstens 16.",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "Noch keine Telefonnummer: Nichts auf dieser Nummer wird ein Befehl sein.",
    ),
    ("{n} of 16: remove {k}.", "{n} von 16: entfernen Sie {k}."),
    (
        "16 of 16: the list is full.",
        "16 von 16: Die Liste ist voll.",
    ),
    ("{n} of 16", "{n} von 16"),
    (
        "is not a telephone: start with + and the country code.",
        "ist keine Telefonnummer: Beginnen Sie mit + und der Landesvorwahl.",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "Ab jetzt sind alle Nachrichten auf {alias} wieder Daten, und die Telefonliste wird gelöscht. Befehlsgespräche, die schon in {hermes} sind, bleiben dort.",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "Soll {alias} Befehle für {hermes} entgegennehmen?",
    ),
    ("Telephones on the list", "Telefonnummern auf der Liste"),
    ("none yet", "noch keine"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Jede Nachricht von einer Telefonnummer dieser Liste wird zu einem Befehl für {hermes}, der ihn mit den ihm verfügbaren Werkzeugen ausführt. Eine falsche Telefonnummer gibt einem Fremden Befehle. Nur {hermes} kann diese Nummer nutzen, solange sie Befehle entgegennimmt.",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "Wenn {hermes} auf dieser Nummer auch eine eigene WhatsApp-Verbindung hat, schalten Sie sie ab: Jede Nachricht würde {hermes} zweimal wecken. Arauto kann das nicht prüfen.",
    ),
    (
        "Yes, take orders for {hermes}",
        "Ja, Befehle für {hermes} entgegennehmen",
    ),
    ("Refused", "Abgelehnt"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "Nur eine Nummer auf WAHA kann Befehle entgegennehmen. Eine Nummer auf der offiziellen API bedient die Öffentlichkeit. Es wurde nichts geändert.",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} hat ebenfalls Zugriff auf {alias}. Eine Nummer, die Befehle entgegennimmt, gehört einem einzigen Hermes: Entfernen Sie diesen Zugriff zuerst. Es wurde nichts geändert.",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} braucht Lesen, Senden und Geweckt werden auf {alias}, um dort Befehle entgegenzunehmen. Es fehlt: {verbs}. Es wurde nichts geändert.",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} steht im WhatsApp-Befehlseintrag von {hermes} (Aktion Befehle). Eine Nummer in diesem Eintrag kann über Arauto keine Befehle entgegennehmen: Entfernen Sie sie zuerst dort. Es wurde nichts geändert.",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "Wählen Sie den Hermes, der die Befehle entgegennimmt. Es wurde nichts geändert.",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "Gespeichert. {alias} nimmt Befehle für {hermes} entgegen. Telefonnummern auf der Liste: {n}.",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "Gespeichert. {alias} bedient die Öffentlichkeit: Alle Nachrichten sind wieder Daten, und die Liste wurde gelöscht.",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} nimmt Befehle entgegen, hat aber jetzt keinen Hermes. Stellen Sie es auf Service für die Öffentlichkeit um, bevor Sie es auf die offizielle API umziehen. Es wurde nichts geändert.",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} nimmt Befehle entgegen, hat aber jetzt keinen Hermes und kann deshalb nicht in diesem Eintrag stehen. Es wurde nichts geändert.",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Jede Nachricht von einem Telefon dieser Liste wird zu einem Befehl für {hermes}, der ihn mit den vorhandenen Werkzeugen ausführt. Alle anderen, die an diese Nummer schreiben, werden vom selben Hermes als Öffentlichkeit betreut. Ein falsches Telefon gibt einem Fremden Befehle. Nur {hermes} kann diese Nummer nutzen, solange sie Befehle annimmt.",
    ),
    (
        "Public service and orders for {hermes}",
        "Betreuung der Öffentlichkeit und Befehle für {hermes}",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "Die Telefone der Liste geben Befehle, jedes in seinem eigenen Chat. Alle anderen werden als Öffentlichkeit betreut, ebenso eine Person der Liste, deren Telefon WhatsApp nicht mitteilt.",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "Mit den Telefonen ausgefüllt, die {hermes} im Tab KI-Agenten Befehle geben. Prüfen Sie sie: Ab jetzt ist diese Liste eigenständig.",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto weckt {hermes} in diesen Chats nicht: Sein eigener Kanal beantwortet sie. Die Ausnahme ist eine Nachricht, deren Telefon nicht bekannt ist: Sie weckt {hermes} trotzdem, als Daten.",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "Betreuung der Öffentlichkeit für alle, Befehle für einen Hermes von Telefonen der Liste, oder beides.",
    ),
    (
        "Public service and orders for one Hermes",
        "Betreuung der Öffentlichkeit und Befehle für einen Hermes",
    ),
    (
        "Public service and orders: no Hermes",
        "Betreuung der Öffentlichkeit und Befehle: kein Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "{alias} die Öffentlichkeit betreuen und Befehle für {hermes} annehmen lassen?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "Ja, die Öffentlichkeit betreuen und Befehle für {hermes} annehmen",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "Gespeichert. {alias} betreut die Öffentlichkeit und nimmt Befehle für {hermes} an. Telefone in der Liste: {n}.",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "Ab jetzt werden bei {alias} nur die Telefone der Liste beantwortet. Alle anderen erhalten keine Antwort und wecken niemanden.",
    ),
    (
        "Show steps in the order chats",
        "Schritte in den Befehls-Chats anzeigen",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "Während {hermes} an einem Befehl arbeitet, sieht die Person, die ihn gegeben hat, in diesem Chat den Namen jedes Werkzeugs, das er startet. Ein Schritt kann fehlen. Die Öffentlichkeit sieht sie nie.",
    ),
    ("Shows steps", "Zeigt Schritte"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "Nur eine Nummer, die Befehle annimmt, kann Schritte anzeigen. Es wurde nichts geändert.",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "Verbinden Sie {hermes} erneut, um Schritte auf {number} anzuzeigen: Sein Connector ist älter als diese Option.",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "{alias} wurde geändert, nachdem Sie dieses Fenster geöffnet haben. Es wurde nichts gespeichert. Das Fenster zeigt jetzt den gespeicherten Stand: Nehmen Sie Ihre Änderung erneut vor.",
    ),
    ("stage|Number", "Nummer"),
    ("Have a template approved", "Eine Vorlage genehmigen lassen"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "Dieses Unternehmensportfolio ist bereits das Konto {account}. Verwenden Sie das Konto {account} oder ein anderes Portfolio. Es wurde nichts gespeichert.",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "Diese App gehört bereits zum Konto {account}. Erstellen Sie eine neue App für dieses Konto (Mission 2): Eine App sendet ihre WhatsApp-Ereignisse nur an eine Adresse. Es wurde nichts gespeichert.",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "Dieses Nachrichtenkonto gehört bereits zum Konto {account}. Es wurde nichts gespeichert.",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "Diese Testnummer gehört bereits zum Konto {account}. Es wurde nichts gespeichert.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich, bis zu 32, beginnend mit einem Buchstaben oder einer Ziffer.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "Verwenden Sie nur Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich. Es wurde nichts gespeichert.",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto führt Sie in kurzen Missionen durch Meta: 13 zum Einrichten des Kontos, danach 4 oder 5 zum Hinzufügen einer Nummer. Jede öffnet den genauen Bildschirm von Meta, sagt Ihnen, was Sie kopieren und wo Sie es einfügen sollen, und prüft es sofort.",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "Nur für die letzte Etappe: ein Telefon für die neue Nummer oder das Telefon der Nummer, die Sie umziehen.",
    ),
    ("Name this account", "Geben Sie diesem Konto einen Namen"),
    ("Account name", "Kontoname"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "Der Name {name} wird bereits von einem anderen Konto verwendet. Es wurde nichts gespeichert.",
    ),
    (
        "Saved. This account is called {name}.",
        "Gespeichert. Dieses Konto heißt {name}.",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: Geben Sie einen Namen (zum Beispiel „Arauto {account}“) und Ihre E-Mail-Adresse ein. {b}.",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "Dieser Schlüssel ist nicht für Arauto. Arauto sendet die Vorlagen nur; ein anderes System von Ihnen kann sie erstellen und braucht einen eigenen Schlüssel. Arauto hat kein Feld dafür. Wenn kein anderes System Vorlagen für dieses Konto erstellt, setzen Sie das Häkchen und machen Sie weiter.",
    ),
    ("{a}: only {manage}.", "{a}: nur {manage}."),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "Ich habe ihn erstellt und dem Team des Vorlagensystems übergeben, oder kein anderes System erstellt Vorlagen",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "Erstellen Sie die Vorlage im WhatsApp Manager. Meta prüft sie. Arauto liest nur die Liste von Meta und sendet genehmigte Vorlagen.",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "Noch keine Vorlage. Wenn Sie sie im WhatsApp Manager erstellen, erscheint sie hier.",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "Anzeigename: Meta hat ihn noch nicht verifiziert; Sie können weitermachen (Mission 11).",
    ),
    (
        "Template approved (mission 13).",
        "Vorlage genehmigt (Mission 13).",
    ),
    (
        "Choose how to add the number",
        "Wählen Sie, wie Sie die Nummer hinzufügen",
    ),
    (
        "Ready, and name the number",
        "Bereit, und benennen Sie die Nummer",
    ),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 Missionen zum Einrichten des Kontos, danach 4 oder 5 zum Hinzufügen einer Nummer",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{done} von {all} erledigt · wählen Sie, wie Sie die Nummer hinzufügen",
    ),
    ("{done} done · 1 left", "{done} erledigt · 1 offen"),
    (
        "The next mission opens when the name is saved.",
        "Die nächste Mission öffnet sich, sobald der Name gespeichert ist.",
    ),
    (
        "Choose one to go on.",
        "Wählen Sie eine Option, um weiterzumachen.",
    ),
    ("Official account · {name}", "Offizielles Konto · {name}"),
    ("Official account", "Offizielles Konto"),
    ("Meta account", "Meta-Konto"),
    (
        "The 17 missions and what Meta says now.",
        "Die 17 Missionen und was Meta jetzt sagt.",
    ),
    ("A new number", "Eine neue Nummer"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "Eine Telefonnummer, die auf keinem Telefon bei WhatsApp ist oder die Sie dort entfernen können.",
    ),
    ("Move a number from WAHA", "Eine Nummer von WAHA umziehen"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "Die Nummer verlässt WAHA und die WhatsApp-App auf dem Telefon; ihre alten Unterhaltungen bleiben zurück.",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "Das Konto {name} ist bereit. Fügen Sie jetzt die Nummer hinzu, an die die Leute schreiben.",
    ),
    (
        "How do you add the number?",
        "Wie möchten Sie die Nummer hinzufügen?",
    ),
    (
        "Next: 5 missions to move the number.",
        "Als Nächstes: 5 Missionen, um die Nummer umzuziehen.",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "Das Konto {name} ist bereit für eine Nummer. Vorher:",
    ),
    ("Name the number", "Benennen Sie die Nummer"),
    ("Alias of the new number", "Alias der neuen Nummer"),
    (
        "Saved. The number will be called {alias}.",
        "Gespeichert. Die Nummer heißt künftig {alias}.",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto verwendet den Code einmal und speichert ihn nirgends.",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "Nummer von {alias} gefunden: {phone}.",
    ),
    (
        "Found the number of {alias}.",
        "Nummer von {alias} gefunden.",
    ),
    (
        "Next, Arauto registers it.",
        "Als Nächstes registriert Arauto sie.",
    ),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta hat die Registrierung abgelehnt (Code {code}). Prüfen Sie die 6 Ziffern und registrieren Sie erneut. Es wurde nichts gespeichert.",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} gehört zum Konto {account}: Die Nummer verwendet dessen Schlüssel und Vorlagen.",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "Wenn Meta den Anzeigenamen später genehmigt, sagt Arauto es Ihnen in den Warnungen: Registrieren Sie erneut, mit derselben PIN, damit die Leute den Namen sehen.",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "Ihre Nachricht ist angekommen und die Antwort von Arauto hat Sie erreicht. Die Nummer steht in der Liste als offiziell · Meta · {account}, Verbunden, noch ohne Hermes mit Zugriff.",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "Schreiben Sie irgendein Wort an {alias} ({phone}) auf WhatsApp.",
    ),
    ("Ready", "Bereit"),
    ("Removed the account {name}.", "Konto {name} entfernt."),
    ("1 number", "1 Nummer"),
    ("{n} numbers", "{n} Nummern"),
    ("Official accounts", "Offizielle Konten"),
    ("Account", "Konto"),
    ("Add a number", "Nummer hinzufügen"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "Jedes Konto hat sein eigenes Unternehmensportfolio, seine eigene App, eigene Schlüssel und eine eigene Webhook-Adresse. Eine Nummer verwendet nur die Schlüssel ihres Kontos.",
    ),
    (
        "Set up another Meta account",
        "Ein weiteres Meta-Konto einrichten",
    ),
    ("{n} of {all}", "{n} von {all}"),
    ("Official account · Meta", "Offizielles Konto · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "Öffnet Mission 4 dieses Kontos mit leerem Feld.",
    ),
    (
        "The missions of this account and what Meta says now.",
        "Die Missionen dieses Kontos und was Meta jetzt sagt.",
    ),
    ("Remove account", "Konto entfernen"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "Entfernen Sie zuerst seine Nummern: {name} hat 1 Nummer.",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "Entfernen Sie zuerst seine Nummern: {name} hat {n} Nummern.",
    ),
    (
        "Asks you to type the account name.",
        "Verlangt die Eingabe des Kontonamens.",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "Eine entfernte Nummer nennt dieses Konto noch, daher kann es nicht entfernt werden. Es wurde nichts geändert.",
    ),
    ("Remove the account {name}?", "Konto {name} entfernen?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "Seine Schlüssel und das App-Geheimnis werden aus Arauto gelöscht. Meta behält das Portfolio, die App und das Nachrichtenkonto: Löschen Sie sie dort, wenn Sie möchten.",
    ),
    (
        "Type the account name to confirm",
        "Geben Sie zur Bestätigung den Kontonamen ein",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "Der eingegebene Name ist nicht der Name dieses Kontos. Es wurde nichts geändert.",
    ),
    (
        "official · Meta · {account}",
        "offiziell · Meta · {account}",
    ),
    ("1 ready", "1 bereit"),
    ("{n} ready", "{n} bereit"),
    ("1 setting up", "1 in Einrichtung"),
    ("{n} setting up", "{n} in Einrichtung"),
    ("1 with keys refused", "1 mit abgelehnten Schlüsseln"),
    ("{n} with keys refused", "{n} mit abgelehnten Schlüsseln"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta hat die Schlüssel des Kontos {account} abgelehnt (Mission 4).",
    ),
    ("AI agents", "KI-Agenten"),
    ("Your [AI agents]", "Ihre [KI-Agenten]"),
    ("Connect an agent", "Agent verbinden"),
    ("Agent", "Agent"),
    ("Connection", "Verbindung"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "Noch kein Agent. Verbinden Sie den ersten mit der Schaltfläche \"Agent verbinden\".",
    ),
    ("OAuth sign-in · {platform}", "OAuth-Anmeldung · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "\"Nummern\" sind die, die der Agent erreicht. Bei einem Hermes oder einem OpenClaw ist die Verbindung der Connector, den sein Gerät angegeben hat: sie ist nicht geprüft. Ein Agent einer anderen Plattform hat keinen Connector: Er meldet sich per OAuth an, von Ihnen genehmigt.",
    ),
    ("Continue sign-in", "Anmeldung fortsetzen"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "Der Connector bestätigt diese Genehmigung, wenn er läuft. Wenn der {who} gesagt hat, sein Programm sei ersetzt oder ein Schlüssel erzeugt worden, muss sein Gateway einmal neu starten. Eine weitere Einladung auszustellen, widerruft diese Genehmigung.",
    ),
    (
        "You give the {who} a name here.",
        "Hier geben Sie dem {who} einen Namen.",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "Der Hub zieht eine Einladung und schreibt eine Nachricht damit, die Sie an diesen OpenClaw in einem Chat senden, in dem Sie ihm Befehle geben, und sonst nirgends.",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "Der {who} lädt den Connector von diesem Hub herunter und antwortet mit einem 6-stelligen Prüfcode.",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "Sie geben den Code hier ein und genehmigen die Verbindung. Fertig: Der {who} wird als verbunden angezeigt, sobald sein Connector bestätigt.",
    ),
    (
        "What name will this {who} have in the panel?",
        "Welchen Namen soll dieser {who} im Panel haben?",
    ),
    ("Name of the {who}", "Name des {who}"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "Der {who} liest die Frist in UTC: {utc}.",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "Die Nachricht weist den {who} an, den Connector von diesem Hub herunterzuladen, und der Download-Ordner ist leer. Es wurde nichts ausgestellt. Stellen Sie die Einladung für {name} mit dem Befehl {command} auf dem Server des Hubs aus.",
    ),
    (
        "Waiting for the {who} {name}",
        "Warten auf den {who} {name}",
    ),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "Jeder Schritt leuchtet auf, sobald der Hub ihn tatsächlich beobachtet. Wenn der {who} um Genehmigung bittet, den Befehl auszuführen, genehmigen Sie selbst, im Befehlskanal.",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "Die Nachricht dieser Einladung kann nicht erneut angezeigt werden. Wenn sie den {who} nicht erreicht hat, stellen Sie eine weitere Einladung aus: Diese funktioniert dann nicht mehr.",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "Der {who} wartet vielleicht auf Ihre Genehmigung, den Befehl auszuführen, im Befehlskanal.",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "Der {who} erreicht diesen Hub vielleicht nicht: Prüfen Sie, ob sein Rechner die Adresse des Hubs erreicht.",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "Die Nachricht ist vielleicht in einem anderen Chat gelandet: Sie funktioniert nur im Befehlskanal dieses {who}.",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "Rechner „{host}“ · System „{os}“ · {who} „{version}“ (nicht geprüft)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "Wenn der {who} ausgeschaltet war und es eine Verwendung gab, hat jemand eine Kopie verwendet.",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "Geben Sie den Code ein, den der {who} im Befehlskanal geantwortet hat. Das Panel zeigt diesen Code nie an.",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "Die Einladung ist abgelaufen, wurde storniert, oder die Anfrage wurde bereits erledigt. Wenn der {who} keinen Code geantwortet hat, genehmigen Sie nicht; wenn er AR-102 geantwortet hat, hat ein anderes Gerät die Einladung verwendet. Stellen Sie zum Verbinden eine weitere Einladung aus.",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "Fügen Sie ihn nach dem Kopieren in den Befehlskanal des {who} {name} ein. Nirgendwo sonst.",
    ),
    (
        "Let's connect your first {who}",
        "Verbinden wir Ihren ersten {who}",
    ),
    ("Connect {who}", "{who} verbinden"),
    ("Waiting for sign-in", "Warten auf Anmeldung"),
    ("Sign-in revoked", "Anmeldung widerrufen"),
    ("Sign-in closed", "Anmeldung geschlossen"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} hat kein Abonnement für neue Notizen: Eine Notiz an ihn wartet, bis er den Hub aufruft. Bitten Sie {name} auf {platform}, sich anzumelden.",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "Der Titel hat 1 bis 60 Zeichen, in einer Zeile.",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "Die Spezialität hat 1 bis 120 Zeichen, in einer Zeile.",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} ist bereits der Name eines Agenten. Wählen Sie einen anderen.",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "Läuft auf Ihrem Server. Eine Einladung in seinem Befehlskanal und ein Code, den Sie hier eingeben.",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "Läuft auf Ihrem Server, neben dem OpenClaw-Gateway. Derselbe Connector: eine Einladung und ein Code, den Sie hier eingeben.",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "Läuft auf ChatGPT. Dort fügen Sie die Adresse dieses Hubs hinzu und genehmigen die Anmeldung hier. Nach dem Abonnieren weckt eine neue Notiz den Agenten.",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Läuft in der Cloud von xAI. Sie fügen die Adresse dieses Hubs beim Bot hinzu und genehmigen die Anmeldung hier. Er liest seine Notizen, wenn er den Hub aufruft: Noch weckt ihn nichts.",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Läuft in der Cloud von Anthropic. Sie fügen die Adresse dieses Hubs in Claude als Connector hinzu und genehmigen die Anmeldung hier. Er liest seine Notizen, wenn er den Hub aufruft: Noch weckt ihn nichts.",
    ),
    ("Sign-in", "Anmeldung"),
    ("Which kind of agent?", "Welche Art von Agent?"),
    (
        "On your server · with the connector",
        "Auf Ihrem Server · mit dem Connector",
    ),
    (
        "On another platform · with OAuth sign-in",
        "Auf einer anderen Plattform · mit OAuth-Anmeldung",
    ),
    ("Not available yet", "Noch nicht verfügbar"),
    (
        "You give the agent a name, a title and a specialty here.",
        "Hier geben Sie dem Agenten einen Namen, einen Titel und eine Spezialität.",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "Auf {platform} fügen Sie die Adresse dieses Hubs hinzu und starten die Anmeldung.",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} öffnet eine Seite dieses Hubs: Dort wählen Sie diesen Agenten und genehmigen mit Ihrem Passkey.",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "Fertig: Der Agent erscheint als verbunden. In dieser Version hat er keine WhatsApp-Nummern.",
    ),
    ("Name of the agent", "Name des Agenten"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "Kleinbuchstaben, Ziffern, Bindestrich und Unterstrich, bis zu 32 Zeichen, beginnend mit einem Buchstaben oder einer Ziffer. Er ändert sich danach nicht mehr.",
    ),
    ("Title", "Titel"),
    ("Specialty", "Spezialität"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "Titel und Spezialität erscheinen den anderen Agenten im Verzeichnis.",
    ),
    ("Create the line", "Zeile anlegen"),
    ("Open the org chart", "Organigramm öffnen"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "Die Anmeldung von {name} schließt 30 Minuten nach dem Öffnen. Machen Sie in seiner Zeile weiter.",
    ),
    ("{name} is connected.", "{name} ist verbunden."),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "Bitten Sie {name} auf {platform}, neue Notizen zu abonnieren: Dann weckt eine Notiz den Agenten. Platzieren Sie ihn im Organigramm und legen Sie seine Verbindungen an: Ohne Verbindung erreicht ihn keine Notiz.",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} liest seine Notizen, wenn er den Hub aufruft. Platzieren Sie ihn im Organigramm und legen Sie seine Verbindungen an: Ohne Verbindung erreicht ihn keine Notiz.",
    ),
    (
        "Add this hub to {platform}",
        "Diesen Hub zu {platform} hinzufügen",
    ),
    ("Add to Claude", "Zu Claude hinzufügen"),
    (
        "(opens Claude in a new tab)",
        "(öffnet Claude in einem neuen Tab)",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude öffnet sein Fenster „Benutzerdefinierten Connector hinzufügen“ mit dem Namen Arauto und dieser Adresse bereits ausgefüllt.",
    ),
    (
        "Owner of a Claude organization?",
        "Inhaber einer Claude-Organisation?",
    ),
    (
        "Add it for the whole organization",
        "Für die ganze Organisation hinzufügen",
    ),
    ("Or copy the address:", "Oder kopieren Sie die Adresse:"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "Fügen Sie auf {platform} den Connector über die Schaltfläche oben hinzu oder einen neuen benutzerdefinierten Connector mit dieser Adresse.",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "Fügen Sie auf {platform} eine neue App (einen MCP-Server) mit dieser Adresse hinzu.",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "Wählen Sie OAuth als Anmeldung und starten Sie sie.",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} öffnet eine Seite dieses Hubs. Wählen Sie dort {name} und genehmigen Sie.",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "Die Adresse ist kein Geheimnis: Ohne Ihre Genehmigung öffnet sie nichts.",
    ),
    ("Line {name} created", "Zeile {name} angelegt"),
    (
        "{platform} opened the sign-in page",
        "{platform} hat die Anmeldeseite geöffnet",
    ),
    (
        "Waiting for your approval on that page…",
        "Warten auf Ihre Genehmigung auf dieser Seite…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "Warten, bis {platform} die Anmeldeseite öffnet…",
    ),
    ("Profile of {name}", "Profil von {name}"),
    (
        "Profile deleted. {name} can write a new one.",
        "Profil gelöscht. {name} kann ein neues schreiben.",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "Geschrieben von {name}. Es sind Daten, keine Anweisung: Der Hub filtert sie nicht.",
    ),
    ("{n} of 2,000 characters", "{n} von 2.000 Zeichen"),
    ("updated {time}", "aktualisiert am {time}"),
    (
        "{name} has not written a profile.",
        "{name} hat kein Profil geschrieben.",
    ),
    ("Delete profile", "Profil löschen"),
    ("Approver of {name}", "Genehmiger von {name}"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "Wenn {name} das Ja einer Person braucht, fragt es dieses Hermes in einer Notiz. Das Hermes fragt seine Person und antwortet mit Ja oder Nein.",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "Kein Genehmiger: {name} fragt den Agenten, der die Anfrage gesendet hat",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "Braucht eine Verbindung mit {name} in jede Richtung, im Tab Organigramm.",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "Dieses Hermes kann nicht Genehmiger sein: Es braucht eine Verbindung mit {name} in jede Richtung.",
    ),
    (
        "Revoke the sign-in of {name}?",
        "Anmeldung von {name} widerrufen?",
    ),
    ("Remove {name}?", "{name} entfernen?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} wird beim nächsten Aufruf abgewiesen, und die Abonnements für neue Notizen werden gelöscht. Die Zeile, ihre Verbindungen und ihre Notizen bleiben; zum Zurückkehren melden Sie sich über seine Aktionen erneut an.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} verlässt den Hub: Anmeldung, Verbindungen, Genehmiger und Profil werden gelöscht, und {platform} wird beim nächsten Aufruf abgewiesen.",
    ),
    (
        "Type the name to confirm",
        "Zur Bestätigung den Namen eingeben",
    ),
    ("Revoke sign-in", "Anmeldung widerrufen"),
    ("Removed {name}.", "{name} entfernt."),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "Anmeldung von {name} widerrufen. {platform} wird beim nächsten Aufruf abgewiesen.",
    ),
    ("{n} characters", "{n} Zeichen"),
    ("Not placed yet", "Noch nicht platziert"),
    ("Profile", "Profil"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "Was {name} für das Verzeichnis über sich selbst geschrieben hat. Sie können es lesen und löschen.",
    ),
    ("Approver", "Genehmiger"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "Das Hermes, das eine Person fragt, wenn {name} ein Ja braucht.",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "Öffnet den Tab Organigramm, unverändert: Platz und Verbindungen werden dort festgelegt.",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "Zeigt die Adresse dieses Hubs erneut und wartet auf die Anmeldung von {platform}.",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} wird beim nächsten Aufruf abgewiesen, und die Abonnements werden gelöscht. Fragt nach dem Namen.",
    ),
    ("Sign in again", "Erneut anmelden"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "Nimmt {name} mit seinen Verbindungen aus dem Hub. Fragt nach dem Namen.",
    ),
    ("signed in on {time}", "angemeldet am {time}"),
    ("Approve a sign-in", "Eine Anmeldung genehmigen"),
    ("Asked by", "Angefragt von"),
    ("Returns to", "Kehrt zurück zu"),
    ("Asked at", "Angefragt um"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} bittet, sich als Agent anzumelden",
    ),
    ("Which agent is it?", "Welcher Agent ist es?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · wartet auf Anmeldung seit {time}",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "Genehmige nur, wenn du diese Anmeldung gerade bei {platform} gestartet hast. {platform} liest und sendet Notizen als {name}, innerhalb seiner Verbindungen.",
    ),
    ("Refuse", "Ablehnen"),
    (
        "Sign in to the panel first",
        "Melde dich zuerst im Panel an",
    ),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "Nur ein Admin mit Passkey genehmigt eine Anmeldung. Melde dich an, dann kommt diese Seite zurück.",
    ),
    (
        "No agent is waiting for a sign-in",
        "Kein Agent wartet auf eine Anmeldung",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "Die Anmeldung von {name} ist geschlossen: Sie bleibt 30 Minuten offen. Im Tab KI-Agenten in der Zeile \"Aktionen\", dann \"Erneut anmelden\". Starte danach die Anmeldung bei {platform} neu. Für einen anderen Agenten lege zuerst seine Zeile an.",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "Lege zuerst die Zeile an: im Tab KI-Agenten \"Agent verbinden\", dann {kind}. Starte danach die Anmeldung bei {platform} neu.",
    ),
    ("Open the panel", "Panel öffnen"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "Genehmigt: {name} ist angemeldet. {platform} macht allein weiter; du kannst diese Seite schließen.",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "Abgelehnt. Nichts wurde genehmigt; {platform} erhält eine Ablehnung. Du kannst diese Seite schließen.",
    ),
    ("Unknown platform", "Unbekannte Plattform"),
    ("the platform", "Plattform"),
    ("the chosen agent", "der gewählte Agent"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "Diese Anmeldeanfrage ist nicht mehr gültig. Starte die Anmeldung auf der Plattform neu.",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "Dieser Agent wartet nicht mehr auf eine Anmeldung.",
    ),
    ("Set up note alerts", "Notizalarme einrichten"),
    ("Note alerts: off", "Notizalarme: aus"),
    ("Notes go to: {agent}", "Notizen gehen an: {agent}"),
    ("Note alerts", "Notizalarme"),
    ("Choose again", "Neu auswählen"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "Die Notizalarme sind nicht eingerichtet: Eine Notiz wartet im Thread, bis OpenBot den Hub aufruft.",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, der von dir gewählte Agent, steht nicht in der neuesten Liste von OpenBot. Notizen gehen jetzt an {sender}, den Agenten, der die Liste gesendet hat.",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "Die OpenBot-Routine wurde gelöscht. Die Zustellung wurde gestoppt. Füge die Adresse einer vorhandenen Routine ein.",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot hat die Signatur abgelehnt. Die Zustellung wurde gestoppt. Ersetze das Geheimnis.",
    ),
    ("Note alerts stopped", "Notizalarme gestoppt"),
    ("Not set up", "Nicht eingerichtet"),
    ("Off", "Aus"),
    ("Stopped", "Gestoppt"),
    ("On", "An"),
    ("No list yet", "Noch keine Liste"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "Wohin Arauto eine Nachricht an eine OpenBot-Routine sendet, wenn eine Notiz eintrifft, und der zugehörige Signaturschlüssel.",
    ),
    ("Who receives the notes", "Wer die Notizen erhält"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "Der OpenBot-Agent, der die Notizen erhält, ausgewählt aus der von OpenBot gesendeten Liste.",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "Was OpenBot für das Verzeichnis über sich geschrieben hat. Du kannst es lesen und löschen.",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot wird beim nächsten Aufruf abgewiesen und seine Notizalarme enden. Fragt nach dem Namen.",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "Entfernt diese Linie mit ihren Verknüpfungen, Notizalarmen und der Agentenliste aus dem Hub. Fragt nach dem Namen.",
    ),
    (
        "AI agents on your computer",
        "KI-Agenten auf deinem Computer",
    ),
    (
        "On your computer · with OAuth sign-in",
        "Auf deinem Computer · mit OAuth-Anmeldung",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "Genehmige auf dem Computer, auf dem OpenBot läuft, nicht am Handy oder an einem anderen Computer: Die Anmeldung kehrt dorthin zurück.",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "Hier gibst du dieser Linie einen Namen, zum Beispiel nach dem Computer, auf dem OpenBot läuft.",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "In OpenBot fügst du die Adresse dieses Hubs als MCP-Server hinzu.",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot öffnet deinen Browser auf einer Seite dieses Hubs: Dort genehmigst du die Anmeldung mit deinem Passkey. Sie kehrt zu 127.0.0.1 auf dem Computer zurück, auf dem OpenBot läuft.",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "Fertig. Danach richtest du die Notizalarme ein und wählst, welcher OpenBot-Agent die Notizen erhält.",
    ),
    ("Name of the line", "Name der Linie"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "Die Anmeldung schließt 30 Minuten nach dem Öffnen. Mach in ihrer Zeile weiter.",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "Richte als Nächstes die Notizalarme ein, damit eine neue Notiz OpenBot erreicht. OpenBot sendet nach der Anmeldung die Liste seiner Agenten: Dort wählst du, welcher die Notizen erhält.",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "Öffne in OpenBot Marketplace › Apps und füge einen MCP-Server mit dieser Adresse hinzu.",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot öffnet deinen Browser zur Anmeldung. Genehmige sie auf der Seite, die sich öffnet.",
    ),
    ("Line created", "Linie erstellt"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot wird beim nächsten Aufruf abgewiesen und seine Notizalarme enden. Die Linie, ihre Verknüpfungen und ihre Notizen bleiben; um zurückzukehren, melde dich über ihre Aktionen erneut an.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} verlässt den Hub: Anmeldung, Verknüpfungen, Notizalarme, Agentenliste und Profil werden gelöscht, und OpenBot wird beim nächsten Aufruf abgewiesen.",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "Anmeldung von {name} widerrufen. OpenBot wird beim nächsten Aufruf abgewiesen und seine Notizalarme enden.",
    ),
    ("(this computer)", "(dieser Computer)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "Genehmige nur, wenn du diese Anmeldung gerade in OpenBot auf diesem Computer gestartet hast.",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "Auch ein anderer Cursor-Agent, nicht nur Grok Bot, kann diese Adresse verwenden. Genehmige nur, wenn du diese Anmeldung in Grok Bot gestartet hast.",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "Diese Adresse stammt nicht von einer OpenBot-Routine. Kopiere sie aus der Routine in OpenBot.",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "Das ist nicht das Signaturgeheimnis einer OpenBot-Routine. Kopiere es erneut aus der Routine in OpenBot.",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot ist nicht angemeldet. Schließe zuerst seine Anmeldung ab.",
    ),
    (
        "This line already holds the most note alerts it can.",
        "Diese Linie hat bereits die höchstmögliche Zahl an Notizalarmen.",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot sagt, dass diese Routine nicht existiert.",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "OpenBot ist auf diesem Computer geschlossen oder beschäftigt. Öffne es und versuche es erneut.",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot hat nicht geantwortet. Versuche es erneut.",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "OpenBot wurde gefragt. Die Liste ändert sich, sobald es antwortet.",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "Dieser Agent steht nicht mehr in der Liste. Wähle einen der Agenten unten.",
    ),
    ("Note alerts · {name}", "Notizalarme · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "Wenn eine Notiz eintrifft, sendet Arauto eine signierte Nachricht an eine Routine in OpenBot.",
    ),
    (
        "Webhook address of the routine",
        "Webhook-Adresse der Routine",
    ),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "Es werden nur Adressen akzeptiert, die mit https://signal.openbot.run/v1/webhooks/ beginnen.",
    ),
    (
        "Secret saved · never shown",
        "Geheimnis gespeichert · wird nie angezeigt",
    ),
    ("Turn off note alerts", "Notizalarme ausschalten"),
    (
        "Signing secret of the OpenBot routine",
        "Signaturgeheimnis der OpenBot-Routine",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "Öffne in OpenBot die Routine, erzeuge ihr Signaturgeheimnis neu, kopiere es und füge es hier ein. Arauto zeigt es nie wieder an.",
    ),
    ("Turn off note alerts?", "Notizalarme ausschalten?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto sendet die Notiznachricht nicht mehr an die OpenBot-Routine. Adresse und Schlüssel werden gelöscht. Notizen warten im Thread, bis OpenBot den Hub aufruft.",
    ),
    ("Turn off", "Ausschalten"),
    (
        "Who receives the notes · {name}",
        "Wer die Notizen erhält · {name}",
    ),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, der zuvor von dir gewählte Agent, steht nicht in der neuesten Liste von OpenBot. Notizen gehen jetzt an {sender}, den Agenten, der die Liste gesendet hat. Wähle unten einen anderen, wenn du möchtest.",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot sendet seine Liste nach der Anmeldung.",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "Richte die Notizalarme ein, um die Liste bei OpenBot anfragen zu können.",
    ),
    ("List received {time}", "Liste empfangen {time}"),
    (
        "Ask OpenBot for the list again",
        "OpenBot erneut nach der Liste fragen",
    ),
    ("Search agents", "Agenten suchen"),
    (
        "Agent that receives the notes",
        "Agent, der die Notizen erhält",
    ),
    ("No agent matches", "Kein Agent passt"),
    (
        "Sent this list · default",
        "Hat diese Liste gesendet · Standard",
    ),
    (
        "Disconnected — needs a new pairing",
        "Getrennt — braucht eine neue Kopplung",
    ),
    ("failed in the engine", "ist in der Engine fehlgeschlagen"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "Unter Nummern: Neu starten; schlägt es erneut fehl, Erneut koppeln.",
    ),
    ("needs a new pairing", "braucht eine neue Kopplung"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "Unter Nummern: Erneut koppeln, mit dem Telefon der Nummer zur Hand.",
    ),
    ("cannot reconnect", "kann sich nicht neu verbinden"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "Der Hub versucht es selbst weiter; kommt sie nicht zurück, prüfen Sie die Engine auf dem Server.",
    ),
    ("is stopped in the engine", "ist in der Engine gestoppt"),
    (
        "was paired with another telephone",
        "wurde mit einem anderen Telefon gekoppelt",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "Unter Nummern das neue Telefon bestätigen oder die Kopplung rückgängig machen.",
    ),
    ("is restricted by Meta", "ist von Meta eingeschränkt"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Sehen Sie die Warnungen des Kontos in den Business settings von Meta.",
    ),
    (
        "had its keys refused by Meta",
        "hat von Meta abgelehnte Schlüssel",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "Ersetzen Sie sie in ihren Aktionen, Schlüssel ersetzen.",
    ),
    (
        "has a payment problem at Meta",
        "hat ein Zahlungsproblem bei Meta",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "Prüfen Sie die Zahlungsmethode in Mission 9 der Einrichtungsanleitung.",
    ),
    (
        "is not registered on the Cloud API",
        "ist nicht in der Cloud API registriert",
    ),
    (
        "Register it again in its Actions, Register again.",
        "Registrieren Sie sie erneut in ihren Aktionen, Erneut registrieren.",
    ),
    ("{n} min", "{n} Min."),
    ("{n} h", "{n} Std."),
    ("{n} d", "{n} Tg."),
    ("Number down", "Nummer ausgefallen"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {situation}, seit {time}. Sie empfängt und sendet keine Nachrichten. {action}",
    ),
    ("Number back", "Nummer wieder da"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) funktioniert wieder seit {time}, nach {duration} Ausfall.",
    ),
    ("Engine not answering", "Engine antwortet nicht"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "Die WhatsApp-Web-Engine antwortet seit {time} nicht. Ihre {n} Nummern empfangen und senden keine Nachrichten. Prüfen Sie die Engine auf dem Server.",
    ),
    ("Engine back", "Engine wieder da"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "Die WhatsApp-Web-Engine antwortet wieder seit {time}, nach {duration} Ausfall.",
    ),
];
