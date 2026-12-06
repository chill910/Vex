# Découvrir le prototype Vex

## 1. Préparer les outils

Installez Rust et un compilateur C Windows compatible. Compilez le compilateur avec `cargo build --release`. Vérifiez le fichier d'exemple avec `target\release\vex.exe check examples\bonjour.vx`, puis produisez l'application avec `target\release\vex.exe build examples\bonjour.vx`.

## 2. Construire une fenêtre

`window` signifie « fenêtre ». Il prend un titre, `size` suivi d'une largeur et d'une hauteur séparées par `x`, puis `light` ou `dark`. Indentez les contrôles avec des espaces. `text` affiche un texte ; `at` introduit les coordonnées horizontale et verticale. La taille indiquée est celle de la fenêtre extérieure, pas de sa zone cliente.

## 3. Lire et utiliser du texte

`input` déclare un champ nommé, son indication initiale, sa position et sa largeur (`width`). `button` crée un bouton. Une instruction `popup` indentée sous celui-ci affiche une boîte de dialogue quand on clique. Dans son titre ou son message, `{nom}` insère le texte actuel du champ nommé. Les noms doivent être uniques et composés de lettres ASCII, chiffres et traits de soulignement ; le premier caractère ne peut pas être un chiffre.

## 4. Imports

Une ligne `import "autre.vx"` à la racine inclut un fichier relatif au fichier qui importe. Les inclusions répétées ne sont traitées qu'une fois, et les cycles sont signalés. Le résultat doit toujours contenir une seule fenêtre. Les fonctions et modules indépendants ne sont pas encore disponibles.

## Exercice corrigé

Créez un champ `prenom` et affichez-le au clic :

```vex
window "Exercice" size 400x200 light
    input prenom "Prenom" at 20, 20 width 200
    button "Afficher" at 240, 20
        popup "Message" "Bonjour {prenom}"
```

Modifiez le texte du champ et cliquez à nouveau : la valeur affichée est lue au moment du clic. Pour les limites actuelles, notamment l'absence de listes et d'opérations de fichiers générales, consultez le README.

## 5. Contrôles et événements disponibles

Le fichier `examples/controles.vx` montre `checkbox`, `dropdown`, `list` et `status`. La case et la liste déroulante sont affichées et réagissent à la souris ; ces contrôles peuvent être utilisés par les actions spécialisées de l’exemple de tâches, mais ne fournissent pas encore de variables générales. `on start` s'exécute après la création des contrôles, `every 30 seconds` déclenche une action périodique et `on close` s'exécute avant la fermeture. Dans ces blocs ou dans un bouton, `clear input nom` vide un champ et `set text of status to "texte"` change la barre d'état. Les interpolations de ces textes sont limitées aux champs `input`.

## 6. Exemple de tâches et sauvegarde

`examples/task_manager.vx` montre une application simple. Saisissez une tâche, choisissez une priorité et cliquez sur Ajouter. Sélectionnez une ligne puis cliquez sur Supprimer : une confirmation apparaît. Sauvegarder écrit `taskflow.txt` dans le répertoire courant, Recharger lit ce fichier, et le démarrage le recharge s'il existe. Lorsque la case est cochée, les boutons Ajouter et Supprimer déclenchent aussi une sauvegarde. Le fichier est écrasé directement ; sauvegardez-le séparément si son contenu est important.

Les instructions spécialisées `add input ... with dropdown ... to list ...`, `remove selected from list ... confirmed`, `save list ... to ...` et `load list ... from ...` manipulent les contrôles de cet exemple. Elles ne sont pas des listes ou des opérations de fichiers générales. Les fonctions, la boucle `for` et les enregistrements restent indisponibles.

## 7. Variables et expressions

Une déclaration à l'indentation de la fenêtre, par exemple `set count = 0`, crée une variable globale. Dans un bouton, `set count = count + 1` la modifie. Le type est déterminé à la déclaration : nombre, texte ou booléen. Les opérateurs arithmétiques et logiques sont décrits dans le README ; les variables peuvent être interpolées dans une action `popup` ou de statut. Ouvrez `examples/compteur.vx`, compilez-le, puis cliquez sur Ajouter : la valeur est conservée entre les clics.

**Exercice corrigé :** modifier `set count = count + 1` en `set count = count + 2`. Chaque clic augmente alors le nombre de deux. Une affectation de texte à `count` est refusée car son type est numérique.

## 8. Conditions, répétitions et fichiers texte

Ouvrez `examples/conditions.vx` et observez les blocs indentés. `if` exécute son bloc lorsque sa condition est vraie ; les blocs `else if` puis `else` sont facultatifs. `while` répète son bloc tant que sa condition reste vraie. `repeat 3 times` exécute son bloc trois fois. Évitez les boucles trop longues dans une interface : elles empêchent Windows de traiter les messages.

Pour écrire une variable texte, utilisez `save "message.txt" with message` ; pour ajouter du texte, utilisez `append "message.txt" with " suite"`. Le fichier est situé dans le répertoire courant. Les actions n'ajoutent pas de saut de ligne automatiquement et l'écriture n'est pas atomique. La lecture générale n'est pas encore prise en charge.

**Exercice corrigé :** dans `examples/conditions.vx`, remplacez `repeat 3 times` par `repeat 2 times`. Le compteur augmente alors de deux à chaque clic, jusqu'à la remise à zéro prévue par l'exemple.

## 9. Notes, dialogues et lancement avec PowerShell

Compilez `examples/notes.vx`, puis lancez `./examples/notes.exe`. Le bouton Ouvrir utilise un dialogue natif pour charger un texte dans la zone multiligne ; Enregistrer ouvre un dialogue de sauvegarde. Une modification actualise la barre d'état grâce à `on change notes`. Ce petit éditeur ne détecte pas les modifications non enregistrées avant de fermer ou de charger un autre fichier. Il utilise la page de codes ANSI Windows et accepte au plus 1 Mio ; conservez une copie de vos données importantes.

Pour un chemin calculé dans PowerShell, construisez-le avec `Join-Path` et utilisez l'opérateur d'appel :

```powershell
$exe = Join-Path $env:TEMP 'vex_test\task_manager.exe'
& $exe
```

La commande seule `$env:TEMP\vex_test\task_manager.exe` n'est pas une invocation valide. Voir le README pour créer le dossier et compiler l'exemple dans ce chemin.

## 10. Dépanner la compilation et le lancement sous Windows

Les messages suivants correspondent à des étapes différentes :

- **`Permission denied` pendant `vex build`** : le compilateur n'a pas pu écrire le fichier de sortie. Un exécutable déjà ouvert ou un problème de droits peuvent en être la cause. Fermez d'abord l'application, puis réessayez. Un dossier temporaire neuf permet de vérifier si le problème concerne le fichier de sortie initial.
- **`CommandNotFoundException` au lancement** : vérifiez le chemin avec `Test-Path` et lancez un chemin construit avec `&`, comme dans la section précédente.
- **`Ressources système insuffisantes pour terminer le service demandé` au lancement** : Windows a refusé de démarrer l'exécutable. Ce message seul ne permet pas de déterminer si la cause vient de Windows, de la sécurité, de l'exécutable généré ou de la chaîne de compilation. Une compilation qui affiche une taille ne prouve pas que le programme pourra être exécuté ; 11 Ko n'indique pas non plus, à lui seul, une erreur.

### Reproduire dans un dossier neuf

Depuis la racine du dépôt dans PowerShell, avec `target\release\vex.exe` déjà disponible :

```powershell
$dir = Join-Path $env:TEMP ('vex_diag_' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $dir | Out-Null
Copy-Item .\examples\task_manager.vx $dir
$source = Join-Path $dir 'task_manager.vx'
$exe = Join-Path $dir 'task_manager.exe'
& .\target\release\vex.exe build $source
if ($LASTEXITCODE -ne 0) { throw 'La compilation a échoué.' }
Get-Item -LiteralPath $exe | Select-Object FullName, Length, LastWriteTime
& $exe
```

### Comparer avec une fenêtre minimale

Dans la même session PowerShell et le même dossier, compilez ce programme avec **le même** `vex.exe`. L'encodage ASCII convient ici car le texte est volontairement composé de caractères ASCII ; il évite aussi l'ajout d'une marque d'ordre des octets par certaines versions de PowerShell.

```powershell
$mini = Join-Path $dir 'mini.vx'
@'
window "Test" size 300x150 light
    text "Bonjour" at 20, 20
'@ | Set-Content -LiteralPath $mini -Encoding Ascii
& .\target\release\vex.exe build $mini
if ($LASTEXITCODE -ne 0) { throw 'La compilation du test a échoué.' }
$miniExe = Join-Path $dir 'mini.exe'
Get-Item -LiteralPath $miniExe | Select-Object FullName, Length, LastWriteTime
& $miniExe
```

Si les deux programmes échouent, notez les deux messages et vérifiez les ressources dans le Gestionnaire des tâches. Après avoir enregistré votre travail, un redémarrage peut aider à distinguer un problème temporaire. Consultez aussi l'Historique de protection de Sécurité Windows, sans désactiver la protection. Si seul le gestionnaire de tâches échoue, conservez les deux exécutables pour comparer la sortie du compilateur. Dans les deux cas, transmettez les messages exacts, la version de Windows et la sortie de `vex version` ; la cause ne peut pas être établie à partir du seul message d'erreur.

## 11. Utiliser Vex Studio

Dans un clone Windows avec Rust installé, exécutez `.\install.ps1 -Local`, puis ouvrez le raccourci **Vex Studio**. L'éditeur peut ouvrir et enregistrer des fichiers UTF-8. Son panneau latéral insère des modèles par double-clic ; Tab insère quatre espaces. Utilisez Vérifier, Compiler ou Lancer : le fichier est enregistré avant l'exécution et les messages apparaissent dans le journal en bas. La barre inférieure affiche la position du curseur et la présence des outils.

Le bouton Environnement vérifie les fichiers disponibles ; Installer TCC demande une confirmation avant le téléchargement. Si `vex.exe` lui-même manque, lancez l'installateur. Les fonctions du langage absentes ne deviennent pas disponibles dans l'éditeur : consultez les limites du README.

La signature est une opération facultative : `vex sign .\examples\mon_app.exe` exige un certificat de signature valide déjà installé dans le magasin personnel de l'utilisateur. L'installation ne crée pas de certificat racine de confiance. Une signature ne garantit ni une réputation SmartScreen suffisante, ni l'absence d'une alerte antivirus.

## 12. Textes et contrôles dynamiques

`examples/texte_dynamique.vx` nomme un texte `message` et un bouton `modifier`. Un clic modifie leurs libellés, celui du champ et celui de la barre d'état, puis masque et désactive certains contrôles. Le bouton Réinitialiser les réaffiche et les réactive. `text "Bonjour" at 20, 20` et `button "OK" at 20, 60` restent valides quand aucun nom n'est nécessaire.

Un bloc `after 500 ms` fonctionne comme un événement à exécution unique. Une modification de champ par `set text of` peut déclencher `on change` : ne modifiez pas le même champ dans ce gestionnaire sans prévoir une condition d'arrêt.
