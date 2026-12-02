# Opela — shell

Bureau, barre des tâches et menu démarrer d'Opela.

Sous-module `apps/shell` d'[Opela](https://github.com/Linux-LMD/opela). Cette branche (`rust-slint`)
migre le shell de C++/Qt6/QML vers **Rust et Slint**.

```
git clone --recurse-submodules https://github.com/Linux-LMD/opela.git
```

## État de la migration

| Élément | C++/QML (`src/`, `qml/`) | Rust/Slint (`src/*.rs`, `ui/`) |
| --- | --- | --- |
| Bureau : icônes, grille, sélection, glisser-déposer | oui | oui |
| Barre : lanceur, horloge, bord, flottante, alignement | oui | oui |
| Menu démarrer et menu contextuel (souris, clavier) | oui | oui |
| Réglages `desktop.ini` suivis en direct | oui | oui (relecture toutes les 500 ms) |
| Thème clair/sombre/auto, accent, fond d'écran | oui | oui |
| Coins arrondis et taille du texte des réglages | non | non |

Le C++ reste dans l'arbre et reste la cible CMake du dépôt principal tant que le shell Rust n'est pas
validé dans la VM de test ; il sera supprimé ensuite.

## Architecture

- `src/host.rs` : surfaces wlr-layer-shell (`smithay-client-toolkit`) dessinées par le rendu logiciel
  de Slint dans des tampons `wl_shm` ; pointeur et clavier renvoyés à Slint. Slint n'a pas de backend
  layer-shell : la plateforme Slint est personnalisée et la boucle d'événements est celle de calloop.
- `src/app.rs` : les trois fenêtres (bureau, barre, menu), menus, réglages, horloge.
- `src/desktop.rs`, `src/grid.rs` : modèle des icônes et placement sur la grille.
- `src/settings.rs` : lecture et écriture de `<config>/opela/desktop.ini` (format `QSettings`,
  partagé avec Paramètres et le compositeur).
- `src/theme.rs`, `src/clock.rs`, `src/launcher.rs` : thème, texte de l'horloge, lancement des applications.
- `ui/*.slint` : interface (`theme.slint` reprend `libs/opela/style/qml/Theme.qml`).

Le menu est une surface layer créée à l'ouverture et détruite à la fermeture.

## Construire et lancer

```
cargo build --release
cargo test
```

Le shell exige un compositeur avec `zwlr_layer_shell_v1` (celui d'Opela, sway, labwc…) ; WSLg n'en a
pas. Pour l'essayer dans une fenêtre, depuis la racine du dépôt principal :

```
build/dev/apps/compositor/opela-compositor -s apps/shell/target/release/opela-shell
```

Contrôle visuel hors écran (écrit `desktop.ppm`, `panel.ppm`, `menu.ppm`) :

```
OPELA_SNAPSHOT_DIR=/tmp/snap cargo test snapshot -- --ignored
```

## Limites connues

- Échelle d'écran fixée à 1 (le réglage `display/scale` n'est pas encore appliqué côté client).
- Pas de curseur propre : le compositeur affiche le sien.
- L'horloge suit `LC_ALL`, `LC_TIME` puis `LANG` comme Qt, mais ne connaît que le français ; toute autre langue donne l'anglais.
- La police « Inter » doit être installée ; sinon Slint prend une police par défaut.
- Slint est sous GPL-3.0 ou licence Slint royalty-free : le crate est donc déclaré en GPL-3.0-only.
