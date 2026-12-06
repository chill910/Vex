# Vex

Vex est un langage à indentation pour créer des applications graphiques Windows natives. Le compilateur Rust, sans dépendance Cargo, vérifie un fichier `.vx`, génère du C Win32 et appelle un compilateur C. Vex Studio est son éditeur Windows. Le langage est en évolution : la [référence](REFERENCE_VEX.md) décrit la syntaxe réellement acceptée par cette branche, sans présenter comme disponibles les fonctionnalités encore absentes.

## Installation depuis l'archive Windows

1. Connectez-vous à GitHub avec un compte ayant accès au dépôt privé et ouvrez les [releases](https://github.com/chill910/Vex/releases).
2. Téléchargez `Vex-Windows.zip`, extrayez-le entièrement, ouvrez le dossier `Vex` extrait et lancez **Installer Vex.cmd**.
3. Ouvrez **Vex Studio** depuis le Bureau ou le menu Démarrer. Le paquet contient les deux exécutables, leur icône, les exemples et une distribution tierce de TinyCC.

L'installation utilise `%LOCALAPPDATA%\Vex`, ajoute son dossier `bin` au PATH utilisateur et configure l'association `.vx` sans droits administrateur. Si une autre application reste choisie par défaut, sélectionnez Vex Studio dans les paramètres Windows. Les exemples déjà présents dans le dossier d'installation ne sont pas écrasés. Après une modification du PATH, une nouvelle console peut être nécessaire.

La release `v0.1.0-preview.1` est une préversion construite depuis un commit antérieur : elle ne contient pas nécessairement les changements récents de cette branche. Le script `install.ps1` sans option télécharge la **dernière release stable** via l'API GitHub et exige un accès anonyme ; il ne constitue donc pas la méthode adaptée à une préversion d'un dépôt privé. Utilisez l'archive téléchargée avec votre compte ou l'installation depuis un clone.

## Construire et installer depuis les sources

Sur Windows, installez Git et Rust/Cargo, puis dans PowerShell :

```powershell
git clone --branch arena/9d14dd28-vex https://github.com/chill910/Vex.git
Set-Location Vex
cargo test --locked
cargo build --release --locked --bins
.\install.ps1 -Local
```

`-Local` construit les deux exécutables et les installe dans le profil utilisateur. S'il ne trouve aucun compilateur C, l'installateur tente de télécharger TCC : l'archive tierce est vérifiée par SHA-256 et son téléchargement nécessite un accès réseau. `install.ps1 -CompilerOnly` n'installe que TCC. `install.ps1 -Bundle <dossier>` installe depuis un paquet déjà extrait et contenant les exécutables, TCC et les exemples.

Pour mettre à jour **un clone Git** de cette branche, fermez d'abord Studio, puis exécutez depuis le dossier du dépôt :

```powershell
git pull --ff-only
if ($LASTEXITCODE -eq 0) { .\install.ps1 -Local }
```

Ne forcez pas la mise à jour si Git signale des modifications locales ou un historique divergent. Un dossier extrait d'un ZIP n'est pas un clone Git : téléchargez une nouvelle archive ou utilisez un clone. La branche de développement n'est pas automatiquement fusionnée dans `main`.

## Premier programme

Fichier `examples/bonjour.vx` :

```vex
window "Bonjour" size 400x200 light
    text "Comment vous appelez-vous ?" at 20, 20
    input username "Votre nom" at 20, 55 width 220
    button "Saluer" at 250, 55
        popup "Bonjour" "Bonjour, {username} !"
```

Après installation, dans PowerShell ouvert à la racine du dépôt :

```powershell
vex check .\examples\bonjour.vx
vex build .\examples\bonjour.vx
.\examples\bonjour.exe
```

`vex check` analyse le programme sans compiler le C. `vex build` écrit l'exécutable à côté de la source ; `vex run` compile un exécutable temporaire, le lance, attend sa fermeture et le supprime. `vex version` affiche la version. Depuis un clone non installé, remplacez `vex` par `.\target\release\vex.exe`.

Le compilateur cherche d'abord `%LOCALAPPDATA%\Vex\tcc\tcc.exe`, puis `tcc`, `zig`, `gcc` ou `cl` dans le PATH. GCC et Zig utilisent `-Os -s -Wl,--subsystem,windows`, TCC utilise `-mwindows` et MSVC ses propres options. `build.rs` intègre l'icône de Studio sans `rc.exe` ni `windres` ; une chaîne Windows fonctionnelle et son éditeur de liens restent nécessaires.

## Vex Studio

La bibliothèque regroupe les constructions disponibles et plusieurs projets complets. Recherchez un terme, sélectionnez un modèle pour voir son contexte et son code, puis utilisez **Insérer le modèle** ou le double-clic. Placez le curseur sur une ligne vide ou sélectionnez le texte à remplacer ; adaptez les noms du modèle à votre projet. Un projet complet s'insère uniquement dans un document vide. Les modèles sont vérifiés par les tests du compilateur.

L'éditeur ouvre les fichiers UTF-8, signale les modifications et affiche les messages de vérification et compilation dans la sortie. **Ctrl+S** enregistre, **Ctrl+O** ouvre, **Ctrl+N** crée, **Ctrl+B** compile, **F5** lance et **Ctrl+A** sélectionne le texte. Utilisez des espaces pour l’indentation. Les commandes de vérification, compilation et lancement enregistrent d'abord le fichier. Le bouton **Associer les fichiers .vx** répare l'association du profil utilisateur.

Les champs du langage généré utilisent actuellement des API Windows ANSI : l'affichage de caractères non ASCII dépend de la page de codes. Le compilateur ne propose pas encore de `canvas`, de fonctions `task`, de collections générales, de JSON ou de HTTP. Les listes de la bibliothèque Vex sont des contrôles graphiques, pas des listes de données générales.

## Documentation et exemples

- [Guide d'apprentissage](GUIDE_APPRENTISSAGE.md) : premiers pas, Studio et dépannage.
- [Référence Vex](REFERENCE_VEX.md) : grammaire, styles, événements, actions et comportement des fichiers.
- [Démonstration vidéo](video_tutoriel/script_et_demo.md) : déroulé et commandes.
- `examples/` : `bonjour.vx`, `texte_dynamique.vx`, `carte_stylisee.vx`, `notes.vx`, `raccourcis.vx`, `task_manager.vx` et autres exemples.
- [Skill Vex pour assistants IA](.agents/skills/vex/SKILL.md) : instructions réutilisables ; copies également disponibles pour les clients compatibles avec `.claude/skills` et `.gemini/skills`.

## Sécurité, signature et publication

Une alerte antivirus ou SmartScreen ne prouve ni un faux positif ni une infection. Ne désactivez pas la protection et ne créez pas d'exclusion automatiquement. Consultez l'historique de protection, conservez le message et comparez avec une fenêtre minimale ; la cause de l'erreur `STATUS_INSUFFICIENT_RESOURCES` signalée précédemment n'est pas établie.

`vex sign fichier.exe` et `build.ps1 -Sign` utilisent un certificat de signature valide déjà présent avec sa clé privée dans `Cert:\CurrentUser\My` : exactement un certificat est requis et l'horodatage contacte un service externe. L'installation ne crée pas d'autorité racine ni ne la rend fiable. Une signature ne garantit pas l'absence d'alertes ou une réputation SmartScreen suffisante.

`.github/workflows/release.yml` construit et publie les exécutables et `Vex-Windows.zip` lors d'un tag `v*`. La signature de publication n'est effectuée que si les deux secrets de signature du dépôt sont configurés ; sinon la release est non signée. `package_release.ps1` télécharge TCC et vérifie son empreinte avant d'assembler l'archive. Les tests Windows vérifient la compilation, l'installation, les ressources d'icône, l'association, les contrôles, la bibliothèque Studio et une compilation avec le TCC de l'archive.
