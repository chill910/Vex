---
name: vex
description: Écrire, vérifier, expliquer ou dépanner une application graphique Windows en langage Vex dans ce dépôt.
---

# Développer en Vex

Utiliser ce skill lorsque la demande concerne une source `.vx`, Vex Studio ou le compilateur Vex. Répondre en français ; conserver les mots-clés Vex en anglais.

## Avant d'écrire

1. Lire `README.md` et `REFERENCE_VEX.md` du dépôt actif. La version installée peut être plus ancienne que le dépôt ; vérifier `vex version` et, si possible, les sources correspondantes.
2. Chercher un exemple proche dans `examples/` ou un modèle dans `src/studio_library.rs`. Pour un doute, vérifier le parseur et le générateur dans `src/main.rs` et `src/expressions.rs`.
3. Fournir un fichier complet, indiquer son chemin exact et respecter l'indentation. Une fenêtre unique commence par `window "..." size 400x200 light` ou `dark`. Déclarer les contrôles à son niveau et les actions sous un bouton ou événement.
4. Ne pas inventer d'instructions : les fonctions `task`, les listes générales, `for`, JSON, HTTP et canvas ne sont pas implémentés dans cette branche. Expliquer honnêtement lorsqu'une demande les nécessite et proposer une solution compatible seulement si elle répond réellement au besoin.

## Syntaxe essentielle

- `text` et `button` peuvent être nommés ; un contrôle doit être nommé pour être modifié. `input`, `textarea`, `checkbox`, `dropdown`, `list`, `checklist` et `panel` sont nommés. `status` désigne la barre d'état unique.
- `set count = 0` au niveau de la fenêtre déclare une variable ; `set count = count + 1` dans une action la modifie. Types : nombre, texte, booléen ; pas de changement de type ni de concaténation de texte.
- Les actions `popup`, `set text of`, `add`, `insert` et `set item` interpolent `{nom}` pour les variables et les contrôles nommés : `checkbox` donne `true` ou `false`, `dropdown` son choix et `list` ou `checklist` sa sélection (vide si aucune). Une initialisation de chaîne n'interpole pas ces valeurs.
- `focus nom` demande le focus pour un contrôle nommé accessible.
- Événements : `on start`, `on close`, `on change champ`, `on select liste`, `on double_click liste`, `on check liste`, `on uncheck liste`, `on key "Escape"`, `on shortcut "Ctrl+S"`, `every 100 ms`, `every 30 seconds`, `after 500 ms`. Les gestionnaires et les boucles s'exécutent sur le fil d'interface ; éviter tout traitement bloquant.
- Styles pour contrôles compatibles : `color`, `bg`, `border`, `border_width`, `padding`, `font`, `size`, `bold`, `italic` ; vérifier les restrictions par type dans la référence. Un panneau est visuel, pas un conteneur.
- Les fichiers relatifs utilisent le répertoire courant ; l'interface générée utilise les API ANSI et peut mal afficher les caractères non ASCII. Éviter de promettre l'Unicode complet.

## Formes obligatoires pour les champs et listes

Respecter chaque mot et chaque argument, y compris les guillemets, la virgule et les dimensions :

- Un champ s'écrit `input champ_tache "Votre tache" at 20, 50 width 250`. La chaîne et `width` sont obligatoires : `input champ_tache at 20, 50` est invalide. La chaîne est une indication visuelle, pas une valeur initiale ; utiliser `set text of champ_tache to "..."` pour définir une valeur.
- Une liste graphique s'écrit `list liste_taches at 20, 205 size 460x90`. `size largeurxhauteur` est obligatoire : `list liste_taches at 20, 205` est invalide.
- Ajouter un texte s'écrit `add "{champ_tache}" to list liste_taches`. Le mot `list` est obligatoire : `add "{champ_tache}" to liste_taches` est invalide. Les champs et les variables référencés entre accolades doivent exister.
- Pour modifier un libellé, le nommer : `text compteur "Taches ajoutees : 0" at 270, 165`, puis utiliser `set text of compteur to "Taches ajoutees : {total}"`. La variable `total` doit être déclarée au niveau de la fenêtre, par exemple `set total = 0`.
- Réinitialiser un compteur ne vide pas automatiquement la liste. Utiliser `clear list liste_taches` uniquement si la demande inclut aussi la suppression des éléments.

## Checklist : cases à cocher dans une liste

- Déclarer `checklist liste_taches at 20, 235 size 460x95` : le nom et la taille positive sont obligatoires.
- Ajouter une ligne décochée avec `add "{champ_prio} - {champ_tache}" to checklist liste_taches`, ou cochée avec `add "{champ_prio} - {champ_tache}" checked to checklist liste_taches`. Les champs interpolés doivent être déclarés.
- `on check liste_taches` et `on uncheck liste_taches` contiennent des actions indentées et se déclenchent après un changement effectué par l'utilisateur, pas après un ajout. L'utilisateur clique sur la case ou sélectionne la ligne et appuie sur Espace.
- `remove selected from checklist liste_taches` et `clear checklist liste_taches` suppriment respectivement la sélection et toutes les lignes. `on select` et `on double_click` sont aussi disponibles.
- Sauvegarder texte et cases avec `save checklist liste_taches to "taches.txt"`, ou avec `save checklist liste_taches to "taches.txt" if checked auto_save` si `auto_save` est une `checkbox`. Recharger avec `load checklist liste_taches from "taches.txt"`. Le format est spécifique aux checklists et ne doit pas être confondu avec celui de `list`. Un chargement ne déclenche pas les événements ; pour sauvegarder automatiquement les changements, appeler `save` dans les actions d'ajout, de suppression et dans `on check` et `on uncheck`.
- Lire la sélection avec `selected_text of liste_taches` et `selected_index of liste_taches`, et le nombre de lignes avec `count of liste_taches`. Sans sélection, texte vide et indice -1. `is_checked(liste_taches, 2)` teste une case ; un indice invalide donne `false`.
- Indices à partir de 0 : `set item 2 of liste_taches to "Texte"`, `insert "Texte" at 1 into checklist liste_taches`, `insert "Texte" checked at 1 into checklist liste_taches`, `set checked of item 2 of liste_taches to true`. L'indice de ces actions est un littéral ou une variable numérique. Une modification programmatique ne déclenche pas `on check`/`on uncheck`. Les événements ne transmettent pas directement l'identité de la ligne.
- Les styles personnalisés et les opérations de fichiers de `list` ne s'appliquent pas à `checklist`. Voir `examples/checklist.vx`, `examples/taskflow_checklist.vx` et `examples/listes_avancees.vx`.

### Exemple de sauvegarde de checklist

Fichier `exemple_sauvegarde.vx` :

```vex
window "Taches" size 480x320 light
    checkbox auto_save "Sauvegarde automatique" at 20, 20 checked
    checklist taches at 20, 60 size 400x160
    button "Ajouter" at 20, 240
        add "Nouvelle tache" to checklist taches
        save checklist taches to "taches.txt" if checked auto_save
    on start
        load checklist taches from "taches.txt"
    on check taches
        save checklist taches to "taches.txt" if checked auto_save
    on uncheck taches
        save checklist taches to "taches.txt" if checked auto_save
```

## Construire une interface dans Studio

L'onglet **Interface** ajoute des contrôles et propose 13 styles prédéfinis ; une fenêtre est créée si le document est vide. Le glisser-déposer met à jour les coordonnées du code. Sélectionner un élément permet de changer son texte, sa taille lorsque la déclaration le permet, et d'appliquer un style compatible. Cliquer sur le fond permet de modifier le titre et la taille de la fenêtre ; une barre d'état peut aussi être ajoutée. **Style** remplace les styles existants ; **Appliquer couleurs** ne modifie que les couleurs renseignées. L'aperçu est schématique et les projets avec `import` ne sont pas pris en charge par le constructeur. Les actions, événements, propriétés non proposées et véritables menus Windows ne sont pas construits visuellement : ne pas prétendre le contraire. Le code reste modifiable dans l'onglet **Code**.

### Exemple de gestionnaire de tâches complet

Fichier `gestionnaire_taches.vx` :

```vex
window "Gestionnaire de taches" size 520x340 light
    set total = 0
    text "Nouvelle tache :" at 20, 20
    input champ_tache "Votre tache" at 20, 50 width 250
    text "Priorite (Normale / Haute / Basse) :" at 20, 90
    input champ_prio "Normale" at 20, 120 width 250
    button btn_ajouter "Ajouter" at 20, 160
        set total = total + 1
        add "{champ_prio} - {champ_tache}" to list liste_taches
        set text of compteur to "Taches ajoutees : {total}"
    button btn_reset "Reinitialiser" at 140, 160
        set total = 0
        set text of compteur to "Taches ajoutees : 0"
    text compteur "Taches ajoutees : 0" at 270, 165
    list liste_taches at 20, 205 size 460x90
```

La priorité est un champ libre : son indication « Normale » ne constitue pas une valeur par défaut et aucune validation de priorité ou de champ vide n'est effectuée dans cet exemple. Le bouton de réinitialisation ne vide pas la liste.

## Autre exemple complet

Fichier `exemple.vx` :

```vex
window "Compteur" size 420x220 light
    set count = 0
    text resultat "Valeur : 0" at 20, 20
    button ajouter "Ajouter" at 20, 60
        set count = count + 1
        set text of resultat to "Valeur : {count}"
    on shortcut "Ctrl+R"
        set count = 0
        set text of resultat to "Valeur : {count}"
```

## Vérifier et dépanner

1. Avant de livrer du code, relire les formes obligatoires ci-dessus, enregistrer la source en UTF-8 sans BOM et lancer `vex check exemple.vx` quand le compilateur est accessible. Si la vérification est impossible, le dire explicitement et ne pas prétendre que le code a été vérifié. Si le dépôt est disponible mais Vex non installé, construire avec `cargo build --release --locked --bins`, puis utiliser `target/release/vex check exemple.vx` sur Linux ou `target\release\vex.exe check exemple.vx` sur Windows. `check` ne vérifie ni l'exécution Windows ni la compilation C. `vex build exemple.vx --out dossier` écrit l'exécutable dans un dossier existant.
2. Corriger la première erreur signalée : indentation en espaces, chaîne entre guillemets, virgule, identifiant unique, type ou référence à un contrôle compatible. Recommencer jusqu'au succès.
3. Sur Windows équipé d'un compilateur C, lancer `vex build exemple.vx`, puis tester `exemple.exe` et ses événements manuellement. `vex run exemple.vx` produit un exécutable temporaire et attend sa fermeture. Ne pas prétendre avoir testé l'interface si Windows ou le compilateur C ne sont pas disponibles.
4. Pour un modèle Studio, insérer sur une ligne vide ou remplacer une sélection ; un projet complet exige un document vide. Adapter les noms et vérifier le fichier entier.
5. En cas d'alerte antivirus, rapporter le message et proposer une investigation sans désactiver les protections ni créer d'exclusion. Une signature ne garantit pas la confiance de SmartScreen.
