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
