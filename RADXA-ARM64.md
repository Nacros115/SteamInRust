# SteamInRust sur Linux ARM64 (Radxa Dragon Q6A)

Branche basée sur SteamInRust 0.30.1 de [madonchik123](https://github.com/madonchik123/SteamInRust). Testée sous Fedora 42.

- **Fenêtres Linux :** Wayland et X11 activés.
- **Jouer :** les jeux passent par le client Steam officiel, ouvert en arrière-plan, qui choisit Proton (et FEX sur ARM64).
- **Installer :** la demande est transmise à Steam.
- **État de Steam :** lu dans le fichier pid, le journal de connexion et `/proc` (`crates/client/src/steam_linux.rs`), car `registry.vdf` ne le donne pas.

Testé : Resident Evil 4, avec Steam fermé puis déjà ouvert. **Pas encore testés :** les boutons Installer et Arrêter, et les autres jeux.

```
cargo build --release -p steam-rs
```

Steam est cherché dans `$STEAMINRUST_STEAM`, puis `~/.local/bin/steam-arm64`, `/usr/bin/steam` et `/usr/games/steam`.

Licence : GPL-3.0, comme le projet d'origine (voir `LICENSE` et `LICENSE-MIT-HISTORICAL`).
