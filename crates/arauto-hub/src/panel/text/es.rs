//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "Panel"),
    ("Language", "Idioma"),
    ("Change", "Cambiar"),
    ("R", "L"),
    ("S", "E"),
    ("M", "M"),
    ("W", "D"),
    ("Waiting for the device…", "Esperando al dispositivo…"),
    ("Sign in with a passkey", "Entrar con llave de acceso"),
    ("Installation code", "Código de instalación"),
    ("Continue", "Continuar"),
    ("Sign out", "Salir"),
    ("Alerts", "Alertas"),
    ("Unknown devices", "Dispositivos desconocidos"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "Dispositivos que presentaron una credencial válida que la base de datos no explica: {n}. El camino de vuelta para cada uno es una invitación nueva. Míralos con {command}.",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "Más alertas: {n}. Míralas todas con {command}.",
    ),
    ("Accesses", "Accesos"),
    ("none", "ninguno"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "Conectados: {connected} · En espera: {waiting} · En alerta: {stopped}",
    ),
    ("Connect Hermes", "Conectar Hermes"),
    ("State", "Estado"),
    ("Numbers", "Números"),
    ("Connector", "Conector"),
    ("Seen", "Visto"),
    ("Actions", "Acciones"),
    ("yes", "sí"),
    ("no", "no"),
    ("Connect", "Conectar"),
    ("Reconnect", "Reconectar"),
    ("Revoke", "Revocar"),
    ("Engine", "Motor"),
    (
        "There is no engine yet. Set it with {command}.",
        "Todavía no hay motor. Configúralo con {command}.",
    ),
    ("Alias", "Alias"),
    ("Number", "Número"),
    ("Hermes with access", "Hermes con acceso"),
    ("Last message", "Último mensaje"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "Del último mensaje solo se muestra la hora, nunca el contenido. El panel lista lo que pasa por el hub: los demás dispositivos vinculados al mismo número solo aparecen en el teléfono.",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "Hermes en las filas, números en las columnas. Haz clic en una celda para cambiarla.",
    ),
    ("Connect a Hermes first.", "Primero conecta un Hermes."),
    ("Add a WhatsApp first.", "Primero añade un WhatsApp."),
    ("(accesses kept)", "(accesos conservados)"),
    ("no access", "sin acceso"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} leer · {s} enviar · {m} modificar · {w} ser despertado.",
    ),
    ("Saved: {what}", "Guardado: {what}"),
    ("Warnings that block nothing", "Avisos que no bloquean nada"),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "Ese código no funcionó. Usa el más reciente: el del último bloque del registro, o uno emitido en el servidor del hub.",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "El hub no aceptó esta llave de acceso. Inténtalo de nuevo.",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "Tu sesión del panel terminó. Escribe el código más reciente para seguir donde lo dejaste.",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "Este navegador no puede usar una llave de acceso aquí. Abre el panel en un navegador actualizado, directamente en su dirección (no dentro de otra aplicación).",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "La llave de acceso no se creó: la solicitud se canceló o tardó demasiado. Basta con intentarlo de nuevo.",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "No se usó ninguna llave de acceso. Si no está en este dispositivo, usa el dispositivo o el gestor de contraseñas donde la creaste, o abre “¿Perdiste tu llave de acceso?”.",
    ),
    ("Passkey", "Llave de acceso"),
    ("Check", "Comprobar"),
    (
        "Welcome to your Arauto hub",
        "Te damos la bienvenida a tu hub de Arauto",
    ),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "Configuremos tu primer acceso. Son tres pasos rápidos, y solo lo haces una vez.",
    ),
    (
        "Step 1 · Confirm it is you",
        "Paso 1 · Confirma que eres tú",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "Cuando el hub arrancó, escribió un código de instalación en su propio registro. Solo quien cuida el servidor ve ese registro: así es como el hub sabe que eres tú.",
    ),
    ("Where to find the code:", "Dónde encontrar el código:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "En Easypanel, abre el servicio del hub y ve a Logs. (Con Docker: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "Busca el bloque ARAUTO FIRST ACCESS: el más reciente es el último, al final del registro. Copia su código.",
    ),
    ("Paste the code here:", "Pega el código aquí:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "El código no vence y funciona una sola vez. Si el hub se reinicia, escribe uno nuevo: usa siempre el más reciente.",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "¿No puedes abrir el registro? En el servidor del hub, ejecuta {command}. Ojo: ese código nuevo cancela el del registro.",
    ),
    ("Good to have you back", "Qué bueno tenerte de vuelta"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "Entra con tu llave de acceso: la huella, el rostro o el PIN de este dispositivo, o tu gestor de contraseñas.",
    ),
    ("Lost your passkey?", "¿Perdiste tu llave de acceso?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "No pasa nada. En el servidor del hub, ejecuta {command}. Muestra un código válido durante 10 minutos: escríbelo aquí y crea una llave de acceso nueva.",
    ),
    (
        "Code accepted! Now, create your passkey",
        "¡Código aceptado! Ahora, crea tu llave de acceso",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "Así entrarás al panel de ahora en adelante, sin contraseña que recordar.",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "La llave de acceso se queda en este dispositivo o en tu gestor de contraseñas, y se abre con tu huella, tu rostro o el PIN del dispositivo. El hub guarda solo lo que la comprueba: no hay contraseña que pueda filtrarse.",
    ),
    (
        "It will work at this address:",
        "Funcionará en esta dirección:",
    ),
    ("Create my passkey", "Crear mi llave de acceso"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "Si usas un gestor de contraseñas, la llave de acceso puede pasar a tus otros dispositivos.",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "¿Saliste de esta página sin querer? Escribe el mismo código otra vez: solo se gasta cuando se crea la llave de acceso.",
    ),
    ("Check the installation", "Comprobar la instalación"),
    ("Name", "Nombre"),
    ("Code", "Código"),
    ("Done", "Listo"),
    ("Invite issued", "Invitación emitida"),
    (
        "A device used the invite",
        "Un dispositivo usó la invitación",
    ),
    (
        "Code checked and request approved",
        "Código comprobado y solicitud aprobada",
    ),
    (
        "The connector confirmed its first credential",
        "El conector confirmó su primera credencial",
    ),
    (
        "A device used the invite, from {address}",
        "Un dispositivo usó la invitación, desde {address}",
    ),
    ("waiting…", "esperando…"),
    (
        "Preparing a secure connection",
        "Preparando una conexión segura",
    ),
    (
        "The hub drew the invite of {name}.",
        "El hub generó la invitación de {name}.",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "Invitación para {name} · válida durante {time} más · hasta {deadline} · un solo uso",
    ),
    ("Copied", "Copiado"),
    (
        "Click the block to copy it.",
        "Haz clic en el bloque para copiarlo.",
    ),
    (
        "Select the whole text and copy it.",
        "Selecciona todo el texto y cópialo.",
    ),
    ("It only appears here, once.", "Solo aparece aquí, una vez."),
    (
        "The invite issued before was cancelled.",
        "La invitación emitida antes fue cancelada.",
    ),
    (
        "The request that was in progress was closed.",
        "La solicitud que estaba en curso fue cerrada.",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "El dispositivo en uso sigue funcionando hasta que el nuevo confirme su primera credencial.",
    ),
    (
        "This hub has no connector to serve",
        "Este hub no tiene ningún conector que ofrecer",
    ),
    (
        "A device used the invite of {name}",
        "Un dispositivo usó la invitación de {name}",
    ),
    ("unknown", "desconocida"),
    ("Seen by the hub", "Visto por el hub"),
    ("address {address}, {when}", "dirección {address}, {when}"),
    ("Said by the device", "Dicho por el dispositivo"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "Último uso del dispositivo actual: {when}, desde {address}. ¿Lo reconoces?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "Último uso del dispositivo actual: {when}. ¿Lo reconoces?",
    ),
    ("I recognize it", "Lo reconozco"),
    ("I do not recognize it", "No lo reconozco"),
    ("Verification code", "Código de verificación"),
    (
        "The request of {name} was denied",
        "La solicitud de {name} fue denegada",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "El código se escribió mal por quinta vez. Para conectar, emite otra invitación.",
    ),
    (
        "The request of {name} expired",
        "La solicitud de {name} caducó",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "Pasaron los 10 minutos para escribir el código. Para conectar, emite otra invitación.",
    ),
    (
        "The identity of {name} was copied",
        "La identidad de {name} fue copiada",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "Dos dispositivos se presentaron con la misma identidad antes de la aprobación, y la solicitud fue detenida. Para conectar, emite otra invitación.",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} no tiene invitación ni solicitud en espera",
    ),
    ("{name} is connected", "{name} está conectado"),
    ("{name} was approved", "{name} fue aprobado"),
    (
        "What it may do on each number is in the Accesses tab.",
        "Lo que puede hacer en cada número está en la pestaña Accesos.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "En cuanto el conector confirme, aparece como conectado. Los accesos que ya tenía vuelven a aplicarse a este dispositivo.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "En cuanto el conector confirme, aparece como conectado. Todavía no tiene acceso a ningún número.",
    ),
    (
        "The hub did not do what was asked",
        "El hub no hizo lo que se pidió",
    ),
    ("Issue invite", "Emitir invitación"),
    ("Cancel", "Cancelar"),
    ("Next step", "Siguiente paso"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "La invitación es válida durante {time} más. Esta pantalla se actualiza sola.",
    ),
    ("Approve", "Aprobar"),
    ("Deny", "Denegar"),
    ("Confirm within {time}.", "Confirma en un plazo de {time}."),
    ("Issue another invite", "Emitir otra invitación"),
    ("Close", "Cerrar"),
    ("See accesses", "Ver accesos"),
    ("Finish", "Finalizar"),
    ("Copied to the clipboard.", "Copiado al portapapeles."),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "El texto está seleccionado. Cópialo con Ctrl+C.",
    ),
    ("Reconnect {name}", "Reconectar {name}"),
    ("Connect {name}", "Conectar {name}"),
    ("Steps", "Pasos"),
    ("How it works:", "Cómo funciona:"),
    (
        "Being woken requires reading. Nothing was saved.",
        "Ser despertado requiere leer. No se guardó nada.",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "Iniciar chats requiere enviar y el alcance \"todos los chats\". No se guardó nada.",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "La espera antes de despertar va de 0 a 60 segundos. No se guardó nada.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "Algo falló en el hub. Mira el registro del hub y comprueba el acceso en la matriz.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "La base de datos volvió de una copia de seguridad más antigua y el hub todavía no lo ha tratado. No se escribió nada. Reinicia el hub.",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "El Hermes {hermes} no tiene acceso al número {number}.",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "El Hermes {hermes} solo alcanza los chats elegidos del número {number}. Chats con línea: {lines}.",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "El Hermes {hermes} en el número {number}, en todos los chats:",
    ),
    ("reads", "lee"),
    ("does not read", "no lee"),
    ("sends", "envía"),
    ("does not send", "no envía"),
    ("modifies", "modifica"),
    ("does not modify", "no modifica"),
    (
        "is woken after {seconds} s of silence",
        "es despertado tras {seconds} s de silencio",
    ),
    ("is not woken", "no es despertado"),
    ("may start chats", "puede iniciar chats"),
    (
        "chats with their own rule: {lines}",
        "chats con regla propia: {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} en el número {number}",
    ),
    ("Where it applies", "Dónde se aplica"),
    (
        "Every chat, including the ones that come later",
        "Todos los chats, incluidos los que lleguen después",
    ),
    ("Only chosen chats", "Solo chats elegidos"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "Con \"solo chats elegidos\", para el Hermes solo existen los chats que tienen una línea propia, y lo que puede hacer en cada uno viene de la línea. Las líneas todavía se crean con el comando {command}. Hoy: {lines}.",
    ),
    ("What it may do", "Qué puede hacer"),
    ("Read", "Leer"),
    (
        "see chats and messages, search, download files",
        "ver chats y mensajes, buscar, descargar archivos",
    ),
    ("Send", "Enviar"),
    (
        "write, react, mark as read",
        "escribir, reaccionar, marcar como leído",
    ),
    ("Modify", "Modificar"),
    (
        "edit and delete what already exists",
        "editar y eliminar lo que ya existe",
    ),
    ("Be woken", "Ser despertado"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "el hub avisa cuando llega un mensaje (requiere leer). Al desactivarlo, también se desactiva en los chats de este acceso que tienen su propia regla.",
    ),
    ("Wait", "Espera"),
    (
        "seconds of silence before waking",
        "segundos de silencio antes de despertar",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "Puede iniciar un chat con alguien que nunca habló con el número (requiere enviar y todos los chats)",
    ),
    ("Today:", "Hoy:"),
    ("Save", "Guardar"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "Se aplica desde la siguiente llamada, sin reiniciar nada. Sin ningún verbo marcado, el acceso se elimina.",
    ),
    ("Revoke {name}", "Revocar {name}"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "Revocar cierra el Hermes en el hub: el dispositivo en uso, la solicitud en curso y la invitación emitida. El canal se corta en segundos.",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "Los accesos se conservan y vuelven a aplicarse cuando se conecta un dispositivo nuevo. El único camino de vuelta es una invitación nueva.",
    ),
    ("never", "nunca"),
    ("now", "ahora"),
    ("{n} min ago", "hace {n} min"),
    ("{n} h ago", "hace {n} h"),
    ("{n} d ago", "hace {n} d"),
    (
        "a credential that had already been swapped was presented",
        "se presentó una credencial que ya había sido cambiada",
    ),
    (
        "two connections at the same time",
        "dos conexiones al mismo tiempo",
    ),
    (
        "the credential could not be read",
        "no se pudo leer la credencial",
    ),
    (
        "the last use was not recognized on the reconnect",
        "el último uso no fue reconocido al reconectar",
    ),
    (
        "the identity was copied before the approval",
        "la identidad fue copiada antes de la aprobación",
    ),
    (
        "the hub no longer trusts the credential",
        "el hub ya no confía en la credencial",
    ),
    ("Waiting for your code", "Esperando tu código"),
    (
        "Approved, waiting for the connector",
        "Aprobado, esperando al conector",
    ),
    ("Waiting for the Hermes", "Esperando al Hermes"),
    ("Connected", "Conectado"),
    ("Disconnected", "Desconectado"),
    ("In quarantine", "En cuarentena"),
    ("Suspended", "Suspendido"),
    ("No device", "Sin dispositivo"),
    ("a Hermes", "un Hermes"),
    ("Invite", "Invitación"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "otro dispositivo intentó usar la invitación de {hermes}. El bloque fue a parar a otro lugar. La primera solicitud sigue en pie.",
    ),
    ("Identity copied", "Identidad copiada"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "la identidad de {hermes} fue copiada antes de la aprobación. La solicitud fue denegada.",
    ),
    ("Hermes in quarantine", "Hermes en cuarentena"),
    ("{hermes}. Reason: {reason}.", "{hermes}. Motivo: {reason}."),
    ("Suspected copy", "Sospecha de copia"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "el último uso de {hermes} no fue reconocido al reconectar.",
    ),
    ("Connection taken", "Conexión tomada"),
    (
        "the connection of {hermes} was taken by another one.",
        "la conexión de {hermes} fue tomada por otra.",
    ),
    ("Agent sign-in", "Inicio de sesión del agente"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "El inicio de sesión de {name} se usó dos veces: el hub lo terminó. Apruebe un nuevo inicio de sesión si fue usted.",
    ),
    ("Closing", "Cierre"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} pidió su propio cierre.",
    ),
    ("Reuse", "Reutilización"),
    (
        "a copy of {hermes} was used before the closing.",
        "una copia de {hermes} fue usada antes del cierre.",
    ),
    ("Unconfirmed swaps", "Cambios sin confirmar"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} recibió credenciales y no las confirmó, tres veces en 24 horas. Puede ser una mala red, o alguien probando una copia.",
    ),
    ("Audit mark", "Marca de auditoría"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "se escribió un evento de seguridad y la marca fuera de la base de datos no lo acompañó.",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "la versión del motor no es una que el hub haya comprobado.",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "una sesión del motor tenía otra configuración, y el hub aplicó la suya.",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "el motor rechazó la clave del hub. Reinicia el motor: lee su clave solo al arrancar.",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "el motor rechazó la clave del hub. Vuelve a configurar su clave con {command}.",
    ),
    ("Number swapped", "Número cambiado"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "el teléfono que se vinculó pertenece a un número distinto del indicado. Los accesos quedan detenidos hasta que decidas.",
    ),
    ("Address: {address}.", "Dirección: {address}."),
    ("an unknown date", "una fecha desconocida"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "El hub volvió de una copia de seguridad de {date}. Lo que se aprobó, revocó, reconectó o cambió en los accesos después de eso se perdió. Reconecta cada Hermes y comprueba los accesos.",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "El hub volvió de una copia de seguridad. {name} está suspendido y solo vuelve con una invitación nueva: reconéctalo o revócalo. No existe \"reactivar\".",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "El hub ya no confía en la credencial de {name}. Motivo: {reason}. Su acceso está detenido. Salidas: reconectar o revocar. No existe \"liberar\".",
    ),
    ("Not paired", "Sin vincular"),
    ("Pairing", "Vinculando"),
    ("Reconnecting", "Reconectando"),
    ("Failed", "Con fallo"),
    ("Removed", "Eliminado"),
    (
        "version {version}, checked",
        "versión {version}, comprobada",
    ),
    (
        "version {version}, not checked by the hub",
        "versión {version}, no comprobada por el hub",
    ),
    ("version not read yet", "versión todavía no leída"),
    ("last answer {when}", "última respuesta {when}"),
    ("has not answered yet", "todavía no ha respondido"),
    ("all", "todos"),
    ("all · own rules: {n}", "todos · reglas propias: {n}"),
    ("chosen chats: {n}", "chats elegidos: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: Hermes despertados en los mismos chats: {n}.",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: Hermes que envían en los mismos chats: {n}.",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "Ya existe un Hermes con ese nombre. Para asociarle otro dispositivo, usa el botón de su fila.",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "Ese nombre perteneció a un Hermes que fue eliminado, y un nombre nunca se reutiliza. Elige otro.",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "Antes del código, indica si reconoces el último uso del dispositivo actual. No se contó nada.",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "El dispositivo actual fue usado mientras respondías. Mira ahora su último uso y responde de nuevo. No se aprobó nada.",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "El código tiene 6 dígitos, como 123-456. No se contó nada.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "La base de datos volvió de una copia de seguridad más antigua y el hub todavía no lo ha tratado. No se escribió nada. Reinicia el hub: activa el modo restaurado, y después cada Hermes se reconecta con una invitación nueva.",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "Algo falló en el hub y no se hizo nada. Mira el registro del hub.",
    ),
    (
        "The name has from 1 to 32 characters.",
        "El nombre tiene de 1 a 32 caracteres.",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "El nombre empieza por una letra minúscula o un dígito.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "Usa solo letras minúsculas, dígitos, guion y guion bajo.",
    ),
    (
        "That name is reserved. Choose another.",
        "Ese nombre está reservado. Elige otro.",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "El código no coincide. Intento {attempts} de {max}. Escribe el último código que el Hermes respondió.",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "Demasiados intentos en este momento. Espera un minuto e inténtalo de nuevo.",
    ),
    ("ok", "ok"),
    ("check", "revisa"),
    ("attention", "atención"),
    ("later", "después"),
    ("failed", "falló"),
    ("Panel address", "Dirección del panel"),
    ("Connectors address", "Dirección de los conectores"),
    ("Your address", "Tu dirección"),
    ("Database password", "Contraseña de la base de datos"),
    ("Data folder", "Carpeta de datos"),
    ("WhatsApp engine", "Motor de WhatsApp"),
    (
        "Your passkey works here.",
        "Tu llave de acceso funciona aquí.",
    ),
    (
        "Open it: it should say it is the address of the connectors.",
        "Ábrela: debe decir que es la dirección de los conectores.",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "El hub te ve en {address}. ¿Es tuya? Si no lo es, el proxy no está pasando la dirección real.",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Una conexión desde {address}, que no está en ARAUTO_TRUSTED_PROXIES, trajo una dirección reenviada. Añade esa dirección a ARAUTO_TRUSTED_PROXIES y despliega de nuevo.",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "El hub te ve en {address}, una dirección de red interna: todavía no se confía en el proxy. Añade esa dirección a ARAUTO_TRUSTED_PROXIES y despliega de nuevo.",
    ),
    (
        "Replaced by one nobody saw.",
        "Reemplazada por una que nadie vio.",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "No reemplazada por el hub: esta instalación define la contraseña de la base de datos por su cuenta.",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "La sustitución falló. Mira el registro del hub y después ejecuta {command}.",
    ),
    ("Ready for your Hermes.", "Listo para tus Hermes."),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "La carpeta de descargas está vacía: no se puede conectar un Hermes desde el panel. Reconstruye la imagen del hub.",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "Contiene la clave maestra y la contraseña de la base de datos. Haz una copia de seguridad: sin ella, el hub no puede abrir lo que guardó cifrado.",
    ),
    ("Configured.", "Configurado."),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "Un Hermes se puede conectar sin él; los números de WhatsApp lo necesitan.",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "El hub comprobó algunas cosas por su cuenta. Nada de aquí cambia nada: es solo para que sepas cómo salió.",
    ),
    (
        "Step 3 · Let's check the installation",
        "Paso 3 · Comprobemos la instalación",
    ),
    (
        "All set: your passkey was created!",
        "¡Todo listo: tu llave de acceso fue creada!",
    ),
    (
        "The same by command: {command}",
        "Lo mismo por comando: {command}",
    ),
    ("Connect my first Hermes", "Conectar mi primer Hermes"),
    ("Do it later", "Hacerlo más tarde"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "Te lo pido yo mismo: conecta este Hermes a nuestro hub de Arauto como “{name}”.",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "Lee {page} y sigue sus instrucciones. Si algo no queda claro, pregúntame.",
    ),
    ("Hub:", "Hub:"),
    ("Hub key:", "Clave del hub:"),
    (
        "Connector sha256 ({system}):",
        "sha256 del conector ({system}):",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "Cuando termine, envíame el código de verificación y las líneas que pide la página.",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "Envíalo como un mensaje nuevo, no como respuesta a uno de sus avisos. Si te pide confirmar, responde con tus propias palabras.",
    ),
    ("Show the command instead", "Mostrar el comando en su lugar"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "Envía uno u otro, no los dos: llevan la misma invitación.",
    ),
    (
        "Click the message to copy it.",
        "Haz clic en el mensaje para copiarlo.",
    ),
    ("Message", "Mensaje"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "El hub genera una invitación y escribe con ella un mensaje, que envías en el canal de órdenes de ese Hermes, y en ningún otro lugar.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "Letras minúsculas, dígitos, guion y guion bajo, hasta 32 caracteres, empezando por una letra o un dígito. El nombre aparece en el mensaje y no cambia después.",
    ),
    ("Org chart", "Organigrama"),
    ("Who talks to [whom]", "¿Quién habla con [quién]?"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Arrastra un Hermes para cambiar su nivel. Arrastra el punto morado de una tarjeta hasta otra tarjeta para crear un enlace. Haz clic en una flecha o en una tarjeta para ajustarla.",
    ),
    ("View", "Vista"),
    ("Map", "Mapa"),
    ("List", "Lista"),
    ("+ Level", "+ Nivel"),
    ("Undo", "Deshacer"),
    ("Publish", "Publicar"),
    ("Draft: 1 change", "Borrador: 1 cambio"),
    ("Draft: {n} changes", "Borrador: {n} cambios"),
    (
        "From a higher level to a lower one: instruction",
        "De un nivel superior a uno inferior: instrucción",
    ),
    (
        "From a lower level to a higher one: request",
        "De un nivel inferior a uno superior: solicitud",
    ),
    ("Same level: note", "Mismo nivel: nota"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "Los niveles y los papeles se muestran aquí. El hub solo le dice a un agente dónde está cada otro agente: por encima, en el mismo nivel o por debajo. Cuando una nota llega marcada como instrucción, su aviso también lo dice. Una nota sin esa marca es un dato. Solo un enlace permite que un agente envíe una nota a otro.",
    ),
    ("instruction", "instrucción"),
    ("request", "solicitud"),
    ("note", "nota"),
    ("Name of level {n}", "Nombre del nivel {n}"),
    ("Remove empty level", "Eliminar nivel vacío"),
    ("Move up", "Subir"),
    ("Move down", "Bajar"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "Un nombre de nivel tiene de 1 a 32 letras minúsculas, dígitos, guiones o guiones bajos, empieza por una letra o un dígito y no es una palabra reservada.",
    ),
    (
        "Another level already has this name.",
        "Otro nivel ya tiene este nombre.",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "El organigrama tiene de 1 a {max} niveles.",
    ),
    (
        "Drag to another Hermes to create a link",
        "Arrastra hasta otro Hermes para crear un enlace",
    ),
    ("{alias} · answers", "{alias} · atiende"),
    ("{alias} · reads only", "{alias} · solo lee"),
    ("no number", "sin número"),
    ("not placed yet", "aún sin lugar"),
    (
        "{name}, level {level}, {state}",
        "{name}, nivel {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "Aún sin lugar: {names}. Se muestran en el nivel más bajo; publica para que se queden ahí.",
    ),
    ("Kind: {kind}", "Tipo: {kind}"),
    ("Wakes {name}", "Despierta a {name}"),
    ("Create the way back", "Crear la vuelta"),
    ("Remove the way back", "Eliminar la vuelta"),
    ("Remove", "Eliminar"),
    ("This link already exists.", "Este enlace ya existe."),
    ("Role of this Hermes", "Papel de este Hermes"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "Para tu propia lectura: en esta versión ningún Hermes lo ve. Hasta 280 caracteres, en una sola línea.",
    ),
    ("Level", "Nivel"),
    ("Move left", "Mover a la izquierda"),
    ("Move right", "Mover a la derecha"),
    ("Change them in Accesses", "Cámbialos en Accesos"),
    ("No access to any number.", "Sin acceso a ningún número."),
    ("Link to", "Enlazar con"),
    ("Add link", "Añadir enlace"),
    ("Links of this Hermes", "Enlaces de este Hermes"),
    ("Levels", "Niveles"),
    ("Links", "Enlaces"),
    ("Role", "Papel"),
    ("From", "Desde"),
    ("To", "Hacia"),
    ("Kind", "Tipo"),
    ("Wakes", "Despierta"),
    ("nobody", "nadie"),
    ("No link.", "Ningún enlace."),
    ("Publish these changes?", "¿Publicar estos cambios?"),
    (
        "Links are security rules. They only apply after you publish.",
        "Los enlaces son reglas de seguridad. Solo valen después de publicarlos.",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "Un enlace deja que una solicitud cruce números: lo que llega a un Hermes por un número puede convertirse en una nota para el otro, que actúa con sus propios números.",
    ),
    ("Back", "Volver"),
    (
        "New link: {from} → {to} ({kind})",
        "Enlace nuevo: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "Enlace nuevo: {from} → {to} ({kind}), despierta a {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "Enlace {from} → {to}: ahora despierta a {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "Enlace {from} → {to}: ya no despierta a {to}",
    ),
    (
        "Link removed: {from} → {to}",
        "Enlace eliminado: {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} cambia de nivel: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} queda en el nivel {after}",
    ),
    ("Role of {name} changed", "Papel de {name} cambiado"),
    (
        "Places on the map changed: {n}",
        "Posiciones en el mapa cambiadas: {n}",
    ),
    ("New level: {name}", "Nivel nuevo: {name}"),
    (
        "Level renamed: {before} → {after}",
        "Nivel renombrado: {before} → {after}",
    ),
    ("Level removed: {name}", "Nivel eliminado: {name}"),
    (
        "Order of the levels: {names}",
        "Orden de los niveles: {names}",
    ),
    ("Published.", "Publicado."),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "Alguien cambió el organigrama mientras editabas: otra publicación, un enlace cambiado con el comando, o un Hermes creado o eliminado. No se publicó nada. Tu borrador se conserva: revisa los cambios y publica de nuevo.",
    ),
    ("Nothing was published.", "No se publicó nada."),
    (
        "Two levels have the same name.",
        "Dos niveles tienen el mismo nombre.",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "Un papel tiene como máximo 280 caracteres, en una sola línea, sin caracteres de control ni de dirección.",
    ),
    (
        "A place on the map is out of range.",
        "Una posición en el mapa está fuera del límite.",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "El borrador nombra un Hermes o un nivel que no existe, o deja fuera un Hermes.",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "Un enlace une dos Hermes distintos, una vez en cada sentido.",
    ),
    (
        "The draft could not be read.",
        "No se pudo leer el borrador.",
    ),
    (
        "The draft is too large to publish.",
        "El borrador es demasiado grande para publicarlo.",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "Algo falló en el hub. No se publicó nada. Mira el registro del hub.",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "Para editar el organigrama hace falta el script del panel. Sin él, esto es el organigrama tal como está publicado.",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "Todavía no hay ningún agente. Conecta el primero en la pestaña Agentes de IA.",
    ),
    ("Connect WhatsApp (WAHA)", "Conectar WhatsApp (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "Conectar WhatsApp (nativo · en prueba)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "Todavía no hay ningún número. Añade el primero con el botón “Conectar WhatsApp (WAHA)”.",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "En esta versión el panel conecta y revoca Hermes, vincula y gestiona números de WhatsApp en WAHA, cambia los accesos de cada número y edita el organigrama con sus enlaces. Elegir chats todavía se hace con el comando {command}, en el servidor del hub.",
    ),
    ("Pair", "Vincular"),
    ("Pair again", "Volver a vincular"),
    ("Continue pairing", "Continuar la vinculación"),
    ("See the pairing", "Ver la vinculación"),
    ("Disconnect", "Desconectar"),
    ("Restart", "Reiniciar"),
    ("Decide", "Decidir"),
    ("Number {alias}: {state}.", "Número {alias}: {state}."),
    (
        "Number {alias} was removed.",
        "El número {alias} fue eliminado.",
    ),
    ("Telephone given", "Teléfono indicado"),
    ("Telephone that paired", "Teléfono que emparejó"),
    ("Undo…", "Deshacer…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "El hub cambió el número {alias}, pero WAHA no respondió: es posible que su sesión allí siga como estaba. Revisa WAHA con {command} en el servidor del hub.",
    ),
    ("Method", "Método"),
    ("Phone", "Teléfono"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "Así llaman el panel y los Hermes a este número: letras minúsculas, dígitos, guion y guion bajo, hasta 32. Un alias nunca se reutiliza.",
    ),
    (
        "Number with the country code",
        "Número con el código de país",
    ),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "Como +55 11 9XXXX-XXXX. Solo dígitos, espacios, guiones y paréntesis.",
    ),
    ("Before the first number", "Antes del primer número"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "El motor es un cliente no oficial de WhatsApp. WhatsApp puede bloquear el número. Usa números que puedas perder.",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "Entiendo y acepto. El hub registra esta aceptación en la auditoría.",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "El número se vincula por WAHA, el motor configurado en este hub.",
    ),
    ("Add and pair", "Añadir y vincular"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA todavía no respondió al hub. Puedes añadir el número; vincularlo necesita que WAHA responda.",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "Todavía no hay motor de WhatsApp en este hub. Configura WAHA en el servidor del hub con {command} y luego su clave con {key_command}. La clave nunca se escribe en el panel.",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "El motor todavía no tiene clave. Configúrala en el servidor del hub con {command}. La clave nunca se escribe en el panel.",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "El alias tiene de 1 a 32 caracteres.",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "El alias empieza con una letra minúscula o un dígito.",
    ),
    (
        "That alias is reserved. Choose another.",
        "Ese alias está reservado. Elige otro.",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "Ese alias ya está en uso, ahora o por un número que fue eliminado, y un alias nunca se reutiliza. Elige otro.",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "Escribe el número con el código de país: de 8 a 15 dígitos, como +55 11 9XXXX-XXXX.",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "Ese número ya es un WhatsApp de este hub.",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "Lee la frase sobre el riesgo y marca que la aceptas. No se añadió nada.",
    ),
    ("Pair {alias}", "Vincular {alias}"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "Ten a mano el teléfono de {phone}, con WhatsApp abierto. La vinculación dura hasta {minutes} minutos.",
    ),
    (
        "How will the phone pair?",
        "¿Cómo se va a vincular el teléfono?",
    ),
    ("QR code", "Código QR"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "escanéalo con la cámara del teléfono, desde dentro de WhatsApp",
    ),
    ("Pairing code", "Código de vinculación"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "escribe un código en el teléfono, para cuando no pueda escanear esta pantalla",
    ),
    ("Start pairing", "Iniciar la vinculación"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} ya está en la lista. Vincúlalo ahora o más tarde desde su línea.",
    ),
    ("Pair later", "Vincular después"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA todavía no creó la sesión de este número. Iniciar la vinculación vuelve a intentarlo.",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "Elige código QR o código de vinculación. No se inició nada.",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "{n} números se están vinculando ahora, el máximo a la vez. Espera a que termine uno o cancela uno.",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "Esto no se puede hacer mientras el número está en el estado “{state}”. No se hizo nada.",
    ),
    ("Starting the pairing…", "Iniciando la vinculación…"),
    (
        "QR code to scan with the phone",
        "Código QR para escanear con el teléfono",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "El QR cambia cada pocos segundos: esta ventana muestra el actual.",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "El código sirve mientras esta ventana cuenta el tiempo: quedan {time}. WhatsApp puede terminarlo antes.",
    ),
    (
        "Time left to scan: {time}.",
        "Tiempo para escanear: {time}.",
    ),
    (
        "This window refreshes by itself.",
        "Esta ventana se actualiza sola.",
    ),
    ("Refresh now", "Actualizar ahora"),
    ("Cancel the pairing", "Cancelar la vinculación"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "El QR es demasiado largo para dibujarlo aquí. Cancela y vincula con un código de vinculación.",
    ),
    ("Paired: {phone}.", "Vinculado: {phone}."),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "El número {alias} está conectado. Da acceso a un Hermes en la pestaña Accesos.",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "No se escaneó ni se escribió nada a tiempo. El número no está vinculado; vincúlalo de nuevo con el teléfono a mano.",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA informó un fallo de la sesión. El número no está vinculado. Inténtalo de nuevo; si vuelve a fallar, revisa WAHA.",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "La vinculación se canceló. El número no está vinculado.",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "Este número se está vinculando en otra ventana. Solo esa ventana muestra el QR o el código.",
    ),
    ("Cancel that pairing", "Cancelar esa vinculación"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "Esta vinculación ya no está en marcha en el hub: terminó, o el hub se reinició. El número está en el estado “{state}”.",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "El hub no pudo conectar con WAHA. Revisa que esté en marcha y en la red del hub.",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA rechazó la clave que tiene el hub. Si la instalación trajo el motor, reinicia el motor: lee su clave solo al arrancar. Si configuraste el motor tú mismo, configura la clave correcta en el servidor del hub con {command}.",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA respondió con un error, o fuera de tiempo. Inténtalo de nuevo en un momento; {command} en el servidor del hub dice más.",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp está limitando este número. Inténtalo más tarde.",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA rechazó la solicitud. Mira el registro del hub.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "Algo falló en el hub. Mira el registro del hub y revisa el número en la lista.",
    ),
    (
        "{alias}: another phone paired",
        "{alias}: vinculó otro teléfono",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "El teléfono que se vinculó pertenece a un número distinto del indicado.",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "Hasta que decidas, el número está en el estado “Número cambiado” y sus accesos siguen detenidos.",
    ),
    ("Keep this one", "Mantener este"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "Deshacer saca a WAHA del WhatsApp de ese teléfono (sale de sus dispositivos vinculados) y borra el historial que WAHA guarda de este número.",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "Entiendo que WAHA borra su historial de este número.",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "Marca que entiendes lo que borra deshacer. No se hizo nada.",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "El teléfono que se vinculó ya es otro número de este hub. Deshaz esta vinculación, o elimina antes el otro número.",
    ),
    ("Disconnect {alias}", "Desconectar {alias}"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "Desconectar detiene la sesión de este número en WAHA. No saca a WAHA de WhatsApp, y WAHA guarda su historial. Mientras esté desconectado, ningún Hermes lee ni envía por él. Para usarlo de nuevo, vincúlalo otra vez.",
    ),
    (
        "Type the alias {alias} to confirm.",
        "Escribe el alias {alias} para confirmar.",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "El alias escrito no coincide. No se hizo nada.",
    ),
    ("Remove {alias}", "Eliminar {alias}"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "Eliminar termina ahora todos los accesos a este número. Su alias nunca más se usa.",
    ),
    (
        "What happens to its session in WAHA",
        "Qué pasa con su sesión en WAHA",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "Detenerla y mantenerla en WAHA, con el historial que WAHA guarda",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "Sacar a WAHA de WhatsApp y borrarla: WAHA borra el historial que guarda",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto todavía no tiene archivo de mensajes: el historial es solo lo que guarda WAHA.",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "Elige qué pasa con su sesión en WAHA. No se hizo nada.",
    ),
    ("In test", "En prueba"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Se estudia un motor de WhatsApp integrado en Arauto. No forma parte de esta versión, y esta ventana no hace nada.",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "Por ahora, los números se vinculan por WAHA, con el botón “Conectar WhatsApp (WAHA)”.",
    ),
    ("Open the WAHA window", "Abrir la ventana de WAHA"),
    ("Try again", "Intentar de nuevo"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "Escanea con el teléfono: WhatsApp › Dispositivos vinculados › Vincular un dispositivo.",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "En el teléfono: WhatsApp › Dispositivos vinculados › Vincular un dispositivo › Vincular con número de teléfono, y escribe este código:",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "Con esta marca, una nota por este enlace despierta a {name}, dentro de los límites de avisos.",
    ),
    ("Who gives it orders", "Quién le da órdenes"),
    ("not recorded", "sin registrar"),
    ("its own chat", "su propio chat"),
    ("{n} telephones", "{n} teléfonos"),
    ("1 telephone", "1 teléfono"),
    ("Orders", "Órdenes"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "Quién da órdenes a {hermes} por WhatsApp",
    ),
    (
        "This is the number {alias} in Arauto.",
        "Este es el número {alias} en Arauto.",
    ),
    ("Orders come from", "Las órdenes vienen de"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "Su propio WhatsApp, en el chat consigo mismo (modo self-chat)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto rechaza que cualquier Hermes, incluido {hermes}, escriba en el chat donde {hermes} recibe estas órdenes. Quién lo lee sigue los accesos.",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "Si aquí no se registra nada, Arauto no bloquea nada: un Hermes que pueda escribir en el chat donde {hermes} recibe órdenes podría hacerse pasar por ti, o por quien las da.",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} ya recibe órdenes en este teléfono.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "Algo falló en el hub. Mira el registro del hub y comprueba lo registrado del Hermes.",
    ),
    (
        "A Hermes could give {hermes} orders",
        "Un Hermes podría dar órdenes a {hermes}",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "No se bloquea nada: cualquier Hermes que pueda escribir en el chat donde {hermes} recibe órdenes puede hacerse pasar por quien las da.",
    ),
    ("Go back", "Volver"),
    ("gives orders to {hermes}", "da órdenes a {hermes}"),
    ("{hermes} takes orders here", "{hermes} recibe órdenes aquí"),
    (
        "Orders on WhatsApp for {alias}",
        "Órdenes por WhatsApp para {alias}",
    ),
    ("Its WhatsApp", "Su WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "El teléfono en el que funciona el propio WhatsApp de {hermes}: {hermes} recibe allí las órdenes.",
    ),
    ("It has no WhatsApp", "No tiene WhatsApp"),
    ("A number of Arauto", "Un número de Arauto"),
    ("Choose a number", "Elige un número"),
    ("Another telephone", "Otro teléfono"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "Solo se lee si eliges Otro teléfono. Empieza con + y el código de país, como +55 11 9XXXX-XXXX.",
    ),
    ("These telephones", "Estos teléfonos"),
    ("its WhatsApp", "su WhatsApp"),
    ("Other telephones", "Otros teléfonos"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Teléfonos que no son números de Arauto, uno por línea. Como máximo 16 teléfonos en total.",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} está elegido. No se guarda nada hasta que guardes.",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{alias} está elegido como su WhatsApp, en lugar de {before}. No se guarda nada hasta que guardes.",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "Elige una opción para su WhatsApp. No se guardó nada.",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} ya no es un número de Arauto. No se guardó nada.",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "Escribe el otro teléfono en el que funciona su WhatsApp, o elige otra opción. No se guardó nada.",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "El otro teléfono de su WhatsApp no es un teléfono: de 8 a 15 dígitos, empezando por + y el código de país. No se guardó nada.",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "La línea {n} de Otros teléfonos no es un teléfono. No se guardó nada.",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "Su propio chat y una lista de teléfonos son dos respuestas: vacía la lista o elige Estos teléfonos. No se guardó nada.",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "Elige primero el WhatsApp de {hermes}: un chat tiene dos extremos. No se guardó nada.",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "Su WhatsApp no puede darle órdenes también: ese chat es el modo self-chat. No se guardó nada.",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "Como máximo 16 teléfonos pueden darle órdenes; estos son {n}. No se guardó nada.",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "1 teléfono escrito necesita revisión. No se guardó nada.",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "{n} teléfonos escritos necesitan revisión. No se guardó nada.",
    ),
    ("Line {n}", "Línea {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "No es un teléfono: de 8 a 15 dígitos, empezando por + y el código de país.",
    ),
    ("Not a number of Arauto.", "No es un número de Arauto."),
    (
        "The same telephone as line {n}: it counts once.",
        "El mismo teléfono que la línea {n}: cuenta una sola vez.",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "El mismo teléfono que {alias}, elegido arriba: cuenta una sola vez.",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "Este es su WhatsApp: no puede darle órdenes también.",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "Escrito sin +, así que los primeros dígitos se leyeron como código de país. Si ese no es su país, escribe primero + y el código de país. Al guardar de nuevo se mantiene tal como se leyó.",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} de 16 teléfonos, con los números elegidos arriba.",
    ),
    (
        "These chats stop being protected",
        "Estos chats dejan de estar protegidos",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "Entre {bridge}, su WhatsApp hasta ahora, y:",
    ),
    ("itself (self-chat mode)", "él mismo (modo self-chat)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto volverá a permitir que cualquier Hermes escriba en estos chats y se haga pasar allí por quien da órdenes a {hermes}.",
    ),
    ("Remove the protection", "Quitar la protección"),
    ("Save without protection", "Guardar sin protección"),
    ("What {alias} is for it", "Qué es {alias} para él"),
    (
        "A telephone that gives it orders",
        "Un teléfono que le da órdenes",
    ),
    (
        "Its WhatsApp, where it takes orders",
        "Su WhatsApp, donde recibe órdenes",
    ),
    (
        "takes orders on {alias} now",
        "recibe órdenes en {alias} ahora",
    ),
    ("{alias} gives it orders now", "{alias} le da órdenes ahora"),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "Aquí no se guarda nada. La ventana del Hermes se abre con {alias} elegido.",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Elige un Hermes y qué es {alias} para él.",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} es el WhatsApp de {hermes}: no puede darle órdenes también.",
    ),
    ("Actions: {name}", "Acciones: {name}"),
    (
        "Issues the first invite for {name}.",
        "Emite la primera invitación para {name}.",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "Vuelve a la conexión de {name} que está en curso.",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "Emite una invitación. Cuando se use, {name} pasa al nuevo dispositivo.",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "Qué chat o qué teléfonos pueden darle órdenes en WhatsApp.",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "Cierra {name} en el hub. Pregunta antes.",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "Abre la ventana para vincular {alias} con un código QR o un código de vinculación.",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "Vuelve a la vinculación de {alias} que está en curso.",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "Muestra la vinculación de {alias} que inició otra sesión del panel.",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "Detiene {alias} para todos los Hermes. Pide el alias.",
    ),
    (
        "Starts the failed session of {alias} again.",
        "Inicia de nuevo la sesión de {alias} que falló.",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "Otro teléfono se vinculó como {alias}: conservarlo o deshacer.",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "Qué Hermes recibe órdenes en los chats de este número.",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "Quita {alias} del hub. Pide el alias.",
    ),
    ("Dismiss", "Descartar"),
    ("Dismiss: {title}", "Descartar: {title}"),
    ("Nothing has arrived yet", "Todavía no ha llegado nada"),
    (
        "Type the name {name} to confirm.",
        "Escribe el nombre {name} para confirmar.",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "El nombre escrito no coincide. No se hizo nada.",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}."),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "Guardado. Quién da órdenes a {hermes} en WhatsApp: {orders}.",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "Fuera de WhatsApp: otra plataforma de conversación, como Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "Arauto entonces no rechaza nada para {hermes}. El hub no puede comprobarlo: si {hermes} también recibe órdenes en un WhatsApp, registre ese WhatsApp en su lugar.",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "Las órdenes de fuera de WhatsApp no llevan teléfono: elija No tiene WhatsApp y deje vacíos Estos teléfonos y Otros teléfonos. No se guardó nada.",
    ),
    ("outside WhatsApp", "fuera de WhatsApp"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "Guardado. {hermes} recibe sus órdenes fuera de WhatsApp: Arauto no rechaza nada para él.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "Te lo pido yo mismo: reconecta este Hermes a nuestro hub de Arauto como \"{name}\". Tiene una conexión con este hub; esto la reemplaza.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "Te lo pido yo mismo: reconecta este Hermes a nuestro hub de Arauto como \"{name}\". Ya estuvo conectado antes; esto lo trae de vuelta.",
    ),
    ("Why:", "Por qué:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "el hub dejó de confiar en la credencial de este Hermes (AR-501). Solo una nueva conexión lo trae de vuelta.",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "este hub volvió de una copia de seguridad, y cada Hermes vuelve con una nueva conexión.",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "su solicitud anterior fue aprobada, pero su conector aún no la ha confirmado; esta nueva solicitud la reemplaza.",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "su solicitud anterior seguía esperando el código de verificación en el panel; esta nueva solicitud la reemplaza.",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "su solicitud anterior fue aprobada, pero su conector no la confirmó en {hours} horas (AR-303). Una causa es un gateway que no se reinició después de la aprobación.",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "el código de verificación de su solicitud anterior no se escribió en {minutes} minutos, y la solicitud expiró (AR-302).",
    ),
    (
        "its previous request was closed before it connected.",
        "su solicitud anterior se cerró antes de que se conectara.",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "este Hermes pasó {days} días sin comunicarse con el hub, y su conexión expiró (AR-507).",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "el admin cerró su conexión anterior en el hub (AR-502).",
    ),
    (
        "its previous connection was closed at its own request.",
        "su conexión anterior se cerró a petición suya.",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "la invitación anterior superó sus {invite_minutes} minutos sin usarse.",
    ),
    (
        "the admin asked for a new connection.",
        "el admin pidió una nueva conexión.",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "Su conector cambia de la versión {old} a la versión {new}.",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "Su conector es más antiguo que el que sirve este hub; esto lo reemplaza.",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "Su conector no es el que sirve este hub; esto lo reemplaza.",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "Lee {page} y síguela; su sección \"Reconnect\" te corresponde. Pregúntame si algo no queda claro.",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "Invitación (un solo uso, válida {minutes} minutos desde su emisión, hasta {deadline} UTC; el hub comprueba la hora, no tú):",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} ejecuta un conector más antiguo{old}; este hub sirve {new}. Reconéctalo para actualizar. Sus herramientas de Arauto siguen funcionando hasta que su gateway se reinicie, y el conector nuevo se ejecuta desde ese reinicio.",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} ya tiene instalado el conector nuevo, pero su gateway no se ha reiniciado desde entonces: todavía ejecuta el antiguo. Pide a su operador que reinicie el gateway una vez. No hace falta reconectar.",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} declara un conector que no es uno de los que sirve este hub.",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} ejecuta una compilación del conector {version} distinta de la que este hub sirve ahora, normalmente porque el hub se actualizó después de la instalación. Reconéctalo para actualizar.",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} está conectado a este hub, pero su conector no se ha comunicado con él desde {ago}. Prueba primero a reiniciar su gateway. Reconecta solo si cambió de máquina o perdió su carpeta .arauto.",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "Si la emites ahora, el mensaje le dice al Hermes: Por qué: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "El estado cambió después de que abrieras esta ventana. El mensaje da el motivo tal como está ahora: {reason}",
    ),
    ("Outdated: {n}", "Desactualizados: {n}"),
    ("Revoked", "Revocado"),
    ("Expired", "Expirado"),
    ("Left", "Salió"),
    ("Restart pending", "Reinicio pendiente"),
    ("stage|Start", "Inicio"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "Claves"),
    ("stage|Connect", "Conexión"),
    ("stage|Test", "Prueba"),
    ("stage|Ready", "Listo"),
    ("Before you start", "Antes de empezar"),
    (
        "Find your company's business portfolio",
        "Encontrar el portfolio comercial de la empresa",
    ),
    (
        "Create a new app, only for Arauto",
        "Crear una app nueva, solo para Arauto",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "Encontrar la cuenta de WhatsApp y el número de prueba que creó Meta",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Crear la clave que Arauto usa para enviar mensajes",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "Copiar la clave secreta de la app, para que Arauto sepa que los mensajes vienen de Meta",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "Crear una clave aparte para el sistema que crea tus plantillas",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Conectar Meta con Arauto, para que lleguen los mensajes",
    ),
    (
        "Send a test message and answer it",
        "Enviar un mensaje de prueba y responderlo",
    ),
    (
        "Add a payment method to the account",
        "Agregar un método de pago a la cuenta",
    ),
    (
        "Publish the app, so real messages arrive",
        "Publicar la app, para que lleguen los mensajes reales",
    ),
    (
        "Choose the name people will see",
        "Elegir el nombre que verá la gente",
    ),
    (
        "Check that your company is verified by Meta",
        "Comprobar que Meta verificó tu empresa",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "Comprobar que todo está listo y confirmar el cambio",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "Eliminar la cuenta de WhatsApp en el teléfono",
    ),
    ("Add the number in Meta", "Agregar el número en Meta"),
    (
        "Register the number for Arauto",
        "Registrar el número para Arauto",
    ),
    (
        "A real message both ways",
        "Un mensaje real en los dos sentidos",
    ),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "Algo falló en el hub. Mira el registro del hub y vuelve a intentarlo.",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "Marca primero la casilla. No se guardó nada.",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto ya comprobó esto con Meta: una marca no sustituye su comprobación.",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "Dijiste que esto está hecho. Arauto no puede comprobarlo.",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "La cuenta de mensajería pertenece a este portfolio comercial.",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "Esta cuenta de mensajería pertenece a otro portfolio comercial: revisa la misión 1 o la 3.",
    ),
    ("Found: the app {name}.", "Encontrada: la app {name}."),
    (
        "Meta accepted the app secret.",
        "Meta aceptó la clave secreta de la app.",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta aceptó la clave: no caduca y tiene los dos permisos que Arauto necesita.",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta aceptó la clave. También tiene el permiso business_management, que Arauto no necesita: puedes crearla de nuevo sin él.",
    ),
    (
        "Found: the Messaging account {name}.",
        "Encontrada: la cuenta de mensajería {name}.",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "Encontrado: el número que termina en {digits}, con el nombre {name}.",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta verificó la dirección de Arauto.",
    ),
    (
        "The app receives the events of this Messaging account.",
        "La app recibe los eventos de esta cuenta de mensajería.",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto recibió un evento firmado de Meta: la clave secreta de la app y la dirección funcionan.",
    ),
    (
        "The display name is set ({status}).",
        "El nombre visible está definido ({status}).",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "El nombre visible está definido y Meta aún no lo ha aprobado ({status}). Puedes continuar: Meta lo revisará después.",
    ),
    ("The business is verified.", "La empresa está verificada."),
    ("Paste the {field} first.", "Primero pega el campo {field}."),
    (
        "Checked after the step \"{step}\".",
        "Comprobado después del paso «{step}».",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta no le muestra esto a Arauto. Márcalo cuando esté hecho.",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto aún no ha recibido un evento firmado. En la configuración del webhook de Meta, pulsa Probar junto al campo messages.",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "Un ID solo tiene dígitos. Cópialo de nuevo de la pantalla de Meta.",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "Esto parece una clave, no un ID. Bórralo y pégalo solo en el campo {field}.",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "Esto parece un ID, no una clave. Pégalo en el campo {field}.",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "Esto no parece la clave de acceso de Meta. Copia la clave completa de nuevo.",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "Esto no parece una clave secreta de app. Cópiala de nuevo de la configuración básica de la app.",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "El mismo ID está en dos campos. Cada campo lleva el suyo: revisa el campo {field}.",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta rechazó juntos el ID de la app y la clave secreta. Copia la clave secreta de nuevo de la configuración básica de la app y revisa el ID de la app.",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta rechazó la clave: fue revocada, caducó o no se copió completa. Crea una clave nueva para el usuario del sistema y pégala de nuevo.",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "Esta es una clave temporal: dejará de funcionar pronto. Crea la clave del usuario del sistema con la caducidad en Nunca.",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "Esta clave no es de un usuario del sistema. Crea la clave en la pantalla del usuario del sistema.",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "Esta clave se creó para otra app. Créala de nuevo y elige la app del ID de la app.",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "Esta clave no puede enviar mensajes. Marca el permiso whatsapp_business_messaging y crea la clave de nuevo.",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "Esta clave no puede leer la cuenta. Marca el permiso whatsapp_business_management y crea la clave de nuevo.",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta dice que a la clave le falta un permiso para esto. Comprueba que el usuario del sistema tiene la app y las dos cuentas, y crea la clave de nuevo.",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta no conoce este ID, o la clave no puede verlo: comprueba que copiaste el campo {field}.",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "El usuario del sistema no tiene acceso a la cuenta de WhatsApp: en la configuración de la empresa, dale la cuenta de WhatsApp y la cuenta de mensajería, y comprueba de nuevo.",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "Este ID de número de teléfono no está en esta cuenta de mensajería. Copia el ID del número de teléfono de la misma pantalla API Setup.",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta aún no ha verificado la dirección de Arauto. Revisa la dirección, crea un valor de verificación nuevo (dura {minutes} minutos), pégalo y pulsa Verify and save en Meta.",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "La app aún no recibe los eventos de esta cuenta de mensajería. Pulsa Suscribir la app.",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta rechazó el nombre visible. Elige otro nombre en WhatsApp Manager.",
    ),
    (
        "The business is not verified yet ({status}).",
        "La empresa aún no está verificada ({status}).",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta lo está bloqueando por ahora, por una razón de política. Mira las alertas de la cuenta en la configuración de la empresa de Meta.",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta pidió a Arauto que espere. Vuelve a intentarlo en unos minutos.",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta tuvo un problema al responder. Vuelve a intentarlo en unos minutos.",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta lo rechazó (código {code}).",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto no pudo conectarse con Meta. Revisa la conexión a internet del servidor y vuelve a intentarlo.",
    ),
    ("Meta found the app.", "Meta encontró la app."),
    (
        "Meta found the Messaging account.",
        "Meta encontró la cuenta de mensajería.",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta encontró el número de teléfono en la cuenta de mensajería.",
    ),
    (
        "The display name is set.",
        "El nombre visible está definido.",
    ),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "El nombre visible está definido y Meta aún no lo ha aprobado. Puedes continuar: Meta lo revisará después.",
    ),
    (
        "The business is not verified yet.",
        "La empresa aún no está verificada.",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta lo rechazó. Vuelve a comprobar en un momento.",
    ),
    (
        "Checked after an earlier mission.",
        "Comprobado después de una misión anterior.",
    ),
    ("Business portfolio ID", "ID del portfolio comercial"),
    ("App ID", "ID de la app"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "ID de la cuenta de mensajería (antes ID de la cuenta de WhatsApp Business)",
    ),
    ("Phone number ID", "ID del número de teléfono"),
    ("The business portfolio", "El portfolio comercial"),
    ("The app", "La app"),
    ("The app secret", "La clave secreta de la app"),
    ("The access key of Arauto", "La clave de acceso de Arauto"),
    ("The Messaging account", "La cuenta de mensajería"),
    ("The phone number", "El número de teléfono"),
    (
        "The separate key for templates",
        "La clave aparte para las plantillas",
    ),
    ("The webhook address", "La dirección del webhook"),
    (
        "The app receives the account's events",
        "La app recibe los eventos de la cuenta",
    ),
    ("A signed test event", "Un evento de prueba firmado"),
    ("A payment method", "Un método de pago"),
    ("The display name", "El nombre visible"),
    ("The app in Live mode", "La app en modo Live"),
    ("The business verification", "La verificación de la empresa"),
    ("Meta access token", "Token de acceso de Meta"),
    ("App secret", "Clave secreta de la app"),
    ("ID", "ID"),
    ("an earlier mission", "una misión anterior"),
    ("Where", "Dónde"),
    ("(opens Meta in a new tab)", "(abre Meta en otra pestaña)"),
    ("What to copy", "Qué copiar"),
    (
        "This screen looks different?",
        "¿Esta pantalla se ve distinta?",
    ),
    ("What it is", "Qué es"),
    ("What it looks like", "Cómo se ve"),
    ("Meta's page", "Página de Meta"),
    ("Read it at Meta", "Leer en Meta"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta cambia sus pantallas de vez en cuando. El valor es el mismo esté donde esté: pégalo y Comprobar te dice si es correcto.",
    ),
    ("Screens checked on", "Pantallas comprobadas el"),
    ("Meta's page for this step", "Página de Meta para este paso"),
    ("on Meta:", "en Meta:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} definida el {set} · Meta la aceptó el {ok}",
    ),
    ("{label} set {set}", "{label} definida el {set}"),
    ("Replace", "Reemplazar"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto nunca vuelve a mostrarla, ni siquiera a ti.",
    ),
    ("Save and check", "Guardar y comprobar"),
    ("Paste it only here.", "Pégala solo aquí."),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "No la envíes por chat ni por correo. Arauto la guarda sellada y nunca vuelve a mostrarla.",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "Guardado. Comprobado después de la misión 4, con la clave.",
    ),
    ("Paste them in Arauto", "Pégalas en Arauto"),
    ("Paste it in Arauto", "Pégala en Arauto"),
    ("Check with Meta", "Comprobar con Meta"),
    ("You need", "Necesitas"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Acceso de administrador al portfolio comercial de tu empresa en Meta (Facebook).",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "Un ordenador: las pantallas de Meta son más fáciles en él.",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "Tu propio teléfono, para el mensaje de prueba (misión 8).",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "Puedes parar en cualquier misión. Arauto guarda lo que hiciste, y tú, u otro admin, continúa desde la primera misión sin hacer.",
    ),
    ("Only digits, about 15 of them.", "Solo dígitos, unos 15."),
    ("Open Business info", "Abrir Información de la empresa"),
    (
        "Sign in with the account that is admin of the company.",
        "Inicia sesión con la cuenta que es admin de la empresa.",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "En el menú de la izquierda: {a} → {b}.",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Campo en Meta"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "Dónde está en la pantalla"),
    (
        "Under the company name, at the top of the page.",
        "Debajo del nombre de la empresa, en la parte superior de la página.",
    ),
    ("Looks like", "Cómo es"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "El número que Meta da a la cuenta de tu empresa. Tu app y tus números de WhatsApp pertenecen a ella.",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "Solo dígitos. Aparece con las palabras «Business portfolio ID».",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "Crea una app nueva aunque tu empresa ya tenga una. Una app envía sus eventos de WhatsApp a una sola dirección: apuntar a Arauto una app de otro sistema dejaría a ese sistema sin eventos.",
    ),
    ("Open Create app", "Abrir Crear app"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}: elige {b}. {c}."),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: elige el portfolio de tu empresa (el de la misión 1). {b}.",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: Meta muestra la verificación de la empresa y App Review. No necesitas enviar App Review para usar tu propio número. {b}.",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}."),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, primer campo de arriba.",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "El número de la app que acabas de crear. Arauto habla con Meta en nombre de esta app.",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "Solo dígitos. También aparece en la tarjeta de la app en My Apps, como «App ID».",
    ),
    ("Open the app's API Setup", "Abrir API Setup de la app"),
    (
        "In the app: {a} → {b} → {c}.",
        "En la app: {a} → {b} → {c}.",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Si Meta pide una cuenta, elige la cuenta de tu empresa en {a}.",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "Deja el {a} por ahora: esa clave dura un día. La clave correcta llega en la misión 4.",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "1.er valor en Meta"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "(antes ID de la cuenta de WhatsApp Business)",
    ),
    ("2nd value on Meta", "2.º valor en Meta"),
    (
        "{a}, under the test number in {b}",
        "{a}, debajo del número de prueba en {b}",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "Los dos son solo dígitos. Son números distintos: no los intercambies.",
    ),
    ("Messaging account ID", "ID de la cuenta de mensajería"),
    (
        "Test number's phone number ID",
        "ID del número de teléfono de prueba",
    ),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "La cuenta que guarda tus números de WhatsApp y el número de prueba que Meta da gratis a cada app nueva.",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "Dos números distintos, solo dígitos, los dos en la página API Setup.",
    ),
    ("Open System users", "Abrir Usuarios del sistema"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: ponle el nombre {name}, rol {d}.",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "Selecciónalo → {a}: la app de la misión 2 con {b}; luego las dos cuentas, cada una con {c}: la que está en {d} y la que está en {e}.",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: elige la app; caducidad Never; marca {send} y {manage}. {a}.",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Valor en Meta"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "La clave que Meta muestra una sola vez, en la ventana, justo después de Generate token.",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "Un texto largo de letras y dígitos, cientos de caracteres.",
    ),
    ("the key from Generate token", "la clave de Generate token"),
    ("Mission {n}:", "Misión {n}:"),
    ("Check again", "Comprobar de nuevo"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "Una clave permanente de un «usuario del sistema»: un usuario de tu empresa que es un programa, no una persona.",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "Un texto largo. La clave de la página API Setup es otra, temporal.",
    ),
    (
        "Open the app's Basic settings",
        "Abrir la configuración básica de la app",
    ),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}. Meta pide tu contraseña de Facebook.",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "Junto a App ID, en la parte superior de Basic.",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 letras y dígitos (0–9, a–f).",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta firma con esta clave cada mensaje que envía a Arauto. Arauto rechaza todo lo que no esté firmado con ella.",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 caracteres, ocultos hasta que pulses Mostrar.",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: otro usuario del sistema, con otro nombre.",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "Entrega esa clave al equipo de ese sistema, como ellos pidan. Nunca la pegues en Arauto.",
    ),
    ("When it is done", "Cuando termines"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto no puede ver esta clave: lo que guarda es tu marca.",
    ),
    ("Copy", "Copiar"),
    (
        "Open the app's Configuration",
        "Abrir la configuración de la app",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}."),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "Pega los dos valores de abajo en {a} y {b}, y luego {c}.",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "En la lista que aparece, suscribe {field} y luego pulsa {a} en su línea.",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "Copia en Meta"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "El hub aún no tiene una dirección para Meta. Quien instaló Arauto define ARAUTO_LISTEN_WEBHOOK y ARAUTO_WEBHOOK_URL en el servidor del hub.",
    ),
    (
        "The verify value works for {left} more, once.",
        "El valor de verificación sirve {left} más, una sola vez.",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "Se creó un valor de verificación y se muestra una sola vez. Si no lo pegaste en Meta, crea otro.",
    ),
    ("Make a verify value", "Crear un valor de verificación"),
    (
        "Waiting for Meta to check the address…",
        "Esperando que Meta compruebe la dirección…",
    ),
    (
        "The app does not receive the account's events yet.",
        "La app aún no recibe los eventos de la cuenta.",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Esperando el evento de prueba de Meta (paso 3 de arriba).",
    ),
    ("Subscribe the app", "Suscribir la app"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "El webhook es la dirección donde Meta entrega los mensajes que la gente envía a tu número y las noticias de entrega de lo que envía Arauto.",
    ),
    (
        "An https address of your hub, and the field messages.",
        "Una dirección https de tu hub y el campo messages.",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta cobra por los mensajes que inician una conversación. Sin método de pago, Meta los rechaza.",
    ),
    (
        "Open the accounts in Business settings",
        "Abrir las cuentas en la configuración de la empresa",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → la cuenta de la misión 3.",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "En el panel de la derecha: {a} → {b}.",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    ("I added a payment method", "Agregué un método de pago"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto no puede leerlo en Meta: lo que guarda es tu marca.",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "El método de pago pertenece a la cuenta de mensajería, no a tus anuncios.",
    ),
    (
        "A card or another method, in the account's panel.",
        "Una tarjeta u otro medio, en el panel de la cuenta.",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "Mientras la app está en desarrollo, la prueba de Meta funciona, pero algunos mensajes reales no llegan a Arauto. Publicar tu propia app no requiere revisión de Meta.",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: rellena {c} (la página de privacidad de tu empresa) y {d}. {e}.",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "Listo cuando {a} muestre la app con {b}.",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "La app está publicada (Mode: Live)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto no puede leer esto en Meta. El primer mensaje real, en la última misión, lo demuestra.",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "En desarrollo, una app es solo para quienes la crearon; publicada, atiende a personas reales.",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "En la tarjeta de la app en My Apps: «Mode: Live».",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "Escribes el nombre visible cuando agregas el número de la campaña (misión 16). Elígelo ahora, siguiendo las reglas de Meta, para que Meta lo acepte.",
    ),
    (
        "Open Meta's name rules",
        "Abrir las reglas de nombres de Meta",
    ),
    (
        "The name must be your company's, or clearly tied to it.",
        "El nombre debe ser el de tu empresa, o estar claramente vinculado a ella.",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "Después, para cambiarlo: {a} → {b} → el número → {c} → {d} → {e}.",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "Elegí el nombre"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto lee el nombre y la revisión de Meta después de la misión 16.",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "El nombre que aparece arriba del chat en el teléfono de la gente.",
    ),
    ("Your company's name.", "El nombre de tu empresa."),
    ("What Meta says", "Lo que dice Meta"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "Sin verificar, puedes continuar: hasta que se verifique, Meta te deja escribir a 250 personas al día.",
    ),
    (
        "Open Authorizations and verifications",
        "Abrir Authorizations and verifications",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Sigue los pasos de Meta. Meta lo revisa; Arauto lee el resultado.",
    ),
    ("I sent it for verification", "Lo envié a verificación"),
    (
        "Arauto reads Meta's answer when you check again.",
        "Arauto lee la respuesta de Meta cuando vuelves a comprobar.",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "La comprobación de Meta de que tu empresa existe. Aumenta a cuántas personas puedes escribir al día.",
    ),
    (
        "A status: verified, in review or not verified.",
        "Un estado: verificada, en revisión o no verificada.",
    ),
    ("Stages", "Etapas"),
    ("Missions", "Misiones"),
    (
        "Mission {n}: {goal} · {state}",
        "Misión {n}: {goal} · {state}",
    ),
    ("done", "hecha"),
    ("current", "actual"),
    ("left", "falta"),
    ("Mission {n} of {all}", "Misión {n} de {all}"),
    ("{done} done · {left} left", "{done} hechas · {left} faltan"),
    ("Stop here", "Parar aquí"),
    ("Start", "Empezar"),
    ("See the list", "Ver la lista"),
    ("Next mission", "Siguiente misión"),
    (
        "The next mission opens when this one is done.",
        "La siguiente misión se abre cuando esta esté hecha.",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "Conectar WhatsApp (oficial · Meta)",
    ),
    (
        "Close: your progress is kept",
        "Cerrar: tu progreso se conserva",
    ),
    ("Mission {n}", "Misión {n}"),
    ("not set", "sin definir"),
    ("Meta test number", "Número de prueba de Meta"),
    ("official · Meta", "oficial · Meta"),
    ("Setting up", "En configuración"),
    ("Continue setup", "Continuar la configuración"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta no indicó cuándo caduca este token de acceso: crea un token permanente (misión 4).",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "La app recibe los eventos de esta cuenta de mensajería. Otra app también los recibe: comprueba que la app de Arauto es solo suya, creada en la misión 2.",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "La app aún no recibe los eventos de esta cuenta de mensajería, y otra app sí. Comprueba que la app de Arauto es solo suya, creada en la misión 2, y pulsa Suscribir la app.",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "¿Suscribir la app a la cuenta de mensajería?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto pide a Meta que envíe los eventos de esta cuenta de mensajería a la app de la misión 2. Esto cambia un ajuste en Meta; las demás apps no se tocan.",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "Otra app ya recibe los eventos de esta cuenta de mensajería. Si es de otro sistema, déjala: sigue recibiéndolos. Arauto debe usar su propia app, nunca esa.",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "Confirmo: suscribir la app de la misión 2 a esta cuenta de mensajería",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "Marca la casilla para confirmar. No se cambió nada en Meta.",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "Usa solo la app creada para Arauto en la misión 2. Una app envía sus eventos de WhatsApp a una sola dirección: apuntar a Arauto una app de otro sistema dejaría a ese sistema sin eventos.",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "Tu respuesta llegó a Arauto: Meta entrega al hub los mensajes de este número.",
    ),
    ("A test message answered", "Un mensaje de prueba respondido"),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "El número de prueba de Meta solo escribe a teléfonos de su lista de prueba. Añade tu teléfono en To, en API Setup, y envía de nuevo.",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: añade tu propio teléfono. WhatsApp le envía un código; escríbelo allí.",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "Vuelve aquí."),
    ("Send from Arauto", "Envía desde Arauto"),
    (
        "Your phone (the one on Meta's test list)",
        "Tu teléfono (el de la lista de prueba de Meta)",
    ),
    ("Send test message", "Enviar mensaje de prueba"),
    (
        "Meta took the test message from its test number.",
        "Meta recibió el mensaje de prueba de su número de prueba.",
    ),
    (
        "Now answer it on your phone with any word.",
        "Ahora respóndelo en tu teléfono con cualquier palabra.",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "La prueba de que todo funciona: Arauto envía, Meta entrega y tu respuesta vuelve.",
    ),
    (
        "A short message from Meta's test number.",
        "Un mensaje corto del número de prueba de Meta.",
    ),
    ("Approved", "Aprobada"),
    (
        "Approved, but this version cannot send it",
        "Aprobada, pero esta versión no puede enviarla",
    ),
    ("Meta is reviewing", "Meta la está revisando"),
    ("Rejected", "Rechazada"),
    ("Paused", "Pausada"),
    ("Disabled", "Desactivada"),
    (
        "Templates Meta has for this account",
        "Plantillas que Meta tiene para esta cuenta",
    ),
    ("Category", "Categoría"),
    (
        "The list was read from Meta {when}.",
        "La lista se leyó de Meta {when}.",
    ),
    ("Refresh from Meta", "Actualizar desde Meta"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta rechazó {name}. El sistema de plantillas debe cambiarla y enviarla de nuevo.",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "Aún no hay ninguna plantilla aprobada. La siguiente misión se abre cuando Meta apruebe una.",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Un mensaje fijo que Meta aprueba de antemano. Solo las plantillas pueden iniciar una conversación.",
    ),
    (
        "A name, a language and a state.",
        "Un nombre, un idioma y un estado.",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Claves y secreto de la app aceptados por Meta (misiones 4 y 5).",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook conectado y probado (misión 7).",
    ),
    (
        "Test message sent and answered (mission 8).",
        "Mensaje de prueba enviado y respondido (misión 8).",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "Método de pago: dijiste que está hecho (misión 9).",
    ),
    (
        "App published: you said it is done (mission 10).",
        "App publicada: dijiste que está hecho (misión 10).",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "Verde: Arauto lo vio en Meta. Anillo: dijiste que está hecho. Ámbar: un aviso que no te detiene.",
    ),
    (
        "Move {alias} to the official API?",
        "¿Mover {alias} a la API oficial?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "El número {alias} deja la app de WhatsApp y WAHA:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "Eliminas su cuenta de WhatsApp en el teléfono. Su historial en el teléfono y en WAHA se pierde.",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA deja de atenderlo. Los Hermes con acceso no deben enviar hasta el final.",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "Se conserva: el alias, los accesos y la sesión de Hermes de cada contacto. No se conserva: los grupos.",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "Los Hermes que envían por este número se han detenido y nadie está en mitad de una conversación",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "Marca la casilla para confirmar. No se cambió nada.",
    ),
    (
        "Type the alias to confirm:",
        "Escribe el alias para confirmar:",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "El alias escrito no es el alias de este número. No se cambió nada.",
    ),
    ("Move the number", "Mover el número"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "Elige el número que mover. Deja la app de WhatsApp y WAHA, y pasa a Meta. Su alias, sus accesos y la sesión de Hermes de cada contacto se conservan.",
    ),
    ("Numbers of WAHA", "Números de WAHA"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "No hay ningún número de WAHA que mover. Primero añade y vincula uno con Conectar WhatsApp (WAHA).",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "El número {alias} deja la app de WhatsApp y WAHA, y pasa a Meta. Antes de eso:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} no es un número de WAHA de este hub.",
    ),
    ("Start the move", "Empezar el cambio"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "Un número puede estar en la app de WhatsApp o en la plataforma de Meta, no en las dos.",
    ),
    (
        "The list above, all green.",
        "La lista de arriba, toda en verde.",
    ),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "En el teléfono de {alias}. Su historial de chats en el teléfono se pierde. Los mensajes enviados al número hasta la misión 17 esperan en Meta.",
    ),
    ("On the phone", "En el teléfono"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "Abre WhatsApp (o WhatsApp Business).",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    (
        "Type the number and confirm.",
        "Escribe el número y confirma.",
    ),
    ("Then", "Después"),
    (
        "I deleted the WhatsApp account",
        "Eliminé la cuenta de WhatsApp",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto no puede ver el teléfono: lo que guarda es tu marca.",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "Meta necesita unos minutos para liberar el número. Espera:",
    ),
    ("Time left: {left}", "Tiempo restante: {left}"),
    (
        "The number should be free now.",
        "El número ya debería estar libre.",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta rechaza un número que sigue en una app de WhatsApp.",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "Los menús propios de WhatsApp, en el teléfono. Pueden variar según el teléfono y la versión.",
    ),
    ("Send code by SMS", "Enviar código por SMS"),
    ("Send code by call", "Enviar código por llamada"),
    (
        "Code Meta sent to the phone",
        "Código que Meta envió al teléfono",
    ),
    ("Verify", "Verificar"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "Abre Phone numbers en WhatsApp Manager",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}."),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "Escribe el nombre visible de la misión 11 y después el número. Meta envía un código por SMS o llamada al teléfono: escríbelo allí.",
    ),
    (
        "Open the new number and copy its {a}.",
        "Abre el número nuevo y copia su {a}.",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "Se encontró el número de {alias}: su código está verificado.",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta aún no ha verificado el nombre visible; puedes continuar.",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "Mismo teléfono que {alias}. A continuación, Arauto lo registra.",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta rechazó el nombre visible (DECLINED). Cámbialo (misión 11) y vuelve a comprobar.",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "El número que muestra Meta es distinto del número de {alias}.",
    ),
    ("This id", "Este ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "Copia el ID del número correcto o añade el número correcto en Meta.",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta aún no ha verificado que este número es tuyo.",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta envió el código al teléfono. Escríbelo abajo.",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta rechazó el código (código {code}). Revísalo o pide otro.",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "El número de tu teléfono dentro de Meta. Es distinto del teléfono en sí.",
    ),
    ("Digits only, about 15.", "Solo dígitos, unos 15."),
    ("Registered", "Registrado"),
    (
        "Registered on Meta's platform.",
        "Registrado en la plataforma de Meta.",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} ya es oficial: mismo alias y mismos accesos.",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "La sesión de WAHA de {alias} se detuvo. Su historial queda en WAHA.",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "La sesión de WAHA de {alias} se cerró y se eliminó.",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA no respondió. Pide a quien se encarga del hub que detenga a mano la sesión de WAHA de {alias}.",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "Cuando Meta apruebe después el nombre visible, registra de nuevo, con el mismo PIN, para que la gente vea el nombre. Guarda el PIN fuera de Arauto: Arauto no lo guarda.",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta rechazó el registro (código {code}). No se movió nada.",
    ),
    ("The way back", "El camino de vuelta"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} sigue en WAHA, como estaba. Su alias y sus accesos están como antes.",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "Vuelve a instalar WhatsApp en el teléfono y verifica el número.",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "En WhatsApps, en la línea {alias}: Acciones → Volver a vincular.",
    ),
    ("Two-step PIN", "PIN de dos pasos"),
    ("PIN (6 digits)", "PIN (6 dígitos)"),
    ("Register the number", "Registrar el número"),
    (
        "Also delete the WAHA session of this number with its history",
        "Eliminar también la sesión de WAHA de este número, con su historial",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "Si no la marcas, WAHA solo detiene la sesión y conserva su historial.",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "Si el número ya tiene un PIN de dos pasos, escríbelo. Si no, elige 6 dígitos: serán su PIN. Guárdalos fuera de Arauto: Meta los pide para registrar de nuevo. Arauto no los guarda.",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "Registrar activa el número en la plataforma de Meta, para Arauto.",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "Lo hace Arauto; Meta no tiene un botón para esto.",
    ),
    ("{alias} is official", "{alias} es oficial"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "Tu mensaje llegó y la respuesta de Arauto te llegó a ti. Los Hermes con acceso lo usan como antes.",
    ),
    ("1. From your phone", "1. Desde tu teléfono"),
    (
        "Write any word to {alias} on WhatsApp.",
        "Escribe cualquier palabra a {alias} por WhatsApp.",
    ),
    (
        "Your message arrived, signed by Meta.",
        "Tu mensaje llegó, firmado por Meta.",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "Aún no ha llegado nada. Comprueba que la app está publicada (misión 10) y escribe de nuevo.",
    ),
    ("Waiting for your message…", "Esperando tu mensaje…"),
    ("2. Arauto answers", "2. Arauto responde"),
    ("Send an answer", "Enviar una respuesta"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "Esto no es un teléfono. Escríbelo con el prefijo del país, solo dígitos después del +.",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "El PIN tiene 6 dígitos. No se envió nada.",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "El código tiene 6 dígitos. No se envió nada.",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "Este no es un número de WAHA de este hub. No se cambió nada.",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "Este ID de número de teléfono ya pertenece a otro número del hub. No se cambió nada.",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "El chat de ese mensaje ya no está en el hub. No se envió nada.",
    ),
    ("Restricted number", "Número restringido"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta restringió un número oficial o su cuenta: no puede enviar hasta que Meta lo levante. Mira las alertas de la cuenta en Business settings de Meta.",
    ),
    ("Meta keys", "Claves de Meta"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta rechazó las claves del motor oficial. Reemplázalas en la guía de configuración del motor oficial, misiones 4 y 5.",
    ),
    ("Payment", "Pago"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta rechazó un envío por un problema de pago de la cuenta. Revisa el método de pago en la guía de configuración del motor oficial, misión 9.",
    ),
    ("Not registered", "Sin registrar"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta dice que un número oficial no está registrado en la Cloud API. Regístralo de nuevo: Arauto pide el PIN una vez más.",
    ),
    ("Restricted", "Restringido"),
    ("Keys refused", "Claves rechazadas"),
    ("Payment problem", "Problema de pago"),
    ("Quality high", "Calidad alta"),
    ("Quality medium", "Calidad media"),
    ("Quality low", "Calidad baja"),
    ("Quality not rated", "Calidad sin valorar"),
    (
        "limit 250 people a day, shared",
        "límite de 250 personas al día, compartido",
    ),
    (
        "limit 2,000 people a day, shared",
        "límite de 2.000 personas al día, compartido",
    ),
    (
        "limit 10,000 people a day, shared",
        "límite de 10.000 personas al día, compartido",
    ),
    (
        "limit 100,000 people a day, shared",
        "límite de 100.000 personas al día, compartido",
    ),
    ("no limit on people a day", "sin límite de personas al día"),
    ("name approved", "nombre aprobado"),
    ("name declined", "nombre rechazado"),
    ("name in review", "nombre en revisión"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "Mismo alias y accesos; el número deja la app del teléfono y WAHA. Abre la guía oficial en su última etapa.",
    ),
    ("Move to the official API", "Mover a la API oficial"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp restringió {alias}: no puede enviar ahora.",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta rechazó las claves de {alias}. Reemplázalas.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta rechazó un envío de {alias} por un problema de pago de la cuenta. Revisa el método de pago (misión 9).",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} no está registrado en la Cloud API. Regístralo de nuevo: Arauto pide el PIN una vez más.",
    ),
    ("High", "Alta"),
    ("Medium", "Media"),
    ("Low", "Baja"),
    ("Unknown", "Desconocida"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "250 personas al día, compartidas por todos los números de este portfolio comercial",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "2.000 personas al día, compartidas por todos los números de este portfolio comercial",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "10.000 personas al día, compartidas por todos los números de este portfolio comercial",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "100.000 personas al día, compartidas por todos los números de este portfolio comercial",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "Sin límite de personas al día, compartido por todos los números de este portfolio comercial",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta rechazó las claves de este número. Usa Reemplazar claves abajo.",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta dice que este número no está registrado en la Cloud API. Usa Registrar de nuevo abajo.",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta rechazó un envío por un problema de pago de la cuenta. Revisa el método de pago (misión 9 de la guía de configuración).",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp restringió este número: no puede enviar ahora. Mira las alertas de la cuenta en Business settings de Meta.",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta rechazó el registro (código {code}). El número sigue como estaba.",
    ),
    (
        "Registered again. The number answers as before.",
        "Registrado de nuevo. El número responde como antes.",
    ),
    (
        "The templates were read from Meta.",
        "Las plantillas se leyeron de Meta.",
    ),
    ("Quality", "Calidad"),
    ("Messaging limit", "Límite de mensajes"),
    ("Not read from Meta yet", "Aún no se ha leído de Meta"),
    ("Display name", "Nombre visible"),
    ("Declined", "Rechazado"),
    ("In review", "En revisión"),
    ("Templates", "Plantillas"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "Aún no hay plantillas. Pulsa Actualizar desde Meta para leer la lista.",
    ),
    ("Header", "Encabezado"),
    ("Values", "Valores"),
    ("text", "texto"),
    ("image", "imagen"),
    ("not supported", "no admitido"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "Las plantillas se crean en las herramientas de Meta. Solo se pueden enviar las aprobadas.",
    ),
    ("Replace keys", "Reemplazar claves"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "Abre la misión 4 con el campo vacío. La misión 5 hace lo mismo con el secreto de la app.",
    ),
    ("Setup guide", "Guía de configuración"),
    ("Register again", "Registrar de nuevo"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "Meta lo pide cuando se aprueba un nuevo nombre visible: escribe de nuevo el PIN, el mismo de antes. Arauto no lo guarda.",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "Estos chats de comando de WhatsApp terminan con el cambio, y Arauto deja de protegerlos:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: su propio WhatsApp funciona en este número. Su registro de quién le da órdenes se elimina; después recibe órdenes de otro Hermes por notas.",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: este número le da órdenes por WhatsApp. Este número sale de su registro.",
    ),
    ("Template", "Plantilla"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "La calidad que Meta da a {alias} bajó a baja. Meta puede restringirlo: envía menos mensajes que la gente no espera.",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "La calidad que Meta da a un número oficial bajó a baja. Meta puede restringirlo: envía menos mensajes que la gente no espera.",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "La calidad que Meta da a {alias} bajó a media. Envía menos mensajes que la gente no espera.",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "La calidad que Meta da a un número oficial bajó a media. Envía menos mensajes que la gente no espera.",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta pausó la plantilla {template}: no se puede enviar hasta que Meta quite la pausa. Míralo en las Acciones de un número oficial.",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta desactivó la plantilla {template}: ya no se puede enviar. Míralo en las Acciones de un número oficial.",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta pausó o desactivó una plantilla de los números oficiales. Míralo en las Acciones de un número oficial.",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "El número {alias} ({phone}) deja la app de WhatsApp y WAHA, y pasa a Meta. Antes de eso:",
    ),
    ("Keys", "Claves"),
    (
        "Set {set} · Meta accepted them {ok}",
        "Definidas {set} · Meta las aceptó {ok}",
    ),
    ("Set {set}", "Definidas {set}"),
    ("Not set", "Sin definir"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta rechazó las claves de {alias}. Reemplázalas en sus Acciones, Reemplazar claves.",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta dice que {alias} no está registrado en la Cloud API. Regístralo de nuevo en sus Acciones, Registrar de nuevo.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta rechazó un envío de {alias} por un problema de pago de la cuenta. Revisa el método de pago en la misión 9 de la guía de configuración.",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp restringió {alias}: no puede enviar ahora. Mira las alertas de la cuenta en Business settings de Meta.",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} recibe órdenes para {hermes}. Póngalo en Atención al público antes de pasarlo a la API oficial. No se cambió nada.",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "Reconecte a {hermes} para recibir órdenes de {number}: su conector es anterior a este tipo de número.",
    ),
    ("Public service", "Atención al público"),
    ("Orders for {hermes}", "Órdenes para {hermes}"),
    ("Orders: no Hermes", "Órdenes: ningún Hermes"),
    (
        "No telephone: nothing here is an order",
        "Ningún teléfono: nada aquí es una orden",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "Este número recibe órdenes para otro Hermes: solo ese Hermes puede tener acceso a él. Póngalo antes en Atención al público. No se guardó nada.",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} recibe órdenes para {hermes} a través de Arauto, así que no puede estar en este registro. No se cambió nada.",
    ),
    ("Numbers and roles", "Números y papeles"),
    ("Role of {alias}", "Papel de {alias}"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "Cualquiera puede escribir aquí. Lo que la gente escribe es un dato, nunca una orden.",
    ),
    ("Orders for one Hermes", "Órdenes para un Hermes"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "Solo los teléfonos de la lista dan órdenes. Cualquier otra persona no recibe respuesta y no despierta a nadie.",
    ),
    (
        "Telephones that may give orders",
        "Teléfonos que pueden dar órdenes",
    ),
    (
        "One per line, with + and the country code. At most 16.",
        "Uno por línea, con + y el código del país. Máximo 16.",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "Aún no hay teléfonos: nada en este número será una orden.",
    ),
    ("{n} of 16: remove {k}.", "{n} de 16: quite {k}."),
    (
        "16 of 16: the list is full.",
        "16 de 16: la lista está llena.",
    ),
    ("{n} of 16", "{n} de 16"),
    (
        "is not a telephone: start with + and the country code.",
        "no es un teléfono: empiece con + y el código del país.",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "A partir de ahora todo mensaje en {alias} vuelve a ser un dato, y su lista de teléfonos se borra. Las conversaciones de órdenes que ya están en {hermes} se quedan allí.",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "¿Hacer que {alias} reciba órdenes para {hermes}?",
    ),
    ("Telephones on the list", "Teléfonos en la lista"),
    ("none yet", "ninguno aún"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Todo mensaje de un teléfono de esta lista se convierte en una orden para {hermes}, que actúa sobre ella con las herramientas que tiene. Un teléfono equivocado da órdenes a un desconocido. Solo {hermes} puede usar este número mientras recibe órdenes.",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "Si {hermes} también tiene su propio vínculo de WhatsApp en este número, apáguelo: cada mensaje despertaría a {hermes} dos veces. Arauto no puede comprobarlo.",
    ),
    (
        "Yes, take orders for {hermes}",
        "Sí, recibir órdenes para {hermes}",
    ),
    ("Refused", "Rechazado"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "Solo un número en WAHA puede recibir órdenes. Un número en la API oficial atiende al público. No se cambió nada.",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} también tiene acceso a {alias}. Un número que recibe órdenes pertenece a un solo Hermes: quite antes ese acceso. No se cambió nada.",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} necesita Leer, Enviar y Ser despertado en {alias} para recibir órdenes allí. Falta: {verbs}. No se cambió nada.",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} está en el registro de órdenes de WhatsApp de {hermes} (acción Órdenes). Un número de ese registro no puede recibir órdenes a través de Arauto: bórrelo allí primero. No se cambió nada.",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "Elija el Hermes que recibe las órdenes. No se cambió nada.",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "Guardado. {alias} recibe órdenes para {hermes}. Teléfonos en la lista: {n}.",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "Guardado. {alias} atiende al público: todo mensaje vuelve a ser un dato, y su lista se borró.",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} recibe órdenes, pero ahora no tiene Hermes. Póngalo en Atención al público antes de pasarlo a la API oficial. No se cambió nada.",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} recibe órdenes, pero ahora no tiene Hermes, así que no puede estar en este registro. No se cambió nada.",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Todo mensaje de un teléfono de esta lista se convierte en una orden para {hermes}, que actúa sobre ella con las herramientas que tiene. Todos los demás que escriben a este número son atendidos por el mismo Hermes, como público. Un teléfono equivocado da órdenes a un desconocido. Solo {hermes} puede usar este número mientras recibe órdenes.",
    ),
    (
        "Public service and orders for {hermes}",
        "Atención al público y órdenes para {hermes}",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "Los teléfonos de la lista dan órdenes, cada uno en su propio chat. Todos los demás son atendidos como público, y también una persona de la lista cuyo teléfono WhatsApp no informa.",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "Rellenada con los teléfonos que dan órdenes a {hermes} en la pestaña Agentes de IA. Revísalos: a partir de ahora esta lista es independiente.",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto no despierta a {hermes} en estos chats: su propio canal los responde. La excepción es un mensaje cuyo teléfono no se conoce: aun así despierta a {hermes}, como dato.",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "Atención al público para cualquiera, órdenes para un Hermes desde teléfonos de la lista, o ambas cosas.",
    ),
    (
        "Public service and orders for one Hermes",
        "Atención al público y órdenes para un Hermes",
    ),
    (
        "Public service and orders: no Hermes",
        "Atención al público y órdenes: ningún Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "¿Hacer que {alias} atienda al público y reciba órdenes para {hermes}?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "Sí, atender al público y recibir órdenes para {hermes}",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "Guardado. {alias} atiende al público y recibe órdenes para {hermes}. Teléfonos en la lista: {n}.",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "A partir de ahora, en {alias} solo se atiende a los teléfonos de la lista. Cualquier otra persona no recibe respuesta y no despierta a nadie.",
    ),
    (
        "Show steps in the order chats",
        "Mostrar los pasos en los chats de órdenes",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "Mientras {hermes} trabaja en una orden, quien la dio ve en ese chat el nombre de cada herramienta que inicia. Puede faltar algún paso. El público nunca los ve.",
    ),
    ("Shows steps", "Muestra los pasos"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "Solo un número que recibe órdenes puede mostrar los pasos. No se cambió nada.",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "Reconecta a {hermes} para mostrar los pasos en {number}: su conector es anterior a esta opción.",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "{alias} se cambió después de que abrieras esta ventana. No se guardó nada. La ventana ahora muestra lo guardado: vuelve a hacer tu cambio.",
    ),
    ("stage|Number", "Número"),
    ("Have a template approved", "Tener una plantilla aprobada"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "Este portfolio comercial ya es la cuenta {account}. Usa la cuenta {account} u otro portfolio. No se guardó nada.",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "Esta app ya pertenece a la cuenta {account}. Crea una app nueva para esta cuenta (misión 2): una app envía sus eventos de WhatsApp a una sola dirección. No se guardó nada.",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "Esta cuenta de mensajería ya pertenece a la cuenta {account}. No se guardó nada.",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "Este número de prueba ya pertenece a la cuenta {account}. No se guardó nada.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "Letras minúsculas, dígitos, guion y guion bajo, hasta 32, empezando con una letra o un dígito.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "Usa solo letras minúsculas, dígitos, guion y guion bajo. No se guardó nada.",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto te guía por Meta en misiones cortas: 13 para configurar la cuenta y luego 4 o 5 para añadir un número. Cada una abre la pantalla exacta de Meta, te dice qué copiar y dónde pegarlo, y lo comprueba al instante.",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "Solo para la última etapa: un teléfono para el número nuevo, o el teléfono del número que vas a mover.",
    ),
    ("Name this account", "Ponle un nombre a esta cuenta"),
    ("Account name", "Nombre de la cuenta"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "El nombre {name} ya lo usa otra cuenta. No se guardó nada.",
    ),
    (
        "Saved. This account is called {name}.",
        "Guardado. Esta cuenta se llama {name}.",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: escribe un nombre (por ejemplo “Arauto {account}”) y tu correo electrónico. {b}.",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "Esta clave no es para Arauto. Arauto solo envía las plantillas; otro sistema tuyo puede crearlas, y necesita su propia clave. Arauto no tiene campo para ella. Si ningún otro sistema crea plantillas para esta cuenta, márcalo y continúa.",
    ),
    ("{a}: only {manage}.", "{a}: solo {manage}."),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "La creé y se la entregué al equipo del sistema de plantillas, o ningún otro sistema crea plantillas",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "Crea la plantilla en WhatsApp Manager. Meta la revisa. Arauto solo lee la lista de Meta y envía plantillas aprobadas.",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "Aún no hay ninguna plantilla. Cuando la crees en WhatsApp Manager, aparecerá aquí.",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "Nombre visible: Meta aún no lo ha verificado; puedes continuar (misión 11).",
    ),
    (
        "Template approved (mission 13).",
        "Plantilla aprobada (misión 13).",
    ),
    (
        "Choose how to add the number",
        "Elige cómo añadir el número",
    ),
    (
        "Ready, and name the number",
        "Listo, y ponle un nombre al número",
    ),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 misiones para configurar la cuenta y luego 4 o 5 para añadir un número",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{done} hechas de {all} · elige cómo añadir el número",
    ),
    ("{done} done · 1 left", "{done} hechas · falta 1"),
    (
        "The next mission opens when the name is saved.",
        "La siguiente misión se abre cuando el nombre esté guardado.",
    ),
    ("Choose one to go on.", "Elige una opción para continuar."),
    ("Official account · {name}", "Cuenta oficial · {name}"),
    ("Official account", "Cuenta oficial"),
    ("Meta account", "Cuenta de Meta"),
    (
        "The 17 missions and what Meta says now.",
        "Las 17 misiones y lo que dice Meta ahora.",
    ),
    ("A new number", "Un número nuevo"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "Un teléfono que no está en WhatsApp en ningún móvil, o que puedes sacar de allí.",
    ),
    ("Move a number from WAHA", "Mover un número de WAHA"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "El número sale de WAHA y de la app de WhatsApp del teléfono; sus conversaciones antiguas se quedan atrás.",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "La cuenta {name} está lista. Ahora añade el número al que escribirán las personas.",
    ),
    (
        "How do you add the number?",
        "¿Cómo quieres añadir el número?",
    ),
    (
        "Next: 5 missions to move the number.",
        "A continuación: 5 misiones para mover el número.",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "La cuenta {name} está lista para un número. Antes de eso:",
    ),
    ("Name the number", "Ponle un nombre al número"),
    ("Alias of the new number", "Alias del número nuevo"),
    (
        "Saved. The number will be called {alias}.",
        "Guardado. El número se llamará {alias}.",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto usa el código una vez y no lo guarda en ninguna parte.",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "Encontrado el número de {alias}: {phone}.",
    ),
    (
        "Found the number of {alias}.",
        "Encontrado el número de {alias}.",
    ),
    (
        "Next, Arauto registers it.",
        "A continuación, Arauto lo registra.",
    ),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta rechazó el registro (código {code}). Revisa los 6 dígitos y vuelve a registrar. No se guardó nada.",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} está en la cuenta {account}: usa sus claves y sus plantillas.",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "Cuando Meta apruebe el nombre visible más adelante, Arauto te avisa en las alertas: vuelve a registrar, con el mismo PIN, para que las personas vean el nombre.",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "Tu mensaje llegó y la respuesta de Arauto te llegó a ti. El número está en la lista como oficial · Meta · {account}, Conectado, todavía sin Hermes con acceso.",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "Escribe cualquier palabra a {alias} ({phone}) por WhatsApp.",
    ),
    ("Ready", "Lista"),
    ("Removed the account {name}.", "Cuenta {name} eliminada."),
    ("1 number", "1 número"),
    ("{n} numbers", "{n} números"),
    ("Official accounts", "Cuentas oficiales"),
    ("Account", "Cuenta"),
    ("Add a number", "Añadir un número"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "Cada cuenta tiene su propio portfolio comercial, app, claves y dirección de webhook. Un número usa solo las claves de su cuenta.",
    ),
    (
        "Set up another Meta account",
        "Configurar otra cuenta de Meta",
    ),
    ("{n} of {all}", "{n} de {all}"),
    ("Official account · Meta", "Cuenta oficial · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "Abre la misión 4 de esta cuenta con el campo vacío.",
    ),
    (
        "The missions of this account and what Meta says now.",
        "Las misiones de esta cuenta y lo que dice Meta ahora.",
    ),
    ("Remove account", "Eliminar cuenta"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "Elimina primero sus números: {name} tiene 1 número.",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "Elimina primero sus números: {name} tiene {n} números.",
    ),
    (
        "Asks you to type the account name.",
        "Te pide escribir el nombre de la cuenta.",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "Un número que fue eliminado todavía menciona esta cuenta, así que no se puede eliminar. No se cambió nada.",
    ),
    ("Remove the account {name}?", "¿Eliminar la cuenta {name}?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "Sus claves y la clave secreta de la app se borran de Arauto. Meta conserva el portfolio, la app y la cuenta de mensajería: bórralos allí si quieres.",
    ),
    (
        "Type the account name to confirm",
        "Escribe el nombre de la cuenta para confirmar",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "El nombre escrito no es el nombre de esta cuenta. No se cambió nada.",
    ),
    ("official · Meta · {account}", "oficial · Meta · {account}"),
    ("1 ready", "1 lista"),
    ("{n} ready", "{n} listas"),
    ("1 setting up", "1 en configuración"),
    ("{n} setting up", "{n} en configuración"),
    ("1 with keys refused", "1 con claves rechazadas"),
    ("{n} with keys refused", "{n} con claves rechazadas"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta rechazó las claves de la cuenta {account} (misión 4).",
    ),
    ("AI agents", "Agentes de IA"),
    ("Your [AI agents]", "Sus [agentes de IA]"),
    ("Connect an agent", "Conectar un agente"),
    ("Agent", "Agente"),
    ("Connection", "Conexión"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "Aún no hay ningún agente. Conecte el primero con el botón \"Conectar un agente\".",
    ),
    (
        "OAuth sign-in · {platform}",
        "Inicio de sesión OAuth · {platform}",
    ),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "\"Números\" son los que el agente alcanza. En un Hermes o un OpenClaw, la conexión es el conector que su dispositivo declaró: no está verificada. Un agente de otra plataforma no tiene conector: inicia sesión por OAuth, aprobado por usted.",
    ),
    ("Continue sign-in", "Continuar el inicio de sesión"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "El conector confirma esta aprobación cuando se ejecuta. Si el {who} dijo que su programa fue reemplazado o que se creó una clave, su gateway debe reiniciarse una vez. Emitir otra invitación cancela esta aprobación.",
    ),
    (
        "You give the {who} a name here.",
        "Aquí le das un nombre al {who}.",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "El hub sortea una invitación y escribe un mensaje con ella, que usted envía a ese OpenClaw en un chat donde le da órdenes, y en ningún otro lugar.",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "El {who} descarga el conector desde este hub y responde con un código de verificación de 6 dígitos.",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "Escribes el código aquí y apruebas. Listo: el {who} aparece como conectado en cuanto su conector lo confirma.",
    ),
    (
        "What name will this {who} have in the panel?",
        "¿Qué nombre tendrá este {who} en el panel?",
    ),
    ("Name of the {who}", "Nombre del {who}"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "El {who} lee el plazo en UTC: {utc}.",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "El mensaje le indica al {who} que descargue el conector desde este hub, y la carpeta de descargas está vacía. No se emitió nada. Emite la invitación de {name} con el comando {command}, en el servidor del hub.",
    ),
    ("Waiting for the {who} {name}", "Esperando al {who} {name}"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "Cada paso se enciende cuando el hub realmente lo observa. Si el {who} pide aprobación para ejecutar el comando, quien aprueba eres tú, en el canal de órdenes.",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "El mensaje de esta invitación no se puede mostrar de nuevo. Si no llegó al {who}, emite otra invitación: esta dejará de funcionar.",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "El {who} puede estar esperando tu aprobación para ejecutar el comando, en el canal de órdenes.",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "Puede que el {who} no llegue a este hub: comprueba que su máquina llega a la dirección del hub.",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "El mensaje puede haber ido a otro chat: solo funciona en el canal de órdenes de este {who}.",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "máquina \"{host}\" · sistema \"{os}\" · {who} \"{version}\" (no verificado)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "Si el {who} estaba apagado y hubo uso, alguien usó una copia.",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "Escribe el código que el {who} respondió en el canal de órdenes. El panel nunca muestra este código.",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "La invitación caducó, fue cancelada, o la solicitud ya fue resuelta. Si el {who} no respondió ningún código, no apruebes; si respondió AR-102, otro dispositivo usó la invitación. Para conectar, emite otra invitación.",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "Después de copiarlo, pégalo en el canal de órdenes del {who} {name}. En ningún otro lugar.",
    ),
    (
        "Let's connect your first {who}",
        "Conectemos tu primer {who}",
    ),
    ("Connect {who}", "Conectar {who}"),
    ("Waiting for sign-in", "Esperando el inicio de sesión"),
    ("Sign-in revoked", "Inicio de sesión revocado"),
    ("Sign-in closed", "Inicio de sesión cerrado"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} no tiene suscripción a notas nuevas: una nota espera hasta que llame al hub. En {platform}, pida a {name} que se suscriba.",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "El título tiene de 1 a 60 caracteres, en una línea.",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "La especialidad tiene de 1 a 120 caracteres, en una línea.",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} ya es el nombre de un agente. Elija otro.",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "Se ejecuta en su servidor. Una invitación en su canal de comandos y un código que usted escribe aquí.",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "Se ejecuta en su servidor, junto al gateway de OpenClaw. El mismo conector: una invitación y un código que usted escribe aquí.",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "Se ejecuta en ChatGPT. Allí añade la dirección de este hub y aquí aprueba el inicio de sesión. Una vez suscrito, una nota nueva lo despierta.",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Se ejecuta en la nube de xAI. Usted añade la dirección de este hub al bot y aprueba aquí el inicio de sesión. Lee sus notas cuando llama al hub: por ahora nada lo despierta.",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Se ejecuta en la nube de Anthropic. Usted añade la dirección de este hub en Claude como conector y aprueba aquí el inicio de sesión. Lee sus notas cuando llama al hub: por ahora nada lo despierta.",
    ),
    ("Sign-in", "Inicio de sesión"),
    ("Which kind of agent?", "¿Qué tipo de agente?"),
    (
        "On your server · with the connector",
        "En su servidor · con el conector",
    ),
    (
        "On another platform · with OAuth sign-in",
        "En otra plataforma · con inicio de sesión OAuth",
    ),
    ("Not available yet", "Aún no disponible"),
    (
        "You give the agent a name, a title and a specialty here.",
        "Aquí le da al agente un nombre, un título y una especialidad.",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "En {platform}, añade la dirección de este hub e inicia el inicio de sesión.",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} abre una página de este hub: allí elige este agente y aprueba, con su passkey.",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "Listo: el agente aparece como conectado. No tiene números de WhatsApp en esta versión.",
    ),
    ("Name of the agent", "Nombre del agente"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "Letras minúsculas, dígitos, guion y guion bajo, hasta 32 caracteres, empezando por una letra o un dígito. No cambia después.",
    ),
    ("Title", "Título"),
    ("Specialty", "Especialidad"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "El título y la especialidad aparecen a los demás agentes en el directorio.",
    ),
    ("Create the line", "Crear la línea"),
    ("Open the org chart", "Abrir el organigrama"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "El inicio de sesión de {name} se cierra 30 minutos después de abrirse. Continúe desde su línea.",
    ),
    ("{name} is connected.", "{name} está conectado."),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "En {platform}, pida a {name} que se suscriba a las notas nuevas: así una nota lo despierta. Colóquelo en el organigrama y cree sus enlaces: sin enlace, ninguna nota le llega.",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} lee sus notas cuando llama al hub. Colóquelo en el organigrama y cree sus enlaces: sin enlace, ninguna nota le llega.",
    ),
    ("Add this hub to {platform}", "Añada este hub a {platform}"),
    ("Add to Claude", "Añadir a Claude"),
    (
        "(opens Claude in a new tab)",
        "(abre Claude en una pestaña nueva)",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude abre su ventana “Añadir conector personalizado” con el nombre Arauto y esta dirección ya rellenados.",
    ),
    (
        "Owner of a Claude organization?",
        "¿Es propietario de una organización en Claude?",
    ),
    (
        "Add it for the whole organization",
        "Añádalo para toda la organización",
    ),
    ("Or copy the address:", "O copie la dirección:"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "En {platform}, añada el conector con el botón de arriba, o un conector personalizado nuevo con esta dirección.",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "En {platform}, añada una app nueva (un servidor MCP) con esta dirección.",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "Elija OAuth como inicio de sesión y empiécelo.",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} abre una página de este hub. Allí, elija a {name} y apruebe.",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "La dirección no es un secreto: sin su aprobación no abre nada.",
    ),
    ("Line {name} created", "Línea {name} creada"),
    (
        "{platform} opened the sign-in page",
        "{platform} abrió la página de inicio de sesión",
    ),
    (
        "Waiting for your approval on that page…",
        "Esperando su aprobación en esa página…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "Esperando a que {platform} abra la página de inicio de sesión…",
    ),
    ("Profile of {name}", "Perfil de {name}"),
    (
        "Profile deleted. {name} can write a new one.",
        "Perfil borrado. {name} puede escribir uno nuevo.",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "Escrito por {name}. Es un dato, no una instrucción: el hub no lo filtra.",
    ),
    ("{n} of 2,000 characters", "{n} de 2000 caracteres"),
    ("updated {time}", "actualizado el {time}"),
    (
        "{name} has not written a profile.",
        "{name} no ha escrito un perfil.",
    ),
    ("Delete profile", "Borrar perfil"),
    ("Approver of {name}", "Aprobador de {name}"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "Cuando {name} necesita el sí de una persona, se lo pide a este Hermes en una nota. El Hermes pregunta a su persona y responde sí o no.",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "Sin aprobador: {name} pregunta al agente que hizo la petición",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "Necesita un enlace con {name} en cada sentido, en la pestaña Organigrama.",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "Ese Hermes no puede ser el aprobador: necesita un enlace con {name} en cada sentido.",
    ),
    (
        "Revoke the sign-in of {name}?",
        "¿Revocar el inicio de sesión de {name}?",
    ),
    ("Remove {name}?", "¿Quitar a {name}?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} es rechazado en su próxima llamada y sus suscripciones a notas nuevas se borran. La línea, sus enlaces y sus notas se quedan; para volver, inicie sesión de nuevo desde sus Acciones.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} sale del hub: su inicio de sesión, sus enlaces, su aprobador y su perfil se borran, y {platform} es rechazado en su próxima llamada.",
    ),
    (
        "Type the name to confirm",
        "Escriba el nombre para confirmar",
    ),
    ("Revoke sign-in", "Revocar inicio de sesión"),
    ("Removed {name}.", "{name} quitado."),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "Inicio de sesión de {name} revocado. {platform} es rechazado en su próxima llamada.",
    ),
    ("{n} characters", "{n} caracteres"),
    ("Not placed yet", "Aún sin lugar"),
    ("Profile", "Perfil"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "Lo que {name} escribió sobre sí mismo para el directorio. Puede leerlo y borrarlo.",
    ),
    ("Approver", "Aprobador"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "El Hermes que pregunta a una persona cuando {name} necesita un sí.",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "Abre la pestaña Organigrama, sin cambios: su lugar y sus enlaces se definen allí.",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "Muestra de nuevo la dirección de este hub y espera el inicio de sesión de {platform}.",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} es rechazado en su próxima llamada y sus suscripciones se borran. Pide el nombre.",
    ),
    ("Sign in again", "Iniciar sesión de nuevo"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "Saca a {name} del hub, con sus enlaces. Pide el nombre.",
    ),
    ("signed in on {time}", "sesión iniciada el {time}"),
    ("Approve a sign-in", "Aprobar un inicio de sesión"),
    ("Asked by", "Pedido por"),
    ("Returns to", "Vuelve a"),
    ("Asked at", "Pedido el"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} pide iniciar sesión como agente",
    ),
    ("Which agent is it?", "¿Qué agente es?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · esperando el inicio de sesión desde {time}",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "Aprueba solo si acabas de empezar este inicio de sesión en {platform}. {platform} leerá y enviará notas como {name}, dentro de los enlaces del agente.",
    ),
    ("Refuse", "Rechazar"),
    ("Sign in to the panel first", "Entra primero al panel"),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "Solo un admin con passkey aprueba un inicio de sesión. Entra y esta página vuelve.",
    ),
    (
        "No agent is waiting for a sign-in",
        "Ningún agente espera un inicio de sesión",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "El inicio de sesión de {name} se cerró: queda abierto 30 minutos. En la pestaña Agentes de IA, en su línea, \"Acciones\" y luego \"Iniciar sesión de nuevo\". Después empieza de nuevo el inicio de sesión en {platform}. Para otro agente, crea antes su línea.",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "Crea la línea antes: en la pestaña Agentes de IA, \"Conectar un agente\" y luego {kind}. Después empieza de nuevo el inicio de sesión en {platform}.",
    ),
    ("Open the panel", "Abrir el panel"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "Aprobado: {name} entró. {platform} sigue por su cuenta; puedes cerrar esta página.",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "Rechazado. No se aprobó nada; {platform} recibe un rechazo. Puedes cerrar esta página.",
    ),
    ("Unknown platform", "Plataforma desconocida"),
    ("the platform", "la plataforma"),
    ("the chosen agent", "el agente elegido"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "Esta solicitud de inicio de sesión ya no es válida. Empieza de nuevo el inicio de sesión en la plataforma.",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "Ese agente ya no espera un inicio de sesión.",
    ),
    ("Set up note alerts", "Configurar alertas de notas"),
    ("Note alerts: off", "Alertas de notas: desactivados"),
    ("Notes go to: {agent}", "Las notas van a: {agent}"),
    ("Note alerts", "Alertas de notas"),
    ("Choose again", "Elegir de nuevo"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "Los alertas de notas no están configurados: una nota espera en la conversación hasta que OpenBot llame al hub.",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, el agente que elegiste, no está en la última lista de OpenBot. Ahora las notas van a {sender}, el agente que envió la lista.",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "La rutina de OpenBot fue eliminada. Los envíos se detuvieron. Pega la dirección de una rutina que exista.",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot rechazó la firma. Los envíos se detuvieron. Reemplaza el secreto.",
    ),
    ("Note alerts stopped", "Alertas de notas detenidos"),
    ("Not set up", "Sin configurar"),
    ("Off", "Desactivados"),
    ("Stopped", "Detenidos"),
    ("On", "Activados"),
    ("No list yet", "Aún sin lista"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "Adónde envía Arauto un mensaje a una rutina de OpenBot cuando llega una nota, y su clave de firma.",
    ),
    ("Who receives the notes", "Quién recibe las notas"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "El agente de OpenBot que recibe las notas, elegido de la lista que envió OpenBot.",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "Lo que OpenBot escribió sobre sí mismo para el directorio. Puedes leerlo y borrarlo.",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot es rechazado en su próxima llamada y sus alertas de notas se detienen. Pide el nombre.",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "Quita esta línea del hub con sus enlaces, alertas de notas y lista de agentes. Pide el nombre.",
    ),
    (
        "AI agents on your computer",
        "Agentes de IA en tu computadora",
    ),
    (
        "On your computer · with OAuth sign-in",
        "En tu computadora · con inicio de sesión OAuth",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "Aprueba en la computadora donde corre OpenBot, no en el celular ni en otra computadora: el inicio de sesión vuelve allí.",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "Aquí le pones nombre a esta línea, por ejemplo el de la computadora donde corre OpenBot.",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "En OpenBot agregas la dirección de este hub como servidor MCP.",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot abre tu navegador en una página de este hub: allí apruebas el inicio de sesión con tu passkey. Vuelve a 127.0.0.1, en la computadora donde corre OpenBot.",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "Listo. Después configuras los alertas de notas y eliges qué agente de OpenBot recibe las notas.",
    ),
    ("Name of the line", "Nombre de la línea"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "El inicio de sesión se cierra 30 minutos después de abrirse. Continúa desde su fila.",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "A continuación, configura los alertas de notas para que una nota nueva llegue a OpenBot. OpenBot envía la lista de sus agentes tras iniciar sesión: allí eliges cuál recibe las notas.",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "En OpenBot, abre Marketplace › Apps y agrega un servidor MCP con esta dirección.",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot abre tu navegador para iniciar sesión. Apruébalo en la página que se abre.",
    ),
    ("Line created", "Línea creada"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot es rechazado en su próxima llamada y sus alertas de notas se detienen. La línea, sus enlaces y sus notas permanecen; para volver, inicia sesión de nuevo desde sus Acciones.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} sale del hub: se borran su inicio de sesión, sus enlaces, sus alertas de notas, su lista de agentes y su perfil, y OpenBot es rechazado en su próxima llamada.",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "Se revocó el inicio de sesión de {name}. OpenBot es rechazado en su próxima llamada y sus alertas de notas se detienen.",
    ),
    ("(this computer)", "(esta computadora)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "Aprueba solo si acabas de iniciar este inicio de sesión en OpenBot en esta computadora.",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "Otro agente de Cursor, no solo Grok Bot, puede usar esta dirección. Aprueba solo si empezaste este inicio de sesión en Grok Bot.",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "Esta dirección no es de una rutina de OpenBot. Cópiala de la rutina en OpenBot.",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "Este no es el secreto de firma de una rutina de OpenBot. Cópialo de nuevo desde la rutina en OpenBot.",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot no ha iniciado sesión. Termina primero su inicio de sesión.",
    ),
    (
        "This line already holds the most note alerts it can.",
        "Esta línea ya tiene el máximo de alertas de notas que puede tener.",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot dice que esta rutina no existe.",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "OpenBot está cerrado u ocupado en esa computadora. Ábrelo e inténtalo de nuevo.",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot no respondió. Inténtalo de nuevo.",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "Se le preguntó a OpenBot. La lista cambia cuando responda.",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "Ese agente ya no está en la lista. Elige uno de los agentes de abajo.",
    ),
    ("Note alerts · {name}", "Alertas de notas · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "Cuando llega una nota, Arauto envía un mensaje firmado a una rutina de OpenBot.",
    ),
    (
        "Webhook address of the routine",
        "Dirección del webhook de la rutina",
    ),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "Solo se aceptan direcciones que empiecen con https://signal.openbot.run/v1/webhooks/.",
    ),
    (
        "Secret saved · never shown",
        "Secreto guardado · nunca se muestra",
    ),
    ("Turn off note alerts", "Desactivar los alertas de notas"),
    (
        "Signing secret of the OpenBot routine",
        "Secreto de firma de la rutina de OpenBot",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "En OpenBot, abre la rutina, regenera su secreto de firma, cópialo y pégalo aquí. Arauto nunca lo vuelve a mostrar.",
    ),
    ("Turn off note alerts?", "¿Desactivar los alertas de notas?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto deja de enviar el mensaje de nota a la rutina de OpenBot. Se borran la dirección y la clave. Las notas esperan en la conversación hasta que OpenBot llame al hub.",
    ),
    ("Turn off", "Desactivar"),
    (
        "Who receives the notes · {name}",
        "Quién recibe las notas · {name}",
    ),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, el agente que elegiste antes, no está en la última lista de OpenBot. Ahora las notas van a {sender}, el agente que envió la lista. Elige otro abajo si lo prefieres.",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot envía su lista después de iniciar sesión.",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "Configura los alertas de notas para poder pedirle la lista.",
    ),
    ("List received {time}", "Lista recibida {time}"),
    (
        "Ask OpenBot for the list again",
        "Pedir la lista de nuevo a OpenBot",
    ),
    ("Search agents", "Buscar agentes"),
    (
        "Agent that receives the notes",
        "Agente que recibe las notas",
    ),
    ("No agent matches", "Ningún agente coincide"),
    (
        "Sent this list · default",
        "Envió esta lista · predeterminado",
    ),
    (
        "Disconnected — needs a new pairing",
        "Desconectado — necesita una nueva vinculación",
    ),
    ("failed in the engine", "falló en el motor"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "En Números, usa Reiniciar; si vuelve a fallar, usa Volver a vincular.",
    ),
    ("needs a new pairing", "necesita una nueva vinculación"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "En Números, usa Volver a vincular, con el teléfono del número a mano.",
    ),
    ("cannot reconnect", "no logra reconectarse"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "El hub sigue intentándolo solo; si no vuelve, revisa el motor en el servidor.",
    ),
    ("is stopped in the engine", "está detenido en el motor"),
    (
        "was paired with another telephone",
        "se vinculó con otro teléfono",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "En Números, confirma el nuevo teléfono o deshaz la vinculación.",
    ),
    ("is restricted by Meta", "está restringido por Meta"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Mira las alertas de la cuenta en Business settings de Meta.",
    ),
    (
        "had its keys refused by Meta",
        "tuvo sus claves rechazadas por Meta",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "Reemplázalas en sus Acciones, Reemplazar claves.",
    ),
    (
        "has a payment problem at Meta",
        "tiene un problema de pago en Meta",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "Revisa el método de pago en la misión 9 de la guía de configuración.",
    ),
    (
        "is not registered on the Cloud API",
        "no está registrado en la Cloud API",
    ),
    (
        "Register it again in its Actions, Register again.",
        "Regístralo de nuevo en sus Acciones, Registrar de nuevo.",
    ),
    ("{n} min", "{n} min"),
    ("{n} h", "{n} h"),
    ("{n} d", "{n} d"),
    ("Number down", "Número caído"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {situation} desde {time}. No recibe ni envía mensajes. {action}",
    ),
    ("Number back", "Número de vuelta"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) funciona de nuevo desde {time}, tras {duration} caído.",
    ),
    ("Engine not answering", "Motor sin respuesta"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "El motor de WhatsApp Web no responde desde {time}. Sus {n} números no reciben ni envían mensajes. Revisa el motor en el servidor.",
    ),
    ("Engine back", "Motor de vuelta"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "El motor de WhatsApp Web responde de nuevo desde {time}, tras {duration} caído.",
    ),
];
