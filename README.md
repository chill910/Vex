# Vex — prototype Win32

Vex est un prototype de langage à indentation. Son compilateur Rust, sans dépendance Cargo, traduit un sous-ensemble de `.vx` en C puis utilise un compilateur C pour construire une application graphique Win32. Les exécutables utilisent les bibliothèques système de Windows ; ils n'embarquent pas de machine virtuelle. Leur taille dépend du compilateur et n'est pas garantie.

**Ce dépôt n'implémente pas encore l'intégralité du langage demandé.** Voir les limites ci-dessous avant de l'utiliser.

## Prérequis et construction

Pour contribuer et construire le compilateur depuis les sources, installez Rust. Un utilisateur disposant déjà de `vex.exe` n’a pas besoin de Rust : sous Windows, `vex build fichier.vx` recherche un compilateur C, puis, si nécessaire, tente automatiquement de télécharger et d’installer TCC. Cette installation nécessite PowerShell, un accès réseau et une archive disponible. Pour MSVC, utilisez une console développeur. Depuis le dépôt :

```powershell
cargo test
cargo build --release
.\target\release\vex.exe check .\examples\task_manager.vx
.\target\release\vex.exe build .\examples\task_manager.vx
.\examples\task_manager.exe
```

`vex check fichier.vx` vérifie la syntaxe et les références aux contrôles, sans appeler de compilateur C. `vex build fichier.vx` produit un exécutable à côté de la source, supprime son fichier C temporaire et affiche sa taille. `vex run fichier.vx` construit un exécutable temporaire, attend sa fermeture puis le supprime. `vex version` indique la version du prototype.

### Lancer un programme copié dans le dossier temporaire

Dans PowerShell, utilisez l'opérateur d'appel `&` pour exécuter un chemin construit à partir de `$env:TEMP`. Par exemple :

```powershell
$testDir = Join-Path $env:TEMP 'vex_test'
New-Item -ItemType Directory -Force -Path $testDir | Out-Null
Copy-Item .\examples\task_manager.vx $testDir
.\target\release\vex.exe build (Join-Path $testDir 'task_manager.vx')
& (Join-Path $testDir 'task_manager.exe')
```

La forme `$env:TEMP\vex_test\task_manager.exe` seule est interprétée par PowerShell comme une expression incorrecte, pas comme une commande. Vous pouvez aussi lancer directement `vex run (Join-Path $testDir 'task_manager.vx')` si `vex` est dans le PATH. Les données `taskflow.txt` sont écrites dans le **répertoire courant de PowerShell**, pas nécessairement à côté de l'exécutable.

La compilation graphique utilise le sous-système Windows. GCC et Zig utilisent `-Os -s -Wl,--subsystem,windows`, MSVC ses options équivalentes, et TCC `-mwindows` : TCC ne prend pas en charge les mêmes options d'optimisation que GCC. Le compilateur cherche TCC dans `%LOCALAPPDATA%\Vex\tcc\tcc.exe`, puis les outils dans le PATH. Si aucun n’est trouvé, il extrait son script d’installation intégré dans un fichier temporaire, appelle PowerShell et le supprime ensuite. Les erreurs des outils et de l’installation sont affichées.

## Scripts PowerShell

Avec `vex.exe` déjà compilé ou présent dans le PATH, et `build.ps1` et `install.ps1` côte à côte :

```powershell
.\build.ps1 .\examples\task_manager.vx
```

En l'absence d'outil C, ce script utilise `install.ps1 -CompilerOnly` pour installer TCC dans `%LOCALAPPDATA%\Vex\tcc`. Le script d'installation télécharge une **distribution tierce** de TinyCC-builder, épinglée au 4 décembre 2026 et vérifiée par SHA-256 ; si cette archive n'est plus disponible, l'installation échoue. Il n'exécute pas les scripts supplémentaires contenus dans l'archive.

### Installer Vex Studio depuis un clone

Sur Windows, installez d'abord Git et Rust (avec Cargo), puis ouvrez PowerShell dans le dossier où vous souhaitez placer Vex. Le dépôt étant privé, votre accès GitHub doit être autorisé dans votre environnement Git.

Pour cloner la branche qui contient Vex Studio et l'installer :

```powershell
git clone --branch arena/9d14dd28-vex https://github.com/chill910/Vex.git
Set-Location Vex
.\install.ps1 -Local
```

La branche `arena/9d14dd28-vex` contient les changements de Vex Studio tant qu'ils ne sont pas fusionnés dans `main`. La commande d'installation compile `vex.exe` et `vex_studio.exe`, les copie dans `%LOCALAPPDATA%\Vex\bin` et crée des raccourcis avec l'icône Vex Studio sur le Bureau et dans le menu Démarrer. Si aucun compilateur C n'est trouvé, elle tente d'installer TCC. Le lancement direct après compilation est aussi possible : `.\target\release\vex_studio.exe`.

### Mettre à jour depuis PowerShell

Fermez Vex Studio, ouvrez PowerShell à la racine du dépôt cloné, puis exécutez cette commande :

```powershell
git pull --ff-only; if ($LASTEXITCODE -eq 0) { .\install.ps1 -Local }
```

Elle récupère uniquement les changements de la branche suivie par votre clone, sans forcer la fusion, puis reconstruit les exécutables et recrée les raccourcis. Git et Rust avec Cargo sont requis. Si Git refuse la mise à jour à cause de modifications locales ou d'un historique divergent, conservez votre travail et examinez le message ; la commande ne force pas l'écrasement. Un dossier extrait d'un ZIP n'est pas un clone Git : il faut télécharger à nouveau les sources ou effectuer un clone.

Les nouveautés de Vex Studio se trouvent d'abord sur `arena/9d14dd28-vex` et ne seront disponibles depuis `main` qu'après leur fusion. Vérifiez votre branche avec `git branch --show-current`.

### Installer depuis une release accessible

Une fois le script et les deux exécutables publiés dans une release accessible au public, la commande suivante installe les deux programmes sans Rust :

```powershell
irm https://raw.githubusercontent.com/chill910/Vex/main/install.ps1 | iex
```

Cette commande suppose que la version à jour du script est déjà fusionnée dans `main` et que le dépôt et sa release sont accessibles anonymement. Avec un dépôt privé, utilisez un clone et `-Local`. Depuis un script local téléchargé, la commande équivalente est :

```powershell
.\install.ps1
```

L'installation distante exige une release contenant `vex.exe`, `vex_studio.exe` et `vex_studio.ico`, chacun avec une empreinte SHA-256 fournie par GitHub. Elle ajoute `%LOCALAPPDATA%\Vex\bin` au PATH utilisateur sans droits administrateur. **Le dépôt est privé** : le téléchargement anonyme ne peut donc pas fonctionner en l'état. Une version de prévisualisation est disponible dans les releases pour les comptes autorisés. Il faut publier une release accessible avant d'utiliser ce mode ; à défaut, compiler avec Cargo comme indiqué ci-dessus. Le script ne demande pas de jeton ni ne gère l'authentification aux dépôts privés.

## Vex Studio

L'éditeur Windows natif dispose d'un thème sombre, d'une bibliothèque de modèles, d'une zone de code et d'un panneau de sortie. La bibliothèque regroupe les constructions actuellement prises en charge par catégorie : contrôles, styles, événements, actions, logique, listes et fichiers. Recherchez un terme, sélectionnez un résultat pour lire son contexte et voir son code, puis cliquez sur **Insérer le modèle** ou double-cliquez. Placez le curseur sur une ligne vide ou sélectionnez le texte à remplacer ; les modèles fournissent leur indentation. Un modèle de fenêtre complète ne s'insère que dans un document vide. Les noms utilisés dans les modèles sont des exemples à adapter aux contrôles et variables du projet. Tab insère quatre espaces. L'éditeur signale les modifications non enregistrées ; la barre inférieure indique ligne/colonne et présence des outils. Les commandes de vérification, compilation et lancement enregistrent d'abord le fichier et s'exécutent en arrière-plan.

L'environnement est contrôlé au démarrage et avec le bouton Environnement. Installer TCC demande confirmation et utilise le même script intégré que Vex. Si `vex.exe` manque, il faut lancer l'installateur : le bouton ne l'installe pas. La détection vérifie la présence des fichiers, pas leur bon fonctionnement. Une source est ouverte en UTF-8 ; l'enregistrement écrase directement le fichier choisi : conservez des copies de sauvegarde. L'éditeur ne fournit pas encore d'aperçu graphique, de numéros de lignes dans la marge, de liens cliquables dans les erreurs ni de pastilles colorées. Les fonctions `task` ne sont pas encore prises en charge par le langage et aucun modèle trompeur n'est proposé.

## Signature numérique

La signature **ne garantit pas** l'absence d'avertissement SmartScreen ou de détection antivirus ; elle ne prouve pas à elle seule que le code est sûr. Pour éviter de modifier silencieusement les autorités de confiance, le projet ne crée pas de certificat racine et ne l'ajoute pas à `Root` ou `TrustedPublisher`. `vex sign mon_app.exe` et `.\build.ps1 fichier.vx -Sign` utilisent explicitement un certificat de signature déjà présent avec sa clé privée dans `Cert:\CurrentUser\My` : exactement un certificat valide doit être disponible. Un service d'horodatage externe est contacté. Si la signature ne peut pas être vérifiée, la commande échoue.

Pour signer les releases, un administrateur peut configurer les secrets GitHub Actions **VEX_PFX_BASE64** (contenu du PFX encodé en Base64) et **VEX_PFX_PASSWORD** dans les paramètres du dépôt. Ne partagez jamais ces valeurs dans une conversation. Lorsque les deux secrets existent, le workflow signe et vérifie les deux exécutables avec `signtool` ; si aucun n'est configuré, il publie sans signature et émet un avertissement. Un certificat reconnu par Windows est nécessaire pour une chaîne de confiance valide. L'usage d'un PFX exportable dans GitHub Actions expose une clé sensible au runner : utilisez une clé dédiée, protégez les secrets et envisagez un service de signature matériel ou cloud.

## Syntaxe disponible

```vex
window "My App" size 400x200 light
    text "Welcome to Vex!" at 20, 20
    input username "Enter your name" at 20, 55 width 220
    button "Say Hello" at 250, 55
        popup "Greeting" "Hello, {username}!"
```

Une fenêtre unique est acceptée ; les contrôles partagent la même indentation en espaces. `text` (ou `label`), `input`, `textarea`, `button`, `checkbox`, `dropdown`, `list` et `status` créent des contrôles. Les actions d'un bouton, de `on start`, de `on close` et de `every N seconds` sont indentées sous leur déclaration. Les actions disponibles sont `popup`, `clear input nom`, `set text of status to "message"` et `close` (interdit dans `on close`). Les chaînes de popup et de statut peuvent interpoler des champs `input` avec `{nom}`. Les échappements sont `\n`, `\t`, `\"` et `\\` ; `#` introduit un commentaire.

## Contrôles dynamiques

Un `text` ou un `button` peut recevoir un nom afin de changer son texte ou son état. Les formes sans nom restent valides :

```vex
window "Exemple" size 400x200 light
    text message "En attente" at 20, 20
    button action "Actualiser" at 20, 60
        set text of message to "Bonjour"
        hide action
    status "Pret" at bottom
```

`set text of nom to "texte"` fonctionne pour les textes et boutons nommés, les champs `input` et `textarea`, et la barre `status`. L'interpolation des variables et champs est disponible. `show nom`, `hide nom`, `enable nom` et `disable nom` fonctionnent sur les contrôles nommés et `status`. Les noms doivent être uniques ; `status` est réservé à la barre d'état. Définir le texte d'un champ déclenche son éventuel `on change` : évitez de réécrire ce même champ dans son gestionnaire, ce qui peut provoquer une récursion.

`after N ms` exécute son bloc une fois après N millisecondes (de 1 à 32767), contrairement à `every N seconds` qui se répète. Windows limite la précision des minuteurs. Un exemple complet figure dans `examples/texte_dynamique.vx`.

## Variables et expressions

Une déclaration `set` au niveau de la fenêtre crée une variable globale à l'application ; elle est initialisée dans l'ordre des déclarations, avant le démarrage. Une affectation `set` dans un bouton ou un événement modifie cette variable. Le type est fixé par son expression initiale : nombre à virgule flottante, texte ou booléen (`true`/`false`). Un nom ne peut pas être partagé avec un contrôle. L'analyse vérifie les types et rejette les références inconnues.

```vex
window "Compteur" size 400x200 light
    set count = 0
    set enabled = true
    button "Incrementer" at 20, 20
        set count = count + 1
        set enabled = count < 10 and true
        popup "Compteur" "Valeur : {count}"
```

Les expressions numériques acceptent `+`, `-`, `*`, `/`, les parenthèses et les comparaisons `<`, `<=`, `>`, `>=`, `==`, `!=`. Les booléens acceptent `and`, `or`, `not`, `==`, `!=`. Les textes acceptent `==` et `!=`, mais pas la concaténation. La division utilise le comportement de l'arithmétique flottante C ; aucune exception Vex n'est prévue. Une variable texte est limitée à 4095 octets et les champs interpolés sont limités à 2047 octets. Les chaînes d'initialisation ne sont pas interpolées ; l'interpolation est disponible dans les actions `popup` et `set text of status`. Consultez `examples/compteur.vx`.

## Conditions, boucles et écriture

Dans un bouton ou un événement, `if`, `else if`, `else`, `while` et `repeat` acceptent des actions indentées, y compris d'autres blocs. Les conditions doivent être booléennes. `repeat` évalue son expression numérique une fois, ignore sa partie fractionnaire, exécute zéro fois pour une valeur négative ou non numérique, et limite le nombre d'itérations à 2 147 483 647. Comme les actions s'exécutent sur le thread de l'interface, une boucle longue ou infinie bloque la fenêtre.

```vex
window "Exemple" size 400x200 light
    set count = 0
    button "Calculer" at 20, 20
        repeat 3 times
            set count = count + 1
        if count >= 3
            popup "Resultat" "Compteur : {count}"
        else
            popup "Resultat" "Pas encore"
```

Les actions `save "fichier.txt" with texte` et `append "fichier.txt" with texte` écrivent une expression de type texte, respectivement en écrasant le fichier ou en ajoutant à la fin. Aucun saut de ligne n'est ajouté automatiquement ; les chemins relatifs sont résolus depuis le répertoire courant. Les erreurs d'ouverture ou d'écriture sont signalées par une boîte de dialogue. L'écriture directe n'est pas atomique et peut tronquer un fichier en cas d'erreur. La lecture générale reste indisponible.

## Éditeur de notes et événements de contrôle

`examples/notes.vx` montre `textarea notes at 20, 50 size 660x300`, puis les actions `load input notes from dialog` et `save input notes to dialog`. Les dialogues sont natifs et leur annulation ne modifie rien. On peut aussi utiliser un chemin littéral à la place de `dialog`. La lecture refuse les fichiers binaires contenant un octet nul et ceux dépassant 1 Mio ; la sauvegarde utilise un fichier temporaire dans le même dossier, puis le remplace. Les textes utilisent l'encodage ANSI de Windows, pas UTF-8 de manière garantie. L'éditeur ne prévient pas des modifications non enregistrées avant ouverture ou fermeture.

Les blocs `on change nom`, `on select nom` et `on double_click nom` acceptent les mêmes actions que les boutons. `on change` fonctionne sur `input` et `textarea`, `on select` sur `list` et `dropdown`, et `on double_click` sur `list`. Le chargement ou l'effacement d'un champ peut aussi déclencher `on change`. Les événements s'exécutent sur le thread de l'interface ; un seul bloc par événement et contrôle est autorisé.

## Gestionnaire de tâches simplifié

L'exemple `examples/task_manager.vx` utilise également ces actions spécialisées :

```vex
add input task_input with dropdown priority_box to list task_list
remove selected from list task_list confirmed
save list task_list to "taskflow.txt"
save list task_list to "taskflow.txt" if checked auto_save
load list task_list from "taskflow.txt"
```

L'ajout préfixe le texte par la priorité, la suppression demande une confirmation, et la sauvegarde écrit une ligne par entrée. Le fichier est relatif au **répertoire courant du processus** et la sauvegarde écrase directement son contenu ; elle n'est pas atomique. La case ne déclenche pas elle-même de sauvegarde : elle conditionne les actions de sauvegarde après ajout et suppression. Les erreurs sont signalées par une boîte de dialogue ; un fichier absent au chargement est ignoré.

La barre d'état suit la largeur de la fenêtre. `dark` colore son fond et les libellés statiques, sans appliquer un thème sombre complet à tous les contrôles. Les textes utilisent actuellement les API ANSI de Windows : les caractères non ASCII peuvent être mal affichés selon la page de codes. Les minuteurs s'exécutent sur le thread de l'interface et ne sont pas de haute précision.

`import "fichier.vx"` est résolu à la racine relativement au fichier courant, avec détection des cycles et déduplication. Les fichiers sont concaténés logiquement : le résultat doit former une seule fenêtre valide. Ce n'est pas encore un système de modules général.

## Limites importantes

Les enregistrements, listes de données générales, fonctions, boucle `for`, contrôles de tableau et de menu, opérations de fichiers générales, JSON, processus et boîtes de dialogue de fichiers ne sont **pas implémentés**. Les actions de liste ci-dessus sont spécialisées et ne remplacent pas ces fonctionnalités. Les instructions inconnues sont rejetées. Le gestionnaire de tâches est une démonstration limitée, et non l'application complète initialement demandée. Ce prototype n'est pas une version 1.0 prête pour la production.

### Ouvrir les fichiers `.vx` avec Vex Studio

L'installation enregistre l'association `.vx` dans le profil Windows courant, sans droits administrateur. Double-cliquez sur un fichier `.vx` pour l'ouvrir dans Studio, ou utilisez le bouton **Associer les fichiers .vx** pour réparer l'association. Si Windows conserve une autre application choisie par défaut, sélectionnez Vex Studio dans les paramètres des applications par défaut. On peut aussi lancer Studio avec le chemin du fichier en argument ; un chemin vide ou invalide ouvre un éditeur vierge. Les fichiers ouverts doivent être encodés en UTF-8.

L'icône est intégrée à l'exécutable à la compilation par `build.rs`, sans compilateur de ressources externe. La chaîne de compilation et l'éditeur de liens Windows restent nécessaires.

### Raccourcis clavier et placement dynamique

Dans Vex Studio : **Ctrl+A** sélectionne le texte de l'éditeur, **Ctrl+S** enregistre, **Ctrl+O** ouvre, **Ctrl+N** crée un document, **Ctrl+B** compile et **F5** lance le programme. Copier, coller, couper et annuler sont assurés par le contrôle d'édition Windows. Les commandes fonctionnent aussi lorsque l'éditeur a le focus.

Dans une application Vex, `examples/raccourcis.vx` montre `on key "Escape"`, `on shortcut "Ctrl+S"`, `move message to 40, 25` et `resize message to 320x30`. Les touches prises en charge comprennent les lettres, chiffres, flèches, Espace, Échap, Entrée et F1 à F12. Les raccourcis acceptent les modificateurs `Ctrl`, `Shift` et `Alt`. Ils sont interceptés pour la fenêtre et ses contrôles : une touche capturée n'est pas transmise au champ qui possède le focus. `if key_down("Space")` teste l'état courant ; `every 16 ms` programme un minuteur Windows, sans garantie de cadence exacte. Les positions et tailles de `move` et `resize` sont actuellement des entiers littéraux ; le placement automatique de la barre d'état reprend au redimensionnement de la fenêtre.

### Archive Windows autonome

Les publications par tag créent `Vex-Windows.zip`, contenant les exécutables, leur icône, les exemples, l'installateur et une distribution tierce de TCC vérifiée par SHA-256 lors de la création de l'archive. Après extraction, lancez `Installer Vex.cmd` : l'installation ne nécessite ni Rust ni téléchargement supplémentaire. Les exemples déjà présents dans le profil ne sont pas écrasés. Les signatures Authenticode des exécutables restent optionnelles et nécessitent le certificat configuré dans les secrets de publication ; l'installation ne crée ni ne rend automatiquement fiable un certificat local.

`collides(x1, y1, w1, h1, x2, y2, w2, h2)` teste le chevauchement strict de deux rectangles de dimensions positives : des rectangles qui se touchent seulement par un bord ne se chevauchent pas. Dans un événement, `beep 440, 100` émet un son système de 440 Hz pendant 100 ms ; cet appel bloque le thread de l'interface pendant sa durée. Les valeurs hors de 37–32767 Hz ou de 1–60000 ms sont ignorées.

### Cartes et contrôles stylisés

`examples/carte_stylisee.vx` présente un panneau, un texte et des boutons nommés avec couleurs, bordures, marge intérieure et police. Ces contrôles acceptent `color`, `bg` ou `background`, `border`, `border_width`, `padding`, `font`, `size`, `bold` et `italic`. Les couleurs sont au format `#RRGGBB` ou parmi `red`, `green`, `blue`, `white`, `black`, `gold` et `gray`. `set color of` et `set bg of` modifient un panneau ou un contrôle compatible ayant reçu un style à sa déclaration. `clear list elements` vide une liste graphique.

Les panneaux sont des contrôles dessinés, pas encore des conteneurs hiérarchiques : déclarez-les avant les contrôles à afficher au-dessus. Les champs `input` et `textarea` acceptent couleurs, police et marge horizontale ; les listes graphiques acceptent couleurs et police. Leur bordure personnalisée, ainsi que la marge des listes, ne sont pas encore prises en charge. Les autres types de contrôles ne sont pas encore stylisables. Les boutons et textes stylisés utilisent un dessin Win32 personnalisé ; le texte est tronqué avec des points si la place manque. Utilisez `resize` pour changer leur taille.

Les listes graphiques acceptent aussi `add "Bonjour {nom}" to list elements` et `remove selected from list elements` (sans confirmation), ainsi que `clear list elements`. `if file_exists("notes.txt")` vérifie qu'un fichier existe ; les chemins utilisent actuellement les API Windows ANSI du compilateur.
