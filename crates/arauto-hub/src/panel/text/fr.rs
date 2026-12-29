//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "Panneau"),
    ("Language", "Langue"),
    ("Change", "Changer"),
    ("R", "L"),
    ("S", "E"),
    ("M", "M"),
    ("W", "R"),
    ("Waiting for the device…", "En attente de l'appareil…"),
    ("Sign in with a passkey", "Entrer avec une clé d'accès"),
    ("Installation code", "Code d'installation"),
    ("Continue", "Continuer"),
    ("Sign out", "Quitter"),
    ("Alerts", "Alertes"),
    ("Unknown devices", "Appareils inconnus"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "Appareils ayant présenté un identifiant valide que la base de données n'explique pas : {n}. Pour chacun, le seul retour possible est une nouvelle invitation. Consultez-les avec {command}.",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "Autres alertes : {n}. Consultez-les toutes avec {command}.",
    ),
    ("Accesses", "Accès"),
    ("none", "aucun"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "Connectés : {connected} · En attente : {waiting} · En alerte : {stopped}",
    ),
    ("Connect Hermes", "Connecter un Hermes"),
    ("State", "État"),
    ("Numbers", "Numéros"),
    ("Connector", "Connecteur"),
    ("Seen", "Vu"),
    ("Actions", "Actions"),
    ("yes", "oui"),
    ("no", "non"),
    ("Connect", "Connecter"),
    ("Reconnect", "Reconnecter"),
    ("Revoke", "Révoquer"),
    ("Engine", "Moteur"),
    (
        "There is no engine yet. Set it with {command}.",
        "Il n'y a pas encore de moteur. Définissez-le avec {command}.",
    ),
    ("Alias", "Alias"),
    ("Number", "Numéro"),
    ("Hermes with access", "Hermes ayant accès"),
    ("Last message", "Dernier message"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "Du dernier message, seule l'heure est affichée, jamais le contenu. Le panneau liste ce qui passe par le hub : les autres appareils liés au même numéro n'apparaissent que sur le téléphone.",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "Les Hermes en lignes, les numéros en colonnes. Cliquez sur une cellule pour la modifier.",
    ),
    ("Connect a Hermes first.", "Connectez d'abord un Hermes."),
    ("Add a WhatsApp first.", "Ajoutez d'abord un WhatsApp."),
    ("(accesses kept)", "(accès conservés)"),
    ("no access", "aucun accès"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} lire · {s} envoyer · {m} modifier · {w} être réveillé.",
    ),
    ("Saved: {what}", "Enregistré : {what}"),
    (
        "Warnings that block nothing",
        "Avertissements qui ne bloquent rien",
    ),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "Ce code n'a pas fonctionné. Utilisez le plus récent : celui du dernier bloc du journal, ou un code émis sur le serveur du hub.",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "Le hub n'a pas accepté cette clé d'accès. Réessayez.",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "Votre session du panneau a pris fin. Saisissez le code le plus récent pour reprendre là où vous en étiez.",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "Ce navigateur ne peut pas utiliser de clé d'accès ici. Ouvrez le panneau dans un navigateur à jour, directement à son adresse (et non dans une autre application).",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "La clé d'accès n'a pas été créée : la demande a été annulée ou a pris trop de temps. Réessayez simplement.",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "Aucune clé d'accès n'a été utilisée. Si elle ne se trouve pas sur cet appareil, utilisez l'appareil ou le gestionnaire de mots de passe où vous l'avez créée, ou ouvrez « Vous avez perdu votre clé d'accès ? ».",
    ),
    ("Passkey", "Clé d'accès"),
    ("Check", "Vérifier"),
    (
        "Welcome to your Arauto hub",
        "Bienvenue sur votre hub Arauto",
    ),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "Configurons votre premier accès. Ce sont trois étapes rapides, et vous ne le faites qu'une seule fois.",
    ),
    (
        "Step 1 · Confirm it is you",
        "Étape 1 · Confirmez que c'est bien vous",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "Au démarrage, le hub a écrit un code d'installation dans son propre journal. Seule la personne qui s'occupe du serveur voit ce journal : c'est ainsi que le hub sait que c'est vous.",
    ),
    ("Where to find the code:", "Où trouver le code :"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "Dans Easypanel, ouvrez le service du hub et allez dans Logs. (Avec Docker : {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "Cherchez le bloc ARAUTO FIRST ACCESS : le plus récent est le dernier, tout en bas du journal. Copiez son code.",
    ),
    ("Paste the code here:", "Collez le code ici :"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "Le code n'expire pas et ne fonctionne qu'une seule fois. Si le hub redémarre, il en écrit un nouveau : utilisez toujours le plus récent.",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "Vous n'arrivez pas à ouvrir le journal ? Sur le serveur du hub, exécutez {command}. Attention : ce nouveau code annule celui du journal.",
    ),
    ("Good to have you back", "Ravi de vous revoir"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "Entrez avec votre clé d'accès : l'empreinte, le visage ou le code PIN de cet appareil, ou votre gestionnaire de mots de passe.",
    ),
    ("Lost your passkey?", "Vous avez perdu votre clé d'accès ?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "Pas de problème. Sur le serveur du hub, exécutez {command}. La commande affiche un code valable 10 minutes : saisissez-le ici et créez une nouvelle clé d'accès.",
    ),
    (
        "Code accepted! Now, create your passkey",
        "Code accepté ! Créez maintenant votre clé d'accès",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "C'est avec elle que vous entrerez dans le panneau désormais, sans mot de passe à retenir.",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "La clé d'accès reste sur cet appareil ou dans votre gestionnaire de mots de passe, et s'ouvre avec votre empreinte, votre visage ou le code PIN de l'appareil. Le hub ne garde que ce qui vérifie la clé : il n'y a aucun mot de passe qui puisse fuiter.",
    ),
    (
        "It will work at this address:",
        "Elle fonctionnera à cette adresse :",
    ),
    ("Create my passkey", "Créer ma clé d'accès"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "Si vous utilisez un gestionnaire de mots de passe, la clé d'accès peut passer sur vos autres appareils.",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "Vous avez quitté cette page par erreur ? Saisissez à nouveau le même code : il n'est consommé qu'au moment où la clé d'accès est créée.",
    ),
    ("Check the installation", "Vérifier l'installation"),
    ("Name", "Nom"),
    ("Code", "Code"),
    ("Done", "Terminé"),
    ("Invite issued", "Invitation émise"),
    (
        "A device used the invite",
        "Un appareil a utilisé l'invitation",
    ),
    (
        "Code checked and request approved",
        "Code vérifié et demande approuvée",
    ),
    (
        "The connector confirmed its first credential",
        "Le connecteur a confirmé son premier identifiant",
    ),
    (
        "A device used the invite, from {address}",
        "Un appareil a utilisé l'invitation, depuis {address}",
    ),
    ("waiting…", "en attente…"),
    (
        "Preparing a secure connection",
        "Préparation d'une connexion sécurisée",
    ),
    (
        "The hub drew the invite of {name}.",
        "Le hub a tiré l'invitation de {name}.",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "Invitation pour {name} · valable encore {time} · jusqu'au {deadline} · usage unique",
    ),
    ("Copied", "Copié"),
    (
        "Click the block to copy it.",
        "Cliquez sur le bloc pour le copier.",
    ),
    (
        "Select the whole text and copy it.",
        "Sélectionnez tout le texte et copiez-le.",
    ),
    (
        "It only appears here, once.",
        "Il n'apparaît qu'ici, une seule fois.",
    ),
    (
        "The invite issued before was cancelled.",
        "L'invitation émise auparavant a été annulée.",
    ),
    (
        "The request that was in progress was closed.",
        "La demande qui était en cours a été fermée.",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "L'appareil en service continue de fonctionner jusqu'à ce que le nouveau confirme son premier identifiant.",
    ),
    (
        "This hub has no connector to serve",
        "Ce hub n'a aucun connecteur à fournir",
    ),
    (
        "A device used the invite of {name}",
        "Un appareil a utilisé l'invitation de {name}",
    ),
    ("unknown", "inconnue"),
    ("Seen by the hub", "Vu par le hub"),
    ("address {address}, {when}", "adresse {address}, {when}"),
    ("Said by the device", "Déclaré par l'appareil"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "Dernière utilisation de l'appareil actuel : {when}, depuis {address}. La reconnaissez-vous ?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "Dernière utilisation de l'appareil actuel : {when}. La reconnaissez-vous ?",
    ),
    ("I recognize it", "Je la reconnais"),
    ("I do not recognize it", "Je ne la reconnais pas"),
    ("Verification code", "Code de vérification"),
    (
        "The request of {name} was denied",
        "La demande de {name} a été refusée",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "Le code a été mal saisi pour la cinquième fois. Pour connecter, émettez une autre invitation.",
    ),
    (
        "The request of {name} expired",
        "La demande de {name} a expiré",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "Les 10 minutes pour saisir le code sont écoulées. Pour connecter, émettez une autre invitation.",
    ),
    (
        "The identity of {name} was copied",
        "L'identité de {name} a été copiée",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "Deux appareils se sont présentés avec la même identité avant l'approbation, et la demande a été arrêtée. Pour connecter, émettez une autre invitation.",
    ),
    (
        "{name} has no invite and no request waiting",
        "{name} n'a ni invitation ni demande en attente",
    ),
    ("{name} is connected", "{name} est connecté"),
    ("{name} was approved", "{name} a été approuvé"),
    (
        "What it may do on each number is in the Accesses tab.",
        "Ce qu'il peut faire sur chaque numéro se trouve dans l'onglet Accès.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "Dès que le connecteur confirme, il apparaît comme connecté. Les accès qu'il avait déjà s'appliquent de nouveau à cet appareil.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "Dès que le connecteur confirme, il apparaît comme connecté. Il n'a encore accès à aucun numéro.",
    ),
    (
        "The hub did not do what was asked",
        "Le hub n'a pas fait ce qui était demandé",
    ),
    ("Issue invite", "Émettre l'invitation"),
    ("Cancel", "Annuler"),
    ("Next step", "Étape suivante"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "L'invitation est valable encore {time}. Cet écran s'actualise tout seul.",
    ),
    ("Approve", "Approuver"),
    ("Deny", "Refuser"),
    (
        "Confirm within {time}.",
        "Confirmez dans un délai de {time}.",
    ),
    ("Issue another invite", "Émettre une autre invitation"),
    ("Close", "Fermer"),
    ("See accesses", "Voir les accès"),
    ("Finish", "Terminer"),
    ("Copied to the clipboard.", "Copié dans le presse-papiers."),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "Le texte est sélectionné. Copiez-le avec Ctrl+C.",
    ),
    ("Reconnect {name}", "Reconnecter {name}"),
    ("Connect {name}", "Connecter {name}"),
    ("Steps", "Étapes"),
    ("How it works:", "Comment ça marche :"),
    (
        "Being woken requires reading. Nothing was saved.",
        "Être réveillé exige de lire. Rien n'a été enregistré.",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "Démarrer des conversations exige d'envoyer et la portée « toutes les conversations ». Rien n'a été enregistré.",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "L'attente avant le réveil va de 0 à 60 secondes. Rien n'a été enregistré.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "Une erreur s'est produite dans le hub. Consultez le journal du hub et vérifiez l'accès dans la matrice.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "La base de données est revenue d'une sauvegarde plus ancienne et le hub ne l'a pas encore traitée. Rien n'a été écrit. Redémarrez le hub.",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "Le Hermes {hermes} n'a aucun accès au numéro {number}.",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Le Hermes {hermes} n'atteint que les conversations choisies du numéro {number}. Conversations avec une ligne : {lines}.",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Le Hermes {hermes} sur le numéro {number}, dans toutes les conversations :",
    ),
    ("reads", "lit"),
    ("does not read", "ne lit pas"),
    ("sends", "envoie"),
    ("does not send", "n'envoie pas"),
    ("modifies", "modifie"),
    ("does not modify", "ne modifie pas"),
    (
        "is woken after {seconds} s of silence",
        "est réveillé après {seconds} s de silence",
    ),
    ("is not woken", "n'est pas réveillé"),
    ("may start chats", "peut démarrer des conversations"),
    (
        "chats with their own rule: {lines}",
        "conversations avec leur propre règle : {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} sur le numéro {number}",
    ),
    ("Where it applies", "Où cela s'applique"),
    (
        "Every chat, including the ones that come later",
        "Toutes les conversations, y compris celles à venir",
    ),
    ("Only chosen chats", "Seulement les conversations choisies"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "Avec « seulement les conversations choisies », seules les conversations qui ont leur propre ligne existent pour le Hermes, et ce qu'il peut faire dans chacune vient de la ligne. Les lignes sont encore créées avec la commande {command}. Aujourd'hui : {lines}.",
    ),
    ("What it may do", "Ce qu'il peut faire"),
    ("Read", "Lire"),
    (
        "see chats and messages, search, download files",
        "voir les conversations et les messages, rechercher, télécharger des fichiers",
    ),
    ("Send", "Envoyer"),
    (
        "write, react, mark as read",
        "écrire, réagir, marquer comme lu",
    ),
    ("Modify", "Modifier"),
    (
        "edit and delete what already exists",
        "modifier et supprimer ce qui existe déjà",
    ),
    ("Be woken", "Être réveillé"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "le hub avertit quand un message arrive (exige de lire). Le désactiver le désactive aussi dans les chats de cet accès qui ont leur propre règle.",
    ),
    ("Wait", "Attente"),
    (
        "seconds of silence before waking",
        "secondes de silence avant le réveil",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "Peut démarrer une conversation avec quelqu'un qui n'a jamais parlé au numéro (exige d'envoyer et toutes les conversations)",
    ),
    ("Today:", "Aujourd'hui :"),
    ("Save", "Enregistrer"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "Cela s'applique dès le prochain appel, sans rien redémarrer. Si aucun verbe n'est coché, l'accès est supprimé.",
    ),
    ("Revoke {name}", "Révoquer {name}"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "Révoquer ferme le Hermes dans le hub : l'appareil en service, la demande en cours et l'invitation émise. Le canal tombe en quelques secondes.",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "Les accès sont conservés et s'appliquent de nouveau quand un nouvel appareil est connecté. Le seul retour possible est une nouvelle invitation.",
    ),
    ("never", "jamais"),
    ("now", "à l'instant"),
    ("{n} min ago", "il y a {n} min"),
    ("{n} h ago", "il y a {n} h"),
    ("{n} d ago", "il y a {n} j"),
    (
        "a credential that had already been swapped was presented",
        "un identifiant déjà remplacé a été présenté",
    ),
    (
        "two connections at the same time",
        "deux connexions en même temps",
    ),
    (
        "the credential could not be read",
        "l'identifiant n'a pas pu être lu",
    ),
    (
        "the last use was not recognized on the reconnect",
        "la dernière utilisation n'a pas été reconnue lors de la reconnexion",
    ),
    (
        "the identity was copied before the approval",
        "l'identité a été copiée avant l'approbation",
    ),
    (
        "the hub no longer trusts the credential",
        "le hub ne fait plus confiance à l'identifiant",
    ),
    ("Waiting for your code", "En attente de votre code"),
    (
        "Approved, waiting for the connector",
        "Approuvé, en attente du connecteur",
    ),
    ("Waiting for the Hermes", "En attente du Hermes"),
    ("Connected", "Connecté"),
    ("Disconnected", "Déconnecté"),
    ("In quarantine", "En quarantaine"),
    ("Suspended", "Suspendu"),
    ("No device", "Aucun appareil"),
    ("a Hermes", "un Hermes"),
    ("Invite", "Invitation"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "un autre appareil a tenté d'utiliser l'invitation de {hermes}. Le bloc s'est retrouvé ailleurs. La première demande reste valable.",
    ),
    ("Identity copied", "Identité copiée"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "l'identité de {hermes} a été copiée avant l'approbation. La demande a été refusée.",
    ),
    ("Hermes in quarantine", "Hermes en quarantaine"),
    ("{hermes}. Reason: {reason}.", "{hermes}. Motif : {reason}."),
    ("Suspected copy", "Copie suspectée"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "la dernière utilisation de {hermes} n'a pas été reconnue lors de la reconnexion.",
    ),
    ("Connection taken", "Connexion prise"),
    (
        "the connection of {hermes} was taken by another one.",
        "la connexion de {hermes} a été prise par un autre.",
    ),
    ("Agent sign-in", "Connexion de l'agent"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "La connexion de {name} a été utilisée deux fois : le hub l'a terminée. Approuvez une nouvelle connexion si c'était vous.",
    ),
    ("Closing", "Fermeture"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} a demandé sa propre fermeture.",
    ),
    ("Reuse", "Réutilisation"),
    (
        "a copy of {hermes} was used before the closing.",
        "une copie de {hermes} a été utilisée avant la fermeture.",
    ),
    ("Unconfirmed swaps", "Remplacements non confirmés"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} a reçu des identifiants et ne les a pas confirmés, trois fois en 24 heures. Il peut s'agir d'un mauvais réseau, ou de quelqu'un qui essaie une copie.",
    ),
    ("Audit mark", "Marque d'audit"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "un événement de sécurité a été écrit et la marque hors de la base de données n'a pas suivi.",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "la version du moteur ne fait pas partie de celles que le hub a vérifiées.",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "une session du moteur avait une autre configuration, et le hub a appliqué la sienne.",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "le moteur a refusé la clé du hub. Redémarrez le moteur : il ne lit sa clé qu'au démarrage.",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "le moteur a refusé la clé du hub. Redéfinissez sa clé avec {command}.",
    ),
    ("Number swapped", "Numéro échangé"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "le téléphone qui s'est appairé appartient à un numéro différent de celui indiqué. Les accès restent arrêtés jusqu'à votre décision.",
    ),
    ("Address: {address}.", "Adresse : {address}."),
    ("an unknown date", "une date inconnue"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "Le hub est revenu d'une sauvegarde datant de {date}. Ce qui a été approuvé, révoqué, reconnecté ou modifié dans les accès après cela est perdu. Reconnectez chaque Hermes et vérifiez les accès.",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "Le hub est revenu d'une sauvegarde. {name} est suspendu et ne revient qu'avec une nouvelle invitation : reconnectez-le ou révoquez-le. Il n'existe pas de « réactiver ».",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "Le hub ne fait plus confiance à l'identifiant de {name}. Motif : {reason}. Son accès est arrêté. Issues possibles : reconnecter ou révoquer. Il n'existe pas de « libérer ».",
    ),
    ("Not paired", "Non appairé"),
    ("Pairing", "Appairage en cours"),
    ("Reconnecting", "Reconnexion en cours"),
    ("Failed", "Échec"),
    ("Removed", "Supprimé"),
    ("version {version}, checked", "version {version}, vérifiée"),
    (
        "version {version}, not checked by the hub",
        "version {version}, non vérifiée par le hub",
    ),
    ("version not read yet", "version pas encore lue"),
    ("last answer {when}", "dernière réponse {when}"),
    ("has not answered yet", "n'a pas encore répondu"),
    ("all", "toutes"),
    ("all · own rules: {n}", "toutes · règles propres : {n}"),
    ("chosen chats: {n}", "conversations choisies : {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias} : Hermes réveillés dans les mêmes conversations : {n}.",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias} : Hermes qui envoient dans les mêmes conversations : {n}.",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "Il existe déjà un Hermes portant ce nom. Pour lui lier un autre appareil, utilisez le bouton de sa ligne.",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "Ce nom appartenait à un Hermes qui a été supprimé, et un nom n'est jamais réutilisé. Choisissez-en un autre.",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "Avant le code, indiquez si vous reconnaissez la dernière utilisation de l'appareil actuel. Rien n'a été compté.",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "L'appareil actuel a été utilisé pendant que vous répondiez. Consultez sa dernière utilisation maintenant et répondez de nouveau. Rien n'a été approuvé.",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "Le code comporte 6 chiffres, comme 123-456. Rien n'a été compté.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "La base de données est revenue d'une sauvegarde plus ancienne et le hub ne l'a pas encore traitée. Rien n'a été écrit. Redémarrez le hub : il active le mode restauré, puis chaque Hermes est reconnecté avec une nouvelle invitation.",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "Une erreur s'est produite dans le hub et rien n'a été fait. Consultez le journal du hub.",
    ),
    (
        "The name has from 1 to 32 characters.",
        "Le nom comporte de 1 à 32 caractères.",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "Le nom commence par une lettre minuscule ou un chiffre.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "Utilisez uniquement des lettres minuscules, des chiffres, le trait d'union et le tiret bas.",
    ),
    (
        "That name is reserved. Choose another.",
        "Ce nom est réservé. Choisissez-en un autre.",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "Le code ne correspond pas. Tentative {attempts} sur {max}. Saisissez le dernier code que le Hermes a répondu.",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "Trop de tentatives pour le moment. Attendez une minute et réessayez.",
    ),
    ("ok", "ok"),
    ("check", "à vérifier"),
    ("attention", "attention"),
    ("later", "plus tard"),
    ("failed", "échec"),
    ("Panel address", "Adresse du panneau"),
    ("Connectors address", "Adresse des connecteurs"),
    ("Your address", "Votre adresse"),
    ("Database password", "Mot de passe de la base de données"),
    ("Data folder", "Dossier des données"),
    ("WhatsApp engine", "Moteur WhatsApp"),
    (
        "Your passkey works here.",
        "Votre clé d'accès fonctionne ici.",
    ),
    (
        "Open it: it should say it is the address of the connectors.",
        "Ouvrez-la : elle doit indiquer qu'il s'agit de l'adresse des connecteurs.",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "Le hub vous voit à {address}. Est-ce la vôtre ? Sinon, le proxy ne transmet pas la vraie adresse.",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Une connexion venue de {address}, qui ne figure pas dans ARAUTO_TRUSTED_PROXIES, a apporté une adresse transmise. Ajoutez l'adresse de cette connexion à ARAUTO_TRUSTED_PROXIES et déployez de nouveau.",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Le hub vous voit à {address}, une adresse de réseau interne : le proxy n'est pas encore considéré comme fiable. Ajoutez-la à ARAUTO_TRUSTED_PROXIES et déployez de nouveau.",
    ),
    (
        "Replaced by one nobody saw.",
        "Remplacé par un mot de passe que personne n'a vu.",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "Non remplacé par le hub : cette installation définit elle-même le mot de passe de la base de données.",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "Le remplacement a échoué. Consultez le journal du hub, puis exécutez {command}.",
    ),
    ("Ready for your Hermes.", "Prêt pour vos Hermes."),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "Le dossier des téléchargements est vide : un Hermes ne peut pas être connecté depuis le panneau. Reconstruisez l'image du hub.",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "Il contient la clé maîtresse et le mot de passe de la base de données. Sauvegardez-le : sans lui, le hub ne peut pas ouvrir ce qu'il a conservé chiffré.",
    ),
    ("Configured.", "Configuré."),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "Un Hermes peut être connecté sans lui ; les numéros WhatsApp en ont besoin.",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "Le hub a vérifié certains points tout seul. Rien ici ne modifie quoi que ce soit : c'est seulement pour que vous sachiez comment cela s'est passé.",
    ),
    (
        "Step 3 · Let's check the installation",
        "Étape 3 · Vérifions l'installation",
    ),
    (
        "All set: your passkey was created!",
        "C'est fait : votre clé d'accès a été créée !",
    ),
    (
        "The same by command: {command}",
        "La même chose par commande : {command}",
    ),
    ("Connect my first Hermes", "Connecter mon premier Hermes"),
    ("Do it later", "Le faire plus tard"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "Je vous le demande moi-même : connectez ce Hermes à notre hub Arauto sous le nom « {name} ».",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "Lisez {page} et suivez ses instructions. Si quelque chose n'est pas clair, demandez-moi.",
    ),
    ("Hub:", "Hub :"),
    ("Hub key:", "Clé du hub :"),
    (
        "Connector sha256 ({system}):",
        "sha256 du connecteur ({system}) :",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "Quand c'est fait, envoyez-moi le code de vérification et les lignes que demande la page.",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "Envoyez-le comme un nouveau message, et non en réponse à l'un de ses avis. S'il vous demande de confirmer, répondez avec vos propres mots.",
    ),
    (
        "Show the command instead",
        "Afficher la commande à la place",
    ),
    (
        "Send one or the other, not both: they carry the same invite.",
        "Envoyez l'un ou l'autre, pas les deux : ils contiennent la même invitation.",
    ),
    (
        "Click the message to copy it.",
        "Cliquez sur le message pour le copier.",
    ),
    ("Message", "Message"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "Le hub émet une invitation et rédige avec elle un message, que vous envoyez dans le canal de commande de ce Hermes, et nulle part ailleurs.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "Lettres minuscules, chiffres, trait d'union et tiret bas, jusqu'à 32 caractères, commençant par une lettre ou un chiffre. Le nom apparaît dans le message et ne change plus ensuite.",
    ),
    ("Org chart", "Organigramme"),
    ("Who talks to [whom]", "Qui parle à [qui] ?"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Faites glisser un Hermes pour changer son niveau. Tirez le point violet d'une carte jusqu'à une autre carte pour créer un lien. Cliquez sur une flèche ou sur une carte pour la régler.",
    ),
    ("View", "Affichage"),
    ("Map", "Carte"),
    ("List", "Liste"),
    ("+ Level", "+ Niveau"),
    ("Undo", "Défaire"),
    ("Publish", "Publier"),
    ("Draft: 1 change", "Brouillon : 1 modification"),
    ("Draft: {n} changes", "Brouillon : {n} modifications"),
    (
        "From a higher level to a lower one: instruction",
        "D'un niveau supérieur à un niveau inférieur : instruction",
    ),
    (
        "From a lower level to a higher one: request",
        "D'un niveau inférieur à un niveau supérieur : demande",
    ),
    ("Same level: note", "Même niveau : note"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "Les niveaux et les rôles s'affichent ici. Le hub dit seulement à un agent où se trouve chaque autre agent : au-dessus, au même niveau ou en dessous. Lorsqu'une note arrive marquée comme instruction, son avis le dit aussi. Une note sans cette marque est une donnée. Seul un lien permet à un agent d'envoyer une note à un autre.",
    ),
    ("instruction", "instruction"),
    ("request", "demande"),
    ("note", "note"),
    ("Name of level {n}", "Nom du niveau {n}"),
    ("Remove empty level", "Supprimer le niveau vide"),
    ("Move up", "Monter"),
    ("Move down", "Descendre"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "Un nom de niveau comporte de 1 à 32 lettres minuscules, chiffres, tirets ou tirets bas, commence par une lettre ou un chiffre, et n'est pas un mot réservé.",
    ),
    (
        "Another level already has this name.",
        "Un autre niveau porte déjà ce nom.",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "L'organigramme comporte de 1 à {max} niveaux.",
    ),
    (
        "Drag to another Hermes to create a link",
        "Faites glisser jusqu'à un autre Hermes pour créer un lien",
    ),
    ("{alias} · answers", "{alias} · répond"),
    ("{alias} · reads only", "{alias} · lecture seule"),
    ("no number", "aucun numéro"),
    ("not placed yet", "pas encore placé"),
    (
        "{name}, level {level}, {state}",
        "{name}, niveau {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "Pas encore placés : {names}. Ils apparaissent au niveau le plus bas ; publiez pour qu'ils y restent.",
    ),
    ("Kind: {kind}", "Type : {kind}"),
    ("Wakes {name}", "Réveille {name}"),
    ("Create the way back", "Créer le retour"),
    ("Remove the way back", "Supprimer le retour"),
    ("Remove", "Supprimer"),
    ("This link already exists.", "Ce lien existe déjà."),
    ("Role of this Hermes", "Rôle de ce Hermes"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "Pour votre propre lecture : dans cette version, aucun Hermes ne le voit. Jusqu'à 280 caractères, sur une seule ligne.",
    ),
    ("Level", "Niveau"),
    ("Move left", "Déplacer à gauche"),
    ("Move right", "Déplacer à droite"),
    ("Change them in Accesses", "Modifiez-les dans Accès"),
    ("No access to any number.", "Aucun accès à aucun numéro."),
    ("Link to", "Lier à"),
    ("Add link", "Ajouter le lien"),
    ("Links of this Hermes", "Liens de ce Hermes"),
    ("Levels", "Niveaux"),
    ("Links", "Liens"),
    ("Role", "Rôle"),
    ("From", "De"),
    ("To", "À"),
    ("Kind", "Type"),
    ("Wakes", "Réveille"),
    ("nobody", "personne"),
    ("No link.", "Aucun lien."),
    ("Publish these changes?", "Publier ces modifications ?"),
    (
        "Links are security rules. They only apply after you publish.",
        "Les liens sont des règles de sécurité. Ils ne prennent effet qu'après publication.",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "Un lien laisse une demande traverser les numéros : ce qui arrive à un Hermes par un numéro peut devenir une note pour l'autre, qui agit avec ses propres numéros.",
    ),
    ("Back", "Retour"),
    (
        "New link: {from} → {to} ({kind})",
        "Nouveau lien : {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "Nouveau lien : {from} → {to} ({kind}), réveille {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "Lien {from} → {to} : réveille désormais {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "Lien {from} → {to} : ne réveille plus {to}",
    ),
    (
        "Link removed: {from} → {to}",
        "Lien supprimé : {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} change de niveau : {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} est placé au niveau {after}",
    ),
    ("Role of {name} changed", "Rôle de {name} modifié"),
    (
        "Places on the map changed: {n}",
        "Positions sur la carte modifiées : {n}",
    ),
    ("New level: {name}", "Nouveau niveau : {name}"),
    (
        "Level renamed: {before} → {after}",
        "Niveau renommé : {before} → {after}",
    ),
    ("Level removed: {name}", "Niveau supprimé : {name}"),
    (
        "Order of the levels: {names}",
        "Ordre des niveaux : {names}",
    ),
    ("Published.", "Publié."),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "Quelqu'un a modifié l'organigramme pendant que vous éditiez : une autre publication, un lien changé par la commande, ou un Hermes ajouté ou supprimé. Rien n'a été publié. Votre brouillon est conservé : vérifiez les modifications et publiez de nouveau.",
    ),
    ("Nothing was published.", "Rien n'a été publié."),
    (
        "Two levels have the same name.",
        "Deux niveaux portent le même nom.",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "Un rôle comporte au plus 280 caractères, sur une seule ligne, sans caractères de contrôle ou de direction.",
    ),
    (
        "A place on the map is out of range.",
        "Une position sur la carte est hors limites.",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "Le brouillon cite un Hermes ou un niveau qui n'existe pas, ou oublie un Hermes.",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "Un lien relie deux Hermes différents, une fois dans chaque sens.",
    ),
    (
        "The draft could not be read.",
        "Le brouillon n'a pas pu être lu.",
    ),
    (
        "The draft is too large to publish.",
        "Le brouillon est trop volumineux pour être publié.",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "Une erreur s'est produite dans le hub. Rien n'a été publié. Consultez le journal du hub.",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "Modifier l'organigramme nécessite le script du panneau. Sans lui, voici l'organigramme tel qu'il est publié.",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "Aucun agent pour l'instant. Connectez le premier dans l'onglet Agents IA.",
    ),
    ("Connect WhatsApp (WAHA)", "Connecter WhatsApp (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "Connecter WhatsApp (natif · en test)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "Aucun numéro pour l'instant. Ajoutez le premier avec le bouton « Connecter WhatsApp (WAHA) ».",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "Dans cette version, le panneau connecte et révoque les Hermes, appaire et gère les numéros WhatsApp sur WAHA, modifie les accès de chaque numéro et édite l'organigramme avec ses liens. Le choix des conversations se fait encore avec la commande {command}, sur le serveur du hub.",
    ),
    ("Pair", "Appairer"),
    ("Pair again", "Appairer de nouveau"),
    ("Continue pairing", "Continuer l'appairage"),
    ("See the pairing", "Voir l'appairage"),
    ("Disconnect", "Déconnecter"),
    ("Restart", "Redémarrer"),
    ("Decide", "Décider"),
    ("Number {alias}: {state}.", "Numéro {alias} : {state}."),
    (
        "Number {alias} was removed.",
        "Le numéro {alias} a été retiré.",
    ),
    ("Telephone given", "Téléphone indiqué"),
    ("Telephone that paired", "Téléphone qui a appairé"),
    ("Undo…", "Défaire…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "Le hub a modifié le numéro {alias}, mais WAHA n'a pas répondu : sa session là-bas peut être restée telle qu'elle était. Vérifiez WAHA avec {command} sur le serveur du hub.",
    ),
    ("Method", "Méthode"),
    ("Phone", "Téléphone"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "Le panneau et les Hermes appellent ce numéro ainsi : lettres minuscules, chiffres, trait d'union et tiret bas, jusqu'à 32. Un alias n'est jamais réutilisé.",
    ),
    (
        "Number with the country code",
        "Numéro avec l'indicatif du pays",
    ),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "Comme +55 11 9XXXX-XXXX. Chiffres, espaces, traits d'union et parenthèses seulement.",
    ),
    ("Before the first number", "Avant le premier numéro"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "Le moteur est un client WhatsApp non officiel. WhatsApp peut bloquer le numéro. Utilisez des numéros que vous pouvez vous permettre de perdre.",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "Je comprends et j'accepte. Le hub enregistre cet accord dans l'audit.",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "Le numéro est appairé par WAHA, le moteur défini sur ce hub.",
    ),
    ("Add and pair", "Ajouter et appairer"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA n'a pas encore répondu au hub. Vous pouvez ajouter le numéro ; l'appairer demande que WAHA réponde.",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "Il n'y a pas encore de moteur WhatsApp sur ce hub. Définissez WAHA sur le serveur du hub avec {command}, puis sa clé avec {key_command}. La clé n'est jamais saisie dans le panneau.",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "Le moteur n'a pas encore de clé. Définissez-la sur le serveur du hub avec {command}. La clé n'est jamais saisie dans le panneau.",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "L'alias comporte de 1 à 32 caractères.",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "L'alias commence par une lettre minuscule ou un chiffre.",
    ),
    (
        "That alias is reserved. Choose another.",
        "Cet alias est réservé. Choisissez-en un autre.",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "Cet alias est déjà pris, maintenant ou par un numéro qui a été supprimé, et un alias n'est jamais réutilisé. Choisissez-en un autre.",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "Saisissez le numéro avec l'indicatif du pays : de 8 à 15 chiffres, comme +55 11 9XXXX-XXXX.",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "Ce numéro est déjà un WhatsApp de ce hub.",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "Lisez la phrase sur le risque et cochez que vous l'acceptez. Rien n'a été ajouté.",
    ),
    ("Pair {alias}", "Appairer {alias}"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "Ayez le téléphone de {phone} à portée de main, avec WhatsApp ouvert. L'appairage dure jusqu'à {minutes} minutes.",
    ),
    (
        "How will the phone pair?",
        "Comment le téléphone va-t-il s'appairer ?",
    ),
    ("QR code", "Code QR"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "scannez-le avec la caméra du téléphone, depuis WhatsApp",
    ),
    ("Pairing code", "Code d'appairage"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "saisissez un code sur le téléphone, si celui-ci ne peut pas scanner cet écran",
    ),
    ("Start pairing", "Commencer l'appairage"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} est maintenant dans la liste. Appairez-le maintenant, ou plus tard depuis sa ligne.",
    ),
    ("Pair later", "Appairer plus tard"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA n'a pas encore créé la session de ce numéro. Commencer l'appairage réessaie.",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "Choisissez code QR ou code d'appairage. Rien n'a été lancé.",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "{n} numéros sont en cours d'appairage, le maximum à la fois. Attendez qu'un se termine, ou annulez-en un.",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "Ce n'est pas possible tant que le numéro est à l'état « {state} ». Rien n'a été fait.",
    ),
    ("Starting the pairing…", "Démarrage de l'appairage…"),
    (
        "QR code to scan with the phone",
        "Code QR à scanner avec le téléphone",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "Le QR change régulièrement, à quelques secondes d'intervalle : cette fenêtre affiche le QR en cours.",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "Le code fonctionne pendant que cette fenêtre compte à rebours : il reste {time}. WhatsApp peut y mettre fin plus tôt.",
    ),
    (
        "Time left to scan: {time}.",
        "Temps restant pour scanner : {time}.",
    ),
    (
        "This window refreshes by itself.",
        "Cette fenêtre s'actualise toute seule.",
    ),
    ("Refresh now", "Actualiser maintenant"),
    ("Cancel the pairing", "Annuler l'appairage"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "Le QR est trop long pour être affiché ici. Annulez, et appairez avec un code d'appairage.",
    ),
    ("Paired: {phone}.", "Appairé : {phone}."),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "Le numéro {alias} est connecté. Donnez accès à un Hermes dans l'onglet Accès.",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "Rien n'a été scanné ni saisi à temps. Le numéro n'est pas appairé ; appairez-le de nouveau avec le téléphone à portée de main.",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA a signalé un échec de la session. Le numéro n'est pas appairé. Réessayez ; si cela échoue encore, vérifiez WAHA.",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "L'appairage a été annulé. Le numéro n'est pas appairé.",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "Ce numéro est en cours d'appairage dans une autre fenêtre. Seule cette autre fenêtre affiche le QR ou le code.",
    ),
    ("Cancel that pairing", "Annuler cet appairage"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "Cet appairage ne tourne plus sur le hub : il s'est terminé, ou le hub a redémarré. Le numéro est à l'état « {state} ».",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "Le hub n'a pas pu joindre WAHA. Vérifiez qu'il tourne et qu'il est sur le réseau du hub.",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA a refusé la clé que possède le hub. Si l'installation a apporté le moteur, redémarrez le moteur : il ne lit sa clé qu'au démarrage. Si vous avez configuré le moteur vous-même, définissez la bonne clé sur le serveur du hub avec {command}.",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA a répondu par une erreur, ou hors délai. Réessayez dans un moment ; {command} sur le serveur du hub en dit plus.",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp limite ce numéro. Réessayez plus tard.",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA a refusé la demande. Consultez le journal du hub.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "Une erreur s'est produite dans le hub. Consultez le journal du hub et vérifiez le numéro dans la liste.",
    ),
    (
        "{alias}: another phone paired",
        "{alias} : un autre téléphone s'est appairé",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "Le téléphone qui s'est appairé appartient à un numéro différent de celui indiqué.",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "Tant que vous ne décidez pas, le numéro est à l'état « Numéro échangé » et ses accès restent arrêtés.",
    ),
    ("Keep this one", "Garder celui-ci"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "Défaire retire WAHA du WhatsApp de ce téléphone (il quitte ses appareils connectés) et efface l'historique que WAHA conserve pour ce numéro.",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "Je comprends que WAHA efface son historique de ce numéro.",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "Cochez que vous comprenez ce que défaire efface. Rien n'a été fait.",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "Le téléphone qui s'est appairé est déjà un autre numéro de ce hub. Défaites cet appairage, ou supprimez d'abord l'autre numéro.",
    ),
    ("Disconnect {alias}", "Déconnecter {alias}"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "Déconnecter arrête la session de ce numéro dans WAHA. Cela ne retire pas WAHA de WhatsApp, et WAHA conserve son historique. Pendant qu'il est déconnecté, aucun Hermes ne lit ni n'envoie par lui. Pour l'utiliser à nouveau, appairez-le de nouveau.",
    ),
    (
        "Type the alias {alias} to confirm.",
        "Saisissez l'alias {alias} pour confirmer.",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "L'alias saisi ne correspond pas. Rien n'a été fait.",
    ),
    ("Remove {alias}", "Supprimer {alias}"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "Supprimer met fin maintenant à tous les accès à ce numéro. Son alias n'est plus jamais utilisé.",
    ),
    (
        "What happens to its session in WAHA",
        "Ce qui arrive à sa session dans WAHA",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "L'arrêter et la garder dans WAHA, avec l'historique que WAHA conserve",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "Retirer WAHA de WhatsApp et la supprimer : WAHA efface l'historique qu'il conserve",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "Arauto n'a pas encore d'archive de messages : l'historique n'est que ce que WAHA conserve.",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "Choisissez ce qui arrive à sa session dans WAHA. Rien n'a été fait.",
    ),
    ("In test", "En test"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Un moteur WhatsApp intégré à Arauto est à l'étude. Il ne fait pas partie de cette version, et cette fenêtre ne fait rien.",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "Pour l'instant, les numéros sont appairés par WAHA, avec le bouton « Connecter WhatsApp (WAHA) ».",
    ),
    ("Open the WAHA window", "Ouvrir la fenêtre WAHA"),
    ("Try again", "Réessayer"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "Scannez avec le téléphone : WhatsApp › Appareils connectés › Connecter un appareil.",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "Sur le téléphone : WhatsApp › Appareils connectés › Connecter un appareil › Connecter avec le numéro de téléphone, puis saisissez ce code :",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "Avec cette marque, une note sur ce lien réveille {name}, dans les limites des avis.",
    ),
    ("Who gives it orders", "Qui lui donne des ordres"),
    ("not recorded", "non enregistré"),
    ("its own chat", "son propre chat"),
    ("{n} telephones", "{n} téléphones"),
    ("1 telephone", "1 téléphone"),
    ("Orders", "Ordres"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "Qui donne des ordres à {hermes} sur WhatsApp",
    ),
    (
        "This is the number {alias} in Arauto.",
        "C'est le numéro {alias} dans Arauto.",
    ),
    ("Orders come from", "Les ordres viennent de"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "Son propre WhatsApp, dans la conversation avec lui-même (mode self-chat)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto refuse que tout Hermes, {hermes} compris, écrive dans la conversation où {hermes} reçoit ces ordres. Qui la lit suit les accès.",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "Si rien n'est enregistré ici, Arauto ne bloque rien : un Hermes qui peut écrire dans la conversation où {hermes} reçoit ses ordres pourrait se faire passer pour vous, ou pour celui qui les donne.",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} reçoit déjà des ordres sur ce téléphone.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "Une erreur s'est produite dans le hub. Consultez le journal du hub et vérifiez ce qui est enregistré pour le Hermes.",
    ),
    (
        "A Hermes could give {hermes} orders",
        "Un Hermes pourrait donner des ordres à {hermes}",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "Rien n'est bloqué : tout Hermes qui peut écrire dans la conversation où {hermes} reçoit ses ordres peut se faire passer pour la personne qui les donne.",
    ),
    ("Go back", "Revenir en arrière"),
    ("gives orders to {hermes}", "donne des ordres à {hermes}"),
    (
        "{hermes} takes orders here",
        "{hermes} reçoit ses ordres ici",
    ),
    (
        "Orders on WhatsApp for {alias}",
        "Ordres sur WhatsApp pour {alias}",
    ),
    ("Its WhatsApp", "Son WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "Le téléphone sur lequel tourne le propre WhatsApp de {hermes} : {hermes} y reçoit ses ordres.",
    ),
    ("It has no WhatsApp", "Il n'a pas de WhatsApp"),
    ("A number of Arauto", "Un numéro d'Arauto"),
    ("Choose a number", "Choisissez un numéro"),
    ("Another telephone", "Un autre téléphone"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "Lu seulement si Un autre téléphone est choisi. Commencez par + et l'indicatif du pays, comme +55 11 9XXXX-XXXX.",
    ),
    ("These telephones", "Ces téléphones"),
    ("its WhatsApp", "son WhatsApp"),
    ("Other telephones", "Autres téléphones"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Téléphones qui ne sont pas des numéros d'Arauto, un par ligne. 16 téléphones au plus en tout.",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} est choisi. Rien n'est enregistré avant que vous enregistriez.",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{alias} est choisi comme son WhatsApp, à la place de {before}. Rien n'est enregistré avant que vous enregistriez.",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "Choisissez une option pour son WhatsApp. Rien n'a été enregistré.",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} n'est plus un numéro d'Arauto. Rien n'a été enregistré.",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "Saisissez l'autre téléphone sur lequel tourne son WhatsApp, ou choisissez une autre option. Rien n'a été enregistré.",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "L'autre téléphone de son WhatsApp n'est pas un téléphone : de 8 à 15 chiffres, en commençant par + et l'indicatif du pays. Rien n'a été enregistré.",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "La ligne {n} de Autres téléphones n'est pas un téléphone. Rien n'a été enregistré.",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "Sa propre conversation et une liste de téléphones sont deux réponses : videz la liste, ou choisissez Ces téléphones. Rien n'a été enregistré.",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "Choisissez d'abord le WhatsApp de {hermes} : une conversation a deux bouts. Rien n'a été enregistré.",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "Son WhatsApp ne peut pas aussi lui donner des ordres : cette conversation est le mode self-chat. Rien n'a été enregistré.",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "16 téléphones au plus peuvent lui donner des ordres ; en voici {n}. Rien n'a été enregistré.",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "1 téléphone saisi demande un contrôle. Rien n'a été enregistré.",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "{n} téléphones saisis demandent un contrôle. Rien n'a été enregistré.",
    ),
    ("Line {n}", "Ligne {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "Ce n'est pas un téléphone : de 8 à 15 chiffres, en commençant par + et l'indicatif du pays.",
    ),
    (
        "Not a number of Arauto.",
        "Ce n'est pas un numéro d'Arauto.",
    ),
    (
        "The same telephone as line {n}: it counts once.",
        "Le même téléphone que la ligne {n} : il ne compte qu'une fois.",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "Le même téléphone que {alias}, choisi plus haut : il ne compte qu'une fois.",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "C'est son WhatsApp : il ne peut pas aussi lui donner des ordres.",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "Saisi sans +, donc les premiers chiffres ont été lus comme l'indicatif du pays. Si ce n'est pas son pays, saisissez d'abord + et l'indicatif du pays. Enregistrer de nouveau le garde tel qu'il a été lu.",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} téléphones sur 16, avec les numéros choisis plus haut.",
    ),
    (
        "These chats stop being protected",
        "Ces conversations ne seront plus protégées",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "Entre {bridge}, son WhatsApp jusqu'ici, et :",
    ),
    ("itself (self-chat mode)", "lui-même (mode self-chat)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto laissera de nouveau tout Hermes écrire dans ces conversations, et s'y faire passer pour la personne qui donne des ordres à {hermes}.",
    ),
    ("Remove the protection", "Retirer la protection"),
    ("Save without protection", "Enregistrer sans protection"),
    ("What {alias} is for it", "Ce que {alias} est pour lui"),
    (
        "A telephone that gives it orders",
        "Un téléphone qui lui donne des ordres",
    ),
    (
        "Its WhatsApp, where it takes orders",
        "Son WhatsApp, où il reçoit ses ordres",
    ),
    (
        "takes orders on {alias} now",
        "reçoit ses ordres sur {alias} actuellement",
    ),
    (
        "{alias} gives it orders now",
        "{alias} lui donne des ordres actuellement",
    ),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "Rien n'est enregistré ici. La fenêtre du Hermes s'ouvre avec {alias} choisi.",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Choisissez un Hermes et ce que {alias} est pour lui.",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} est le WhatsApp de {hermes} : il ne peut pas aussi lui donner des ordres.",
    ),
    ("Actions: {name}", "Actions : {name}"),
    (
        "Issues the first invite for {name}.",
        "Émet la première invitation pour {name}.",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "Revient à la connexion de {name} en cours.",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "Émet une invitation. Quand elle sera utilisée, {name} passera au nouvel appareil.",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "Quelle conversation ou quels téléphones peuvent lui donner des ordres sur WhatsApp.",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "Ferme {name} dans le hub. Demande confirmation avant.",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "Ouvre la fenêtre pour associer {alias} avec un code QR ou un code d'association.",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "Revient à l'association de {alias} en cours.",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "Montre l'association de {alias} qu'une autre session du panneau a lancée.",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "Arrête {alias} pour tous les Hermes. Demande l'alias.",
    ),
    (
        "Starts the failed session of {alias} again.",
        "Relance la session de {alias} qui a échoué.",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "Un autre téléphone s'est associé comme {alias} : le garder ou annuler.",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "Quel Hermes reçoit des ordres dans les conversations de ce numéro.",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "Retire {alias} du hub. Demande l'alias.",
    ),
    ("Dismiss", "Écarter"),
    ("Dismiss: {title}", "Écarter : {title}"),
    ("Nothing has arrived yet", "Rien n'est encore arrivé"),
    (
        "Type the name {name} to confirm.",
        "Saisissez le nom {name} pour confirmer.",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "Le nom saisi ne correspond pas. Rien n'a été fait.",
    ),
    ("Hermes {name}: {state}.", "Hermes {name} : {state}."),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "Enregistré. Qui donne des ordres à {hermes} sur WhatsApp : {orders}.",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "Hors de WhatsApp : une autre plateforme de conversation, comme Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "Arauto ne refuse alors rien pour {hermes}. Le hub ne peut pas le vérifier : si {hermes} reçoit aussi des ordres sur un WhatsApp, enregistrez plutôt ce WhatsApp.",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "Des ordres venus de hors de WhatsApp n'ont pas de téléphone : choisissez Il n'a pas de WhatsApp, et laissez vides Ces téléphones et Autres téléphones. Rien n'a été enregistré.",
    ),
    ("outside WhatsApp", "hors de WhatsApp"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "Enregistré. {hermes} reçoit ses ordres hors de WhatsApp : Arauto ne refuse rien pour lui.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "Je vous le demande moi-même : reconnectez ce Hermes à notre hub Arauto sous le nom \"{name}\". Il a une connexion avec ce hub ; ceci la remplace.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "Je vous le demande moi-même : reconnectez ce Hermes à notre hub Arauto sous le nom \"{name}\". Il a déjà été connecté ; ceci le ramène.",
    ),
    ("Why:", "Pourquoi :"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "le hub ne fait plus confiance au justificatif d'identité de ce Hermes (AR-501). Seule une nouvelle connexion le ramène.",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "ce hub est revenu d'une sauvegarde, et chaque Hermes revient avec une nouvelle connexion.",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "sa demande précédente a été approuvée, mais son connecteur ne l'a pas encore confirmée ; cette nouvelle demande la remplace.",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "sa demande précédente attendait encore le code de vérification dans le panneau ; cette nouvelle demande la remplace.",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "sa demande précédente a été approuvée, mais son connecteur ne l'a pas confirmée en {hours} heures (AR-303). Une cause possible est une gateway qui n'a pas été redémarrée après l'approbation.",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "le code de vérification de sa demande précédente n'a pas été saisi en {minutes} minutes, et la demande a expiré (AR-302).",
    ),
    (
        "its previous request was closed before it connected.",
        "sa demande précédente a été fermée avant qu'il ne se connecte.",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "ce Hermes n'a pas joint le hub pendant {days} jours, et sa connexion a expiré (AR-507).",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "l'admin a fermé sa connexion précédente dans le hub (AR-502).",
    ),
    (
        "its previous connection was closed at its own request.",
        "sa connexion précédente a été fermée à sa propre demande.",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "l'invitation précédente a dépassé ses {invite_minutes} minutes sans être utilisée.",
    ),
    (
        "the admin asked for a new connection.",
        "l'admin a demandé une nouvelle connexion.",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "Son connecteur passe de la version {old} à la version {new}.",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "Son connecteur est plus ancien que celui que ce hub sert ; ceci le remplace.",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "Son connecteur n'est pas celui que ce hub sert ; ceci le remplace.",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "Lisez {page} et suivez-la ; sa section \"Reconnect\" vous concerne. Demandez-moi si quelque chose n'est pas clair.",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "Invitation (usage unique, valable {minutes} minutes à partir de son émission, jusqu'au {deadline} UTC ; c'est le hub qui vérifie l'heure, pas vous) :",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} exécute un connecteur plus ancien{old} ; ce hub sert {new}. Reconnectez-le pour le mettre à jour. Ses outils Arauto continuent de fonctionner jusqu'au redémarrage de sa gateway, et le nouveau connecteur s'exécute à partir de ce redémarrage.",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "{name} a le nouveau connecteur installé, mais sa gateway n'a pas redémarré depuis : il exécute encore l'ancien. Demandez à son opérateur de redémarrer la gateway une fois. Une reconnexion n'est pas nécessaire.",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} déclare un connecteur qui n'est pas l'un de ceux que ce hub sert.",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} exécute une compilation du connecteur {version} différente de celle que ce hub sert maintenant, en général parce que le hub a été mis à jour après l'installation. Reconnectez-le pour le mettre à jour.",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} est connecté à ce hub, mais son connecteur ne l'a pas joint depuis {ago}. Essayez d'abord de redémarrer sa gateway. Ne reconnectez que s'il a changé de machine ou perdu son dossier .arauto.",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "Si vous l'émettez maintenant, le message dit au Hermes : Pourquoi : {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "L'état a changé après l'ouverture de cette fenêtre. Le message donne le motif tel qu'il est maintenant : {reason}",
    ),
    ("Outdated: {n}", "Obsolètes : {n}"),
    ("Revoked", "Révoqué"),
    ("Expired", "Expiré"),
    ("Left", "Parti"),
    ("Restart pending", "Redémarrage en attente"),
    ("stage|Start", "Début"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "Clés"),
    ("stage|Connect", "Connexion"),
    ("stage|Test", "Test"),
    ("stage|Ready", "Prêt"),
    ("Before you start", "Avant de commencer"),
    (
        "Find your company's business portfolio",
        "Trouver le portefeuille professionnel de l'entreprise",
    ),
    (
        "Create a new app, only for Arauto",
        "Créer une nouvelle app, uniquement pour Arauto",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "Trouver le compte WhatsApp et le numéro de test créé par Meta",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Créer la clé qu'Arauto utilise pour envoyer des messages",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "Copier la clé secrète de l'app, pour qu'Arauto sache que les messages viennent de Meta",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "Créer une clé distincte pour le système qui crée vos modèles",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Connecter Meta à Arauto, pour que les messages arrivent",
    ),
    (
        "Send a test message and answer it",
        "Envoyer un message de test et y répondre",
    ),
    (
        "Add a payment method to the account",
        "Ajouter un moyen de paiement au compte",
    ),
    (
        "Publish the app, so real messages arrive",
        "Publier l'app, pour que les vrais messages arrivent",
    ),
    (
        "Choose the name people will see",
        "Choisir le nom que les gens verront",
    ),
    (
        "Check that your company is verified by Meta",
        "Vérifier que votre entreprise est vérifiée par Meta",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "Vérifier que tout est prêt et confirmer le transfert",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "Supprimer le compte WhatsApp sur le téléphone",
    ),
    ("Add the number in Meta", "Ajouter le numéro dans Meta"),
    (
        "Register the number for Arauto",
        "Enregistrer le numéro pour Arauto",
    ),
    (
        "A real message both ways",
        "Un vrai message dans les deux sens",
    ),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "Quelque chose a échoué dans le hub. Consultez le journal du hub, puis réessayez.",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "Cochez d'abord la case. Rien n'a été enregistré.",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto a déjà vérifié cela auprès de Meta : une coche ne remplace pas sa vérification.",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "Vous avez dit que c'est fait. Arauto ne peut pas le vérifier.",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "Le compte de messagerie appartient à ce portefeuille professionnel.",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "Ce compte de messagerie appartient à un autre portefeuille professionnel : vérifiez la mission 1 ou la 3.",
    ),
    ("Found: the app {name}.", "Trouvé : l'app {name}."),
    (
        "Meta accepted the app secret.",
        "Meta a accepté la clé secrète de l'app.",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta a accepté la clé : elle n'expire pas et a les deux autorisations dont Arauto a besoin.",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta a accepté la clé. Elle a aussi l'autorisation business_management, dont Arauto n'a pas besoin : vous pouvez la recréer sans elle.",
    ),
    (
        "Found: the Messaging account {name}.",
        "Trouvé : le compte de messagerie {name}.",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "Trouvé : le numéro se terminant par {digits}, nommé {name}.",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta a vérifié l'adresse d'Arauto.",
    ),
    (
        "The app receives the events of this Messaging account.",
        "L'app reçoit les événements de ce compte de messagerie.",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto a reçu un événement signé de Meta : la clé secrète de l'app et l'adresse fonctionnent.",
    ),
    (
        "The display name is set ({status}).",
        "Le nom affiché est défini ({status}).",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "Le nom affiché est défini et Meta ne l'a pas encore approuvé ({status}). Vous pouvez continuer : Meta l'examinera plus tard.",
    ),
    ("The business is verified.", "L'entreprise est vérifiée."),
    (
        "Paste the {field} first.",
        "Collez d'abord le champ {field}.",
    ),
    (
        "Checked after the step \"{step}\".",
        "Vérifié après l'étape « {step} ».",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta ne montre pas cela à Arauto. Cochez quand c'est fait.",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto n'a pas encore reçu d'événement signé. Dans les paramètres du webhook de Meta, cliquez sur Tester à côté du champ messages.",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "Un ID ne contient que des chiffres. Copiez-le à nouveau depuis l'écran de Meta.",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "Cela ressemble à une clé, pas à un ID. Effacez-le et collez-le uniquement dans le champ {field}.",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "Cela ressemble à un ID, pas à une clé. Collez-le dans le champ {field}.",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "Cela ne ressemble pas à la clé d'accès de Meta. Copiez à nouveau la clé entière.",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "Cela ne ressemble pas à une clé secrète d'app. Copiez-la à nouveau depuis les paramètres de base de l'app.",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "Le même ID se trouve dans deux champs. Chaque champ prend le sien : vérifiez le champ {field}.",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta a refusé ensemble l'ID de l'app et la clé secrète. Copiez à nouveau la clé secrète depuis les paramètres de base de l'app et vérifiez l'ID de l'app.",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta a refusé la clé : elle a été révoquée, a expiré ou n'a pas été copiée en entier. Créez une nouvelle clé pour l'utilisateur système et collez-la à nouveau.",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "Cette clé est temporaire : elle cessera bientôt de fonctionner. Créez la clé de l'utilisateur système avec l'expiration réglée sur Jamais.",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "Cette clé n'est pas celle d'un utilisateur système. Créez la clé dans l'écran de l'utilisateur système.",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "Cette clé a été créée pour une autre app. Recréez-la et choisissez l'app de l'ID de l'app.",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "Cette clé ne peut pas envoyer de messages. Cochez l'autorisation whatsapp_business_messaging et recréez la clé.",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "Cette clé ne peut pas lire le compte. Cochez l'autorisation whatsapp_business_management et recréez la clé.",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta dit qu'il manque une autorisation à la clé pour cela. Vérifiez que l'utilisateur système a l'app et les deux comptes, puis recréez la clé.",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta ne connaît pas cet ID, ou la clé ne peut pas le voir : vérifiez que vous avez copié le champ {field}.",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "L'utilisateur système n'a pas accès au compte WhatsApp : dans les paramètres de l'entreprise, donnez-lui le compte WhatsApp et le compte de messagerie, puis vérifiez à nouveau.",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "Cet ID de numéro de téléphone n'est pas dans ce compte de messagerie. Copiez l'ID du numéro de téléphone depuis le même écran API Setup.",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta n'a pas encore vérifié l'adresse d'Arauto. Vérifiez l'adresse, créez une nouvelle valeur de vérification (elle dure {minutes} minutes), collez-la et cliquez sur Verify and save dans Meta.",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "L'app ne reçoit pas encore les événements de ce compte de messagerie. Cliquez sur Abonner l'app.",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta a refusé le nom affiché. Choisissez un autre nom dans WhatsApp Manager.",
    ),
    (
        "The business is not verified yet ({status}).",
        "L'entreprise n'est pas encore vérifiée ({status}).",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta bloque cela pour le moment, pour une raison de politique. Consultez les alertes du compte dans les paramètres de l'entreprise de Meta.",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta a demandé à Arauto d'attendre. Réessayez dans quelques minutes.",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "Meta a eu un problème pour répondre. Réessayez dans quelques minutes.",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta l'a refusé (code {code}).",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto n'a pas pu joindre Meta. Vérifiez la connexion internet du serveur et réessayez.",
    ),
    ("Meta found the app.", "Meta a trouvé l'app."),
    (
        "Meta found the Messaging account.",
        "Meta a trouvé le compte de messagerie.",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta a trouvé le numéro de téléphone dans le compte de messagerie.",
    ),
    ("The display name is set.", "Le nom affiché est défini."),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "Le nom affiché est défini et Meta ne l'a pas encore approuvé. Vous pouvez continuer : Meta l'examinera plus tard.",
    ),
    (
        "The business is not verified yet.",
        "L'entreprise n'est pas encore vérifiée.",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta l'a refusé. Vérifiez à nouveau dans un instant.",
    ),
    (
        "Checked after an earlier mission.",
        "Vérifié après une mission précédente.",
    ),
    ("Business portfolio ID", "ID du portefeuille professionnel"),
    ("App ID", "ID de l'app"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "ID du compte de messagerie (anciennement ID du compte WhatsApp Business)",
    ),
    ("Phone number ID", "ID du numéro de téléphone"),
    ("The business portfolio", "Le portefeuille professionnel"),
    ("The app", "L'app"),
    ("The app secret", "La clé secrète de l'app"),
    ("The access key of Arauto", "La clé d'accès d'Arauto"),
    ("The Messaging account", "Le compte de messagerie"),
    ("The phone number", "Le numéro de téléphone"),
    (
        "The separate key for templates",
        "La clé distincte pour les modèles",
    ),
    ("The webhook address", "L'adresse du webhook"),
    (
        "The app receives the account's events",
        "L'app reçoit les événements du compte",
    ),
    ("A signed test event", "Un événement de test signé"),
    ("A payment method", "Un moyen de paiement"),
    ("The display name", "Le nom affiché"),
    ("The app in Live mode", "L'app en mode Live"),
    (
        "The business verification",
        "La vérification de l'entreprise",
    ),
    ("Meta access token", "Jeton d'accès Meta"),
    ("App secret", "Clé secrète de l'app"),
    ("ID", "ID"),
    ("an earlier mission", "une mission précédente"),
    ("Where", "Où"),
    (
        "(opens Meta in a new tab)",
        "(ouvre Meta dans un nouvel onglet)",
    ),
    ("What to copy", "Quoi copier"),
    ("This screen looks different?", "Cet écran est différent ?"),
    ("What it is", "Ce que c'est"),
    ("What it looks like", "À quoi ça ressemble"),
    ("Meta's page", "Page de Meta"),
    ("Read it at Meta", "Lire sur Meta"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta modifie ses écrans de temps en temps. La valeur est la même où qu'elle soit : collez-la et Vérifier vous dit si elle est correcte.",
    ),
    ("Screens checked on", "Écrans vérifiés le"),
    ("Meta's page for this step", "Page de Meta pour cette étape"),
    ("on Meta:", "sur Meta :"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label} définie le {set} · acceptée par Meta le {ok}",
    ),
    ("{label} set {set}", "{label} définie le {set}"),
    ("Replace", "Remplacer"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto ne la montre plus jamais, pas même à vous.",
    ),
    ("Save and check", "Enregistrer et vérifier"),
    ("Paste it only here.", "Collez-la uniquement ici."),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "Ne l'envoyez pas par chat ni par e-mail. Arauto la garde scellée et ne la montre plus jamais.",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "Enregistré. Vérifié après la mission 4, avec la clé.",
    ),
    ("Paste them in Arauto", "Collez-les dans Arauto"),
    ("Paste it in Arauto", "Collez-la dans Arauto"),
    ("Check with Meta", "Vérifier avec Meta"),
    ("You need", "Il vous faut"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Un accès administrateur au portefeuille professionnel de votre entreprise sur Meta (Facebook).",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "Un ordinateur : les écrans de Meta y sont plus faciles.",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "Votre propre téléphone, pour le message de test (mission 8).",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "Vous pouvez vous arrêter à n'importe quelle mission. Arauto garde ce que vous avez fait, et vous, ou un autre admin, reprenez à la première mission non faite.",
    ),
    (
        "Only digits, about 15 of them.",
        "Seulement des chiffres, environ 15.",
    ),
    ("Open Business info", "Ouvrir Informations sur l'entreprise"),
    (
        "Sign in with the account that is admin of the company.",
        "Connectez-vous avec le compte qui est admin de l'entreprise.",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "Dans le menu à gauche : {a} → {b}.",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Champ sur Meta"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "Où c'est à l'écran"),
    (
        "Under the company name, at the top of the page.",
        "Sous le nom de l'entreprise, en haut de la page.",
    ),
    ("Looks like", "À quoi ça ressemble"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "Le numéro que Meta donne au compte de votre entreprise. Votre app et vos numéros WhatsApp en dépendent.",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "Seulement des chiffres. Affiché avec les mots « Business portfolio ID ».",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "Créez une nouvelle app même si votre entreprise en a déjà une. Une app envoie ses événements WhatsApp à une seule adresse : pointer vers Arauto l'app d'un autre système couperait ce système.",
    ),
    ("Open Create app", "Ouvrir Créer une app"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a} : choisissez {b}. {c}."),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a} : choisissez le portefeuille de votre entreprise (celui de la mission 1). {b}.",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a} : Meta liste la vérification de l'entreprise et App Review. Vous n'avez pas besoin d'envoyer App Review pour utiliser votre propre numéro. {b}.",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}."),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, premier champ en haut.",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "Le numéro de l'app que vous venez de créer. Arauto parle à Meta au nom de cette app.",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "Seulement des chiffres. Aussi sur la carte de l'app dans My Apps, comme « App ID ».",
    ),
    ("Open the app's API Setup", "Ouvrir API Setup de l'app"),
    (
        "In the app: {a} → {b} → {c}.",
        "Dans l'app : {a} → {b} → {c}.",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Si Meta demande un compte, choisissez le compte de votre entreprise dans {a}.",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "Laissez {a} de côté pour l'instant : cette clé dure un jour. La bonne clé arrive à la mission 4.",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "1re valeur sur Meta"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "(anciennement ID du compte WhatsApp Business)",
    ),
    ("2nd value on Meta", "2e valeur sur Meta"),
    (
        "{a}, under the test number in {b}",
        "{a}, sous le numéro de test dans {b}",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "Les deux ne contiennent que des chiffres. Ce sont des numéros différents : ne les intervertissez pas.",
    ),
    ("Messaging account ID", "ID du compte de messagerie"),
    (
        "Test number's phone number ID",
        "ID du numéro de téléphone de test",
    ),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "Le compte qui contient vos numéros WhatsApp, et le numéro de test que Meta offre à chaque nouvelle app.",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "Deux numéros différents, seulement des chiffres, tous deux sur la page API Setup.",
    ),
    ("Open System users", "Ouvrir Utilisateurs système"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c} : donnez-lui le nom {name}, rôle {d}.",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "Sélectionnez-le → {a} : l'app de la mission 2 avec {b} ; puis les deux comptes, chacun avec {c} : celui sous {d} et celui sous {e}.",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a} : choisissez l'app ; expiration Never ; cochez {send} et {manage}. {a}.",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Valeur sur Meta"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "La clé que Meta montre une seule fois, dans la fenêtre, juste après Generate token.",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "Un long texte de lettres et de chiffres, des centaines de caractères.",
    ),
    ("the key from Generate token", "la clé de Generate token"),
    ("Mission {n}:", "Mission {n} :"),
    ("Check again", "Vérifier à nouveau"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "Une clé permanente d'un « utilisateur système » : un utilisateur de votre entreprise qui est un programme, pas une personne.",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "Un long texte. La clé de la page API Setup est une autre, temporaire.",
    ),
    (
        "Open the app's Basic settings",
        "Ouvrir les paramètres de base de l'app",
    ),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}. Meta demande votre mot de passe Facebook.",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "À côté de App ID, en haut de Basic.",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 lettres et chiffres (0–9, a–f).",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta signe chaque message qu'elle envoie à Arauto avec cette clé. Arauto refuse tout ce qui n'est pas signé avec elle.",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 caractères, masqués jusqu'à ce que vous cliquiez sur Afficher.",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b} : un autre utilisateur système, avec un autre nom.",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "Remettez cette clé à l'équipe de ce système, comme elle le demande. Ne la collez jamais dans Arauto.",
    ),
    ("When it is done", "Quand c'est fait"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto ne peut pas voir cette clé : il garde seulement votre coche.",
    ),
    ("Copy", "Copier"),
    (
        "Open the app's Configuration",
        "Ouvrir la configuration de l'app",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}."),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "Collez les deux valeurs ci-dessous dans {a} et {b}, puis {c}.",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "Dans la liste qui apparaît, abonnez-vous à {field}, puis cliquez sur {a} sur sa ligne.",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "Copier dans Meta"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "Le hub n'a pas encore d'adresse pour Meta. La personne qui a installé Arauto définit ARAUTO_LISTEN_WEBHOOK et ARAUTO_WEBHOOK_URL sur le serveur du hub.",
    ),
    (
        "The verify value works for {left} more, once.",
        "La valeur de vérification est valable encore {left}, une seule fois.",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "Une valeur de vérification a été créée et n'est affichée qu'une fois. Si vous ne l'avez pas collée dans Meta, créez-en une autre.",
    ),
    ("Make a verify value", "Créer une valeur de vérification"),
    (
        "Waiting for Meta to check the address…",
        "En attente de la vérification de l'adresse par Meta…",
    ),
    (
        "The app does not receive the account's events yet.",
        "L'app ne reçoit pas encore les événements du compte.",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "En attente de l'événement de test de Meta (étape 3 ci-dessus).",
    ),
    ("Subscribe the app", "Abonner l'app"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "Le webhook est l'adresse où Meta livre les messages que les gens envoient à votre numéro, et les accusés de livraison de ce qu'Arauto envoie.",
    ),
    (
        "An https address of your hub, and the field messages.",
        "Une adresse https de votre hub, et le champ messages.",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta facture les messages qui démarrent une conversation. Sans moyen de paiement, Meta les refuse.",
    ),
    (
        "Open the accounts in Business settings",
        "Ouvrir les comptes dans les paramètres de l'entreprise",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → le compte de la mission 3.",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "Dans le panneau de droite : {a} → {b}.",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    (
        "I added a payment method",
        "J'ai ajouté un moyen de paiement",
    ),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto ne peut pas le lire sur Meta : il garde seulement votre coche.",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "Le moyen de paiement appartient au compte de messagerie, pas à vos publicités.",
    ),
    (
        "A card or another method, in the account's panel.",
        "Une carte ou un autre moyen, dans le panneau du compte.",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "Tant que l'app est en développement, le test de Meta fonctionne, mais certains vrais messages n'arrivent pas à Arauto. Publier votre propre app ne demande aucun examen de Meta.",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b} : remplissez {c} (la page de confidentialité de votre entreprise) et {d}. {e}.",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "Terminé quand {a} montre l'app avec {b}.",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "L'app est publiée (Mode: Live)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto ne peut pas lire cela sur Meta. Le premier vrai message, dans la dernière mission, le prouve.",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "En développement, une app n'est que pour ses créateurs ; publiée, elle sert de vraies personnes.",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "Sur la carte de l'app dans My Apps : « Mode: Live ».",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "Vous saisissez le nom affiché quand vous ajoutez le numéro de la campagne (mission 16). Choisissez-le dès maintenant, selon les règles de Meta, pour que Meta l'accepte.",
    ),
    ("Open Meta's name rules", "Ouvrir les règles de nom de Meta"),
    (
        "The name must be your company's, or clearly tied to it.",
        "Le nom doit être celui de votre entreprise, ou clairement lié à elle.",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "Plus tard, pour le changer : {a} → {b} → le numéro → {c} → {d} → {e}.",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "J'ai choisi le nom"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto lit le nom et l'examen de Meta après la mission 16.",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "Le nom en haut de la conversation sur le téléphone des gens.",
    ),
    ("Your company's name.", "Le nom de votre entreprise."),
    ("What Meta says", "Ce que dit Meta"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "Non vérifiée, vous pouvez continuer : tant qu'elle n'est pas vérifiée, Meta vous laisse écrire à 250 personnes par jour.",
    ),
    (
        "Open Authorizations and verifications",
        "Ouvrir Authorizations and verifications",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Suivez les étapes de Meta. Meta l'examine ; Arauto lit le résultat.",
    ),
    (
        "I sent it for verification",
        "Je l'ai envoyée pour vérification",
    ),
    (
        "Arauto reads Meta's answer when you check again.",
        "Arauto lit la réponse de Meta quand vous vérifiez à nouveau.",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "La vérification par Meta que votre entreprise existe. Elle augmente le nombre de personnes à qui vous pouvez écrire par jour.",
    ),
    (
        "A status: verified, in review or not verified.",
        "Un statut : vérifiée, en cours d'examen ou non vérifiée.",
    ),
    ("Stages", "Étapes"),
    ("Missions", "Missions"),
    (
        "Mission {n}: {goal} · {state}",
        "Mission {n} : {goal} · {state}",
    ),
    ("done", "faite"),
    ("current", "en cours"),
    ("left", "reste"),
    ("Mission {n} of {all}", "Mission {n} sur {all}"),
    (
        "{done} done · {left} left",
        "{done} faites · {left} restantes",
    ),
    ("Stop here", "S'arrêter ici"),
    ("Start", "Commencer"),
    ("See the list", "Voir la liste"),
    ("Next mission", "Mission suivante"),
    (
        "The next mission opens when this one is done.",
        "La mission suivante s'ouvre quand celle-ci est faite.",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "Connecter WhatsApp (officiel · Meta)",
    ),
    (
        "Close: your progress is kept",
        "Fermer : votre progression est conservée",
    ),
    ("Mission {n}", "Mission {n}"),
    ("not set", "non défini"),
    ("Meta test number", "Numéro de test Meta"),
    ("official · Meta", "officiel · Meta"),
    ("Setting up", "En configuration"),
    ("Continue setup", "Continuer la configuration"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta n'a pas indiqué quand ce jeton d'accès expire : créez un jeton permanent (mission 4).",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "L'app reçoit les événements de ce compte de messagerie. Une autre app les reçoit aussi : vérifiez que l'app d'Arauto lui est propre, créée à la mission 2.",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "L'app ne reçoit pas encore les événements de ce compte de messagerie, et une autre app les reçoit. Vérifiez que l'app d'Arauto lui est propre, créée à la mission 2, puis cliquez sur Abonner l'app.",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "Abonner l'app au compte de messagerie ?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto demande à Meta d'envoyer les événements de ce compte de messagerie à l'app de la mission 2. Cela modifie un réglage chez Meta ; les autres apps ne sont pas touchées.",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "Une autre app reçoit déjà les événements de ce compte de messagerie. Si elle appartient à un autre système, laissez-la : elle continue de les recevoir. Arauto doit utiliser sa propre app, jamais celle-là.",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "Je confirme : abonner l'app de la mission 2 à ce compte de messagerie",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "Cochez la case pour confirmer. Rien n'a été modifié chez Meta.",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "Utilisez uniquement l'app créée pour Arauto à la mission 2. Une app envoie ses événements WhatsApp à une seule adresse : pointer vers Arauto l'app d'un autre système couperait ce système.",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "Votre réponse est arrivée dans Arauto : Meta remet au hub les messages de ce numéro.",
    ),
    (
        "A test message answered",
        "Un message de test auquel on a répondu",
    ),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Le numéro de test de Meta n'écrit qu'aux téléphones de sa liste de test. Ajoutez votre téléphone dans To, sur API Setup, puis renvoyez.",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b} : ajoutez votre propre téléphone. WhatsApp lui envoie un code ; saisissez-le là-bas.",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "Revenez ici."),
    ("Send from Arauto", "Envoyer depuis Arauto"),
    (
        "Your phone (the one on Meta's test list)",
        "Votre téléphone (celui de la liste de test de Meta)",
    ),
    ("Send test message", "Envoyer le message de test"),
    (
        "Meta took the test message from its test number.",
        "Meta a pris le message de test de son numéro de test.",
    ),
    (
        "Now answer it on your phone with any word.",
        "Répondez-y maintenant sur votre téléphone, avec n'importe quel mot.",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "La preuve que tout fonctionne : Arauto envoie, Meta remet, votre réponse revient.",
    ),
    (
        "A short message from Meta's test number.",
        "Un court message du numéro de test de Meta.",
    ),
    ("Approved", "Approuvé"),
    (
        "Approved, but this version cannot send it",
        "Approuvé, mais cette version ne peut pas l'envoyer",
    ),
    ("Meta is reviewing", "Meta l'examine"),
    ("Rejected", "Rejeté"),
    ("Paused", "En pause"),
    ("Disabled", "Désactivé"),
    (
        "Templates Meta has for this account",
        "Modèles que Meta a pour ce compte",
    ),
    ("Category", "Catégorie"),
    (
        "The list was read from Meta {when}.",
        "La liste a été lue chez Meta {when}.",
    ),
    ("Refresh from Meta", "Actualiser depuis Meta"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta a rejeté {name}. Le système de modèles doit le modifier et le renvoyer.",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "Aucun modèle approuvé pour l'instant. La mission suivante s'ouvre quand Meta en approuvera un.",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Un message fixe que Meta approuve à l'avance. Seuls les modèles peuvent démarrer une conversation.",
    ),
    (
        "A name, a language and a state.",
        "Un nom, une langue et un état.",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Clés et secret de l'app acceptés par Meta (missions 4 et 5).",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Webhook connecté et testé (mission 7).",
    ),
    (
        "Test message sent and answered (mission 8).",
        "Message de test envoyé et répondu (mission 8).",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "Moyen de paiement : vous avez dit que c'est fait (mission 9).",
    ),
    (
        "App published: you said it is done (mission 10).",
        "App publiée : vous avez dit que c'est fait (mission 10).",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "Vert : Arauto l'a vu chez Meta. Anneau : vous avez dit que c'est fait. Ambre : un avis, qui ne vous arrête pas.",
    ),
    (
        "Move {alias} to the official API?",
        "Transférer {alias} vers l'API officielle ?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "Le numéro {alias} quitte l'app WhatsApp et WAHA :",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "Vous supprimez son compte WhatsApp sur le téléphone. Son historique sur le téléphone et dans WAHA est perdu.",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA cesse de le servir. Les Hermes qui y ont accès ne doivent pas envoyer jusqu'à la fin.",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "Conservé : l'alias, les accès, la session Hermes de chaque contact. Non conservé : les groupes.",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "Les Hermes qui envoient par ce numéro se sont arrêtés, et personne n'est au milieu d'une conversation",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "Cochez la case pour confirmer. Rien n'a été modifié.",
    ),
    (
        "Type the alias to confirm:",
        "Saisissez l'alias pour confirmer :",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "L'alias saisi n'est pas l'alias de ce numéro. Rien n'a été modifié.",
    ),
    ("Move the number", "Transférer le numéro"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "Choisissez le numéro à transférer. Il quitte l'app WhatsApp et WAHA, et passe chez Meta. Son alias, ses accès et la session Hermes de chaque contact restent.",
    ),
    ("Numbers of WAHA", "Numéros WAHA"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "Aucun numéro WAHA à transférer. Ajoutez-en d'abord un et appairez-le avec Connecter WhatsApp (WAHA).",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Le numéro {alias} quitte l'app WhatsApp et WAHA, et passe chez Meta. Avant cela :",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} n'est pas un numéro WAHA de ce hub.",
    ),
    ("Start the move", "Commencer le transfert"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "Un numéro peut être sur l'app WhatsApp ou sur la plateforme de Meta, pas sur les deux.",
    ),
    (
        "The list above, all green.",
        "La liste ci-dessus, toute en vert.",
    ),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "Sur le téléphone de {alias}. Son historique de conversations sur le téléphone est perdu. Les messages envoyés au numéro jusqu'à la mission 17 attendent chez Meta.",
    ),
    ("On the phone", "Sur le téléphone"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "Ouvrez WhatsApp (ou WhatsApp Business).",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    (
        "Type the number and confirm.",
        "Saisissez le numéro et confirmez.",
    ),
    ("Then", "Ensuite"),
    (
        "I deleted the WhatsApp account",
        "J'ai supprimé le compte WhatsApp",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto ne voit pas le téléphone : il garde seulement votre coche.",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "Meta a besoin de quelques minutes pour libérer le numéro. Patientez :",
    ),
    ("Time left: {left}", "Temps restant : {left}"),
    (
        "The number should be free now.",
        "Le numéro devrait être libre maintenant.",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta refuse un numéro qui est encore sur une app WhatsApp.",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "Les menus propres à WhatsApp, sur le téléphone. Ils peuvent varier selon le téléphone et la version.",
    ),
    ("Send code by SMS", "Envoyer le code par SMS"),
    ("Send code by call", "Envoyer le code par appel"),
    (
        "Code Meta sent to the phone",
        "Code que Meta a envoyé au téléphone",
    ),
    ("Verify", "Vérifier"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "Ouvrez Phone numbers dans WhatsApp Manager",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}."),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "Saisissez le nom affiché de la mission 11, puis le numéro. Meta envoie un code par SMS ou par appel au téléphone : saisissez-le là-bas.",
    ),
    (
        "Open the new number and copy its {a}.",
        "Ouvrez le nouveau numéro et copiez son {a}.",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "Numéro de {alias} trouvé : son code est vérifié.",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta n'a pas encore vérifié le nom affiché ; vous pouvez continuer.",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "Même téléphone que {alias}. Ensuite, Arauto l'enregistre.",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta a refusé le nom affiché (DECLINED). Changez-le (mission 11), puis vérifiez à nouveau.",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Le numéro que Meta montre est différent du numéro de {alias}.",
    ),
    ("This id", "Cet ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "Copiez l'ID du bon numéro, ou ajoutez le bon numéro chez Meta.",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta n'a pas encore vérifié que ce numéro est le vôtre.",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta a envoyé le code au téléphone. Saisissez-le ci-dessous.",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta a refusé le code (code {code}). Vérifiez-le, ou demandez-en un autre.",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "Le numéro de votre téléphone chez Meta. Différent du téléphone lui-même.",
    ),
    (
        "Digits only, about 15.",
        "Seulement des chiffres, environ 15.",
    ),
    ("Registered", "Enregistré"),
    (
        "Registered on Meta's platform.",
        "Enregistré sur la plateforme de Meta.",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} est désormais officiel : même alias et mêmes accès.",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "La session WAHA de {alias} a été arrêtée. Son historique reste dans WAHA.",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "La session WAHA de {alias} a été déconnectée et supprimée.",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA n'a pas répondu. Demandez à la personne qui gère le hub d'arrêter à la main la session WAHA de {alias}.",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "Quand Meta approuvera plus tard le nom affiché, enregistrez de nouveau, avec le même PIN, pour que les gens voient le nom. Gardez le PIN en dehors d'Arauto : Arauto ne le garde pas.",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta a refusé l'enregistrement (code {code}). Rien n'a été transféré.",
    ),
    ("The way back", "Le chemin du retour"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} est toujours sur WAHA, comme avant. Son alias et ses accès sont comme avant.",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "Réinstallez WhatsApp sur le téléphone et vérifiez le numéro.",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "Dans WhatsApps, sur la ligne {alias} : Actions → Appairer de nouveau.",
    ),
    ("Two-step PIN", "PIN à deux étapes"),
    ("PIN (6 digits)", "PIN (6 chiffres)"),
    ("Register the number", "Enregistrer le numéro"),
    (
        "Also delete the WAHA session of this number with its history",
        "Supprimer aussi la session WAHA de ce numéro, avec son historique",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "Si la case n'est pas cochée, WAHA arrête seulement la session et garde son historique.",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "Si le numéro a déjà un PIN à deux étapes, saisissez-le. Sinon, choisissez 6 chiffres : ils deviennent son PIN. Gardez-les en dehors d'Arauto : Meta les demande pour enregistrer de nouveau. Arauto ne les garde pas.",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "Enregistrer active le numéro sur la plateforme de Meta, pour Arauto.",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "C'est Arauto qui le fait ; Meta n'a pas de bouton pour cela.",
    ),
    ("{alias} is official", "{alias} est officiel"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "Votre message est arrivé et la réponse d'Arauto vous est parvenue. Les Hermes qui y ont accès l'utilisent comme avant.",
    ),
    ("1. From your phone", "1. Depuis votre téléphone"),
    (
        "Write any word to {alias} on WhatsApp.",
        "Écrivez n'importe quel mot à {alias} sur WhatsApp.",
    ),
    (
        "Your message arrived, signed by Meta.",
        "Votre message est arrivé, signé par Meta.",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "Rien n'est encore arrivé. Vérifiez que l'app est publiée (mission 10), puis écrivez de nouveau.",
    ),
    ("Waiting for your message…", "En attente de votre message…"),
    ("2. Arauto answers", "2. Arauto répond"),
    ("Send an answer", "Envoyer une réponse"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "Ce n'est pas un téléphone. Saisissez-le avec l'indicatif du pays, seulement des chiffres après le +.",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "Le PIN a 6 chiffres. Rien n'a été envoyé.",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "Le code a 6 chiffres. Rien n'a été envoyé.",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "Ce n'est pas un numéro WAHA de ce hub. Rien n'a été modifié.",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "Cet ID de numéro de téléphone appartient déjà à un autre numéro du hub. Rien n'a été modifié.",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "La conversation de ce message n'est plus dans le hub. Rien n'a été envoyé.",
    ),
    ("Restricted number", "Numéro restreint"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta a restreint un numéro officiel ou son compte : il ne peut pas envoyer tant que Meta ne lève pas la restriction. Consultez les alertes du compte dans Business settings de Meta.",
    ),
    ("Meta keys", "Clés Meta"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta a refusé les clés du moteur officiel. Remplacez-les dans le guide de configuration du moteur officiel, missions 4 et 5.",
    ),
    ("Payment", "Paiement"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta a refusé un envoi à cause d'un problème de paiement du compte. Vérifiez le moyen de paiement dans le guide de configuration du moteur officiel, mission 9.",
    ),
    ("Not registered", "Non enregistré"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta indique qu'un numéro officiel n'est pas enregistré sur la Cloud API. Enregistrez-le de nouveau : Arauto demande le PIN une fois de plus.",
    ),
    ("Restricted", "Restreint"),
    ("Keys refused", "Clés refusées"),
    ("Payment problem", "Problème de paiement"),
    ("Quality high", "Qualité élevée"),
    ("Quality medium", "Qualité moyenne"),
    ("Quality low", "Qualité faible"),
    ("Quality not rated", "Qualité non évaluée"),
    (
        "limit 250 people a day, shared",
        "limite de 250 personnes par jour, partagée",
    ),
    (
        "limit 2,000 people a day, shared",
        "limite de 2 000 personnes par jour, partagée",
    ),
    (
        "limit 10,000 people a day, shared",
        "limite de 10 000 personnes par jour, partagée",
    ),
    (
        "limit 100,000 people a day, shared",
        "limite de 100 000 personnes par jour, partagée",
    ),
    (
        "no limit on people a day",
        "aucune limite de personnes par jour",
    ),
    ("name approved", "nom approuvé"),
    ("name declined", "nom refusé"),
    ("name in review", "nom en cours d'examen"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "Mêmes alias et accès ; le numéro quitte l'app du téléphone et WAHA. Ouvre le guide officiel à sa dernière étape.",
    ),
    ("Move to the official API", "Passer à l'API officielle"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp a restreint {alias} : il ne peut pas envoyer pour l'instant.",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta a refusé les clés de {alias}. Remplacez-les.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta a refusé un envoi de {alias} à cause d'un problème de paiement du compte. Vérifiez le moyen de paiement (mission 9).",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} n'est pas enregistré sur la Cloud API. Enregistrez-le de nouveau : Arauto demande le PIN une fois de plus.",
    ),
    ("High", "Élevée"),
    ("Medium", "Moyenne"),
    ("Low", "Faible"),
    ("Unknown", "Inconnue"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "250 personnes par jour, partagées par tous les numéros de ce portefeuille professionnel",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "2 000 personnes par jour, partagées par tous les numéros de ce portefeuille professionnel",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "10 000 personnes par jour, partagées par tous les numéros de ce portefeuille professionnel",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "100 000 personnes par jour, partagées par tous les numéros de ce portefeuille professionnel",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "Aucune limite de personnes par jour, partagée par tous les numéros de ce portefeuille professionnel",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta a refusé les clés de ce numéro. Utilisez Remplacer les clés ci-dessous.",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta indique que ce numéro n'est pas enregistré sur la Cloud API. Utilisez Enregistrer de nouveau ci-dessous.",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta a refusé un envoi à cause d'un problème de paiement du compte. Vérifiez le moyen de paiement (mission 9 du guide de configuration).",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp a restreint ce numéro : il ne peut pas envoyer pour l'instant. Consultez les alertes du compte dans Business settings de Meta.",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta a refusé l'enregistrement (code {code}). Le numéro reste comme avant.",
    ),
    (
        "Registered again. The number answers as before.",
        "Enregistré de nouveau. Le numéro répond comme avant.",
    ),
    (
        "The templates were read from Meta.",
        "Les modèles ont été lus chez Meta.",
    ),
    ("Quality", "Qualité"),
    ("Messaging limit", "Limite de messages"),
    ("Not read from Meta yet", "Pas encore lu chez Meta"),
    ("Display name", "Nom affiché"),
    ("Declined", "Refusé"),
    ("In review", "En cours d'examen"),
    ("Templates", "Modèles"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "Aucun modèle pour l'instant. Appuyez sur Actualiser depuis Meta pour lire la liste.",
    ),
    ("Header", "En-tête"),
    ("Values", "Valeurs"),
    ("text", "texte"),
    ("image", "image"),
    ("not supported", "non pris en charge"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "Les modèles sont créés dans les outils de Meta. Seuls les modèles approuvés peuvent être envoyés.",
    ),
    ("Replace keys", "Remplacer les clés"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "Ouvre la mission 4 avec un champ vide. La mission 5 fait de même pour le secret de l'app.",
    ),
    ("Setup guide", "Guide de configuration"),
    ("Register again", "Enregistrer de nouveau"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "Meta le demande après l'approbation d'un nouveau nom affiché : saisissez de nouveau le PIN, le même qu'avant. Arauto ne le garde pas.",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "Ces conversations de commande WhatsApp se terminent avec le transfert, et Arauto cesse de les protéger :",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes} : son propre WhatsApp fonctionne sur ce numéro. Son enregistrement de qui lui donne des ordres est supprimé ; il reçoit ensuite des ordres d'un autre Hermes par notes.",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes} : ce numéro lui donne des ordres sur WhatsApp. Ce numéro sort de son enregistrement.",
    ),
    ("Template", "Modèle"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "La qualité que Meta attribue à {alias} est tombée à faible. Meta peut le restreindre : envoyez moins de messages que les gens ne s'attendent pas à recevoir.",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "La qualité que Meta attribue à un numéro officiel est tombée à faible. Meta peut le restreindre : envoyez moins de messages que les gens ne s'attendent pas à recevoir.",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "La qualité que Meta attribue à {alias} est tombée à moyenne. Envoyez moins de messages que les gens ne s'attendent pas à recevoir.",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "La qualité que Meta attribue à un numéro officiel est tombée à moyenne. Envoyez moins de messages que les gens ne s'attendent pas à recevoir.",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta a mis en pause le modèle {template} : il ne peut pas être envoyé tant que Meta ne lève pas la pause. Voyez-le dans les Actions d'un numéro officiel.",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta a désactivé le modèle {template} : il ne peut plus être envoyé. Voyez-le dans les Actions d'un numéro officiel.",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta a mis en pause ou désactivé un modèle des numéros officiels. Voyez-le dans les Actions d'un numéro officiel.",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Le numéro {alias} ({phone}) quitte l'app WhatsApp et WAHA, et passe chez Meta. Avant cela :",
    ),
    ("Keys", "Clés"),
    (
        "Set {set} · Meta accepted them {ok}",
        "Définies {set} · acceptées par Meta {ok}",
    ),
    ("Set {set}", "Définies {set}"),
    ("Not set", "Non définies"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta a refusé les clés de {alias}. Remplacez-les dans ses Actions, Remplacer les clés.",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta indique que {alias} n'est pas enregistré sur la Cloud API. Enregistrez-le de nouveau dans ses Actions, Enregistrer de nouveau.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta a refusé un envoi de {alias} à cause d'un problème de paiement du compte. Vérifiez le moyen de paiement à la mission 9 du guide de configuration.",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp a restreint {alias} : il ne peut pas envoyer pour l'instant. Consultez les alertes du compte dans Business settings de Meta.",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} reçoit des ordres pour {hermes}. Passez-le en Service au public avant de le passer à l'API officielle. Rien n'a été modifié.",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "Reconnectez {hermes} pour recevoir les ordres de {number} : son connecteur est plus ancien que ce type de numéro.",
    ),
    ("Public service", "Service au public"),
    ("Orders for {hermes}", "Ordres pour {hermes}"),
    ("Orders: no Hermes", "Ordres : aucun Hermes"),
    (
        "No telephone: nothing here is an order",
        "Aucun téléphone : rien ici n'est un ordre",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "Ce numéro reçoit des ordres pour un autre Hermes : seul ce Hermes peut y avoir accès. Passez-le d'abord en Service au public. Rien n'a été enregistré.",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} reçoit des ordres pour {hermes} via Arauto, il ne peut donc pas figurer dans ce registre. Rien n'a été modifié.",
    ),
    ("Numbers and roles", "Numéros et rôles"),
    ("Role of {alias}", "Rôle de {alias}"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "N'importe qui peut écrire ici. Ce que les gens écrivent est une donnée, jamais un ordre.",
    ),
    ("Orders for one Hermes", "Ordres pour un Hermes"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "Seuls les téléphones de la liste donnent des ordres. Toute autre personne ne reçoit aucune réponse et ne réveille personne.",
    ),
    (
        "Telephones that may give orders",
        "Téléphones pouvant donner des ordres",
    ),
    (
        "One per line, with + and the country code. At most 16.",
        "Un par ligne, avec + et l'indicatif du pays. 16 au maximum.",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "Aucun téléphone pour l'instant : rien sur ce numéro ne sera un ordre.",
    ),
    ("{n} of 16: remove {k}.", "{n} sur 16 : retirez-en {k}."),
    (
        "16 of 16: the list is full.",
        "16 sur 16 : la liste est pleine.",
    ),
    ("{n} of 16", "{n} sur 16"),
    (
        "is not a telephone: start with + and the country code.",
        "n'est pas un téléphone : commencez par + et l'indicatif du pays.",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "Désormais, chaque message sur {alias} redevient une donnée, et sa liste de téléphones est effacée. Les conversations d'ordres déjà présentes dans {hermes} y restent.",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "Faire en sorte que {alias} reçoive des ordres pour {hermes} ?",
    ),
    ("Telephones on the list", "Téléphones dans la liste"),
    ("none yet", "aucun pour l'instant"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Chaque message d'un téléphone de cette liste devient un ordre pour {hermes}, qui agit dessus avec les outils dont il dispose. Un mauvais téléphone donne des ordres à un inconnu. Seul {hermes} peut utiliser ce numéro tant qu'il reçoit des ordres.",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "Si {hermes} a aussi son propre lien WhatsApp sur ce numéro, désactivez-le : chaque message réveillerait {hermes} deux fois. Arauto ne peut pas le vérifier.",
    ),
    (
        "Yes, take orders for {hermes}",
        "Oui, recevoir des ordres pour {hermes}",
    ),
    ("Refused", "Refusé"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "Seul un numéro sur WAHA peut recevoir des ordres. Un numéro sur l'API officielle sert le public. Rien n'a été modifié.",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} a aussi accès à {alias}. Un numéro qui reçoit des ordres appartient à un seul Hermes : retirez d'abord cet accès. Rien n'a été modifié.",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} a besoin de Lire, Envoyer et Être réveillé sur {alias} pour y recevoir des ordres. Manque : {verbs}. Rien n'a été modifié.",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} figure dans le registre des ordres WhatsApp de {hermes} (action Ordres). Un numéro de ce registre ne peut pas recevoir d'ordres via Arauto : retirez-le d'abord de là. Rien n'a été modifié.",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "Choisissez le Hermes qui reçoit les ordres. Rien n'a été modifié.",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "Enregistré. {alias} reçoit des ordres pour {hermes}. Téléphones dans la liste : {n}.",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "Enregistré. {alias} sert le public : chaque message redevient une donnée, et sa liste est effacée.",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} reçoit des ordres, mais n'a plus de Hermes. Passez-le en Service au public avant de le passer à l'API officielle. Rien n'a été modifié.",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} reçoit des ordres, mais n'a plus de Hermes, il ne peut donc pas figurer dans ce registre. Rien n'a été modifié.",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Tout message d'un téléphone de cette liste devient un ordre pour {hermes}, qui agit dessus avec les outils dont il dispose. Toutes les autres personnes qui écrivent à ce numéro sont servies par le même Hermes, comme le public. Un mauvais téléphone donne des ordres à un inconnu. Seul {hermes} peut utiliser ce numéro tant qu'il reçoit des ordres.",
    ),
    (
        "Public service and orders for {hermes}",
        "Service au public et ordres pour {hermes}",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "Les téléphones de la liste donnent des ordres, chacun dans sa propre conversation. Tous les autres sont servis comme le public, de même qu'une personne de la liste dont WhatsApp ne communique pas le téléphone.",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "Remplie avec les téléphones qui donnent des ordres à {hermes} dans l'onglet Agents IA. Vérifiez-les : à partir de maintenant, cette liste est distincte.",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto ne réveille pas {hermes} dans ces conversations : son propre canal y répond. L'exception est un message dont le téléphone n'est pas connu : il réveille quand même {hermes}, comme donnée.",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "Service au public pour tout le monde, ordres pour un Hermes depuis des téléphones de la liste, ou les deux.",
    ),
    (
        "Public service and orders for one Hermes",
        "Service au public et ordres pour un Hermes",
    ),
    (
        "Public service and orders: no Hermes",
        "Service au public et ordres : aucun Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "Faire en sorte que {alias} serve le public et reçoive des ordres pour {hermes} ?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "Oui, servir le public et recevoir des ordres pour {hermes}",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "Enregistré. {alias} sert le public et reçoit des ordres pour {hermes}. Téléphones dans la liste : {n}.",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "À partir de maintenant, sur {alias}, seuls les téléphones de la liste reçoivent une réponse. Toute autre personne n'a pas de réponse et ne réveille personne.",
    ),
    (
        "Show steps in the order chats",
        "Afficher les étapes dans les conversations d'ordres",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "Pendant que {hermes} travaille sur un ordre, la personne qui l'a donné voit dans cette conversation le nom de chaque outil qu'il démarre. Une étape peut manquer. Le public ne les voit jamais.",
    ),
    ("Shows steps", "Affiche les étapes"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "Seul un numéro qui reçoit des ordres peut afficher les étapes. Rien n'a été modifié.",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "Reconnectez {hermes} pour afficher les étapes sur {number} : son connecteur est plus ancien que cette option.",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "{alias} a été modifié après l'ouverture de cette fenêtre. Rien n'a été enregistré. La fenêtre affiche maintenant ce qui est enregistré : refaites votre modification.",
    ),
    ("stage|Number", "Numéro"),
    ("Have a template approved", "Faire approuver un modèle"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "Ce portefeuille professionnel est déjà le compte {account}. Utilisez le compte {account}, ou un autre portefeuille. Rien n'a été enregistré.",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "Cette app appartient déjà au compte {account}. Créez une nouvelle app pour ce compte (mission 2) : une app envoie ses événements WhatsApp à une seule adresse. Rien n'a été enregistré.",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "Ce compte de messagerie appartient déjà au compte {account}. Rien n'a été enregistré.",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "Ce numéro de test appartient déjà au compte {account}. Rien n'a été enregistré.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "Lettres minuscules, chiffres, trait d'union et tiret bas, jusqu'à 32, en commençant par une lettre ou un chiffre.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "Utilisez uniquement des lettres minuscules, des chiffres, le trait d'union et le tiret bas. Rien n'a été enregistré.",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto vous guide dans Meta en courtes missions : 13 pour configurer le compte, puis 4 ou 5 pour ajouter un numéro. Chacune ouvre l'écran exact de Meta, vous dit quoi copier et où le coller, et le vérifie aussitôt.",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "Seulement pour la dernière étape : un téléphone pour le nouveau numéro, ou le téléphone du numéro que vous allez transférer.",
    ),
    ("Name this account", "Donnez un nom à ce compte"),
    ("Account name", "Nom du compte"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "Le nom {name} est déjà utilisé par un autre compte. Rien n'a été enregistré.",
    ),
    (
        "Saved. This account is called {name}.",
        "Enregistré. Ce compte s'appelle {name}.",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a} : saisissez un nom (par exemple « Arauto {account} ») et votre e-mail. {b}.",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "Cette clé n'est pas pour Arauto. Arauto ne fait qu'envoyer les modèles ; un autre de vos systèmes peut les créer, et il a besoin de sa propre clé. Arauto n'a pas de champ pour elle. Si aucun autre système ne crée de modèles pour ce compte, cochez la case et continuez.",
    ),
    ("{a}: only {manage}.", "{a} : seulement {manage}."),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "Je l'ai créée et remise à l'équipe du système de modèles, ou aucun autre système ne crée de modèles",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "Créez le modèle dans WhatsApp Manager. Meta l'examine. Arauto ne fait que lire la liste chez Meta et envoyer les modèles approuvés.",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "Aucun modèle pour l'instant. Quand vous le créerez dans WhatsApp Manager, il apparaîtra ici.",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "Nom affiché : Meta ne l'a pas encore vérifié ; vous pouvez continuer (mission 11).",
    ),
    (
        "Template approved (mission 13).",
        "Modèle approuvé (mission 13).",
    ),
    (
        "Choose how to add the number",
        "Choisissez comment ajouter le numéro",
    ),
    (
        "Ready, and name the number",
        "Prêt, et donnez un nom au numéro",
    ),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 missions pour configurer le compte, puis 4 ou 5 pour ajouter un numéro",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "{done} faites sur {all} · choisissez comment ajouter le numéro",
    ),
    ("{done} done · 1 left", "{done} faites · 1 restante"),
    (
        "The next mission opens when the name is saved.",
        "La mission suivante s'ouvre quand le nom est enregistré.",
    ),
    (
        "Choose one to go on.",
        "Choisissez une option pour continuer.",
    ),
    ("Official account · {name}", "Compte officiel · {name}"),
    ("Official account", "Compte officiel"),
    ("Meta account", "Compte Meta"),
    (
        "The 17 missions and what Meta says now.",
        "Les 17 missions et ce que Meta dit maintenant.",
    ),
    ("A new number", "Un nouveau numéro"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "Un numéro de téléphone qui n'est sur WhatsApp sur aucun téléphone, ou que vous pouvez en retirer.",
    ),
    (
        "Move a number from WAHA",
        "Transférer un numéro depuis WAHA",
    ),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "Le numéro quitte WAHA et l'app WhatsApp du téléphone ; ses anciennes conversations restent derrière.",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "Le compte {name} est prêt. Ajoutez maintenant le numéro auquel les gens écriront.",
    ),
    (
        "How do you add the number?",
        "Comment voulez-vous ajouter le numéro ?",
    ),
    (
        "Next: 5 missions to move the number.",
        "Ensuite : 5 missions pour transférer le numéro.",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "Le compte {name} est prêt pour un numéro. Avant cela :",
    ),
    ("Name the number", "Donnez un nom au numéro"),
    ("Alias of the new number", "Alias du nouveau numéro"),
    (
        "Saved. The number will be called {alias}.",
        "Enregistré. Le numéro s'appellera {alias}.",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto utilise le code une seule fois et ne le conserve nulle part.",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "Numéro de {alias} trouvé : {phone}.",
    ),
    ("Found the number of {alias}.", "Numéro de {alias} trouvé."),
    (
        "Next, Arauto registers it.",
        "Ensuite, Arauto l'enregistre.",
    ),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta a refusé l'enregistrement (code {code}). Vérifiez les 6 chiffres et enregistrez à nouveau. Rien n'a été enregistré.",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} est sur le compte {account} : il utilise ses clés et ses modèles.",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "Quand Meta approuvera le nom affiché plus tard, Arauto vous le dit dans les alertes : enregistrez à nouveau, avec le même PIN, pour que les gens voient le nom.",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "Votre message est arrivé et la réponse d'Arauto vous est parvenue. Le numéro est dans la liste comme officiel · Meta · {account}, Connecté, sans Hermes ayant accès pour l'instant.",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "Écrivez un mot quelconque à {alias} ({phone}) sur WhatsApp.",
    ),
    ("Ready", "Prête"),
    ("Removed the account {name}.", "Compte {name} supprimé."),
    ("1 number", "1 numéro"),
    ("{n} numbers", "{n} numéros"),
    ("Official accounts", "Comptes officiels"),
    ("Account", "Compte"),
    ("Add a number", "Ajouter un numéro"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "Chaque compte a son propre portefeuille professionnel, son app, ses clés et son adresse de webhook. Un numéro utilise seulement les clés de son compte.",
    ),
    (
        "Set up another Meta account",
        "Configurer un autre compte Meta",
    ),
    ("{n} of {all}", "{n} sur {all}"),
    ("Official account · Meta", "Compte officiel · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "Ouvre la mission 4 de ce compte avec le champ vide.",
    ),
    (
        "The missions of this account and what Meta says now.",
        "Les missions de ce compte et ce que Meta dit maintenant.",
    ),
    ("Remove account", "Supprimer le compte"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "Supprimez d'abord ses numéros : {name} a 1 numéro.",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "Supprimez d'abord ses numéros : {name} a {n} numéros.",
    ),
    (
        "Asks you to type the account name.",
        "Vous demande de saisir le nom du compte.",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "Un numéro qui a été supprimé mentionne encore ce compte, donc il ne peut pas être supprimé. Rien n'a été modifié.",
    ),
    ("Remove the account {name}?", "Supprimer le compte {name} ?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "Ses clés et la clé secrète de l'app sont effacées d'Arauto. Meta conserve le portefeuille, l'app et le compte de messagerie : supprimez-les là-bas si vous le souhaitez.",
    ),
    (
        "Type the account name to confirm",
        "Saisissez le nom du compte pour confirmer",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "Le nom saisi n'est pas le nom de ce compte. Rien n'a été modifié.",
    ),
    ("official · Meta · {account}", "officiel · Meta · {account}"),
    ("1 ready", "1 prête"),
    ("{n} ready", "{n} prêtes"),
    ("1 setting up", "1 en configuration"),
    ("{n} setting up", "{n} en configuration"),
    ("1 with keys refused", "1 avec clés refusées"),
    ("{n} with keys refused", "{n} avec clés refusées"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta a refusé les clés du compte {account} (mission 4).",
    ),
    ("AI agents", "Agents IA"),
    ("Your [AI agents]", "Vos [agents IA]"),
    ("Connect an agent", "Connecter un agent"),
    ("Agent", "Agent"),
    ("Connection", "Connexion"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "Aucun agent pour l'instant. Connectez le premier avec le bouton \"Connecter un agent\".",
    ),
    ("OAuth sign-in · {platform}", "Connexion OAuth · {platform}"),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "Les \"Numéros\" sont ceux que l'agent atteint. Pour un Hermes ou un OpenClaw, la connexion est le connecteur que son appareil a déclaré : elle n'est pas vérifiée. Un agent d'une autre plateforme n'a pas de connecteur : il se connecte par OAuth, avec votre approbation.",
    ),
    ("Continue sign-in", "Continuer la connexion"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "Le connecteur confirme cette approbation quand il s'exécute. Si le {who} a dit que son programme a été remplacé ou qu'une clé a été créée, sa gateway doit redémarrer une fois. Émettre une autre invitation annule cette approbation.",
    ),
    (
        "You give the {who} a name here.",
        "Ici, vous donnez un nom au {who}.",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "Le hub tire une invitation et écrit un message avec elle, que vous envoyez à cet OpenClaw dans une conversation où vous lui donnez des ordres, et nulle part ailleurs.",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "Le {who} télécharge le connecteur depuis ce hub et répond avec un code de vérification à 6 chiffres.",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "Vous saisissez le code ici et approuvez. C'est fait : le {who} apparaît comme connecté dès que son connecteur le confirme.",
    ),
    (
        "What name will this {who} have in the panel?",
        "Quel nom ce {who} portera-t-il dans le panneau ?",
    ),
    ("Name of the {who}", "Nom du {who}"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "Le {who} lit l'échéance en UTC : {utc}.",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "Le message demande au {who} de télécharger le connecteur depuis ce hub, et le dossier des téléchargements est vide. Rien n'a été émis. Émettez l'invitation de {name} avec la commande {command}, sur le serveur du hub.",
    ),
    ("Waiting for the {who} {name}", "En attente du {who} {name}"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "Chaque étape s'allume quand le hub l'observe réellement. Si le {who} demande une approbation pour exécuter la commande, c'est vous qui approuvez, dans le canal de commande.",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "Le message de cette invitation ne peut plus être affiché. S'il n'est pas arrivé au {who}, émettez une autre invitation : celle-ci cessera alors de fonctionner.",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "Le {who} attend peut-être votre approbation pour exécuter la commande, dans le canal de commande.",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "Le {who} n'atteint peut-être pas ce hub : vérifiez que sa machine atteint l'adresse du hub.",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "Le message est peut-être parti dans un autre chat : il ne fonctionne que dans le canal de commande de ce {who}.",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "machine « {host} » · système « {os} » · {who} « {version} » (non vérifié)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "Si le {who} était éteint et qu'il y a eu une utilisation, quelqu'un a utilisé une copie.",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "Saisissez le code que le {who} a répondu dans le canal de commande. Le panneau n'affiche jamais ce code.",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "L'invitation a expiré, a été annulée, ou la demande a déjà été traitée. Si le {who} n'a répondu aucun code, n'approuvez pas ; s'il a répondu AR-102, un autre appareil a utilisé l'invitation. Pour connecter, émettez une autre invitation.",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "Après l'avoir copié, collez-le dans le canal de commande du {who} {name}. Nulle part ailleurs.",
    ),
    (
        "Let's connect your first {who}",
        "Connectons votre premier {who}",
    ),
    ("Connect {who}", "Connecter un {who}"),
    ("Waiting for sign-in", "En attente de connexion"),
    ("Sign-in revoked", "Connexion révoquée"),
    ("Sign-in closed", "Connexion fermée"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "{name} n'a aucun abonnement aux nouvelles notes : une note pour lui attend qu'il appelle le hub. Sur {platform}, demandez à {name} de s'abonner.",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "Le titre compte de 1 à 60 caractères, sur une ligne.",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "La spécialité compte de 1 à 120 caractères, sur une ligne.",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} est déjà le nom d'un agent. Choisissez-en un autre.",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "Tourne sur votre serveur. Une invitation dans son canal de commande et un code que vous saisissez ici.",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "Tourne sur votre serveur, à côté de la passerelle OpenClaw. Le même connecteur : une invitation et un code que vous saisissez ici.",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "Tourne sur ChatGPT. Vous y ajoutez l'adresse de ce hub et vous approuvez la connexion ici. Une fois abonné, une nouvelle note le réveille.",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Tourne dans le cloud de xAI. Vous ajoutez l'adresse de ce hub au bot et vous approuvez la connexion ici. Il lit ses notes quand il appelle le hub : rien ne le réveille pour l'instant.",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Tourne dans le cloud d'Anthropic. Vous ajoutez l'adresse de ce hub dans Claude comme connecteur et vous approuvez la connexion ici. Il lit ses notes quand il appelle le hub : rien ne le réveille pour l'instant.",
    ),
    ("Sign-in", "Connexion"),
    ("Which kind of agent?", "Quel type d'agent ?"),
    (
        "On your server · with the connector",
        "Sur votre serveur · avec le connecteur",
    ),
    (
        "On another platform · with OAuth sign-in",
        "Sur une autre plateforme · avec connexion OAuth",
    ),
    ("Not available yet", "Pas encore disponible"),
    (
        "You give the agent a name, a title and a specialty here.",
        "Vous donnez ici à l'agent un nom, un titre et une spécialité.",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "Sur {platform}, vous ajoutez l'adresse de ce hub et démarrez la connexion.",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} ouvre une page de ce hub : vous y choisissez cet agent et approuvez, avec votre passkey.",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "Terminé : l'agent apparaît comme connecté. Il n'a pas de numéros WhatsApp dans cette version.",
    ),
    ("Name of the agent", "Nom de l'agent"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "Lettres minuscules, chiffres, trait d'union et tiret bas, jusqu'à 32 caractères, en commençant par une lettre ou un chiffre. Il ne change plus ensuite.",
    ),
    ("Title", "Titre"),
    ("Specialty", "Spécialité"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "Le titre et la spécialité apparaissent aux autres agents dans l'annuaire.",
    ),
    ("Create the line", "Créer la ligne"),
    ("Open the org chart", "Ouvrir l'organigramme"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "La connexion de {name} se ferme 30 minutes après son ouverture. Continuez depuis sa ligne.",
    ),
    ("{name} is connected.", "{name} est connecté."),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "Sur {platform}, demandez à {name} de s'abonner aux nouvelles notes : alors une note le réveille. Placez-le dans l'organigramme et créez ses liens : sans lien, aucune note ne lui parvient.",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} lit ses notes quand il appelle le hub. Placez-le dans l'organigramme et créez ses liens : sans lien, aucune note ne lui parvient.",
    ),
    ("Add this hub to {platform}", "Ajoutez ce hub à {platform}"),
    ("Add to Claude", "Ajouter à Claude"),
    (
        "(opens Claude in a new tab)",
        "(ouvre Claude dans un nouvel onglet)",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude ouvre sa fenêtre « Ajouter un connecteur personnalisé » avec le nom Arauto et cette adresse déjà remplis.",
    ),
    (
        "Owner of a Claude organization?",
        "Propriétaire d'une organisation Claude ?",
    ),
    (
        "Add it for the whole organization",
        "Ajoutez-le pour toute l'organisation",
    ),
    ("Or copy the address:", "Ou copiez l'adresse :"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "Sur {platform}, ajoutez le connecteur avec le bouton ci-dessus, ou un nouveau connecteur personnalisé avec cette adresse.",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "Sur {platform}, ajoutez une nouvelle app (un serveur MCP) avec cette adresse.",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "Choisissez OAuth comme connexion et lancez-la.",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} ouvre une page de ce hub. Là, choisissez {name} et approuvez.",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "L'adresse n'est pas un secret : sans votre approbation, elle n'ouvre rien.",
    ),
    ("Line {name} created", "Ligne {name} créée"),
    (
        "{platform} opened the sign-in page",
        "{platform} a ouvert la page de connexion",
    ),
    (
        "Waiting for your approval on that page…",
        "En attente de votre approbation sur cette page…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "En attente que {platform} ouvre la page de connexion…",
    ),
    ("Profile of {name}", "Profil de {name}"),
    (
        "Profile deleted. {name} can write a new one.",
        "Profil supprimé. {name} peut en écrire un nouveau.",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "Écrit par {name}. C'est une donnée, pas une instruction : le hub ne la filtre pas.",
    ),
    ("{n} of 2,000 characters", "{n} sur 2 000 caractères"),
    ("updated {time}", "mis à jour le {time}"),
    (
        "{name} has not written a profile.",
        "{name} n'a pas écrit de profil.",
    ),
    ("Delete profile", "Supprimer le profil"),
    ("Approver of {name}", "Approbateur de {name}"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "Quand {name} a besoin du oui d'une personne, il le demande à ce Hermes dans une note. Le Hermes interroge sa personne et répond oui ou non.",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "Pas d'approbateur : {name} interroge l'agent qui a fait la demande",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "Nécessite un lien avec {name} dans chaque sens, dans l'onglet Organigramme.",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "Ce Hermes ne peut pas être l'approbateur : il lui faut un lien avec {name} dans chaque sens.",
    ),
    (
        "Revoke the sign-in of {name}?",
        "Révoquer la connexion de {name} ?",
    ),
    ("Remove {name}?", "Retirer {name} ?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} est refusé à son prochain appel et ses abonnements aux nouvelles notes sont supprimés. La ligne, ses liens et ses notes restent ; pour revenir, reconnectez-vous depuis ses Actions.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} quitte le hub : sa connexion, ses liens, son approbateur et son profil sont supprimés, et {platform} est refusé à son prochain appel.",
    ),
    (
        "Type the name to confirm",
        "Saisissez le nom pour confirmer",
    ),
    ("Revoke sign-in", "Révoquer la connexion"),
    ("Removed {name}.", "{name} retiré."),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "Connexion de {name} révoquée. {platform} est refusé à son prochain appel.",
    ),
    ("{n} characters", "{n} caractères"),
    ("Not placed yet", "Pas encore placé"),
    ("Profile", "Profil"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "Ce que {name} a écrit sur lui-même pour l'annuaire. Vous pouvez le lire et le supprimer.",
    ),
    ("Approver", "Approbateur"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "Le Hermes qui interroge une personne quand {name} a besoin d'un oui.",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "Ouvre l'onglet Organigramme, inchangé : sa place et ses liens se définissent là.",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "Affiche de nouveau l'adresse de ce hub et attend la connexion de {platform}.",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} est refusé à son prochain appel et ses abonnements sont supprimés. Demande le nom.",
    ),
    ("Sign in again", "Se reconnecter"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "Retire {name} du hub, avec ses liens. Demande le nom.",
    ),
    ("signed in on {time}", "connecté le {time}"),
    ("Approve a sign-in", "Approuver une connexion"),
    ("Asked by", "Demandé par"),
    ("Returns to", "Retourne vers"),
    ("Asked at", "Demandé à"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} demande à se connecter comme agent",
    ),
    ("Which agent is it?", "Quel agent est-ce ?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · en attente de connexion depuis {time}",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "Approuvez seulement si vous venez de lancer cette connexion sur {platform}. {platform} lira et enverra des notes comme {name}, dans les liens de l'agent.",
    ),
    ("Refuse", "Refuser"),
    (
        "Sign in to the panel first",
        "Connectez-vous d'abord au panneau",
    ),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "Seul un admin avec une passkey approuve une connexion. Connectez-vous, et cette page revient.",
    ),
    (
        "No agent is waiting for a sign-in",
        "Aucun agent n'attend de connexion",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "La connexion de {name} s'est fermée : elle reste ouverte 30 minutes. Dans l'onglet Agents IA, sur sa ligne, \"Actions\", puis \"Se reconnecter\". Relancez ensuite la connexion sur {platform}. Pour un autre agent, créez d'abord sa ligne.",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "Créez d'abord la ligne : dans l'onglet Agents IA, \"Connecter un agent\", puis {kind}. Relancez ensuite la connexion sur {platform}.",
    ),
    ("Open the panel", "Ouvrir le panneau"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "Approuvé : {name} est connecté. {platform} continue seul ; vous pouvez fermer cette page.",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "Refusé. Rien n'a été approuvé ; {platform} reçoit un refus. Vous pouvez fermer cette page.",
    ),
    ("Unknown platform", "Plateforme inconnue"),
    ("the platform", "la plateforme"),
    ("the chosen agent", "l'agent choisi"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "Cette demande de connexion n'est plus valide. Relancez la connexion sur la plateforme.",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "Cet agent n'attend plus de connexion.",
    ),
    ("Set up note alerts", "Configurer les alertes de notes"),
    ("Note alerts: off", "Alertes de notes : désactivées"),
    ("Notes go to: {agent}", "Les notes vont à : {agent}"),
    ("Note alerts", "Alertes de notes"),
    ("Choose again", "Choisir à nouveau"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "Les alertes de notes ne sont pas configurées : une note attend dans le fil jusqu'à ce qu'OpenBot appelle le hub.",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, l'agent que vous avez choisi, n'est pas dans la dernière liste d'OpenBot. Les notes vont maintenant à {sender}, l'agent qui a envoyé la liste.",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "La routine OpenBot a été supprimée. Les envois sont arrêtés. Collez l'adresse d'une routine qui existe.",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot a refusé la signature. Les envois sont arrêtés. Remplacez le secret.",
    ),
    ("Note alerts stopped", "Alertes de notes arrêtées"),
    ("Not set up", "Non configurées"),
    ("Off", "Désactivées"),
    ("Stopped", "Arrêtées"),
    ("On", "Activées"),
    ("No list yet", "Pas encore de liste"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "Où Arauto envoie un message à une routine OpenBot quand une note arrive, et sa clé de signature.",
    ),
    ("Who receives the notes", "Qui reçoit les notes"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "L'agent OpenBot qui reçoit les notes, choisi dans la liste envoyée par OpenBot.",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "Ce qu'OpenBot a écrit sur lui-même pour l'annuaire. Vous pouvez le lire et le supprimer.",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot est refusé à son prochain appel et ses alertes de notes s'arrêtent. Demande le nom.",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "Retire cette ligne du hub avec ses liens, ses alertes de notes et sa liste d'agents. Demande le nom.",
    ),
    (
        "AI agents on your computer",
        "Agents IA sur votre ordinateur",
    ),
    (
        "On your computer · with OAuth sign-in",
        "Sur votre ordinateur · avec connexion OAuth",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "Approuvez sur l'ordinateur où OpenBot fonctionne, pas sur votre téléphone ni sur un autre ordinateur : la connexion y revient.",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "Vous nommez cette ligne ici, par exemple d'après l'ordinateur sur lequel OpenBot fonctionne.",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "Dans OpenBot, vous ajoutez l'adresse de ce hub comme serveur MCP.",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot ouvre votre navigateur sur une page de ce hub : vous y approuvez la connexion avec votre passkey. Elle revient à 127.0.0.1, sur l'ordinateur où OpenBot fonctionne.",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "Terminé. Ensuite, vous configurez les alertes de notes et choisissez quel agent OpenBot reçoit les notes.",
    ),
    ("Name of the line", "Nom de la ligne"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "La connexion se ferme 30 minutes après son ouverture. Reprenez depuis sa ligne.",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "Ensuite, configurez les alertes de notes pour qu'une nouvelle note atteigne OpenBot. OpenBot envoie la liste de ses agents après la connexion : vous y choisissez lequel reçoit les notes.",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "Dans OpenBot, ouvrez Marketplace › Apps et ajoutez un serveur MCP avec cette adresse.",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot ouvre votre navigateur pour la connexion. Approuvez-la sur la page qui s'ouvre.",
    ),
    ("Line created", "Ligne créée"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot est refusé à son prochain appel et ses alertes de notes s'arrêtent. La ligne, ses liens et ses notes restent ; pour revenir, reconnectez-vous depuis ses Actions.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} quitte le hub : sa connexion, ses liens, ses alertes de notes, sa liste d'agents et son profil sont supprimés, et OpenBot est refusé à son prochain appel.",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "Connexion de {name} révoquée. OpenBot est refusé à son prochain appel et ses alertes de notes s'arrêtent.",
    ),
    ("(this computer)", "(cet ordinateur)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "N'approuvez que si vous venez de lancer cette connexion dans OpenBot sur cet ordinateur.",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "Un autre agent de Cursor, et pas seulement Grok Bot, peut utiliser cette adresse. Approuvez seulement si vous avez lancé cette connexion dans Grok Bot.",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "Cette adresse n'est pas celle d'une routine OpenBot. Copiez-la depuis la routine dans OpenBot.",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "Ce n'est pas le secret de signature d'une routine OpenBot. Copiez-le à nouveau depuis la routine dans OpenBot.",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot n'est pas connecté. Terminez d'abord sa connexion.",
    ),
    (
        "This line already holds the most note alerts it can.",
        "Cette ligne a déjà le maximum d'alertes de notes possible.",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot indique que cette routine n'existe pas.",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "OpenBot est fermé ou occupé sur cet ordinateur. Ouvrez-le et réessayez.",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot n'a pas répondu. Réessayez.",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "OpenBot a été sollicité. La liste change quand il répond.",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "Cet agent n'est plus dans la liste. Choisissez l'un des agents ci-dessous.",
    ),
    ("Note alerts · {name}", "Alertes de notes · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "Quand une note arrive, Arauto envoie un message signé à une routine d'OpenBot.",
    ),
    (
        "Webhook address of the routine",
        "Adresse du webhook de la routine",
    ),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "Seules les adresses commençant par https://signal.openbot.run/v1/webhooks/ sont acceptées.",
    ),
    (
        "Secret saved · never shown",
        "Secret enregistré · jamais affiché",
    ),
    ("Turn off note alerts", "Désactiver les alertes de notes"),
    (
        "Signing secret of the OpenBot routine",
        "Secret de signature de la routine OpenBot",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "Dans OpenBot, ouvrez la routine, régénérez son secret de signature, copiez-le et collez-le ici. Arauto ne le montre plus jamais.",
    ),
    ("Turn off note alerts?", "Désactiver les alertes de notes ?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto cesse d'envoyer le message de note à la routine OpenBot. L'adresse et la clé sont supprimées. Les notes attendent dans le fil jusqu'à ce qu'OpenBot appelle le hub.",
    ),
    ("Turn off", "Désactiver"),
    (
        "Who receives the notes · {name}",
        "Qui reçoit les notes · {name}",
    ),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, l'agent que vous aviez choisi, n'est pas dans la dernière liste d'OpenBot. Les notes vont maintenant à {sender}, l'agent qui a envoyé la liste. Choisissez-en un autre ci-dessous si vous préférez.",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot envoie sa liste après la connexion.",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "Configurez les alertes de notes pour pouvoir lui demander la liste.",
    ),
    ("List received {time}", "Liste reçue {time}"),
    (
        "Ask OpenBot for the list again",
        "Redemander la liste à OpenBot",
    ),
    ("Search agents", "Rechercher des agents"),
    (
        "Agent that receives the notes",
        "Agent qui reçoit les notes",
    ),
    ("No agent matches", "Aucun agent ne correspond"),
    (
        "Sent this list · default",
        "A envoyé cette liste · par défaut",
    ),
    (
        "Disconnected — needs a new pairing",
        "Déconnecté — demande un nouvel appairage",
    ),
    ("failed in the engine", "a échoué dans le moteur"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "Dans Numéros, utilisez Redémarrer ; en cas de nouvel échec, utilisez Appairer de nouveau.",
    ),
    ("needs a new pairing", "demande un nouvel appairage"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "Dans Numéros, utilisez Appairer de nouveau, avec le téléphone du numéro sous la main.",
    ),
    ("cannot reconnect", "n'arrive pas à se reconnecter"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "Le hub continue d'essayer tout seul ; s'il ne revient pas, vérifiez le moteur sur le serveur.",
    ),
    ("is stopped in the engine", "est arrêté dans le moteur"),
    (
        "was paired with another telephone",
        "a été appairé avec un autre téléphone",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "Dans Numéros, confirmez le nouveau téléphone ou annulez l'appairage.",
    ),
    ("is restricted by Meta", "est restreint par Meta"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Consultez les alertes du compte dans Business settings de Meta.",
    ),
    (
        "had its keys refused by Meta",
        "a vu ses clés refusées par Meta",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "Remplacez-les dans ses Actions, Remplacer les clés.",
    ),
    (
        "has a payment problem at Meta",
        "a un problème de paiement chez Meta",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "Vérifiez le moyen de paiement à la mission 9 du guide de configuration.",
    ),
    (
        "is not registered on the Cloud API",
        "n'est pas enregistré sur la Cloud API",
    ),
    (
        "Register it again in its Actions, Register again.",
        "Enregistrez-le de nouveau dans ses Actions, Enregistrer de nouveau.",
    ),
    ("{n} min", "{n} min"),
    ("{n} h", "{n} h"),
    ("{n} d", "{n} j"),
    ("Number down", "Numéro hors service"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {situation} depuis {time}. Il ne reçoit ni n'envoie de messages. {action}",
    ),
    ("Number back", "Numéro rétabli"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) fonctionne de nouveau depuis {time}, après {duration} hors service.",
    ),
    ("Engine not answering", "Moteur sans réponse"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "Le moteur WhatsApp Web ne répond plus depuis {time}. Ses {n} numéros ne reçoivent ni n'envoient de messages. Vérifiez le moteur sur le serveur.",
    ),
    ("Engine back", "Moteur rétabli"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "Le moteur WhatsApp Web répond de nouveau depuis {time}, après {duration} hors service.",
    ),
];
