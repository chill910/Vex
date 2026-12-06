# Vex

Vex est un langage à indentation pour créer des applications graphiques Windows natives. Il comprend un compilateur écrit en Rust sans dépendance Cargo et **Vex Studio**, un éditeur Windows avec une bibliothèque de modèles.

Le compilateur vérifie les fichiers `.vx`, génère du C Win32 et produit un exécutable avec un compilateur C. Le langage évolue : la [référence Vex](REFERENCE_VEX.md) décrit les constructions actuellement prises en charge.

## Installer depuis le code source

Sur Windows, installez Git, Rust et Cargo, puis ouvrez PowerShell :

```powershell
git clone https://github.com/chill910/Vex.git
Set-Location Vex
cargo test --locked
.\install.ps1 -Local
```

Un compte GitHub autorisé est nécessaire tant que le dépôt est privé. Le script compile Vex et Studio puis les installe pour l'utilisateur courant dans `%LOCALAPPDATA%\Vex\bin`. Il ajoute ce dossier au PATH utilisateur, crée des raccourcis et configure l'association `.vx`. Si Windows conserve une autre application par défaut, choisissez Vex Studio dans les paramètres. Une nouvelle console peut être nécessaire pour prendre en compte le PATH.

Pour construire sans installer :

```powershell
cargo build --release --locked --bins
.\target\release\vex.exe version
.\target\release\vex_studio.exe
```

Pour compiler les programmes Vex, il faut aussi un compilateur C Windows. Vex cherche TCC dans `%LOCALAPPDATA%\Vex\tcc`, puis `tcc`, `zig`, `gcc` ou `cl` dans le PATH. Si aucun n'est disponible, l'installation tente de télécharger TinyCC : l'archive tierce est vérifiée par SHA-256 et nécessite un accès réseau. `install.ps1 -CompilerOnly` installe seulement TinyCC. GCC et Zig utilisent les options `-Os -s -Wl,--subsystem,windows` ; TCC et MSVC utilisent leurs propres options.

## Mettre à jour

Depuis votre clone Git, fermez Studio puis exécutez :

```powershell
git pull --ff-only
if ($LASTEXITCODE -eq 0) { .\install.ps1 -Local }
```

En cas de modifications locales ou d'historique divergent, examinez le message Git avant de continuer. La commande met à jour la branche actuellement extraite dans votre clone.

## Premier programme

Fichier `examples/bonjour.vx` :

```vex
window "Bonjour" size 400x200 light
    text "Comment vous appelez-vous ?" at 20, 20
    input username "Votre nom" at 20, 55 width 220
    button "Saluer" at 250, 55
        popup "Bonjour" "Bonjour, {username} !"
```

Depuis la racine du dépôt, après installation :

```powershell
vex check .\examples\bonjour.vx
vex build .\examples\bonjour.vx
.\examples\bonjour.exe
```

`vex check` vérifie le programme sans compiler le C. `vex build` écrit l'exécutable à côté de la source. Pour choisir un dossier existant : `vex build fichier.vx --out dossier` (ou `vex build --out dossier fichier.vx`). `vex run` compile et lance un exécutable temporaire, puis le supprime après sa fermeture. `vex version` affiche la version. Sans installation, utilisez `.\target\release\vex.exe` à la place de `vex`.

## Vex Studio

Ouvrez Studio depuis un raccourci ou avec `vex_studio`. Recherchez un modèle dans la bibliothèque et sélectionnez-le pour voir son aperçu et son contexte. Cliquez sur **Insérer le modèle** ou double-cliquez : un fragment s'insère sur une ligne vide ou remplace une sélection ; un projet complet exige un document vide. Adaptez les noms et l'indentation à votre programme.

### Construire une interface

Cliquez sur **Interface** à côté de **Code**. Choisissez un type de contrôle et un des styles proposés, puis cliquez sur **Ajouter**. Dans un document vide, cette action crée aussi une fenêtre. Sélectionnez un élément dans l'aperçu et faites-le glisser pour modifier ses coordonnées ; le code est mis à jour immédiatement. Pour un élément sélectionné, modifiez son texte ou sa taille puis cliquez sur **Appliquer**. Cliquez sur le fond de l’aperçu pour modifier le titre et la taille de la fenêtre. Les champs de couleurs acceptent `#RRGGBB` ou un nom reconnu ; **Appliquer couleurs** modifie uniquement les couleurs renseignées. Le bouton **Style** remplace les styles existants de cet élément par le style choisi ; **Standard** les supprime. Les cases, listes déroulantes et checklists n'acceptent pas de style personnalisé : le style choisi n'est pas appliqué à leur création.

L'aperçu est schématique : il n'exécute pas les actions et ne reproduit pas parfaitement les contrôles, polices ou bordures Windows. Les champs texte et taille laissés vides ne modifient pas ces propriétés. Les boutons et textes ont une taille fixe dans leur déclaration ; leurs actions, les événements et les autres propriétés restent à modifier dans **Code**. Les projets utilisant `import` ne sont pas modifiés par le constructeur. Il ne crée pas de véritables menus Windows, qui ne sont pas encore pris en charge par le langage.

Les boutons **Vérifier**, **Compiler** et **Lancer** enregistrent d'abord le document et affichent les messages dans la sortie. L'éditeur indique les modifications non enregistrées. Raccourcis : Ctrl+S pour enregistrer, Ctrl+O pour ouvrir, Ctrl+N pour créer, Ctrl+B pour compiler, F5 pour lancer et Ctrl+A pour tout sélectionner. L'indentation se fait avec des espaces.

## Apprendre et utiliser une IA

- [Guide d'apprentissage](GUIDE_APPRENTISSAGE.md) : prise en main et dépannage.
- [Référence Vex](REFERENCE_VEX.md) : contrôles, styles, événements, expressions, actions et fichiers.
- [Skill pour assistants IA](UTILISER_SKILL_IA.md) : utilisation avec des clients compatibles Claude, Gemini et d'autres assistants.
- `examples/` : exemples de programmes Vex complets.

Les applications générées utilisent actuellement des API Windows ANSI : l'affichage des caractères non ASCII dépend de la page de codes. Les fonctions `task`, les listes générales, JSON, HTTP et canvas ne sont pas encore implémentés ; `list` et `checklist` sont des contrôles graphiques. Voir `examples/checklist.vx` pour les cases à cocher et `examples/taskflow_checklist.vx` pour leur sauvegarde.

## Tests et sécurité

`cargo test --locked` vérifie notamment les modèles de Studio et les exemples de la documentation. Le workflow de tests Windows compile les exemples et vérifie l'installation locale, les contrôles, les raccourcis, les styles et Studio.

Une alerte antivirus ou SmartScreen ne prouve ni un faux positif ni une infection. Ne désactivez pas la protection : consultez l'historique de protection et conservez le message. `vex sign fichier.exe` ou `build.ps1 -Sign` peuvent signer un exécutable sous Windows si exactement un certificat de signature valide avec clé privée est disponible dans `Cert:\CurrentUser\My`. La signature utilise un serveur d'horodatage externe ; elle ne garantit pas l'absence d'alertes ni une réputation SmartScreen suffisante.

Dans l’onglet **Code** de Studio, les lignes du fichier sont numérotées à gauche. `Tab` insère quatre espaces ou indente les lignes sélectionnées ; `Maj+Tab` désindente les lignes sélectionnées (ou la ligne courante).
