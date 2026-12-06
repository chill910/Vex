# Apprendre Vex

Vex permet d'écrire une petite interface Windows avec des mots-clés anglais et une structure indentée. Ce guide accompagne l'état actuel du dépôt ; la [référence](REFERENCE_VEX.md) détaille toutes les constructions reconnues et les restrictions de chaque contrôle.

## 1. Installer et ouvrir Studio

Suivez l'installation Windows dans le [README](README.md). Un clone sur la bonne branche peut être mis à jour avec `git pull`.

Dans Vex Studio, choisissez **Nouveau**, puis une fenêtre complète dans la bibliothèque. Le champ de recherche filtre les modèles ; sélectionnez-en un pour voir son aperçu et son contexte. Cliquez sur **Insérer le modèle** ou double-cliquez. Un projet complet ne s'insère que dans un document vide ; un fragment s'insère sur une ligne vide ou remplace la sélection. Adaptez les noms et l'indentation au programme.

L'onglet **Interface** propose un aperçu, des contrôles à ajouter et des styles prédéfinis. Glissez un élément pour déplacer ses coordonnées dans le code ; sélectionnez-le pour modifier son texte ou sa taille quand son type le permet. **Style** remplace les styles de la déclaration. Les champs de couleur et **Appliquer couleurs** changent seulement les couleurs renseignées. L'aperçu est schématique : les actions et menus non pris en charge doivent être traités dans le code. Les fichiers avec `import` restent modifiables dans l'éditeur de code seulement.

Enregistrez en `.vx` avec **Enregistrer** ou Ctrl+S. **Vérifier** détecte les erreurs de syntaxe et de types, **Compiler** crée un `.exe` à côté de la source et **Lancer** construit puis exécute temporairement. Ces commandes enregistrent d'abord le document. Les messages apparaissent dans la zone de sortie ; l'indicateur de modification signale les changements non enregistrés. Ctrl+O ouvre, Ctrl+N crée, Ctrl+B compile, F5 lance et Ctrl+A sélectionne tout.

## 2. Créer une fenêtre

Fichier `examples/bonjour.vx` :

```vex
window "Bonjour" size 400x200 light
    text "Comment vous appelez-vous ?" at 20, 20
    input username "Votre nom" at 20, 55 width 220
    button "Saluer" at 250, 55
        popup "Bonjour" "Bonjour, {username} !"
```

La fenêtre est la racine. Ses contrôles sont indentés de quatre espaces ; l'action est indentée sous le bouton. `{username}` est remplacé par le texte courant du champ dans le message. Les noms doivent être uniques et constitués de lettres ASCII, chiffres ou `_`, sans commencer par un chiffre.

## 3. Modifier l'interface et compter

Fichier `examples/compteur.vx` :

```vex
window "Compteur" size 420x220 light
    set count = 0
    set enabled = true
    set label = "Valeur"
    text "Cliquez pour augmenter le compteur." at 20, 20
    button "Ajouter" at 20, 60
        set count = count + 1
        set enabled = count < 10 and true
        set text of status to "{label} : {count}, actif : {enabled}"
    button "Remettre" at 150, 60
        set count = 0
        set text of status to "{label} : {count}"
    status "Pret" at bottom
```

Les variables sont déclarées au niveau de la fenêtre et gardent leur type. Dans les actions acceptant l'interpolation, on peut afficher aussi bien des variables que des champs. Une chaîne de déclaration n'est pas interpolée. Pour modifier un texte ou bouton, donnez-lui un nom ; les exemples `texte_dynamique.vx` et `carte_stylisee.vx` montrent aussi visibilité, activation, styles et panneaux.

## 4. Poursuivre

- `examples/conditions.vx` : conditions et boucles. Attention : une boucle longue bloque l'interface.
- `examples/notes.vx` : zone multiligne et dialogues d'ouverture et d'enregistrement.
- `examples/task_manager.vx` : liste graphique, sélection et sauvegarde.
- `examples/checklist.vx` : éléments cochés, ajout et événements de cochage.
- `examples/taskflow_checklist.vx` : sauvegarde et rechargement des états cochés.
- `examples/listes_avancees.vx` : sélection, insertion, modification et état des lignes.
- `examples/raccourcis.vx` : touches, déplacements, collisions et bip.
- `examples/carte_stylisee.vx` : police, couleurs, bordure et panneau.

Pour un assistant IA, consultez les instructions d'installation et d'utilisation du [skill Vex](UTILISER_SKILL_IA.md). Demandez-lui un fichier complet et la commande de vérification, puis vérifiez et testez vous-même le résultat.

## 5. En cas de problème

- **Erreur de syntaxe** : lisez le fichier et la ligne indiqués ; vérifiez indentation, guillemets, virgules et noms uniques. Les tabulations d'indentation sont interdites.
- **Contrôle inconnu ou incompatible** : vérifiez son nom et son type ; tous les contrôles n'acceptent pas toutes les actions ni tous les styles.
- **Compilateur C introuvable** : vérifiez l'environnement dans Studio ou lancez son bouton **Installer TCC**. Sur Windows, Vex tente aussi l'installation de TCC si aucun compilateur n'est trouvé ; cela nécessite le réseau.
- **Accents incorrects** : les applications générées utilisent encore les API ANSI Windows ; le résultat dépend de la page de codes. Utilisez des libellés ASCII si nécessaire.
- **Alerte de sécurité** : ne désactivez pas l'antivirus. Relevez le message et consultez l'historique de protection ; voir le README pour la signature et les alertes.
