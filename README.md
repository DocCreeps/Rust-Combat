# RPG Combat — mini RPG de terminal

Mini RPG de terminal sans dépendance externe. Choisis l'un des huit aventuriers prédéfinis, chacun avec un métier de base différent. Recrute jusqu'à trois autres personnages à la taverne pour former une équipe de quatre. Le joueur choisit lui-même l'action de chaque membre en combat.

## Lancer le jeu

```bash
cargo run
```

Au début, choisis parmi Bran (Épéiste), Yseult (Prêtre), Sile (Voleur), Nara (Érudit), Mira (Danseur), Bastian (Marchand), Edda (Apothicaire) et Rowan (Chasseur). Les sept autres restent disponibles à la taverne. Le recrutement coûte le tarif de base du compagnon, augmenté de 5 or par niveau du héros au-dessus du niveau 1; une recrue rejoint jusqu'à deux niveaux sous le héros et progresse ensuite indépendamment. En aventure, des monstres et leur niveau (à un niveau près du héros) sont tirés au hasard; continuer l'aventure ne demande pas de choisir le prochain adversaire. En arène, tu choisis parmi les monstres débloqués et un niveau de défi, jusqu'au niveau 100. En combat, chaque membre vivant a son propre tour et le joueur décide de son action. Les attaques peuvent rater, être bloquées, toucher normalement ou faire un coup critique. La vitesse détermine l'ordre des tours. L'écran affiche l'initiative et des jauges de PV/PM, ainsi que les états et les KO.

Le niveau maximum est 100. Chaque victoire attribue à tous les membres du groupe la même XP, sans la diviser; le montant vaut `25 + 18 × niveau de l'adversaire`. Chaque niveau demande `100 + 125 × (niveau actuel - 1)` XP, avec le reliquat conservé. Contre des adversaires toujours au niveau du héros, le niveau 10 arrive après environ 45 victoires et le niveau 100 après environ 646; l'aventure varie car les ennemis peuvent avoir un niveau de plus ou de moins. Les niveaux donnent +10 HP max, +2 MP max, +2 attaque, +1 défense, +2 soin et +1 vitesse. Les gains d'or valent de 10 à 18 fois le niveau adverse. Le repos complet du groupe coûte `10 + 3 × (niveau du héros - 1)` or. La boutique permet d'acheter un article pour un membre éligible; le butin trouvé rejoint le sac du héros et peut être transféré à un compagnon à la Guilde.

Le catalogue central contient 38 objets : armes, armures, accessoires, potions, remèdes d'états, fragment de quête et matériaux propres aux dix monstres. Les consommables et matériaux s'empilent par type. L'équipement suit la progression : armes et armures se débloquent aux niveaux 2, 5, 10, 20, 35, 50 et 75. Les grandes potions de vie et de mana sont disponibles au niveau 20, les élixirs au niveau 50. Une victoire donne de l'or et peut donner un objet courant : potion de vie (20 %), potion de mana (15 %), arme (10 %), armure (10 %), accessoire (5 %), remède (5 %) ou aucun (35 %). Avant le niveau 2, les chances d'arme et d'armure donnent une potion de vie à la place. Chaque espèce a en plus son propre matériau de butin et une chance propre de laisser un fragment de sceau. Tout le butin arrive dans le sac du héros; à la Guilde, il peut être transféré à un compagnon. Trois fragments de sceau s'échangent contre 500 or.

Chaque espèce possède une technique spéciale réglée dans le tableau des monstres : dégâts bonus, fréquence d'utilisation, chance d'altération et matériau de butin. Le loup peut empoisonner, le gobelin étourdir, le slime cracher son venin, le sanglier charger, et le dragon brûler sa cible. Le squelette et le golem peuvent aussi se mettre en garde quand leurs PV sont bas. Les monstres utilisent en plus les compétences et l'archétype du métier associé.

L'action gratuite « Se défendre » réduit de moitié les dégâts du prochain coup. Certaines compétences de métier renforcent aussi la défense ou protègent un allié. Les compétences actives sont disponibles dès que le personnage a le niveau requis et possède le métier correspondant. Elles utilisent le tour du personnage et coûtent des MP, sauf les aptitudes d'Inventeur adaptées avec un coût de MP ou un usage limité. Chaque choix de soin, de protection, d'objet et d'attaque appartient au joueur.

La Guilde, accessible pendant la préparation, permet de changer l'équipement, de configurer les compétences de soutien, de choisir un métier secondaire et de transférer objets et équipement entre les membres. À partir du niveau 10, le personnage peut prendre comme secondaire n'importe lequel des autres métiers de base, puis en changer librement à la Guilde. Les compétences actives débloquées des deux métiers sont utilisables; quatre emplacements sont réservés aux compétences de soutien passives. Chaque compétence active gagne automatiquement des rangs à l'usage : il faut 5 utilisations pour passer du rang 1 au rang 2, puis 7, 9, jusqu'à 21 utilisations pour atteindre le rang 10, soit 117 utilisations au total. Les rangs ajoutent de la puissance à l'effet de la compétence. Le menu de combat affiche aussi les utilisations faites vers le prochain rang.

Le choix reprend le principe des métiers secondaires d'OT2 : il ajoute les compétences du métier choisi et 20 % de ses statistiques de départ. Cette version garde la progression par niveau et par utilisation demandée pour le mini-RPG, au lieu de reproduire le système de PC du jeu. Les métiers avancés sont l'Inventeur (niveau 12), le Maître d'armes (16), le Mage (20) et le Chaman (24). Une fois le niveau atteint, leur licence apparaît à la Guilde; seuls les métiers dont la licence a été obtenue apparaissent ensuite dans le choix secondaire. Chaque métier a deux passifs propres à cette adaptation, débloqués aux niveaux 5 et 8. Ils restent appris si le personnage change ensuite de métier secondaire, et quatre au maximum peuvent être équipés.

| Métier | Compétences actives (noms d'OT2) | Compétences de soutien de cette adaptation |
| --- | --- | --- |
| Épéiste | Taillade agressive, Rempart, Katana apathique, Incitation, Katana revanchard, Lame de Brand | Volonté de fer (niv. 5), Instinct du combat (niv. 8) |
| Prêtre | Soin des blessures, Lumière sacrée, Prière à la Flamme, Sceptre magique, Bouclier protecteur, Résurrection | Résilience (niv. 5), Dévotion (niv. 8) |
| Danseur | Danse du lion, Ruade fatale, Parade du paon, Vent tourbillonnant, Danse du kodachi, Grâce déroutante | Grâce du danseur (niv. 5), Rappel (niv. 8) |
| Marchand | Flèche chanceuse, Repos, Collecte, Feinte, Artifice infernal, Largesse de Bifelgan | Instinct du marchand (niv. 5), Bourse profonde (niv. 8) |
| Érudit | Boule de feu, Analyse, Éclair de génie, Vent glacial, Éclair, Déchaînement élémentaire | Réserve érudite (niv. 5), Concentration élémentaire (niv. 8) |
| Voleur | Nuit noire, Vif pas, Vitriol de hibou, Vol de PV, Attaque sournoise, Jugement d'Aeber | Mains vives (niv. 5), Œil d'aigle (niv. 8) |
| Apothicaire | Art curatif, Glaçon, Thérapie, Hache-éclair, Arsenic, Soins continus | Sagesse des herbes (niv. 5), Second souffle (niv. 8) |
| Chasseur | Tir acéré, Ciblage, Oiseau de foudre, Piège, Dissection, Flèche de Draefendi | Instinct du prédateur (niv. 5), Pas insaisissable (niv. 8) |
| Inventeur | Catapulte modulable, Bottes à ressort, Viseur critique, Flacon explosif, Bobine d'Arkar, Marteau accélérateur | Montage rapide (niv. 5), Pièces de rechange (niv. 8) |
| Maître d'armes | Éclosion armée, Bouclier vengeur, Rugissement céleste, Percée tournante, Danse folâtre, Délivrance | Maîtrise des armes (niv. 5), Inflexible (niv. 8) |
| Mage | Ire, Ardeur, Sort, Sceau d'immortalité, Barrière réflective, Sceau d'infinité | Réserve astrale (niv. 5), Récupération étendue (niv. 8) |
| Chaman | Oraison du feu maudit, Oraison du blizzard, Prière pour la pluie, Danse épurative, Oraison d'éclair, Rituel sacrificiel | Affinité élémentaire (niv. 5), Maîtrise des rituels (niv. 8) |

Les noms des aptitudes actives sont ceux de la version française d'OT2. Le mini RPG en reprend une sélection de six par métier et adapte certains effets au combat contre un seul ennemi. Les aptitudes ne s'affichent qu'après leur déblocage et progressent à l'usage. Les réserves de MP restent limitées : la plupart des aventuriers ne peuvent pas lancer leurs compétences fortes à chaque tour.

Les récupérations emblématiques sont présentes : Repos rend des PV et des MP au Marchand (une fois par combat dans cette adaptation), Vol de PV convertit la moitié des dégâts en soins, Sceptre magique rend des MP sur ses frappes, Art curatif soigne ou ranime un allié, et Bobine d'Arkar restaure 40 % des PV et des MP d'un allié (une fois par combat). Prière pour la pluie rend des MP à un allié (une fois par combat dans cette adaptation). Les PT d'OT2 sont représentés par les MP du mini RPG; les effets collectifs, les altérations et certains bonus sont simplifiés.

## Sauvegarde et limites actuelles

La partie est sauvegardée dans `rpg_combat.sav`, dans le répertoire courant. Le jeu enregistre l'équipe avant un combat, après une victoire et en quittant; au lancement, tu peux continuer ou commencer une nouvelle partie. Le format est versionné, le fichier temporaire sert au remplacement et une copie `.bak` permet une reprise si le fichier principal est absent ou invalide. La sauvegarde contient les personnages, leur progression, leur équipement, leurs compétences et leurs inventaires.

L'équilibrage reste une première passe : les combats d'ouverture et les coûts ont été ajustés après des parcours manuels, mais les niveaux avancés, les longues sessions, les stocks d'objets et les probabilités de butin demandent encore plusieurs parcours complets. Les matériaux propres aux monstres sont collectionnables mais n'ont pas encore d'usage; les fragments de sceau, eux, s'échangent à la Guilde. Les estimations de progression ci-dessus supposent des adversaires au niveau du groupe et ne remplacent pas ces essais.

## Organisation du code

- `src/main.rs` lance le jeu; il ne contient pas les règles ni les menus.
- `src/lib.rs` est la façade du modèle; les règles métier sont regroupées dans `src/domain/`.
- `src/domain/character.rs` définit un personnage. `src/domain/character/` sépare son combat, ses compétences, sa progression et son inventaire.
- `src/domain/jobs/` contient les données de chaque classe. `src/domain/items/catalog.rs` est le tableau unique des objets : type, puissance, niveau requis, prix, disponibilité en boutique et butin.
- `src/game/mod.rs` orchestre la partie. `game/battle/` gère les tours et les emprunts aux membres; `game/world/` contient les rencontres et les modèles de monstres; `game/progression/` distribue les récompenses.
- `game/locations/` contient les bâtiments (Guilde, Auberge, Boutique, Taverne). `game/menus/` contient la création d'équipe, la préparation et l'interface terminal.
- Les tests du modèle et de l'application sont séparés dans `src/tests.rs` et `src/game/tests.rs`.

`game/world/monsters.rs` rassemble les monstres dans un tableau lisible : archétype de combat, niveau de base et statistiques de référence. Au moment de créer une rencontre, les statistiques augmentent avec l'écart entre le niveau du monstre et son niveau de base. La Boutique et les récompenses lisent le même catalogue d'objets, ce qui évite de répéter les prix et les statistiques dans plusieurs fichiers.

## Suivre les propriétaires

- `Character` possède son nom (`String`), ses compétences (`Vec<Skill>`), son inventaire (`Vec<Item>`) et ses équipements (`Option<Item>`).
- Un `Item` a un seul propriétaire. L'équiper le déplace du sac vers l'équipement; une potion est retirée quand elle est consommée. La taverne crée un groupe de personnages; `transfer_item_to` montre le move d'un objet entre deux membres.
- Les profils immuables des métiers sont partagés avec `Rc<ClassProfile>`. Les statistiques, compétences et inventaires restent propres à chaque personnage.
- `Stats` contient seulement des nombres et dérive `Copy`. Les objets contenant une `String` ne sont pas `Copy`.

Cette séparation rend les mutations faciles à suivre : l'attaque reçoit deux emprunts mutables, tandis que les getters prêtent seulement des références immuables.

## `self`, `&self`, `&mut self` et `mut self`

Les formes existent dans le code :

```rust
hero.class();                              // class(&self): lecture
hero.attack(&mut enemy, &mut rng);         // attack(&mut self, &mut Character, ...)
hero.change_secondary_class(Some(Class::Cleric)); // &mut self, métier secondaire au niveau 10
let items = hero.into_inventory();         // self: consomme le personnage et rend son sac
```

Un emprunt `&T` permet de lire. Plusieurs emprunts immuables peuvent coexister. Un emprunt `&mut T` permet de modifier et doit être exclusif pendant sa durée. Les méthodes ordinaires utilisent cette règle directement avant d'introduire une forme de mutabilité intérieure.

Un builder peut prendre `mut self` pour modifier la valeur qu'il possède puis la rendre :

```rust
fn renamed(mut self, new_name: String) -> Self {
    self.name = new_name;
    self
}
```

### Reborrow

Un emprunt mutable peut être reprêté temporairement :

```rust
let target: &mut Character = &mut enemy;
let damage = hero.attack(&mut *target, &mut rng); // emprunt mutable temporaire de target
println!("{damage} dégâts");           // target est à nouveau utilisable ici
```

L'expression `&mut *target` est un reborrow. Le prêt temporaire prend fin à la fin de l'appel.

## Moves, `Copy` et `Clone`

- **Move** : `hero.add_item(item)` transfère la propriété de `item` au personnage. L'ancienne variable ne peut ensuite plus servir.
- **Copy** : copier `Stats` copie ses six nombres. C'est explicite dans le type avec `#[derive(Copy, Clone)]`.
- **Clone** : `String::clone()` duplique le texte alloué; `Rc::clone()` partage le même profil et incrémente son compteur de références. Ce ne sont pas les mêmes coûts.

Une `String` ou un `Vec` est généralement une petite structure sur la stack qui possède un tampon alloué sur le heap. La stack contient aussi les valeurs locales comme les indices et les nombres. Le move d'une `String` déplace son en-tête et transfère son tampon sans recopier son texte. `Box<T>` possède une valeur allouée sur le heap.

## Emprunts qui échouent, puis leur correction

Ces exemples sont volontairement invalides et ne font pas partie des fichiers compilés.

### 1. Utiliser une valeur après son move

```rust,compile_fail
let potion = Item::health_potion();
hero.add_item(potion);                  // potion est déplacée dans hero
println!("{}", potion.name());          // erreur : valeur empruntée après son move
```

Lire avant de transférer la propriété :

```rust
let potion = Item::health_potion();
let name = potion.name().to_owned();
hero.add_item(potion);
println!("{name}");
```

### 2. Modifier pendant qu'une référence immuable est encore utilisée

```rust,compile_fail
let level = &hero;
hero.gain_experience(100);              // emprunt mutable interdit tant que `level` vit
println!("{}", level.level());
```

Terminer la lecture avant la mutation :

```rust
let old_level = hero.level();           // copie de l'entier retourné
hero.gain_experience(100);
println!("avant : {old_level}, après : {}", hero.level());
```

### 3. Créer deux références mutables au même personnage

```rust,compile_fail
let first = &mut hero;
let second = &mut hero;                 // erreur : deux emprunts mutables qui se chevauchent
first.defend();
second.gain_experience(10);
```

N'en garder qu'une, ou utiliser des portées disjointes :

```rust
let player = &mut hero;
player.defend();
player.gain_experience(10);
```

Le compilateur ne prouve pas seulement qu'une référence pointe vers une valeur vivante : le borrow checker empêche aussi les accès incompatibles pendant un même intervalle.

### 4. Renvoyer une référence vers une variable locale

```rust,compile_fail
fn local_name() -> &str {
    let name = String::from("Ari");
    &name                                  // erreur : name disparaît au retour
}
```

Renvoyer une valeur possédée, ou attacher la durée de vie de la référence à un argument :

```rust
fn owned_name() -> String {
    String::from("Ari")
}

fn find_skill<'a>(character: &'a Character, wanted: &str) -> Option<&'a Skill> {
    character.skills().iter().find(|skill| skill.name() == wanted)
}
```

`'a` indique que la compétence retournée ne peut pas vivre plus longtemps que `character`. Dans une méthode dont la sortie emprunte `self`, Rust peut souvent inférer cette relation.

## Pointeurs intelligents et mutabilité intérieure

Les références simples suffisent au combat. Les pointeurs suivants répondent à d'autres besoins; les exemples sont des variations pédagogiques, pas des dépendances nécessaires au jeu.

### `Box<T>` : propriété sur le heap

```rust
let boxed_hero = Box::new(Character::new("Ari", Rc::clone(&profile)));
```

Le `Box` possède le personnage alloué sur le heap. Il est utile quand la taille doit être indirecte ou pour représenter un type récursif. Pour une variable locale ordinaire, `Character` directement est plus simple.

### `Rc<T>` : partage en lecture seule

Le jeu partage le `ClassProfile` avec `Rc<ClassProfile>`. `Rc::clone(&profile)` crée un autre propriétaire partagé sans copier le profil. `Rc` est adapté à ce jeu mono-thread; son compteur n'est pas atomique.

### `Cell<T>` : petit état copiable derrière `&self`

Si une compétence doit compter ses utilisations sans exiger `&mut self`, `Cell` peut stocker un entier copiable :

```rust
use std::cell::Cell;

struct SkillCounter {
    uses: Cell<u32>,
}

impl SkillCounter {
    fn record_use(&self) {
        self.uses.set(self.uses.get() + 1);
    }
}
```

Pour l'état normal d'une compétence, `&mut self` reste plus direct. `Cell` est utile lorsque l'API doit garder `&self`.

### `RefCell<T>` : vérification des emprunts à l'exécution

Un journal partagé par plusieurs parties d'un combat pourrait employer `Rc<RefCell<Vec<String>>>` :

```rust
use std::cell::RefCell;
use std::rc::Rc;

let log = Rc::new(RefCell::new(Vec::<String>::new()));
let logger_for_hero = Rc::clone(&log);
logger_for_hero.borrow_mut().push("Ari attaque".to_owned());
```

`RefCell` applique les règles d'emprunt à l'exécution : un `borrow_mut()` simultané à un `borrow()` incompatible provoque une panique. Quand c'est possible, une fonction recevant `&mut Vec<String>` est plus simple et vérifiée à la compilation. `RefCell` ne doit pas servir à contourner sans raison le borrow checker.

## Exercices

1. Ajoute une compétence de défense ou un effet temporaire, puis compare une mutation avec `&mut self` à une variante `Cell`.
2. Fais échanger une potion entre deux personnages avec `transfer_item_to`; explique pourquoi le sac source ne contient plus l'objet.
3. Ajoute un accessoire qui augmente une statistique et vérifie que le maximum de HP ou de MP reste une borne.
4. Ajoute une méthode de recherche de compétence qui retourne `Option<&Skill>` et note pourquoi sa référence dépend du personnage.
5. Essaie les exemples `compile_fail` séparément avec `rustc`, puis reformule le message d'erreur avec tes mots.
