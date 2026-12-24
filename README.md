# RPG Combat

Mini RPG en Rust jouable dans le terminal ou dans une interface graphique bêta. Crée un héros, forme une équipe, explore, combats des monstres et fais progresser tes personnages.

## Choisir au démarrage

Lance le jeu depuis le dossier du projet :

```powershell
cargo run
```

Un menu te demande ensuite de choisir :

1. **Terminal**
2. **Interface graphique (bêta)**

## Lancer directement un mode

Terminal :

```powershell
cargo run -- --terminal
```

Interface graphique (bêta) :

```powershell
cargo run -- --desktop
```

## Commandes utiles

Vérifier que le projet compile :

```powershell
cargo check
```

Formater le code Rust :

```powershell
cargo fmt
```

## Ce que l'application permet

- Créer un personnage parmi huit classes de départ et recruter jusqu'à trois compagnons à la taverne. Le joueur choisit les actions de chaque membre.
- Partir à l'aventure avec des rencontres aléatoires ou choisir un combat et son niveau dans l'arène.
- Combattre au tour par tour : la vitesse détermine l'ordre d'action; les attaques peuvent toucher, rater, être bloquées ou faire un coup critique.
- Gagner de l'expérience et de l'or, monter jusqu'au niveau 100, débloquer des compétences et améliorer celles-ci en les utilisant.
- Visiter les lieux du village : auberge, église, boutique, taverne et guilde pour se reposer, ranimer, acheter, recruter, gérer l'équipement et choisir un métier secondaire.
- Trouver des objets après les combats, les utiliser sur un membre de l'équipe et transférer le butin à la guilde.
- Sauvegarder la partie dans `rpg_combat.sav`.

## Touches utiles

- `Alt+1` : carte; `Alt+2` : équipe; `Alt+3` : sac.
- `Ctrl+S` : sauvegarder.
- Les boutons `A−` et `A+` changent la taille du texte.

## Organisation du code

- `src/domain/` contient les règles et les données du RPG : personnages, classes, compétences, objets et combats.
- `src/game/` relie ces règles aux écrans, aux lieux, aux rencontres, aux récompenses et aux sauvegardes.
- `src/game/desktop.rs` construit l'interface graphique bêta avec egui.
- `src/main.rs` démarre l'application.
