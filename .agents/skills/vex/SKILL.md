---
name: vex
description: Écrire, vérifier, expliquer ou dépanner une application graphique Windows en langage Vex dans ce dépôt.
---

# Développer en Vex

Utiliser ce skill lorsque la demande concerne une source `.vx`, Vex Studio ou le compilateur Vex. Répondre en français ; conserver les mots-clés Vex en anglais.

## Avant d'écrire

1. Lire `README.md` et `REFERENCE_VEX.md` du dépôt actif. La version installée peut être plus ancienne que le dépôt ; vérifier `vex version` et, si possible, les sources correspondantes. Ne pas supposer que la prérelease contient les changements de cette branche.
2. Chercher un exemple proche dans `examples/` ou un modèle dans `src/studio_library.rs`. Pour un doute, vérifier le parseur et le générateur dans `src/main.rs` et `src/expressions.rs`.
3. Fournir un fichier complet, indiquer son chemin exact et respecter l'indentation. Une fenêtre unique commence par `window "..." size 400x200 light` ou `dark`. Déclarer les contrôles à son niveau et les actions sous un bouton ou événement.
4. Ne pas inventer d'instructions : les fonctions `task`, les listes générales, `for`, JSON, HTTP et canvas ne sont pas implémentés dans cette branche. Expliquer honnêtement lorsqu'une demande les nécessite et proposer une solution compatible seulement si elle répond réellement au besoin.

## Syntaxe essentielle

- `text` et `button` peuvent être nommés ; un contrôle doit être nommé pour être modifié. `input`, `textarea`, `checkbox`, `dropdown`, `list` et `panel` sont nommés. `status` désigne la barre d'état unique.
- `set count = 0` au niveau de la fenêtre déclare une variable ; `set count = count + 1` dans une action la modifie. Types : nombre, texte, booléen ; pas de changement de type ni de concaténation de texte.
- Les actions `popup`, `set text of` et `add "..." to list` interpolent `{nom}` pour les champs et variables. Une initialisation de chaîne n'interpole pas ces valeurs.
- Événements : `on start`, `on close`, `on change champ`, `on select liste`, `on double_click liste`, `on key "Escape"`, `on shortcut "Ctrl+S"`, `every 100 ms`, `every 30 seconds`, `after 500 ms`. Les gestionnaires et les boucles s'exécutent sur le fil d'interface ; éviter tout traitement bloquant.
- Styles pour contrôles compatibles : `color`, `bg`, `border`, `border_width`, `padding`, `font`, `size`, `bold`, `italic` ; vérifier les restrictions par type dans la référence. Un panneau est visuel, pas un conteneur.
- Les fichiers relatifs utilisent le répertoire courant ; l'interface générée utilise les API ANSI et peut mal afficher les caractères non ASCII. Éviter de promettre l'Unicode complet.

## Exemple complet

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

1. Enregistrer la source en UTF-8 sans BOM et lancer `vex check exemple.vx`. Si le dépôt est disponible mais Vex non installé, construire avec `cargo build --release --locked --bins`, puis utiliser `target/release/vex check exemple.vx` sur Linux ou `target\release\vex.exe check exemple.vx` sur Windows. `check` ne vérifie ni l'exécution Windows ni la compilation C.
2. Corriger la première erreur signalée : indentation en espaces, chaîne entre guillemets, virgule, identifiant unique, type ou référence à un contrôle compatible. Recommencer jusqu'au succès.
3. Sur Windows équipé d'un compilateur C, lancer `vex build exemple.vx`, puis tester `exemple.exe` et ses événements manuellement. `vex run exemple.vx` produit un exécutable temporaire et attend sa fermeture. Ne pas prétendre avoir testé l'interface si Windows ou le compilateur C ne sont pas disponibles.
4. Pour un modèle Studio, insérer sur une ligne vide ou remplacer une sélection ; un projet complet exige un document vide. Adapter les noms et vérifier le fichier entier.
5. En cas d'alerte antivirus, rapporter le message et proposer une investigation sans désactiver les protections ni créer d'exclusion. Une signature ne garantit pas la confiance de SmartScreen.
