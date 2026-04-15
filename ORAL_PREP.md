# Préparation oral — IA MiniGame (Rust)
> 7-8 min — ESIEE OUAP-4333E
> Parler dans CET ORDRE — c'est l'ordre dans lequel le code a été écrit

---

## PLAN CHRONOLOGIQUE

```
1. "D'abord j'ai posé les règles communes à tous les jeux"  → game/mod.rs
2. "Ensuite j'ai défini ce qu'est une IA"                   → agent/mod.rs
3. "Ensuite j'ai codé le Morpion"                           → game/tictactoe.rs
4. "Ensuite j'ai codé l'IA Minimax"                         → agent/minimax.rs
5. "Et j'ai tout branché dans le terminal"                  → main.rs
```

---

## ÉTAPE 1 — game/mod.rs : les règles communes

### `pub` — c'est quoi ?

```rust
pub trait Game { ... }
pub struct Reward(pub f64);
pub enum GameError { ... }
```

> **Ce que tu dis :**
> "`pub` ça veut dire public — ce code est accessible depuis les autres fichiers.
> En Rust, par défaut tout est privé. Si je n'écris pas `pub`, le Morpion
> ne pourrait pas utiliser le trait `Game` défini ici.
> C'est une bonne pratique : on expose seulement ce qui doit l'être."

---

### `GameError` — l'enum des erreurs

```rust
#[derive(Debug)]
pub enum GameError {
    IllegalAction,
    GameAlreadyOver,
}
```

> **Ce que tu dis :**
> "J'ai créé un `enum` pour représenter les erreurs possibles.
> Un `enum` c'est un type qui ne peut prendre qu'une valeur parmi une liste fixe.
> Ici soit c'est `IllegalAction` (coup illégal), soit `GameAlreadyOver` (partie finie).
> `#[derive(Debug)]` demande au compilateur de générer automatiquement
> le code pour afficher cet enum — utile pour déboguer."

---

### `Reward` — le newtype

```rust
pub struct Reward(pub f64);
```

> **Ce que tu dis :**
> "`Reward` c'est ce qu'on appelle un newtype en Rust — une struct avec un seul champ.
> J'aurais pu utiliser directement un `f64` (nombre à virgule flottante),
> mais en l'enveloppant dans `Reward`, le compilateur m'empêche de confondre
> une récompense avec n'importe quel autre nombre.
> `Reward(1.0)` c'est une victoire, `Reward(-1.0)` une défaite, `Reward(0.0)` un nul."

---

### Le trait `Game` — le contrat

```rust
pub trait Game {
    type State: Clone;
    type Action: Clone;

    fn state(&self) -> &Self::State;
    fn legal_actions(&self) -> Vec<Self::Action>;
    fn step(&mut self, action: Self::Action) -> Result<Reward, GameError>;
    fn is_terminal(&self) -> bool;
    fn reset(&mut self);
}
```

> **Ce que tu dis :**
> "Un `trait` c'est un contrat. Tout jeu qui veut fonctionner avec mon IA
> doit respecter ce contrat : avoir un état, des actions légales,
> pouvoir appliquer un coup, savoir si la partie est finie, se réinitialiser.
> C'est comme une interface en Java, mais plus puissant."

**`type State: Clone` — c'est quoi ?**
> "Ce sont des types associés. Chaque jeu définit lui-même ce que c'est
> que son 'état' et ses 'actions'. Pour le Morpion, l'état c'est un tableau
> de 9 cases et une action c'est un numéro de 0 à 8.
> Le `: Clone` après `State` c'est une contrainte — l'état doit être clonable,
> c'est-à-dire copiable. C'est obligatoire parce que le Minimax va devoir
> copier l'état pour explorer les branches sans modifier l'original."

**`&self` vs `&mut self` — c'est quoi ?**
> "`&self` veut dire 'j'emprunte le jeu en lecture seule, je ne le modifie pas'.
> `&mut self` veut dire 'j'emprunte le jeu en écriture, je vais le modifier'.
> `step()` prend `&mut self` parce qu'il modifie le plateau.
> `state()` prend `&self` parce qu'il lit seulement.
> Rust vérifie ça à la compilation — impossible de modifier accidentellement
> quelque chose qu'on voulait juste lire."

**`Result<Reward, GameError>` — c'est quoi ?**
> "`Result` c'est le type de retour quand une fonction peut échouer.
> Soit elle retourne `Ok(Reward(...))` si tout s'est bien passé,
> soit elle retourne `Err(GameError::IllegalAction)` si le coup était illégal.
> En Rust il n'y a pas d'exceptions comme en Java — les erreurs sont
> dans le type de retour. Le compilateur force l'appelant à gérer les deux cas."

---

## ÉTAPE 2 — agent/mod.rs : ce qu'est une IA

```rust
use crate::game::Game;

pub trait Agent<G: Game> {
    fn choose_action(&self, state: &G::State) -> G::Action;
}
```

**`use crate::game::Game` — c'est quoi ?**
> "`use` c'est l'import en Rust. `crate` désigne le projet courant.
> Je dis : 'va chercher le trait `Game` dans le fichier `game/mod.rs`
> de ce projet'. Sans ce `use`, Rust ne saurait pas ce que `Game` veut dire ici."

**`Agent<G: Game>` — c'est quoi ?**
> "C'est un générique contraint. `G` c'est un paramètre de type —
> comme un paramètre de fonction, mais pour les types.
> `: Game` c'est la contrainte : G doit être un type qui implémente le trait `Game`.
> Ça veut dire que `Agent` fonctionne avec n'importe quel jeu —
> le Morpion, le Puissance 4, les Échecs — sans modifier le code de l'agent.
> J'écris l'IA une seule fois et elle marche partout."

> **Ce que tu dis en résumé :**
> "J'ai défini ce qu'est une IA : quelque chose qui, étant donné un état de jeu,
> choisit une action. Peu importe le jeu, tant qu'il respecte le contrat `Game`."

---

## ÉTAPE 3 — game/tictactoe.rs : le Morpion

### C'est quoi un `enum` ?

```rust
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Empty,
    X,
    O,
}
```

> **Ce que tu dis :**
> "Un `enum` c'est un type qui ne peut prendre qu'une valeur parmi une liste fixe.
> Une case du plateau ne peut être QUE vide, X ou O — rien d'autre.
> Le compilateur le garantit. En C j'aurais utilisé des entiers 0, 1, 2,
> et rien ne m'empêcherait d'écrire 42 par accident. En Rust c'est impossible.
>
> `Copy` veut dire que la valeur se copie automatiquement comme un entier —
> pas besoin d'appeler `.clone()`. C'est possible parce qu'un `enum` simple
> tient en mémoire dans quelques octets.
>
> `PartialEq` permet de comparer deux cases avec `==`.
> Sans ça, `board[i] == Cell::Empty` ne compilerait pas."

---

### Le résultat d'une partie — `enum` avec données

```rust
pub enum GameResult {
    Win(Cell),   // victoire — on précise qui a gagné : X ou O
    Draw,        // nul
    Ongoing,     // en cours
}
```

> "Un `enum` en Rust peut contenir des données.
> `Win(Cell)` porte en lui le joueur gagnant.
> En Java ce serait une classe avec un attribut.
> En Rust c'est une seule ligne, et le pattern matching
> force à extraire la valeur avant de l'utiliser."

---

### La struct Morpion

```rust
#[derive(Clone, Debug)]
pub struct Morpion {
    pub board: [Cell; 9],
    pub current_player: Cell,
}
```

> "Le plateau c'est `[Cell; 9]` — un tableau de taille fixe connue à la compilation.
> C'est alloué sur la pile, pas sur le tas — plus rapide qu'un `Vec`.
> `#[derive(Clone)]` génère automatiquement `.clone()` dont le Minimax a besoin
> pour copier le plateau avant d'explorer chaque branche."

---

### Les combinaisons gagnantes

Le plateau est numéroté comme ça :
```
0 | 1 | 2
---------
3 | 4 | 5
---------
6 | 7 | 8
```

```rust
let lines = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8], // 3 lignes horizontales
    [0, 3, 6], [1, 4, 7], [2, 5, 8], // 3 colonnes verticales
    [0, 4, 8], [2, 4, 6],             // 2 diagonales
];
```

> "Il y a exactement 8 façons de gagner au Morpion — je les ai toutes listées.
> Pour chaque combinaison je vérifie que les 3 cases sont identiques et non vides :
> `board[a] == board[b] == board[c]` et `board[a] != Empty`.
> Si c'est vrai, quelqu'un a gagné."

---

### `impl Game for Morpion` — remplir le contrat

> "C'est ici que je dis à Rust : 'Morpion respecte le contrat Game'.
> Je dois implémenter toutes les méthodes définies dans le trait.
> Si j'en oublie une, le compilateur refuse avec un message clair.
> C'est la différence avec les interfaces Java où on peut laisser des méthodes
> non implémentées sans que ça plante à la compilation."

### `legal_actions` — les itérateurs

```rust
fn legal_actions(&self) -> Vec<usize> {
    (0..9)
        .filter(|&i| self.board[i] == Cell::Empty)
        .collect()
}
```

> "`0..9` génère les indices de 0 à 8.
> `.filter()` prend une closure — une fonction anonyme — et garde
> seulement les cases vides. `.collect()` construit le `Vec`.
> C'est le style fonctionnel de Rust. Le compilateur optimise
> cette chaîne d'itérateurs aussi bien qu'une boucle `for` — zero cost."

### `step` — Result et pattern matching

```rust
fn step(&mut self, action: usize) -> Result<Reward, GameError> {
    if self.board[action] != Cell::Empty {
        return Err(GameError::IllegalAction);
    }
    self.board[action] = self.current_player;

    let reward = match self.result() {
        GameResult::Win(_) => Reward(1.0),
        GameResult::Draw   => Reward(0.0),
        GameResult::Ongoing => { self.switch_player(); Reward(0.0) }
    };
    Ok(reward)
}
```

> "Si le coup est illégal je retourne `Err`. Sinon j'applique le coup
> et j'utilise un `match` pour calculer la récompense.
> Le `match` est exhaustif — le compilateur refuse si j'oublie un cas de `GameResult`.
> C'est impossible de laisser un cas non géré par accident."

---

## ÉTAPE 4 — Les deux agents : MinimaxAgent et RandomAgent

### Pourquoi deux agents ?

> "J'ai créé deux agents qui implémentent tous les deux le même trait `Agent<Morpion>`.
> `RandomAgent` joue toujours le premier coup disponible — il sert à tester
> que le jeu fonctionne sans avoir à réfléchir à une IA.
> `MinimaxAgent` joue de façon optimale. En les échangeant dans `main.rs`,
> je peux faire jouer l'IA contre elle-même ou contre un humain
> sans changer une seule ligne du code du jeu."

### RandomAgent — la struct vide

```rust
pub struct RandomAgent;

impl Agent<Morpion> for RandomAgent {
    fn choose_action(&self, state: &[Cell; 9]) -> usize {
        state.iter()
            .enumerate()
            .filter(|&(_, cell)| *cell == Cell::Empty)
            .map(|(i, _)| i)
            .next()
            .unwrap()
    }
}
```

> "`RandomAgent` est une struct sans champ — en Rust on peut avoir des structs vides,
> elles servent juste à porter une implémentation de trait.
> La méthode utilise `.enumerate()` qui donne l'indice en plus de la valeur,
> `.filter()` pour garder les cases vides, `.next()` pour prendre le premier résultat.
> `unwrap()` est sûr ici car on ne demande jamais un coup quand la partie est finie."

### MinimaxAgent — agent optimal

> "MinimaxAgent a un seul champ : `maximizing_player`, le joueur que l'IA contrôle.
> Ça lui permet de savoir si un résultat est une victoire ou une défaite pour elle."

---

## ÉTAPE 5 — agent/minimax.rs : l'algorithme

### Le principe Minimax

> "L'IA explore tous les coups possibles jusqu'à la fin de la partie.
> À chaque position finale elle attribue un score :
> +1 si l'IA gagne, -1 si elle perd, 0 si nul.
> Ensuite elle remonte les scores : quand c'est son tour elle choisit
> le maximum, quand c'est le tour de l'adversaire elle suppose
> qu'il choisira le minimum."

### Le code

```rust
fn minimax(game: &mut TicTacToe, is_maximizing: bool) -> f64 {
    if game.is_terminal() {
        return evaluate(game);
    }

    game.legal_actions()
        .iter()
        .map(|&action| {
            let mut clone = game.clone();      // copie explicite
            clone.step(action).unwrap();
            minimax(&mut clone, !is_maximizing)
        })
        .fold(
            if is_maximizing { f64::NEG_INFINITY } else { f64::INFINITY },
            if is_maximizing { f64::max } else { f64::min },
        )
}
```

> "Deux choses importantes ici :
>
> `game.clone()` — je copie le jeu avant d'explorer une branche.
> Si je ne clonais pas, appliquer un coup modifierait l'état réel
> et toutes les autres branches exploreraient le mauvais état.
> Rust m'oblige à être explicite sur cette copie — ownership.
>
> `.map().fold()` — pour chaque action je calcule son score Minimax,
> puis `.fold()` garde le meilleur. `fold` avec `NEG_INFINITY` et `f64::max`
> c'est exactement un 'trouver le maximum' — mais en style fonctionnel."

---

## RÉSUMÉ DES PRINCIPES RUST — à dire si on te pose des questions

| Mot-clé | En une phrase simple |
|---|---|
| `pub` | Rend quelque chose accessible depuis les autres fichiers |
| `mut` | Rend une variable modifiable (par défaut tout est immuable) |
| `&self` | J'emprunte en lecture — je ne modifie pas |
| `&mut self` | J'emprunte en écriture — je peux modifier |
| `Clone` | Ce type peut être copié avec `.clone()` |
| `trait` | Un contrat que les types doivent respecter |
| `G: Game` | G peut être n'importe quel type qui respecte le contrat Game |
| `Result` | Soit succès `Ok(...)`, soit erreur `Err(...)` — pas d'exceptions |
| `enum` | Un type avec plusieurs variantes exclusives |
| `#[derive]` | Le compilateur génère automatiquement du code standard |
| `use` | Import d'un module ou type depuis un autre fichier |
| Closure `\|x\| ...` | Fonction anonyme, comme un lambda en Python |
