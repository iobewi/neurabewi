# SIM-01 — Revue R1/R2 : qualification différentielle de l'intégration de la FCEM

Ce rapport fait suite à la décision de revue R1/R2. Le premier candidat
(`7c130f8`, rapport `RAPPORT.md`, MOT-06 FAIL) reste la **référence
expérimentale**. La campagne vérifie la cohérence mathématique du modèle, pas
sa fidélité au moteur réel.

## 1. Identification

| Élément | Valeur |
|---|---|
| Dépôt / PR | iobewi/neurabewi, PR #9, branche `feat/stepper-sim` |
| Référence expérimentale | `7c130f837eeb3876e581729045b37fd38d5fec00` |
| Candidat final | `96042ae5a38ef445279ae68f63f75e4189dce0ac` |
| Toolchain | rustc 1.100.1 (20ddd0171 2026-11-25), LLVM 23.1.5, cargo 1.100.1 |
| Hôte | x86_64-unknown-linux-gnu, Linux 6.6.87.2-microsoft-standard-WSL2 |
| Périmètre modifié | `crates/stepper-sim` uniquement ; aucune crate `hw-*` ni `neural-core` touchée |

Commits de la revue, au-dessus de `7c130f8`. Les corrections et les preuves
sont dans des commits distincts :

| Commit | Objet |
|---|---|
| `3cdf954` | R2 : héritage de `[workspace.lints]` et correction des avertissements, sans changement de comportement (CSV identiques octet par octet à `7c130f8`) |
| `4f5a183` | R1 : FCEM intégrée analytiquement sur le sous-pas (`electrical::advance_rotating`) |
| `7a990ee` | R1 : cohérence temporelle entre courant, couple et position (pas « kick-drift-kick », couple et FCEM instantanés exposés dans `State`) |
| `96042ae` | R1 : nouveaux oracles (vitesses négatives et très faibles, inversion de vitesse, rotor libre, réciprocité, bilan énergétique, temps d'exécution) |
| *(ce commit)* | Preuves : ce rapport, `r1/analyse-differentielle.md`, CSV |

## 2. R1 — Intégration analytique de la FCEM

### 2.1 Solution retenue

Sur un sous-pas de durée h, on suppose constants la vitesse ω, R, L et les
tensions. En notation complexe, avec I = iA + j·iB et V = vA + j·vB, la FCEM
s'écrit E(t) = Kt·ω·j·e^{j(φ + ωe·t)}, où ωe = p·ω. L'équation
L·dI/dt = V − R·I − E(t) est alors linéaire à coefficients constants, et sa
solution exacte est :

I(h) = I_RL(h) − (Kt·ω/L) · j·e^{jφ} · (e^{j·y} − e^{−x}) / (R/L + j·ωe),
avec x = h·R/L et y = ωe·h.

Exigences de la revue :

| Exigence | Traitement |
|---|---|
| Calcul isolé dans `electrical.rs` | `advance_rotating` ; `lib.rs` ne fait que l'appeler |
| Solution RL préservée à vitesse nulle | Le terme FCEM vaut exactement zéro. MOT-01 et MOT-02 sont identiques octet par octet à la référence |
| Vitesses négatives et passages par zéro | Formule valable pour tout signe de ωe. Testé à ω = ±2 et ±20 rad/s, et au passage de ω par zéro (inversion, rotor libre) |
| Très faibles vitesses | ω = ±10⁻³ rad/s : erreur 2,9·10⁻¹⁰ A |
| Pas d'annulation numérique sur les sous-pas courts | Numérateur calculé comme −expm1(−x) − 2·sin²(y/2) + j·sin(y). Le dénominateur ne s'annule jamais (R/L > 0) |
| Cohérence temporelle courant / couple / position | Pas « kick-drift-kick » : une même vitesse ω_{n+½} sert à la FCEM et au déplacement du rotor, donc les trajectoires électrique et mécanique suivent le même angle. Le couple est évalué aux deux extrémités du sous-pas |
| Oracle indépendant | Solutions fermées (MOT-01 à MOT-06), et un RK4 écrit dans les tests à 0,1 µs, auto-vérifié à 0,05 µs (écart ≤ 3,1·10⁻¹³ A) |
| Seuils inchangés | 0,1 % relatif, plus 1 µA, 1 µN·m, 1 µrad, 1 µrad/s, 1 µV ou 1 µW en absolu |
| Pas par défaut inchangé | 10 µs ; aucun pas réduit pour obtenir un PASS |

### 2.2 Candidats comparés

Les quatre candidats exécutent **les mêmes tests**, ceux de `96042ae`. Seul
`src/` est remplacé par celui du commit indiqué :

| Candidat | `src/` | FCEM | Mécanique |
|---|---|---|---|
| C1 | `64f0004` | début du sous-pas | Euler semi-implicite |
| C2 | `3cdf954` | milieu du sous-pas | Euler semi-implicite |
| C3 | `4f5a183` | intégrée analytiquement (ω_n) | Euler semi-implicite |
| C4 | `96042ae` | intégrée analytiquement (ω_{n+½}) | « kick-drift-kick » (Verlet) |

C3 correspond au candidat 3 de la revue, tel qu'il était demandé. C4 y ajoute
la cohérence temporelle exigée par R1. Le test de réciprocité instantanée lit
le couple et la FCEM exposés dans `State`, qui n'existent qu'à partir de C4 :
il est noté N/A pour C1 à C3.

## 3. Résultats

### 3.1 Exécutions

`cargo test -p stepper-sim --no-fail-fast --locked`, en Debug puis en Release :

| Candidat | Debug | Release | Tests en échec |
|---|---|---|---|
| C1 | 20 PASS / 3 FAIL | 20 / 3 | MOT-06 ω constant, inversion, rotor libre |
| C2 | 20 / 3 | 20 / 3 | MOT-06 ω constant, inversion, rotor libre |
| C3 | 21 / 2 | 21 / 2 | MOT-06 inversion, rotor libre |
| C4 | **23 / 1** | **23 / 1** | MOT-06 rotor libre |

Pour chaque candidat, les CSV produits en Debug et en Release sont identiques
octet par octet.

Contrôles sur C4 :
- `cargo fmt --check` : PASS.
- `cargo clippy -p stepper-sim --all-targets -- -D warnings`, avec les lints
  du workspace : PASS, aucun avertissement.

### 3.2 Points hors tolérance, par expérience (Debug)

| Expérience | C1 | C2 | C3 | C4 |
|---|---|---|---|---|
| MOT-01 | 0 / 11 100 | 0 / 11 100 | 0 / 11 100 | 0 / 11 100 |
| MOT-02 | 0 / 8 820 | 0 / 8 820 | 0 / 8 820 | 0 / 8 820 |
| MOT-03 | 0 / 7 668 | 0 / 7 668 | 0 / 7 668 | 0 / 7 668 |
| MOT-04 | 0 / 11 934 | 0 / 11 934 | 0 / 11 934 | 0 / 11 934 |
| MOT-05 | 0 / 5 220 | 0 / 5 220 | 0 / 5 220 | 0 / 5 220 |
| MOT-06 ω constant (±2, ±20, 8, ±10⁻³ rad/s) | 11 261 / 50 652 | 16 / 50 652 | 0 / 50 652 | 0 / 50 652 |
| MOT-06 inversion de vitesse (oracle RK4) | 1 715 / 28 808 | 5 035 / 28 808 | 5 037 / 28 808 | **0** / 28 808 |
| MOT-06 rotor libre (oracle RK4) | 6 904 / 9 608 | 7 028 / 9 608 | 7 028 / 9 608 | **44** / 9 608 |
| MOT-06 réciprocité et énergie | N/A | N/A | N/A | 0 / 22 424 |

### 3.3 Erreurs maximales et convergence

Erreur absolue maximale, tous moteurs confondus, à 10 / 5 / 2,5 µs, avec
l'ordre de convergence observé :

| Scénario | Grandeur | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|
| ω constant | courants (A) | 8,0e-3 / 4,0e-3 / 2,0e-3 (ordre 1) | 2,8e-5 / 7,2e-6 / 2,1e-6 (ordre 2) | 6,6e-7, plancher indépendant de h | 6,6e-7, plancher |
| ω constant | couple de freinage (N·m) | 6,4e-4 → 1,6e-4 (ordre 1) | 4,7e-7 → 7,1e-8 | 7,1e-8, plancher | 7,1e-8, plancher |
| Inversion | courants (A) | 2,2e-4 → 5,4e-5 (ordre 1) | 1,3e-3 → 3,2e-4 (ordre 1) | 1,3e-3 → 3,2e-4 (ordre 1) | 5,9e-7 / 1,5e-7 / 3,7e-8 (**ordre 2,00**) |
| Inversion | angle (rad) | 4,0e-5 → 1,0e-5 (ordre 1) | idem | idem | 3,2e-12 → 1,9e-13 (ordre 2) |
| Rotor libre | courants (A) | 1,4e-2 → 3,4e-3 (ordre 1) | 1,7e-2 → 4,1e-3 (ordre 1) | idem C2 | 7,2e-5 / 1,8e-5 / 4,5e-6 (**ordre 2,00**) |
| Rotor libre | vitesse (rad/s) | 3,3e-1 → 8,1e-2 | 3,4e-1 → 8,3e-2 | idem C2 | 8,1e-4 / 2,0e-4 / 5,1e-5 (ordre 2,00) |

Lecture :

- **Le plancher de C3 et C4 à vitesse constante** (≈ 6,6·10⁻⁷ A) ne dépend
  pas de h. Il vient de l'hypothèse de l'oracle analytique : ω est supposé
  rigoureusement constant, alors qu'il varie de 3·10⁻⁵ en relatif pendant la
  fenêtre de mesure. Ce n'est pas une erreur du schéma.
- **C2 n'améliore pas C1 en inversion de vitesse.** Le décalage du point
  milieu y est calculé avec ω_n alors que le rotor avance à ω_{n+1}. La
  correction de phase et l'incohérence de trajectoire se cumulent, alors que
  dans C1 elles se compensent en partie.
- **C3 montre que l'intégration analytique seule ne suffit pas.** Tant que la
  position avance à une autre vitesse que celle utilisée pour la FCEM,
  l'erreur reste d'ordre 1 dès que ω varie. Il faut la cohérence temporelle
  de C4 pour obtenir l'ordre 2 partout.

### 3.4 Passages par zéro

Points où |courant attendu| < 1 % de la crête de sa série :

| Scénario | C1 (FAIL, 10 µs) | C2 | C3 | C4 |
|---|---|---|---|---|
| ω constant (3 385 points par pas) | 185 FAIL, 8,0e-3 A | 10 FAIL à 10 µs, 2 à 5 µs, 0 à 2,5 µs | 0, 6,5e-7 A | 0, 6,5e-7 A |
| Inversion (117 points) | 105 FAIL, 1,4e-4 A | 117 FAIL, 1,3e-3 A | 117 FAIL, 1,3e-3 A | 0, 3,1e-7 A |
| Rotor libre (286 points) | 235 FAIL, 2,6e-3 A | 233 FAIL | 233 FAIL | 9 FAIL à 10 µs, 7,5e-6 A ; 0 à 5 et 2,5 µs |

Autour de l'inversion de la vitesse (|ω| < 0,05 rad/s), l'erreur max sur les
courants à 10 / 5 / 2,5 µs vaut :

| Scénario | C1 | C2 / C3 | C4 |
|---|---|---|---|
| Inversion | 2,0e-4 / 1,0e-4 / 5,0e-5 | 2,0e-4 / 1,0e-4 / 5,0e-5 | 5,4e-7 / 1,3e-7 / 3,4e-8 |
| Rotor libre | 4,1e-3 / 2,0e-3 / 1,0e-3 | 3,9e-3 / 1,9e-3 / 9,6e-4 | 1,2e-5 / 2,9e-6 / 7,2e-7 |

### 3.5 Réciprocité : identité physique et bilan numérique (C4)

Ces deux propriétés sont vérifiées séparément.

1. **Identité physique instantanée** : eA·iA + eB·iB = T·ω, contrôlée à
   chaque état observé, sur 4 moteurs × 3 pas × 2 000 instants. Le couple et
   la FCEM exposés par `State` sont comparés à leurs expressions analytiques
   calculées par l'oracle à partir de l'angle, de la vitesse et des courants
   observés :
   - écart : **0 bit** sur eA, eB et T ;
   - eI − Tω ≤ **2,2·10⁻¹⁶ W**, soit l'arrondi flottant, quel que soit h.

   C'est une identité : elle tient par construction, au même instant et au
   même angle.
2. **Bilan énergétique numérique intégré** sur 20 ms de rotor libre, dont un
   couple extérieur : ∫v·i dt + ∫Tp·ω dt = ∫R·i² dt + Δ(L·i²/2) + Δ(J·ω²/2),
   avec une quadrature par trapèzes au pas h. Le résidu relatif vaut
   **2,6·10⁻⁵ / 6,5·10⁻⁶ / 1,6·10⁻⁶** à 10 / 5 / 2,5 µs, soit l'ordre 2,00.
   C'est une propriété du schéma et de la quadrature : il n'est pas nul, il
   converge. Il reste dans le critère de 0,1 % de l'énergie fournie aux trois
   pas.

### 3.6 Temps d'exécution

`Motor::step`, en ns par sous-pas, moyenne des 4 moteurs, mesure unique sur
WSL2, donnée à titre indicatif :

| Candidat | Debug 10 µs | Debug 2,5 µs | Release 10 µs | Release 5 µs | Release 2,5 µs |
|---|---|---|---|---|---|
| C1 | 212 | 208 | 126 | 126 | 130 |
| C2 | 227 | 222 | 163 | 160 | 147 |
| C3 | 281 | 275 | 147 | 147 | 144 |
| C4 | 481 | 455 | 239 | 233 | 238 |

C4 coûte environ 1,9 fois C1 en Release. La cause : deux évaluations du
couple et de l'accélération, et quatre `sin_cos` par sous-pas au lieu d'un.
Au pas par défaut, cela fait 24 µs de calcul par milliseconde simulée.

## 4. Point ouvert : rotor libre de C4 à 10 et 5 µs

Les 44 points hors tolérance de C4 se répartissent ainsi : 35 sur la vitesse,
dont 29 à 10 µs et 6 à 5 µs, et 9 sur les courants à 10 µs. Ils sont **tous
au voisinage d'un passage par zéro de ω ou d'un courant**, dans le scénario
« rotor libre ». Ce scénario, ajouté par R1, est une dynamique couplée
électromécanique : rotor de 20 à 80 g·cm² sans charge, ω jusqu'à 20 rad/s,
oscillation amortie par la FCEM.

- **Pire écart sur la vitesse** : 2,9·10⁻⁴ rad/s, soit 1,5·10⁻⁵ de la vitesse
  crête, au-dessus du seuil absolu de 1 µrad/s.
- **Pire écart sur les courants** : 7,2·10⁻⁶ A, au-dessus du seuil de 1 µA.
- **Convergence** : d'ordre 2 exact (rapport 4,0 à chaque division du pas).
  Tout passe à 2,5 µs.
- **Origine** : l'erreur restante vient du schéma mécanique couplé, d'ordre 2.
  Elle ne vient plus de la FCEM : l'inversion à vitesse imposée est exacte à
  3,7·10⁻⁸ A près à 2,5 µs.

Les critères n'ont pas été modifiés et le pas par défaut n'a pas été réduit.
Options pour la revue, aucune n'étant appliquée :

1. classer la dynamique libre du rotor dans la qualification mécanique, et non
   dans SIM-01 ;
2. adopter un schéma couplé d'ordre supérieur ;
3. définir pour les grandeurs oscillantes un critère rapporté à la crête de la
   série.

## 5. R2 — Qualité logicielle

| Exigence | État |
|---|---|
| Héritage des lints du workspace | `[lints] workspace = true` (`missing_docs`, `clippy::pedantic`) |
| Avertissements de documentation et de style corrigés | 77 corrigés : API publique documentée, sections `# Errors`, `#[must_use]` |
| Pas de désactivation globale | Seulement des `allow` locaux : casts justifiés sur place, et `many_single_char_names` par fichier de test pour garder la notation physique |
| `Cargo.lock` vérifié avec `--locked` | PASS (toutes les campagnes ont tourné avec `--locked`) |
| Tests hors des fichiers fonctionnels | Oui : tous les tests sont dans `tests/` ; aucun `#[cfg(test)]` dans `src/` |

## 6. Observations et limites

- **Asymétrie Q15** (+32767 → 0,99997·Vs, −32768 → −Vs) : consignée pour
  SIM-02, sans modification.
- **Hypothèses du sous-pas** : ω, R, L et les tensions sont constants. La
  température est figée sur le sous-pas, et le modèle thermique et la détente
  sont neutralisés dans cette campagne, donc non qualifiés.
- **Limites du modèle inchangées** par rapport à `RAPPORT.md` §7 : machine
  sinusoïdale idéale, pas de saturation, commande moyennée, roue libre non
  modélisée (SIM-02).

## 7. Verdicts du candidat final C4 (`96042ae`)

| ID | Expérience | Verdict |
|---|---|---|
| MOT-01 | Réponse RL à un échelon | **PASS** |
| MOT-02 | Décroissance sous tension nulle (freinage) | **PASS** |
| MOT-03 | Symétrie des phases | **PASS** |
| MOT-04 | Inversion de polarité | **PASS** |
| MOT-05 | Couple en fonction de l'angle | **PASS** |
| MOT-06 | FCEM à ω constant, vitesses négatives et très faibles | **PASS** |
| MOT-06 | Inversion du sens de rotation (oracle RK4) | **PASS** |
| MOT-06 | Réciprocité instantanée eA·iA + eB·iB = T·ω | **PASS** (arrondi) |
| MOT-06 | Bilan énergétique intégré | **PASS** (converge à l'ordre 2) |
| MOT-06 | Rotor libre, dynamique couplée (oracle RK4) | **FAIL** : 44 / 9 608 points à 10 et 5 µs ; PASS à 2,5 µs (§4) |

Verdict global de MOT-06 : **FAIL**, limité au scénario « rotor libre » et
soumis à la décision de revue du §4. La référence `7c130f8` reste MOT-06
FAIL. SIM-02 n'est pas commencé et la PR n'est pas fusionnée.
