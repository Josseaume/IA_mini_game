
# Projets Rust — ESIEE OUAP-4333E

Cours de Yann Asset. Notions couvertes : cargo, closures, itérateurs,
pattern matching, ownership/borrowing, structs/enums/impl, traits,
génériques, `Result`/`Option`/`?`, lib `image`.

---

## Objectif final : Jeu d'échecs + IA Minimax

Les jeux simples ne sont pas des fins en soi — ce sont des **échafaudages**.
Chaque étape valide une brique de l'architecture avant de l'amener aux échecs.

---

## Architecture partagée (posée dès le Jeu 1, jamais modifiée)

```rust
trait Game {
    type State: Clone;
    type Action: Clone;

    fn state(&self) -> &Self::State;
    fn legal_actions(&self) -> Vec<Self::Action>;
    fn step(&mut self, action: Self::Action) -> Result<Reward, GameError>;
    fn is_terminal(&self) -> bool;
    fn reset(&mut self);
}

trait Agent<G: Game> {
    fn choose_action(&self, state: &G::State) -> G::Action;
    fn train(&mut self, experience: &Experience<G>);
}

// Boucle générique, identique pour tous les jeux
fn run<G: Game, A: Agent<G>>(game: &mut G, agent: &mut A, episodes: usize) { ... }
```

```
src/
  main.rs          — CLI : choix du jeu et du mode (humain vs IA, IA vs IA)
  game/
    mod.rs         — trait Game, Reward, GameError, Experience
    tictactoe.rs   — étape 1
    connect4.rs    — étape 2
    chess/
      mod.rs
      board.rs
      pieces.rs
      moves.rs
  agent/
    mod.rs         — trait Agent
    minimax.rs     — Minimax + alpha-bêta (réutilisé pour tous les jeux)
    random.rs      — agent aléatoire (utile pour tester)
  render/
    mod.rs         — trait Renderer
    terminal.rs    — affichage ASCII
```

---

## Plan d'attaque

---

### Étape 1 — Morpion + Minimax  ✦ priorité absolue

**But :** poser l'architecture complète sur un jeu trivial.
Si cette étape est solide, tout le reste se branche dessus.

**Ce qu'on construit :**
- `trait Game` + `impl Game for Morpion`
- `trait Agent` + `impl Agent for MinimaxAgent`
- Rendu ASCII dans le terminal
- Mode humain vs IA fonctionnel

**Notions du cours :**

| Notion | Usage |
|---|---|
| `enum` + pattern matching | `Case { Vide, X, O }`, `GameResult { Win(Player), Draw, Ongoing }` |
| Structs + `impl` | `Morpion { plateau: [Case; 9], joueur_courant: Case }` |
| Traits | `Game`, `Agent`, `Renderer` — posés une fois pour toutes |
| Récursion | Minimax explore l'arbre entier (petit espace d'états) |
| `Result` / `?` | Coup illégal = `Err`, propagation propre |
| Itérateurs + closures | `legal_actions()` via `filter`, scoring via `map`/`max_by` |
| Macros de dérivation | `#[derive(Clone, Copy, PartialEq, Debug)]` |

**Fichiers :** `src/game/morpion.rs`

**Temps estimé : 1 à 2 jours**

---

### Étape 2 — Puissance 4 + Minimax alpha-bêta  ✦ si le temps le permet

**But :** forcer l'amélioration du Minimax avec élagage et heuristique
avant de l'appliquer aux échecs. L'espace d'états est trop grand pour
un Minimax pur, comme aux échecs.

**Ce qu'on construit :**
- `impl Game for Puissance4` (branchement direct sur l'architecture existante)
- Amélioration de `MinimaxAgent` : profondeur limitée + alpha-bêta
- Fonction d'évaluation heuristique (compter les alignements)

**Notions du cours :**

| Notion | Usage |
|---|---|
| `enum` + pattern matching | `Jeton { Rouge, Jaune }`, vérification des 4 directions |
| Génériques contraints | `fn minimax<G: Game>(game: &G, depth: u8, alpha: f64, beta: f64)` |
| Closures + itérateurs | Évaluation heuristique : `windows(4).map(...).sum()` |
| `Result` / `?` | Colonne pleine = `Err` |
| Réutilisation de traits | Zéro modification de `MinimaxAgent`, juste un nouvel `impl Game` |

**Fichiers :** `src/game/puissance4.rs`

**Temps estimé : 1 jour** (l'agent Minimax existe déjà)

---

### Étape 3 — Échecs + Minimax alpha-bêta  ✦ objectif final

**But :** le projet principal. On réutilise tout ce qui précède,
on ajoute la complexité des règles d'échecs.

**Ce qu'on construit :**

**3a — Le plateau et les pièces**
```rust
enum PieceKind { Pawn, Knight, Bishop, Rook, Queen, King }
enum Color { White, Black }
struct Piece { kind: PieceKind, color: Color }
struct Board { squares: [[Option<Piece>; 8]; 8], ... }
```

**3b — La génération de coups légaux**
```rust
struct Move { from: Square, to: Square, promotion: Option<PieceKind> }
impl Board {
    fn legal_moves(&self, color: Color) -> Vec<Move> { ... }
    fn is_in_check(&self, color: Color) -> bool { ... }
}
```

**3c — L'évaluation heuristique**
- Matériel : Pion=1, Cavalier=3, Fou=3, Tour=5, Dame=9
- Bonus positionnel : tables de valeurs par pièce et case

**3d — `impl Game for Chess`**
Branchement direct sur `MinimaxAgent` existant.

**Notions du cours :**

| Notion | Usage |
|---|---|
| `enum` + pattern matching | `PieceKind`, `Color`, `GameResult`, coups spéciaux |
| Structs + `impl` | `Board`, `Piece`, `Move`, `Square` |
| Traits | `impl Game for Chess` — branche sur toute l'architecture |
| Génériques contraints | `MinimaxAgent<G: Game>` fonctionne sans modification |
| Newtype | `Square(u8)` pour les cases, `Depth(u8)` pour la recherche |
| Itérateurs + closures | Génération de coups par pièce, évaluation matérielle |
| Pattern matching exhaustif | Coups spéciaux : roque, en passant, promotion |
| `Result` / `?` | Coup illégal, état invalide |
| `Option` | Case vide = `None`, pièce = `Some(Piece)` |
| Ownership + `Clone` | Copie du plateau pour explorer les branches Minimax |

**Règles à implémenter par ordre de priorité :**
1. Mouvements de base de toutes les pièces
2. Échec et mat / pat
3. Promotion du pion
4. Roque
5. Prise en passant *(optionnel si manque de temps)*

**Temps estimé : 3 à 5 jours**

---

## Récapitulatif du plan

| Étape | Jeu | Fichier | IA | Temps | Obligatoire |
|---|---|---|---|---|---|
| 1 | Morpion | `game/morpion.rs` | Minimax pur | 1-2 j | Oui — pose l'architecture |
| 2 | Puissance 4 | `game/puissance4.rs` | Minimax + alpha-bêta | 1 j | Recommandé — prépare l'IA échecs |
| 3 | Échecs | `game/chess/` | Minimax + alpha-bêta + heuristique | 3-5 j | Oui — objectif final |

**Si le temps manque :** sauter l'étape 2 et aller directement aux échecs
après le Tic-tac-toe. Le Minimax alpha-bêta peut être développé directement
pour les échecs, c'est juste un peu plus difficile à déboguer sans étape intermédiaire.

---

## Notions du cours couvertes

| Notion | Où |
|---|---|
| `struct` + `impl` | Chaque jeu, chaque agent, `Board`, `Piece`, `Move` |
| `enum` + pattern matching | États, actions, pièces, directions |
| Traits | `Game`, `Agent`, `Renderer` — cœur de l'architecture |
| Génériques contraints | `MinimaxAgent<G: Game>`, `run<G, A>` |
| Closures + `Fn` | Fonctions d'évaluation passées en paramètre |
| Itérateurs | Génération de coups, évaluation, `filter`/`map`/`fold` |
| Ownership / `Clone` | Copie des états pour l'exploration Minimax |
| `Result` / `?` | Coups illégaux, erreurs I/O, parsing FEN |
| `Option` | Cases vides, pièces capturées, promotions |
| Newtypes | `Square`, `Depth`, `Reward` |
| Macros de dérivation | `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `Debug` |
| `HashMap` | Tables de transposition (cache Minimax) si on va loin |
