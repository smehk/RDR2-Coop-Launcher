// Mise à jour du launcher : la dernière Release GitHub remplace l'exe. Le mod est dans l'exe, il suit donc.
use super::*;
use std::{thread::sleep, time::Duration};

const FILE: &str = "RDR2-Coop-Launcher.exe";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub enum News {
    Loading(String),
    Ready(String),
    Blocked(String),
    Done,
}

/// Adresse de la dernière Release, et début obligatoire du lien de téléchargement.
#[cfg(not(feature = "shot"))]
fn source() -> Option<(String, String)> {
    let repo = "smehk/RDR2-Coop-Launcher";
    Some((
        format!("https://api.github.com/repos/{repo}/releases/latest"),
        format!("https://github.com/{repo}/releases/download/"),
    ))
}
/// Les versions de contrôle ne consultent qu'un serveur d'essai, s'il est indiqué.
#[cfg(feature = "shot")]
fn source() -> Option<(String, String)> {
    let base = env::var("FRONTIER_MAJ").ok()?;
    Some((format!("{base}/latest"), format!("{base}/")))
}

fn number(s: &str) -> Option<Vec<u32>> {
    let s = s.trim_start_matches('v');
    s.split('.').map(|n| n.parse().ok()).collect()
}
/// Version, lien et empreinte de la Release, si elle est plus récente que ce launcher.
fn newer(json: &str, from: &str) -> Option<(String, String, String)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = v["tag_name"].as_str()?;
    if number(tag)? <= number(VERSION)? {
        return None;
    }
    let file = v["assets"].as_array()?.iter().find(|a| a["name"] == FILE)?;
    let url = file["browser_download_url"].as_str()?;
    let sum = file["digest"].as_str()?.strip_prefix("sha256:")?;
    let name = tag.trim_start_matches('v').to_string();
    url.starts_with(from)
        .then(|| (name, url.into(), sum.into()))
}
/// Windows laisse renommer un exe ouvert : l'ancien reste à côté jusqu'au prochain démarrage.
fn swap(exe: &Path, new: &[u8]) -> R<()> {
    let (fresh, old) = (exe.with_extension("nouveau"), exe.with_extension("ancien"));
    let _ = fs::remove_file(&old);
    let done = fs::write(&fresh, new).and_then(|_| {
        fs::rename(exe, &old)?;
        fs::rename(&fresh, exe).inspect_err(|_| {
            let _ = fs::rename(&old, exe);
        })
    });
    if done.is_err() {
        let _ = fs::remove_file(&fresh);
    }
    Ok(done?)
}
/// Sans réseau ou sans nouveauté, il ne se passe rien.
pub fn look(tell: impl Fn(News)) -> R<()> {
    let exe = env::current_exe()?;
    let old = exe.with_extension("ancien");
    if old.exists() {
        // L'ancienne version peut mettre un instant à se fermer.
        for _ in 0..50 {
            if fs::remove_file(&old).is_ok() {
                tell(News::Done);
                break;
            }
            sleep(Duration::from_millis(100));
        }
    }
    let Some((api, from)) = source() else {
        return Ok(());
    };
    let _guard = lock("maj.lock")?;
    let json = String::from_utf8(fetch(&api, "2000000", "20", "")?)?;
    let Some((name, url, sum)) = newer(&json, &from) else {
        return Ok(());
    };
    // Déjà cette version, même si son numéro interne n'a pas suivi : surtout ne pas boucler.
    if hash(&fs::read(&exe)?) == sum {
        return Ok(());
    }
    tell(News::Loading(name.clone()));
    let done = fetch(&url, "300000000", "900", "").and_then(|b| {
        if hash(&b) != sum {
            return Err("Empreinte de la mise à jour différente.".into());
        }
        swap(&exe, &b)
    });
    match done {
        Ok(_) => {
            log(&tf("Launcher {} installé.", &[&name]));
            tell(News::Ready(name));
        }
        Err(e) => {
            log(&tf("Arrêt : {}", &[&tr(&e.to_string())]));
            tell(News::Blocked(name));
        }
    }
    Ok(())
}
pub fn restart() -> R<()> {
    Command::new(env::current_exe()?).spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release() {
        let from = "https://github.com/x/releases/download/";
        let json = |tag: &str, url: &str| {
            format!(
                r#"{{"tag_name":"{tag}","assets":[{{"name":"{FILE}","digest":"sha256:ab","browser_download_url":"{url}"}}]}}"#
            )
        };
        let good = format!("{from}v99/{FILE}");
        assert_eq!(newer(&json("v99.0.0", &good), from).unwrap().0, "99.0.0");
        // Ni version égale, ni version plus ancienne, ni numéro illisible, ni autre adresse.
        for (tag, url) in [
            (VERSION, good.as_str()),
            ("v1.0.0", &good),
            ("essai", &good),
            ("v99.0.0", "https://ailleurs.example/a.exe"),
        ] {
            assert!(newer(&json(tag, url), from).is_none(), "{tag} {url}");
        }
        assert!(number("1.10.0") > number("1.9.9"));
        assert!(include_str!("../launcher.rc").contains(&format!("\"{VERSION}\"")));
    }
    #[test]
    fn replace() -> R<()> {
        let dir = env::temp_dir().join(format!("frontier-maj-{}", now()));
        fs::create_dir(&dir)?;
        let exe = dir.join("a b.exe");
        fs::write(&exe, b"un")?;
        swap(&exe, b"deux")?;
        assert_eq!(fs::read(&exe)?, b"deux");
        assert_eq!(fs::read(dir.join("a b.ancien"))?, b"un");
        swap(&exe, b"trois")?;
        assert_eq!(fs::read_dir(&dir)?.count(), 2);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
