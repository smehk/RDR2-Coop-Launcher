// Français et anglais. Le texte français sert de clé : une phrase absente d'ici reste en français.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}
pub fn set(en: bool) {
    ENGLISH.store(en, Ordering::Relaxed)
}
fn file() -> P {
    data().join("langue.txt")
}
/// Choix enregistré, sinon langue d'affichage de Windows.
pub fn load() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    set(match fs::read_to_string(file()).as_deref().map(str::trim) {
        Ok("fr") => false,
        Ok("en") => true,
        // Les dix bits bas donnent la langue principale ; 0x0c est le français.
        _ => (unsafe { GetUserDefaultUILanguage() }) & 0x3ff != 0x0c,
    });
}
pub fn save(en: bool) -> R<()> {
    set(en);
    put(&file(), if en { b"en" } else { b"fr" })
}
pub fn tr(s: &str) -> &str {
    if !english() {
        return s;
    }
    TEXT.iter().find(|(fr, _)| *fr == s).map_or(s, |(_, en)| en)
}
/// Traduit un modèle, puis remplace chaque `{}` dans l'ordre.
pub fn tf(s: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut parts = tr(s).split("{}");
    out += parts.next().unwrap_or("");
    for (p, a) in parts.zip(args) {
        out += &a.to_string();
        out += p;
    }
    out
}

pub const TEXT: &[(&str, &str)] = &[
    // Navigation et fenêtre
    ("JOUER", "PLAY"),
    ("INSTALLATION", "SETUP"),
    ("RÉGLAGES", "SETTINGS"),
    ("SAUVEGARDES", "SAVES"),
    ("DIAGNOSTIC", "STATUS"),
    ("GUIDE", "GUIDE"),
    ("Réduire", "Minimize"),
    ("Agrandir", "Maximize"),
    ("Fermer", "Close"),
    ("{} sur {}", "{} of {}"),
    (
        "Launcher {}, mod {} non officiel",
        "Launcher {}, unofficial mod {}",
    ),
    // Mise à jour
    (
        "Launcher mis à jour : version {}.",
        "Launcher updated to version {}.",
    ),
    (
        "Mise à jour {} : téléchargement…",
        "Downloading update {}…",
    ),
    (
        "Version {} installée. Elle s’ouvrira au prochain démarrage.",
        "Version {} installed. It will open next time you start the launcher.",
    ),
    (
        "Mise à jour {} impossible. Télécharge-la sur GitHub.",
        "Update {} could not be installed. Download it from GitHub.",
    ),
    (
        "Empreinte de la mise à jour différente.",
        "The update does not match its checksum.",
    ),
    ("Launcher {} installé.", "Launcher {} installed."),
    ("À mettre à jour", "Update needed"),
    (
        "Une version plus ancienne du mod est en place. Installe le mod.",
        "An older version of the mod is in place. Install the mod.",
    ),
    (
        "Le launcher cherche sa mise à jour sur GitHub à chaque ouverture. Elle contient aussi la dernière version du mod.",
        "The launcher looks for its update on GitHub each time it opens. It also brings the latest version of the mod.",
    ),
    // Accueil
    ("RED DEAD COOP HISTOIRE", "RED DEAD COOP STORY"),
    ("Jouer l’histoire à deux, avec le mod.", "Play the story together, with the mod."),
    ("Jouer en ligne, sans le mod.", "Play online, without the mod."),
    (
        "Installer le mod et lancer le jeu",
        "Install the mod and start the game",
    ),
    ("Installer le mod seulement", "Only install the mod"),
    ("Désactiver le mod et lancer le jeu", "Disable the mod and start the game"),
    ("Désactiver le mod seulement", "Only disable the mod"),
    ("Lancer le jeu", "Start the game"),
    ("Activer le mod et lancer le jeu", "Enable the mod and start the game"),
    ("Activer le mod seulement", "Only enable the mod"),
    ("Mettre à jour le mod et lancer le jeu", "Update the mod and start the game"),
    ("Mettre à jour le mod seulement", "Only update the mod"),
    ("Change seulement le mod. Le jeu reste fermé.", "Only changes the mod. The game stays closed."),
    ("Désactivé", "Disabled"),
    ("Activer", "Enable"),
    ("Mettre à jour", "Update"),
    ("Annuler le lancement", "Cancel launch"),
    ("Annulation du lancement…", "Cancelling the launch…"),
    (
        "Lancement du jeu dans {} s…",
        "Starting the game in {} s…",
    ),
    ("Lancement annulé. Le mod est activé.", "Launch cancelled. The mod is enabled."),
    ("Lancement annulé. Le mod est désactivé.", "Launch cancelled. The mod is disabled."),
    ("Tes réglages sont appliqués, puis le jeu se lance.", "Applies your settings, then starts the game."),
    ("Le jeu se lance sans le mod. Tes réglages sont conservés.", "Starts the game without the mod. Your settings are kept."),
    ("Rôle", "Role"),
    ("Hébergeur", "Host"),
    ("Invité", "Guest"),
    (
        "L’hébergeur ouvre la partie avec son histoire. L’invité le rejoint avec un code.",
        "The host opens the session with their story. The guest joins with a code.",
    ),
    ("Pseudo", "Player name"),
    ("Version du jeu", "Game version"),
    (
        "La boutique où le jeu a été acheté.",
        "The store where the game was bought.",
    ),
    ("Mod coop", "Coop mod"),
    ("Activé", "Enabled"),
    ("Non installé", "Not installed"),
    ("Installer, réparer, vérifier ou désactiver le mod.", "Install, repair, check or disable the mod."),
    ("TU HÉBERGES LA PARTIE", "YOU ARE THE HOST"),
    ("TU REJOINS TON AMI", "YOU ARE JOINING YOUR FRIEND"),
    (
        "Lance Coop, puis charge ta sauvegarde Histoire.",
        "Start Coop, then load your Story save.",
    ),
    (
        "Appuie deux fois sur F10, ouvre Session, puis Copy my join code.",
        "Press F10 twice, open Session, then Copy my join code.",
    ),
    (
        "Envoie ce code à ton ami, en privé.",
        "Send this code to your friend in private.",
    ),
    (
        "Lance Coop, puis charge une sauvegarde Histoire.",
        "Start Coop, then load a Story save.",
    ),
    (
        "Copie le code envoyé par ton ami.",
        "Copy the code your friend sent you.",
    ),
    (
        "Appuie deux fois sur F10, ouvre Session, puis Join with the code I copied.",
        "Press F10 twice, open Session, then Join with the code I copied.",
    ),
    (
        "Tes changements s’appliqueront au prochain lancement de Coop.",
        "Your changes will apply the next time you start Coop.",
    ),
    ("Prêt à jouer.", "Ready to play."),
    (
        "Choisis le dossier de Red Dead Redemption 2 pour commencer.",
        "Choose your Red Dead Redemption 2 folder to begin.",
    ),
    // Installation
    ("Jeu détecté", "Detected game"),
    (
        "Aucun jeu trouvé sur Steam, Epic Games ou Rockstar. Indique son dossier ci-dessous.",
        "No game found on Steam, Epic Games or Rockstar. Enter its folder below.",
    ),
    (
        "Utiliser cette installation du jeu.",
        "Use this copy of the game.",
    ),
    ("Autre dossier", "Another folder"),
    ("Dossier", "Folder"),
    ("Boutique", "Store"),
    ("Utiliser ce dossier", "Use this folder"),
    (
        "Le dossier doit contenir RDR2.exe.",
        "The folder must contain RDR2.exe.",
    ),
    ("Réinstaller", "Reinstall"),
    ("Installer", "Install"),
    ("Réparer", "Repair"),
    ("Vérifier", "Check"),
    ("Désactiver", "Disable"),
    (
        "Copie ta progression, installe le mod et applique tes réglages.",
        "Backs up your progress, installs the mod and applies your settings.",
    ),
    (
        "Remet les fichiers du mod manquants ou modifiés, après une copie de sécurité.",
        "Restores missing or changed mod files, after making a backup.",
    ),
    (
        "Contrôle chaque fichier du mod sans rien modifier.",
        "Checks every mod file without changing anything.",
    ),
    (
        "Enlève le mod du jeu. Tes réglages et tes sauvegardes restent.",
        "Removes the mod from the game. Your settings and saves stay.",
    ),
    (
        "Le jeu doit être fermé. La première fois, il faut une sauvegarde Histoire et une connexion Internet : ScriptHook est téléchargé depuis son site officiel, dev-c.com, puis contrôlé.",
        "The game must be closed. The first time, you need a Story save and an Internet connection: ScriptHook is downloaded from its official site, dev-c.com, then checked.",
    ),
    // Réglages
    ("Connexion", "Connection"),
    ("Profil", "Profile"),
    ("Standard", "Standard"),
    ("Longue distance", "Long distance"),
    ("Personnalisé", "Custom"),
    (
        "Longue distance réduit les saccades quand vous habitez loin.",
        "Long distance reduces stutter when you live far apart.",
    ),
    ("Lissage", "Smoothing"),
    ("Positions par seconde", "Positions per second"),
    ("Monde par seconde", "World per second"),
    ("Missions", "Missions"),
    ("Monde partagé", "Shared world"),
    ("À l’essai", "Experimental"),
    ("Touches en jeu", "In-game keys"),
    ("Monde de l’hôte", "Host’s world"),
    ("Appel en mission", "Mission call"),
    ("Objectifs GPS", "GPS objectives"),
    ("Instructions", "Instructions"),
    ("Cinématiques", "Cutscenes"),
    ("Dialogues", "Dialogue"),
    ("Pause commune", "Shared pause"),
    ("Dead Eye partagé", "Shared Dead Eye"),
    ("Incarner un compagnon", "Play as a companion"),
    ("Rejoindre en mission", "Join during a mission"),
    ("Mondes locaux", "Local worlds"),
    ("PNJ locaux", "Local NPCs"),
    ("Noms des joueurs", "Player names"),
    ("Trajets partagés", "Shared waypoints"),
    ("Cheval à deux", "Ride double"),
    (
        "Ton partenaire est appelé au début d’une mission.",
        "Your partner is called when a mission starts.",
    ),
    (
        "L’invité voit les objectifs et le GPS.",
        "The guest sees the objectives and GPS route.",
    ),
    (
        "Les consignes de mission s’affichent.",
        "Mission instructions are shown.",
    ),
    (
        "Vous regardez les cinématiques ensemble.",
        "You watch cutscenes together.",
    ),
    (
        "Les conversations et les sous-titres sont synchronisés.",
        "Conversations and subtitles are in sync.",
    ),
    (
        "L’invité peut rejoindre l’histoire en cours.",
        "The guest can join the story in progress.",
    ),
    (
        "L’invité joue un membre du gang pendant les missions.",
        "The guest plays a gang member during missions.",
    ),
    (
        "Vous partagez le monde et le chapitre de l’hôte.",
        "You share the host’s world and chapter.",
    ),
    (
        "La pause de l’hôte vaut pour les deux pendant les missions.",
        "The host’s pause applies to both players during missions.",
    ),
    (
        "Les ralentis touchent les deux joueurs.",
        "Slow motion affects both players.",
    ),
    (
        "Fonction à l’essai. Faites le même choix chez les deux joueurs.",
        "Experimental. Both players must make the same choice.",
    ),
    (
        "Fonction à l’essai. Nécessite les mondes locaux.",
        "Experimental. Requires local worlds.",
    ),
    ("Signaler un point", "Ping a spot"),
    ("Liste du groupe", "Party list"),
    ("Groupe de mission", "Mission party"),
    ("Emotes", "Emotes"),
    ("Appliquer", "Apply"),
    ("Annuler", "Cancel"),
    (
        "Enregistre ces réglages dans le mod. Le jeu doit être fermé.",
        "Saves these settings to the mod. The game must be closed.",
    ),
    ("Réglages modifiés", "Unsaved changes"),
    (
        "Tous les réglages sont appliqués",
        "All settings are applied",
    ),
    // Sauvegardes
    ("Copier ma progression", "Back up my progress"),
    (
        "Copie et vérifie tous tes fichiers de sauvegarde Histoire.",
        "Copies and checks all your Story save files.",
    ),
    ("Ouvrir le dossier des copies", "Open the backup folder"),
    (
        "Affiche les copies dans l’Explorateur.",
        "Shows the backups in File Explorer.",
    ),
    ("Copies disponibles", "Available backups"),
    (
        "Aucune copie pour l’instant. Une copie est faite avant chaque installation.",
        "No backups yet. One is made before every install.",
    ),
    ("{} fichier", "{} file"),
    ("{} fichiers", "{} files"),
    (
        "Restaurer cette copie. Une confirmation sera demandée.",
        "Restore this backup. You will be asked to confirm.",
    ),
    (
        "Remplacer ta progression actuelle par cette copie ? L’état actuel sera copié avant.",
        "Replace your current progress with this backup? Your current saves are backed up first.",
    ),
    ("Remplacer", "Replace"),
    (
        "Ferme le jeu et vérifie la synchronisation cloud avant de restaurer.",
        "Close the game and check cloud sync before restoring.",
    ),
    ("Copie locale", "Local backup"),
    // Diagnostic
    ("État", "Status"),
    ("Jeu trouvé", "Game found"),
    ("Mod activé", "Mod enabled"),
    ("Réglages enregistrés", "Settings saved"),
    ("ScriptHook téléchargé", "ScriptHook downloaded"),
    ("Progression copiée", "Progress backed up"),
    ("Outils", "Tools"),
    ("Vérifier le mod", "Check the mod"),
    ("Ouvrir le journal", "Open the log"),
    (
        "Affiche le journal et le code source du mod dans l’Explorateur.",
        "Shows the log and the mod’s source code in File Explorer.",
    ),
    ("Dernières opérations", "Recent activity"),
    ("Rien à signaler pour l’instant.", "Nothing to report yet."),
    ("Arrêt : {}", "Stopped: {}"),
    // Guide
    ("Avant de partir", "Before you ride"),
    (
        "Installez la même version du launcher sur les deux PC.",
        "Use the same launcher version on both PCs.",
    ),
    (
        "Choisissez un hébergeur, un invité et deux pseudos différents.",
        "Pick one host, one guest and two different player names.",
    ),
    (
        "Ayez chacun une sauvegarde Histoire, de préférence au chapitre 2 ou après.",
        "Each player needs a Story save, ideally in chapter 2 or later.",
    ),
    ("Se retrouver", "Meet up"),
    (
        "Les deux joueurs lancent Red Dead Coop histoire et chargent leur sauvegarde.",
        "Both players start Red Dead Coop Story and load their save.",
    ),
    (
        "L’hébergeur appuie deux fois sur F10, ouvre Session, puis Copy my join code.",
        "The host presses F10 twice, opens Session, then Copy my join code.",
    ),
    (
        "L’invité copie ce code, appuie deux fois sur F10, puis choisit Join with the code I copied.",
        "The guest copies that code, presses F10 twice, then picks Join with the code I copied.",
    ),
    ("Menu Coop", "Coop menu"),
    ("F10 deux fois", "F10 twice"),
    ("Statut de la partie", "Session status"),
    ("Rejoindre ou observer", "Join or watch"),
    ("Réanimer", "Revive"),
    ("À savoir", "Good to know"),
    (
        "Les missions suivent l’histoire de l’hébergeur. Ferme le jeu avant de changer de rôle.",
        "Missions follow the host’s story. Close the game before you change roles.",
    ),
    (
        "Pour jouer en ligne, passe toujours par Red Dead Online dans ce launcher : le mod est désactivé avant le lancement.",
        "To play online, always use Red Dead Online in this launcher: the mod is removed before the game starts.",
    ),
    (
        "La partie n’est pas publiée. L’ouverture de ports, l’envoi de journaux et les mises à jour automatiques du mod sont désactivés.",
        "Your session is not listed publicly. Port opening, log uploads and automatic mod updates are turned off.",
    ),
    (
        "Application et mod non officiels, sans lien avec Rockstar Games. Mod : BigCheeseThe3st/rdr2-coop, licence GPL v3. ScriptHook : Alexander Blade. Polices : Kelly Slab et Rokkitt, licence OFL. Des antivirus ont signalé le chargeur du mod.",
        "Unofficial app and mod, not affiliated with Rockstar Games. Mod: BigCheeseThe3st/rdr2-coop, GPL v3 license. ScriptHook: Alexander Blade. Fonts: Kelly Slab and Rokkitt, OFL license. Some antivirus tools have flagged the mod’s loader.",
    ),
    // Opérations en cours
    (
        "Vérification du mod, puis lancement du jeu…",
        "Checking the mod, then starting the game…",
    ),
    ("Préparation du jeu sans le mod…", "Getting the game ready without the mod…"),
    ("Installation du mod…", "Installing the mod…"),
    ("Réparation du mod…", "Repairing the mod…"),
    ("Contrôle des fichiers…", "Checking files…"),
    ("Désactivation du mod…", "Disabling the mod…"),
    ("Copie de ta progression…", "Backing up your progress…"),
    (
        "Restauration de ta progression…",
        "Restoring your progress…",
    ),
    ("Ouverture du dossier…", "Opening the folder…"),
    // Résultats
    ("Jeu {} sélectionné.", "{} game selected."),
    (
        "{} fichiers de progression copiés et vérifiés.",
        "{} save files backed up and checked.",
    ),
    (
        "{} fichiers restaurés. Copie préalable conservée.",
        "{} files restored. The earlier saves were backed up first.",
    ),
    (
        "Mod vérifié : tous les fichiers sont en place.",
        "Mod checked: all files are in place.",
    ),
    ("Mod activé et vérifié, réglages enregistrés.", "Mod enabled and checked, settings saved."),
    ("Mod désactivé. Tes réglages et tes sauvegardes sont conservés.", "Mod disabled. Your settings and saves are kept."),
    ("Le jeu se lance sans le mod. Choisis Online dans le menu du jeu.", "The game is starting without the mod. Choose Online in the game menu."),
    (
        "Le jeu se lance. Charge une sauvegarde Histoire.",
        "The game is starting. Load a Story save.",
    ),
    ("Dossier ouvert.", "Folder opened."),
    ("Copie {} fichiers : {}", "Backed up {} files: {}"),
    ("Installation {}", "Installed {}"),
    ("Retrait {}", "Removed {}"),
    // Erreurs
    (
        "Opération interrompue. Ouvre Diagnostic pour le détail.",
        "The operation was interrupted. Open Status for details.",
    ),
    (
        "Ferme RDR2 avant toute modification.",
        "Close RDR2 before making any change.",
    ),
    (
        "Lien ou jonction refusé : {}",
        "Link or junction not allowed: {}",
    ),
    ("Sauvegarde incomplète", "The backup is incomplete."),
    (
        "ScriptHook officiel indisponible ou empreinte différente. Installation bloquée.",
        "The official ScriptHook is unavailable or its checksum differs. Install blocked.",
    ),
    (
        "Vérifie le pseudo et les touches.",
        "Check the player name and the keys.",
    ),
    (
        "Choisis le dossier contenant RDR2.exe et common_0.rpf.",
        "Choose the folder that contains RDR2.exe and common_0.rpf.",
    ),
    (
        "Aucune sauvegarde Histoire trouvée. Crées-en une dans le jeu avant de continuer.",
        "No Story save found. Create one in the game before you continue.",
    ),
    ("Copie incorrecte", "This backup is not valid."),
    ("Dossier tiers : {}", "Folder from another mod: {}"),
    (
        "Empreinte différente : {}. Vérifie le conflit avant de réparer.",
        "Checksum differs: {}. Look into the conflict before repairing.",
    ),
    (
        "Fichier tiers à vérifier : {}",
        "Unknown file to look into: {}",
    ),
    ("Absent : {}", "Missing: {}"),
    ("Pack invalide : {}", "Invalid package: {}"),
    ("Retrait incomplet : {}", "Not fully removed: {}"),
    (
        "Le dossier ne correspond pas à la plateforme.",
        "The folder does not match the selected store.",
    ),
    ("Steam introuvable", "Steam was not found."),
    (
        "Une opération est déjà en cours.",
        "Another operation is already running.",
    ),
    (
        "Version de RDR2 illisible.",
        "The RDR2 version could not be read.",
    ),
    ("Version du jeu inconnue.", "Unknown game version."),
    (
        "Version non testée : Coop limitée à RDR2 1.0.1491.x.",
        "Untested version: Coop only supports RDR2 1.0.1491.x.",
    ),
];
