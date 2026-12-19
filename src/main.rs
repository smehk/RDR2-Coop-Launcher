#![windows_subsystem = "windows"]
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Cursor, Read, Write},
    os::windows::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf as P},
    process::Command,
    time::SystemTime,
};
use winreg::{enums::*, RegKey};
mod lang;
mod maj;
mod ui;
use lang::{tf, tr};
type R<T> = Result<T, Box<dyn std::error::Error>>;
const INI: &str = "scripts/RDR2Coop.ini";
const DLL: &str = "dinput8.dll";
const SHR: &str = "ScriptHookRDR2.dll";
const SHHASH: &str = "a3be69dcd33e6cffe316d7c17ee5c4f7fcedf0c7b7fa8cf68177398e6594c39f";
const MOD: &str = "0.9.2.1";
const PACK: &[u8] = include_bytes!("../pack.zip");
const MODSRC: &[u8] = include_bytes!("../source-mod.zip");
const STORES: [&str; 3] = ["Epic Games", "Steam", "Rockstar"];
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn manifest() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../hashes").lines().map(|l| {
        let (h, n) = l.split_once(' ').unwrap();
        (n, h)
    })
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn sys(n: &str) -> P {
    P::from(env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join(n)
}
fn cmd(p: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(p);
    c.creation_flags(0x08000000);
    c
}
fn idle() -> R<()> {
    let o = cmd(sys("tasklist.exe"))
        .args(["/FO", "CSV", "/NH"])
        .output()?;
    let s = String::from_utf8_lossy(&o.stdout).to_lowercase();
    if !o.status.success() || s.contains("\"rdr2.exe\"") || s.contains("\"playrdr2.exe\"") {
        return Err("Ferme RDR2 avant toute modification.".into());
    }
    Ok(())
}
fn reg(h: HKEY, k: &str, v: &str) -> Option<String> {
    RegKey::predef(h).open_subkey(k).ok()?.get_value(v).ok()
}
fn data() -> P {
    P::from(env::var_os("LOCALAPPDATA").unwrap()).join("FrontierCoop")
}
fn profiles() -> P {
    #[cfg(test)]
    if env::var_os("MOCK_GAME").is_some() {
        return data().join("Profiles");
    }
    let d = reg(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders",
        "Personal",
    )
    .map(P::from)
    .unwrap_or_else(|| P::from(env::var_os("USERPROFILE").unwrap()).join("Documents"));
    d.join("Rockstar Games/Red Dead Redemption 2/Profiles")
}
fn steam() -> Option<P> {
    reg(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath")
        .or_else(|| {
            reg(
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node\Valve\Steam",
                "InstallPath",
            )
        })
        .map(P::from)
}
fn vdf(s: &str, k: &str) -> Vec<String> {
    s.lines()
        .filter_map(|l| {
            let mut f = l.split('"');
            if f.nth(1)? == k {
                Some(f.nth(1)?.replace("\\\\", "\\"))
            } else {
                None
            }
        })
        .collect()
}
fn detect() -> Vec<(P, usize)> {
    let mut v = vec![];
    let mut add = |p: P, i| {
        if p.join("RDR2.exe").is_file() && !v.contains(&(p.clone(), i)) {
            v.push((p, i))
        }
    };
    if let Some(p) = steam() {
        let mut dirs = vec![p.clone()];
        dirs.extend(
            vdf(
                &fs::read_to_string(p.join("steamapps/libraryfolders.vdf")).unwrap_or_default(),
                "path",
            )
            .into_iter()
            .map(P::from),
        );
        for l in dirs {
            let s = l.join("steamapps");
            for n in vdf(
                &fs::read_to_string(s.join("appmanifest_1174180.acf")).unwrap_or_default(),
                "installdir",
            ) {
                add(s.join("common").join(n), 1)
            }
        }
    }
    for k in [
        r"SOFTWARE\WOW6432Node\Rockstar Games\Red Dead Redemption 2",
        r"SOFTWARE\Rockstar Games\Red Dead Redemption 2",
    ] {
        for (n, i) in [
            ("InstallFolderEpic", 0),
            ("InstallFolderSteam", 1),
            ("InstallFolder", 2),
        ] {
            if let Some(s) = reg(HKEY_LOCAL_MACHINE, k, n) {
                add(s.into(), i)
            }
        }
    }
    for e in fs::read_dir(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests")
        .into_iter()
        .flatten()
        .flatten()
    {
        if e.path().extension().is_some_and(|x| x == "item") {
            if let Ok(j) =
                serde_json::from_slice::<serde_json::Value>(&fs::read(e.path()).unwrap_or_default())
            {
                if j["AppName"] == "Heather" {
                    if let Some(s) = j["InstallLocation"].as_str() {
                        add(s.into(), 0)
                    }
                }
            }
        }
    }
    v
}
fn safe(p: &Path) -> R<()> {
    for a in p.ancestors() {
        match fs::symlink_metadata(a) {
            Ok(m) if m.file_attributes() & 1024 != 0 => {
                return Err(tf("Lien ou jonction refusé : {}", &[&a.display()]).into())
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => (),
        }
    }
    Ok(())
}
fn put(p: &Path, b: &[u8]) -> R<()> {
    safe(p)?;
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension(format!("tmp{}", now()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, p)?;
    Ok(())
}
fn snap(src: &Path, dest: &Path) -> R<usize> {
    safe(src)?;
    let mut count = 0;
    for e in fs::read_dir(src)? {
        let e = e?;
        let p = e.path();
        safe(&p)?;
        let out = dest.join(e.file_name());
        if p.is_dir() {
            count += snap(&p, &out)?
        } else if e
            .file_name()
            .to_string_lossy()
            .to_uppercase()
            .starts_with("SRDR")
        {
            let bytes = fs::read(&p)?;
            put(&out, &bytes)?;
            if fs::read(&out)? != bytes {
                return Err("Sauvegarde incomplète".into());
            }
            count += 1
        }
    }
    Ok(count)
}
fn log(msg: &str) {
    if let Ok(mut f) = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(data().join("journal.txt"))
    {
        let _ = writeln!(f, "{}  {}", now(), msg);
    }
}
fn fetch(url: &str, size: &str, secs: &str, from: &str) -> R<Vec<u8>> {
    // Les versions de contrôle passent aussi par un serveur local.
    let proto = if cfg!(feature = "shot") {
        "=https,http"
    } else {
        "=https"
    };
    let out = cmd(sys("curl.exe"))
        .args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", proto, "--max-time", secs])
        .args(["--max-filesize", size, "-e", from, url])
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().into());
    }
    Ok(out.stdout)
}
fn hook() -> R<Vec<u8>> {
    let p = data().join("ScriptHook.zip");
    if let Ok(b) = fs::read(&p) {
        if hash(&b) == SHHASH {
            return Ok(b);
        }
    }
    let out = fetch(
        "https://www.dev-c.com/files/ScriptHookRDR2_1.0.1491.17.zip",
        "8000000",
        "70",
        "https://www.dev-c.com/rdr2/scripthookrdr2/",
    )
    .unwrap_or_default();
    if hash(&out) != SHHASH {
        return Err(
            "ScriptHook officiel indisponible ou empreinte différente. Installation bloquée."
                .into(),
        );
    }
    put(&p, &out)?;
    Ok(out)
}
fn unzip(z: &mut zip::ZipArchive<Cursor<&[u8]>>, n: &str) -> R<Vec<u8>> {
    let mut b = vec![];
    z.by_name(n)?.read_to_end(&mut b)?;
    Ok(b)
}
fn value<'a>(s: &'a str, k: &str) -> Option<&'a str> {
    s.lines()
        .find_map(|l| l.split_once('=').filter(|(a, _)| *a == k).map(|(_, v)| v))
}
const OPT: [(&str, &str, bool); 15] = [
    ("HostWorld", "Monde de l’hôte", true),
    ("MissionSteps", "Appel en mission", true),
    ("GuestObjectives", "Objectifs GPS", true),
    ("MissionCard", "Instructions", true),
    ("Cutscenes", "Cinématiques", true),
    ("MissionDialogue", "Dialogues", true),
    ("HostPauseForAll", "Pause commune", true),
    ("SharedSlowMotion", "Dead Eye partagé", true),
    ("CompanionPlay", "Incarner un compagnon", false),
    ("StoryPull", "Rejoindre en mission", true),
    ("Bubbles", "Mondes locaux", false),
    ("EntityMigration", "PNJ locaux", false),
    ("Names", "Noms des joueurs", true),
    ("Waypoint", "Trajets partagés", true),
    ("RideDouble", "Cheval à deux", true),
];
const KEYS: [(&str, &str); 4] = [
    ("Ping", "F2"),
    ("PartyList", "F3"),
    ("MissionParty", "F4"),
    ("EmoteMenu", "F5"),
];
#[derive(Clone, PartialEq)]
struct Config {
    host: bool,
    name: String,
    smooth: u32,
    send: u32,
    world: u32,
    opts: Vec<bool>,
    keys: Vec<String>,
}
impl Config {
    fn read(s: &str) -> Self {
        let num = |k, d| value(s, k).and_then(|v| v.parse().ok()).unwrap_or(d);
        Self {
            host: value(s, "RunServer") == Some("Yes"),
            name: value(s, "Name").unwrap_or("Player").to_string(),
            smooth: num("SmoothingMs", 100),
            send: num("SendHz", 30),
            world: num("WorldHz", 20),
            opts: OPT
                .iter()
                .map(|(k, _, d)| value(s, k).map_or(*d, |v| v == "Yes"))
                .collect(),
            keys: KEYS
                .iter()
                .map(|(k, d)| {
                    value(s.split("\n[Keys]").nth(1).unwrap_or(""), k)
                        .unwrap_or(d)
                        .into()
                })
                .collect(),
        }
    }
    fn render(&self, s: &str) -> R<String> {
        if self.name.trim().is_empty()
            || self.name.contains(['\r', '\n', '='])
            || self
                .keys
                .iter()
                .any(|x| x.len() > 12 || !x.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return Err("Vérifie le pseudo et les touches.".into());
        }
        let yn = |b| if b { "Yes" } else { "No" };
        let mut keys = false;
        let mut out = String::new();
        for l in s.lines() {
            if l.starts_with('[') {
                keys = l == "[Keys]"
            }
            let mut line = l.to_string();
            if let Some((k, _)) = l.split_once('=') {
                let new = if keys {
                    KEYS.iter()
                        .position(|t| t.0 == k)
                        .map(|i| self.keys[i].clone())
                } else {
                    match k {
                        "Name" => Some(self.name.trim().into()),
                        "RunServer" | "PreferHost" => Some(yn(self.host).into()),
                        "Public" | "UPnP" | "UpdateCheck" | "SendLogs" | "OwnMissionsAsGuest" => {
                            Some("No".into())
                        }
                        "ListServer" | "Server" | "Password" => Some(String::new()),
                        "Port" => Some("27460".into()),
                        "SmoothingMs" => Some(self.smooth.to_string()),
                        "SendHz" => Some(self.send.to_string()),
                        "WorldHz" => Some(self.world.to_string()),
                        "EntityMigration" if !self.opts[10] => Some("No".into()),
                        _ => OPT
                            .iter()
                            .position(|t| t.0 == k)
                            .map(|i| yn(self.opts[i]).into()),
                    }
                };
                if let Some(v) = new {
                    line = format!("{k}={v}")
                }
            }
            out += &line;
            out += "\r\n"
        }
        Ok(out)
    }
}

fn initial(g: &Game) -> Config {
    let mut c = Config::read(&g.current());
    if !g.saved().exists() {
        c.smooth = 100;
        c.keys = KEYS.iter().map(|x| x.1.into()).collect()
    }
    c
}
#[derive(Clone)]
struct Game {
    dir: P,
    store: usize,
}
impl Game {
    fn home(&self) -> P {
        data().join(&hash(self.dir.to_string_lossy().to_lowercase().as_bytes())[..16])
    }
    fn saved(&self) -> P {
        self.home().join("profil.ini")
    }
    fn current(&self) -> String {
        fs::read_to_string(self.dir.join(INI))
            .or_else(|_| fs::read_to_string(self.saved()))
            .unwrap_or_default()
    }
    /// Fichiers posés par la dernière installation : une nouvelle version du mod sait les remplacer.
    fn placed(&self) -> Vec<(String, String)> {
        fs::read_to_string(self.home().join("fichiers.txt"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once(' '))
            .filter(|(_, n)| {
                let mut parts = Path::new(n).components();
                parts.all(|c| matches!(c, std::path::Component::Normal(_)))
            })
            .map(|(h, n)| (n.into(), h.into()))
            .collect()
    }
    fn valid(&self) -> R<()> {
        safe(&self.dir)?;
        if !self.dir.is_absolute()
            || !self.dir.join("RDR2.exe").is_file()
            || !self.dir.join("common_0.rpf").is_file()
        {
            return Err("Choisis le dossier contenant RDR2.exe et common_0.rpf.".into());
        }
        Ok(())
    }
    fn backup(&self) -> R<String> {
        self.valid()?;
        let dst = self.home().join("copies").join(now().to_string());
        let src = profiles();
        let n = if src.is_dir() { snap(&src, &dst)? } else { 0 };
        if n == 0 {
            return Err(
                "Aucune sauvegarde Histoire trouvée. Crées-en une dans le jeu avant de continuer."
                    .into(),
            );
        }
        log(&tf("Copie {} fichiers : {}", &[&n, &dst.display()]));
        Ok(tf("{} fichiers de progression copiés et vérifiés.", &[&n]))
    }
    fn restore(&self, src: &Path) -> R<String> {
        self.valid()?;
        if src.parent() != Some(self.home().join("copies").as_path()) {
            return Err("Copie incorrecte".into());
        }
        idle()?;
        self.backup()?;
        let n = snap(src, &profiles())?;
        Ok(tf(
            "{} fichiers restaurés. Copie préalable conservée.",
            &[&n],
        ))
    }
    fn check(&self, repair: bool) -> R<()> {
        self.valid()?;
        let placed = self.placed();
        let allow="amd_ags_x64.dll bink2w64.dll dxilconv7.dll eossdk-win64-shipping.dll ffx_fsr2_api_dx12_x64.dll ffx_fsr2_api_vk_x64.dll ffx_fsr2_api_x64.dll nvlowlatencyvk.dll nvngx_dlss.dll oo2core_5_win64.dll steam_api64.dll steam_api.dll rdr2.exe playrdr2.exe";
        for sub in ["", "scripts", "RDR2Coop"] {
            let start = self.dir.join(sub);
            safe(&start)?;
            if !start.try_exists()? {
                continue;
            }
            let mut dirs = vec![start];
            while let Some(dir) = dirs.pop() {
                for e in fs::read_dir(dir)? {
                    let p = e?.path();
                    safe(&p)?;
                    let rel = p
                        .strip_prefix(&self.dir)?
                        .to_string_lossy()
                        .replace('\\', "/");
                    let low = rel.to_lowercase();
                    if p.is_dir() {
                        if sub != "" {
                            dirs.push(p)
                        } else if ["lml", "mods", "plugins"].contains(&low.as_str()) {
                            return Err(tf("Dossier tiers : {}", &[&rel]).into());
                        }
                        continue;
                    }
                    let old = placed.iter().find(|(n, _)| n.eq_ignore_ascii_case(&rel));
                    let ours = match old {
                        Some((n, h)) => n == INI || hash(&fs::read(&p)?) == *h,
                        None => false,
                    };
                    if ours {
                        continue;
                    }
                    if let Some((n, h)) = manifest().find(|(n, _)| n.eq_ignore_ascii_case(&rel)) {
                        if n != INI
                            && hash(&fs::read(&p)?) != h
                            && !(repair && self.home().join("managed").is_file())
                        {
                            return Err(tf(
                                "Empreinte différente : {}. Vérifie le conflit avant de réparer.",
                                &[&rel],
                            )
                            .into());
                        }
                    } else if (sub != "" && !low.ends_with(".log") && !low.ends_with(".txt"))
                        || (sub == ""
                            && [".asi", ".dll", ".exe", ".lua"]
                                .iter()
                                .any(|x| low.ends_with(x))
                            && !allow.split_whitespace().any(|x| x == low))
                    {
                        return Err(tf("Fichier tiers à vérifier : {}", &[&rel]).into());
                    }
                }
            }
        }
        Ok(())
    }
    fn verify(&self) -> R<String> {
        self.check(false)?;
        for (n, h) in manifest() {
            let p = self.dir.join(n);
            if !p.is_file() {
                return Err(tf("Absent : {}", &[&n]).into());
            }
            if n != INI && hash(&fs::read(p)?) != h {
                return Err(
                    "Une version plus ancienne du mod est en place. Installe le mod.".into(),
                );
            }
        }
        Ok("Mod vérifié : tous les fichiers sont en place.".into())
    }
    fn install(&self, c: &Config, repair: bool) -> R<String> {
        idle()?;
        self.check(repair)?;
        #[cfg(not(test))]
        compatible(&self.dir)?;
        let sh = hook()?;
        let mut z = zip::ZipArchive::new(Cursor::new(PACK))?;
        let mut sz = zip::ZipArchive::new(Cursor::new(sh.as_slice()))?;
        let mut files = vec![];
        let mut s = self.current();
        for (n, h) in manifest() {
            let mut b = if [SHR, DLL].contains(&n) {
                unzip(&mut sz, &format!("bin/{n}"))?
            } else {
                unzip(&mut z, n)?
            };
            if hash(&b) != h {
                return Err(tf("Pack invalide : {}", &[&n]).into());
            }
            if n == INI {
                let template = String::from_utf8(b)?;
                if !s.contains("[Net]")
                    || !s.contains("[Keys]")
                    || value(&s, "ListServer").is_none()
                {
                    s = template
                }
                b = c.render(&s)?.into_bytes()
            }
            files.push((n, b))
        }
        self.backup()?;
        idle()?;
        let stamp = self.home().join("avant").join(now().to_string());
        files.sort_by_key(|(n, _)| *n == DLL);
        for (n, b) in files {
            let p = self.dir.join(n);
            if p.try_exists()? {
                let old = fs::read(&p)?;
                if old == b {
                    continue;
                }
                put(&stamp.join(n), &old)?
            }
            put(&p, &b)?;
            log(&tf("Installation {}", &[&n]));
            if n == INI {
                put(&self.saved(), &b)?
            }
        }
        // Fichiers de l'ancienne version du mod qui n'existent plus dans la nouvelle.
        for (n, h) in self.placed() {
            let p = self.dir.join(&n);
            let gone = manifest().all(|(m, _)| !m.eq_ignore_ascii_case(&n));
            if gone && p.is_file() && hash(&fs::read(&p)?) == h {
                fs::remove_file(p)?;
                log(&tf("Retrait {}", &[&n]));
            }
        }
        self.verify()?;
        let list = include_bytes!("../hashes");
        put(&self.home().join("fichiers.txt"), list)?;
        put(&self.home().join("managed"), MOD.as_bytes())?;
        Ok("Mod activé et vérifié, réglages enregistrés.".into())
    }
    fn remove(&self) -> R<String> {
        idle()?;
        self.check(false)?;
        let mut list = self.placed();
        list.extend(manifest().map(|(n, h)| (n.into(), h.into())));
        list.sort_by_key(|(n, _)| n != DLL);
        for (n, _) in &list {
            let p = self.dir.join(n);
            if p.try_exists()? {
                let b = fs::read(&p)?;
                if n == INI {
                    put(&self.saved(), &b)?
                } else if !list.iter().any(|(m, h)| m == n && *h == hash(&b)) {
                    return Err(n.as_str().into());
                }
                fs::remove_file(p)?;
                log(&tf("Retrait {}", &[&n]))
            }
        }
        self.check(false)?;
        for (n, _) in &list {
            if self.dir.join(n).try_exists()? {
                return Err(tf("Retrait incomplet : {}", &[&n]).into());
            }
        }
        Ok("Mod désactivé. Tes réglages et tes sauvegardes sont conservés.".into())
    }
    /// `start` laisse le temps d'annuler : une fois l'ordre envoyé à la boutique, il est trop tard.
    fn launch(&self, online: bool, start: impl FnOnce() -> bool) -> R<String> {
        idle()?;
        self.valid()?;
        let found = detect();
        if found
            .iter()
            .any(|(p, i)| *i == self.store && p != &self.dir)
            && !found.contains(&(self.dir.clone(), self.store))
        {
            return Err("Le dossier ne correspond pas à la plateforme.".into());
        }
        let mut run = match self.store {
            0 => {
                let ep = P::from(env::var_os("LOCALAPPDATA").unwrap())
                    .join("Epic Games/Launcher/EpicGamesLauncher.exe");
                let mut c = if ep.is_file() {
                    cmd(ep)
                } else {
                    let mut exe = cmd(sys("rundll32.exe"));
                    exe.arg("url.dll,FileProtocolHandler");
                    exe
                };
                c.arg("com.epicgames.launcher://apps/Heather?action=launch&silent=true");
                c
            }
            1 => {
                let mut c = cmd(steam().ok_or("Steam introuvable")?.join("steam.exe"));
                c.args(["-applaunch", "1174180"]);
                c
            }
            _ => cmd(self.dir.join("PlayRDR2.exe")),
        };
        if !start() {
            return Ok(if online {
                "Lancement annulé. Le mod est désactivé."
            } else {
                "Lancement annulé. Le mod est activé."
            }
            .into());
        }
        run.current_dir(&self.dir).spawn()?;
        Ok(if online {
            "Le jeu se lance sans le mod. Choisis Online dans le menu du jeu."
        } else {
            "Le jeu se lance. Charge une sauvegarde Histoire."
        }
        .into())
    }
}
fn open_dir(p: P) -> R<String> {
    fs::create_dir_all(&p)?;
    cmd(sys("explorer.exe")).arg(p).spawn()?;
    Ok("Dossier ouvert.".into())
}
fn init() -> R<()> {
    fs::create_dir_all(data())?;
    let f = data().join("source-mod.zip");
    if !f.exists() {
        put(&f, MODSRC)?
    }
    put(
        &data().join("LICENSE-mod.txt"),
        include_bytes!("../LICENSE"),
    )?;
    Ok(())
}
fn lock(name: &str) -> R<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    Ok(fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .open(data().join(name))
        .map_err(|_| "Une opération est déjà en cours.")?)
}
fn action(game: Game, c: Config, id: usize, restore: P, start: impl FnOnce() -> bool) -> R<String> {
    let _guard = lock("session.lock")?;
    game.valid()?;
    idle()?;
    match id {
        0 => {
            game.install(&c, false)?;
            game.launch(false, start)
        }
        1 => {
            game.remove()?;
            game.launch(true, start)
        }
        2 => game.install(&c, false),
        3 => game.install(&c, true),
        4 => game.verify(),
        5 => game.remove(),
        6 => game.backup(),
        7 => game.restore(&restore),
        8 => open_dir(game.home()),
        _ => open_dir(data()),
    }
}

use winreg::HKEY;
fn main() -> eframe::Result {
    lang::load();
    ui::run(init().err().map(|e| e.to_string()))
}

/// Les tests qui changent l'environnement ou la langue passent l'un après l'autre.
#[cfg(test)]
pub static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths() {
        assert_eq!(
            vdf("\"path\"    \"D:\\\\SteamLibrary\"", "path"),
            vec![r"D:\SteamLibrary"]
        );
        assert_eq!(
            vdf("\"installdir\" \"Red Dead Redemption 2\"", "installdir").len(),
            1
        );
    }
    #[test]
    fn role() {
        let mut c = Config::read("");
        let s="[Coop]\nRunServer=No\nPreferHost=No\nPublic=Yes\nListServer=off\nPing=Yes\n[Keys]\nPing=\n";
        c.host = true;
        let r = c.render(s).unwrap();
        assert!(
            r.contains("RunServer=Yes")
                && r.contains("Public=No")
                && r.contains("Ping=F2")
                && r.contains("Ping=Yes")
                && r.contains("ListServer=\r")
        );
        c.host = false;
        assert!(c.render(&r).unwrap().contains("PreferHost=No"));
    }
    // Un commentaire du modèle cite [Keys] avant la vraie section.
    #[test]
    fn keys() {
        let mut z = zip::ZipArchive::new(Cursor::new(PACK)).unwrap();
        let s = String::from_utf8(unzip(&mut z, INI).unwrap()).unwrap();
        let mut c = Config::read(&s);
        c.keys = KEYS.iter().map(|k| k.1.into()).collect();
        let r = c.render(&s).unwrap();
        assert_eq!(Config::read(&r).keys, c.keys);
        assert!(r.contains("Ping=Yes"));
    }
    #[test]
    fn cycle() -> R<()> {
        let _alone = ALONE.lock();
        let base = env::temp_dir().join(format!("frontier-essai-{}", now()));
        fs::create_dir(&base)?;
        env::set_var("LOCALAPPDATA", &base);
        env::set_var("MOCK_GAME", "1");
        init()?;
        let dir = base.join("jeu");
        fs::create_dir(&dir)?;
        for n in ["RDR2.exe", "common_0.rpf"] {
            put(&dir.join(n), b"simulation")?
        }
        put(&profiles().join("test/SRDR30001"), b"avant")?;
        if let Ok(p) = env::var("HOOK_TEST") {
            fs::copy(p, data().join("ScriptHook.zip"))?;
        }
        let g = Game { dir, store: 1 };
        let mut c = initial(&g);
        c.host = true;
        c.name = "Test".into();
        g.install(&c, false)?;
        assert!(initial(&g).host);
        put(&g.dir.join("RDR2Coop.asi"), b"altered")?;
        assert!(g.remove().is_err());
        g.install(&c, true)?;
        fs::remove_file(g.dir.join(SHR))?;
        g.install(&c, true)?;
        put(&g.dir.join("other.asi"), b"unknown")?;
        assert!(g.remove().is_err());
        fs::remove_file(g.dir.join("other.asi"))?;
        g.remove()?;
        assert_eq!(initial(&g).name, "Test");
        assert!(!g.dir.join(DLL).exists());
        c.host = false;
        g.install(&c, false)?;
        assert!(!initial(&g).host);
        let f = fs::read_dir(g.home().join("copies"))?
            .next()
            .unwrap()?
            .path();
        put(&profiles().join("test/SRDR30001"), b"apres")?;
        g.restore(&f)?;
        assert_eq!(fs::read(profiles().join("test/SRDR30001"))?, b"avant");
        // Nouvelle version du mod : l'ancien fichier est remplacé, celui qui a disparu est retiré.
        g.install(&c, false)?;
        let (kept, gone) = (
            g.dir.join("RDR2Coop.asi"),
            g.dir.join("RDR2Coop/ancien.dll"),
        );
        let list = fs::read_to_string(g.home().join("fichiers.txt"))?
            .lines()
            .filter(|l| !l.ends_with(" RDR2Coop.asi"))
            .map(|l| format!("{l}\n"))
            .collect::<String>();
        let v0 = hash(b"v0");
        let list = format!("{list}{v0} RDR2Coop.asi\n{v0} RDR2Coop/ancien.dll\n");
        put(&g.home().join("fichiers.txt"), list.as_bytes())?;
        for remove in [false, true] {
            put(&g.home().join("fichiers.txt"), list.as_bytes())?;
            put(&kept, b"v0")?;
            put(&gone, b"v0")?;
            assert!(g.verify().is_err());
            if remove {
                g.remove()?;
                assert!(!kept.exists() && !gone.exists());
            } else {
                g.install(&c, false)?;
                assert!(hash(&fs::read(&kept)?) != v0 && !gone.exists());
            }
        }
        // Lancement annulé : le mod change bien d'état, mais rien ne démarre.
        for (id, there) in [(1, false), (0, true), (5, false)] {
            let m = action(g.clone(), c.clone(), id, P::new(), || false)?;
            assert_eq!(m.starts_with("Lancement annulé"), id < 2);
            assert_eq!(g.dir.join(DLL).exists(), there);
        }
        // Sans annulation, le programme part : whoami tient ici la place du jeu.
        fs::copy(sys("whoami.exe"), g.dir.join("PlayRDR2.exe"))?;
        let g = Game { store: 2, ..g };
        assert!(action(g, c, 1, P::new(), || true)?.starts_with("Le jeu se lance sans le mod"));
        Ok(())
    }
}

// The version resource is read as data. Never load or execute a candidate game.
#[cfg(not(test))]
fn compatible(dir: &Path) -> R<()> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "version")]
    extern "system" {
        fn GetFileVersionInfoSizeW(name: *const u16, h: *mut u32) -> u32;
        fn GetFileVersionInfoW(name: *const u16, h: u32, size: u32, b: *mut c_void) -> i32;
        fn VerQueryValueW(
            b: *const c_void,
            q: *const u16,
            out: *mut *mut c_void,
            n: *mut u32,
        ) -> i32;
    }
    let p: Vec<u16> = dir
        .join("RDR2.exe")
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let mut dummy = 0;
    // All buffers remain live for the length of the calls; VS_FIXEDFILEINFO uses DWORD fields.
    unsafe {
        let len = GetFileVersionInfoSizeW(p.as_ptr(), &mut dummy);
        if len == 0 || len > 16777216 {
            return Err("Version de RDR2 illisible.".into());
        }
        let mut b = vec![0u32; len.div_ceil(4) as usize];
        let ptr = b.as_mut_ptr().cast();
        let mut out = std::ptr::null_mut();
        let mut n = 0;
        if GetFileVersionInfoW(p.as_ptr(), 0, len, ptr) == 0
            || VerQueryValueW(ptr, [92, 0].as_ptr(), &mut out, &mut n) == 0
            || n < 16
            || out.is_null()
        {
            return Err("Version du jeu inconnue.".into());
        }
        let fields = std::slice::from_raw_parts(out.cast::<u32>(), 4);
        if fields[0] != 0xFEEF04BD || fields[2] != 65536 || fields[3] >> 16 != 1491 {
            return Err("Version non testée : Coop limitée à RDR2 1.0.1491.x.".into());
        }
    }
    Ok(())
}
/// Millisecondes Unix vers l'heure locale de Windows.
fn stamp(ms: &str, long: bool) -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn FileTimeToLocalFileTime(utc: *const u64, local: *mut u64) -> i32;
    }
    let Ok(t) = ms.parse::<u64>() else {
        return "Copie locale".into();
    };
    let utc = (t + 11_644_473_600_000) * 10_000;
    let mut local = utc;
    // FILETIME : deux DWORD, soit un u64 petit-boutiste sur Windows.
    unsafe { FileTimeToLocalFileTime(&utc, &mut local) };
    let t = (local / 10_000) as i64 - 11_644_473_600_000;
    let (h, mi) = (t / 3_600_000 % 24, t / 60_000 % 60);
    let days = t / 86_400_000 + 719468;
    let era = days / 146097;
    let d = days % 146097;
    let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let k = d - (365 * y + y / 4 - y / 100);
    let m = (5 * k + 2) / 153;
    let day = k - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = era * 400 + y + if month <= 2 { 1 } else { 0 };
    let en = lang::english();
    if !long {
        // Jour et mois écrits dans l'ordre ISO en anglais : 12/04 y serait ambigu.
        return if en {
            format!("{month:02}-{day:02} {h:02}:{mi:02}")
        } else {
            format!("{day:02}/{month:02} {h:02}:{mi:02}")
        };
    }
    let names = if en {
        "January February March April May June July August September October November December"
    } else {
        "janvier février mars avril mai juin juillet août septembre octobre novembre décembre"
    };
    let name = names.split(' ').nth(month as usize - 1).unwrap_or("");
    format!("{day} {name} {year}, {h:02}:{mi:02}")
}
