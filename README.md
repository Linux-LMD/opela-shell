# Opela — shell

Bureau, barre des tâches et menu démarrer d'Opela.

Sous-module `apps/shell` d'[Opela](https://github.com/Linux-LMD/opela), écrit en **Rust et Slint**.

```
git clone --recurse-submodules https://github.com/Linux-LMD/opela.git
```

## Architecture

- `src/host.rs` : surfaces wlr-layer-shell (`smithay-client-toolkit`) dessinées par le rendu logiciel
  de Slint dans des tampons `wl_shm` ; pointeur et clavier renvoyés à Slint. Slint n'a pas de backend
  layer-shell : la plateforme Slint est personnalisée et la boucle d'événements est celle de calloop.
- `src/app.rs` : les trois fenêtres (bureau, barre, menu), menus, réglages, horloge.
- `src/desktop.rs`, `src/grid.rs` : modèle des icônes et placement sur la grille.
- Réglages, thème et lancement des applications viennent du crate partagé `opela` (`libs/`).
- `src/clock.rs` : texte de l'horloge.
- `ui/*.slint` : interface (les design tokens viennent de la bibliothèque Slint `@opela`).

Le menu est une surface layer créée à l'ouverture et détruite à la fermeture.

## Construire et lancer

Depuis la racine du dépôt principal :
```
cargo build --release -p opela-shell
cargo test -p opela-shell
```

Le shell exige un compositeur avec `zwlr_layer_shell_v1` (celui d'Opela, sway, labwc…) ; WSLg n'en a
pas. Pour l'essayer dans une fenêtre, depuis la racine du dépôt principal :

```
just run-nested release
```

Contrôle visuel hors écran (écrit `desktop.ppm`, `panel.ppm`, `menu.ppm`) :

```
OPELA_SNAPSHOT_DIR=/tmp/snap cargo test -p opela-shell snapshot -- --ignored
```

## Limites connues

- Échelle d'écran fixée à 1 (le réglage `display/scale` n'est pas encore appliqué côté client).
- Pas de curseur propre : le compositeur affiche le sien.
- L'horloge suit `LC_ALL`, `LC_TIME` puis `LANG`, mais ne connaît que le français ; toute autre langue donne l'anglais.
- La police « Inter » doit être installée ; sinon Slint prend une police par défaut.
- Slint est sous GPL-3.0 ou licence Slint royalty-free : le crate est donc déclaré en GPL-3.0-only.
