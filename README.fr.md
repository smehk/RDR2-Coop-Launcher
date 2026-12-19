<p align="center">
  <img src="./assets/readme/hero-fr.webp" width="100%" alt="RDR2 Coop Launcher : joue l'histoire de Red Dead Redemption 2 avec un ami. Un cow-boy se repose près de son cheval devant un soleil bas, un second cavalier arrive.">
</p>

<p align="center"><a href="README.md">English</a> &nbsp;|&nbsp; <b>Français</b></p>

<p align="center">
  Un petit launcher Windows pour le mod non officiel <a href="https://github.com/BigCheeseThe3st/rdr2-coop">rdr2-coop</a>.<br>
  Il s'occupe de l'installation, des réglages et de tes sauvegardes. Toi, tu montes en selle.
</p>

<p align="center">
  <a href="https://github.com/smehk/RDR2-Coop-Launcher/releases"><img src="./assets/readme/download-fr.webp" width="420" alt="Télécharger pour Windows"></a>
</p>

<p align="center">
  <img src="./assets/readme/wall-fr.webp" width="100%" alt="Deux vraies captures du launcher : l'accueil avec les boutons Coop et Online, et la page des réglages.">
</p>

<h2><img src="./assets/readme/title-trails-fr.webp" width="100%" alt="Deux boutons, deux pistes"></h2>

Le mod ne doit jamais se trouver dans le dossier du jeu quand tu joues en ligne. Le launcher s'en charge : chaque bouton met le jeu dans le bon état avant de le lancer.

<p align="center">
  <img src="./assets/readme/trails-fr.webp" width="100%" alt="Red Dead Coop histoire installe et contrôle le mod, puis lance l'histoire à deux. Red Dead Online retire le mod, puis lance le jeu standard.">
</p>

<h2><img src="./assets/readme/title-ride-fr.webp" width="100%" alt="Chevaucher à deux"></h2>

**Avant de commencer, il faut à chaque joueur :**

- Windows 10 ou 11, 64 bits
- Red Dead Redemption 2 sur PC, version 1.0.1491.x, acheté sur Steam, Epic Games ou Rockstar
- Une sauvegarde Histoire, de préférence au chapitre 2 ou après
- Une connexion Internet pour la première installation

**Ensuite :**

1. Les deux joueurs téléchargent la même version depuis les [Releases](https://github.com/smehk/RDR2-Coop-Launcher/releases) et l'ouvrent.
2. L'un choisit **Hébergeur**, l'autre **Invité**. Prenez deux pseudos différents.
3. Les deux cliquent sur **Red Dead Coop histoire**, puis **Installer le mod et lancer le jeu** (ensuite, simplement **Lancer le jeu**), et chargent une sauvegarde Histoire.
4. L'hébergeur appuie deux fois sur <kbd>F10</kbd>, ouvre **Session**, puis **Copy my join code**, et envoie le code en privé.
5. L'invité copie le code, appuie deux fois sur <kbd>F10</kbd>, puis choisit **Join with the code I copied**.

<h2><img src="./assets/readme/title-features-fr.webp" width="100%" alt="Dans les sacoches"></h2>

- **Il trouve ton jeu.** Les installations Steam, Epic Games et Rockstar sont détectées toutes seules.
- **Il protège tes sauvegardes.** Ta progression Histoire est copiée avant chaque installation, et peut être restaurée.
- **Il contrôle chaque fichier.** Tous les fichiers du mod sont comparés à des empreintes connues. Ceux qui manquent ou ont changé se réparent.
- **Il simplifie les réglages.** Profil de connexion, missions, monde partagé et touches en jeu, dans un seul menu.
- **Il se met à jour seul.** À chaque ouverture, il cherche une version plus récente sur GitHub, contrôle son empreinte SHA-256 et redémarre dessus. Chaque version contient sa version du mod, mise en place à la prochaine installation.
- **Il laisse changer d'avis.** Le mod s'active ou se désactive sans lancer le jeu, et un lancement s'annule pendant 5 secondes.
- **Il parle français et anglais.** Il suit Windows, et FR / EN en haut à droite permet d'en changer.

<h2><img src="./assets/readme/title-safety-fr.webp" width="100%" alt="Éviter les ennuis"></h2>

> [!WARNING]
> Ne va jamais en ligne avec le mod installé. Lance toujours Red Dead Online depuis le launcher.

- **Privé par défaut.** L'ouverture de ports, la publication de la partie, l'envoi de journaux et les mises à jour automatiques du mod sont désactivés. Le launcher ne crée aucune règle de pare-feu.
- **Alertes antivirus.** Des antivirus ont signalé le chargeur du mod. Le launcher ne modifie jamais les réglages de ton antivirus. Le code source du mod est dans `source-mod.zip` pour que tu puisses le vérifier.
- **Script Hook RDR2 n'est pas inclus.** Son auteur interdit de le redistribuer. Le launcher le télécharge depuis [dev-c.com](https://www.dev-c.com/rdr2/scripthookrdr2/) et contrôle son empreinte SHA-256 avant de l'utiliser.
- **Tes fichiers.** Les réglages, les copies et le journal sont dans `%LOCALAPPDATA%\FrontierCoop`.

<h2><img src="./assets/readme/title-build-fr.webp" width="100%" alt="Compiler"></h2>

Il faut Rust avec la chaîne `x86_64-pc-windows-gnu`.

```sh
cargo build --release
cargo test --release
```

Le programme se trouve dans `target\release\frontier.exe`.

<details>
<summary><b>Notes de compilation et organisation du projet</b></summary>

<br>

- `windres`, fourni par [llvm-mingw](https://github.com/mstorsjo/llvm-mingw), ajoute l'icône. Sans lui, la compilation fonctionne quand même.
- Pour publier une mise à jour, augmente la version dans `Cargo.toml` et `launcher.rc`, puis publie une Release portant ce numéro, avec l'exe joint sous le nom `RDR2-Coop-Launcher.exe`. Les launchers ne voient que les Releases publiques.
- Pour une nouvelle version du mod, remplace aussi `pack.zip`, `hashes` et `source-mod.zip`, et change `MOD` dans `src/main.rs`.
- Le test d'installation utilise un faux dossier de jeu et télécharge Script Hook RDR2. Pour réutiliser une copie existante, donne le chemin de son zip dans `HOOK_TEST`.

| Chemin | Contenu |
| --- | --- |
| `src/main.rs` | Détection, installation, retrait, copies, lancement |
| `src/ui.rs` | Interface |
| `src/lang.rs` | Textes français et anglais |
| `assets/make_assets.py` | Compose les images du launcher |
| `assets/lettering.py` | Dessine les lettres du logo et des titres |
| `assets/make_fonts.py` | Produit la police des titres |
| `assets/readme/make_readme.py` | Compose les images de cette page |
| `pack.zip`, `hashes` | Mod 0.9.2.1 et ses empreintes |
| `source-mod.zip` | Code source du mod |

</details>

<h2><img src="./assets/readme/title-credits-fr.webp" width="100%" alt="Crédits"></h2>

- **Mod :** rdr2-coop 0.9.2.1 de [BigCheeseThe3st](https://github.com/BigCheeseThe3st/rdr2-coop), [GPL v3](LICENSE)
- **Script Hook RDR2 :** Alexander Blade
- **Polices :** [Kelly Slab](assets/OFL-KellySlab.txt) et [Rokkitt](assets/OFL-Rokkitt.txt), SIL Open Font License. La police des titres est une version modifiée de Rokkitt.
- **Illustrations :** réalisées pour ce projet à partir de [photos du domaine public](assets/photos/README.md) d'Erwin E. Smith et de l'autobiographie de Nat Love (1907). Les lettres du logo ont été dessinées pour ce projet.
- **Launcher :** [GNU GPL v3](LICENSE)

Ce projet n'est ni affilié à Rockstar Games ou Take-Two Interactive, ni approuvé par eux. Red Dead Redemption et Red Dead Online sont des marques de leur propriétaire. Il faut posséder le jeu.

<p align="center">
  <img src="./assets/readme/farewell-fr.webp" width="100%" alt="À bientôt sur la piste. Projet de fan non officiel. Le jeu n'est pas fourni.">
</p>
