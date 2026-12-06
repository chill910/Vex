# Référence du langage Vex

Cette référence décrit le compilateur présent dans cette branche. Pour apprendre progressivement, voir [GUIDE_APPRENTISSAGE.md](GUIDE_APPRENTISSAGE.md) ; pour des modèles vérifiés, consulter `src/studio_library.rs` et `examples/`.

## Structure et règles

Une source UTF-8 contient une seule déclaration `window "Titre" size 720x480 light` ou `dark`, à la racine. La taille est celle de la fenêtre extérieure. Les déclarations sous la fenêtre partagent une indentation en espaces ; les actions sont indentées sous un bouton ou un événement. Évitez les tabulations. Les coordonnées et tailles déclaratives sont des entiers littéraux de 0 à 32767 ; la taille de la fenêtre et celle d'un panneau doivent être positives. Les tailles utilisent `largeurxhauteur`, sans espaces autour de `x`.

Les noms sont uniques dans le programme, composés de lettres ASCII, chiffres ou `_`, et commencent par une lettre ou `_`. `status` est réservé comme nom de contrôle à la barre d'état ; `true`, `false`, `and`, `or` et `not` ne sont pas des identifiants. Les chaînes utilisent des guillemets ; les échappements reconnus sont `\n`, `\t`, `\"` et `\\`. `#` introduit un commentaire, sauf une couleur hexadécimale après une propriété de couleur.

`import "autre.vx"` à la racine inclut un fichier relatif au fichier qui importe. Les fichiers inclus sont dédupliqués et les cycles détectés ; le résultat assemblé doit contenir une seule fenêtre. Ce n'est pas un système de modules ou de fonctions.

## Contrôles

| Déclaration à l'intérieur de la fenêtre | Rôle |
| --- | --- |
| `text "Bonjour" at 20, 20` ; `text message "Bonjour" at 20, 20` | Texte non nommé ou nommé ; `label` est un synonyme. |
| `input nom "Votre nom" at 20, 55 width 220` | Champ nommé avec indication initiale. |
| `textarea notes at 20, 100 size 400x200` | Champ multiligne nommé. |
| `button "OK" at 20, 55` ; `button action "OK" at 20, 55` | Bouton non nommé ou nommé, suivi d'actions indentées. |
| `checkbox actif "Actif" at 20, 100 checked` | Case nommée ; `checked` est facultatif. |
| `dropdown choix ["Un", "Deux"] at 220, 100 width 140` | Liste déroulante nommée, avec choix littéraux. |
| `list elements at 20, 150 size 400x200` | Liste graphique nommée. |
| `checklist taches at 20, 150 size 400x200` | Liste graphique nommée avec cases à cocher et dimensions positives. |
| `panel carte at 10, 10 size 450x200 bg #102030 border gold` | Panneau visuel nommé, dessiné derrière les autres contrôles. |
| `status "Pret" at bottom` | Barre d'état unique, redimensionnée avec la fenêtre. |

Les panneaux ne sont pas des conteneurs hiérarchiques : les autres contrôles restent enfants de la fenêtre. Un `text` ou `button` doit être nommé pour être modifié par son nom. `input`, `textarea`, `checkbox`, `dropdown`, `list`, `checklist` et `panel` sont nécessairement nommés. Une liste graphique n'est pas une liste de données générale.

## Styles

Les `text` et `button` nommés, ainsi que les `panel`, acceptent à la suite de leur déclaration `color`, `bg` ou `background`, `border`, `border_width`, `padding`, `font "Segoe UI"`, `size 16`, `bold` et `italic`. `input` et `textarea` acceptent couleur, fond, police et marge horizontale ; `list` accepte couleur, fond et police. Les bordures personnalisées des champs et listes, ainsi que la marge des listes, sont refusées. Les autres contrôles ne prennent pas ces styles.

Les couleurs sont `#RRGGBB` ou `red`, `green`, `blue`, `white`, `black`, `gold`, `gray` ou `grey`. Les propriétés ne doivent pas être répétées. La police a une taille de 1 à 512 ; le texte et les boutons stylisés sont dessinés par Vex et leur texte peut être tronqué. Les panneaux ont toujours un style ; pour `set color of` et `set bg of`, les autres contrôles compatibles doivent avoir au moins une propriété de style à la déclaration. Voir `examples/carte_stylisee.vx`.

## Variables et expressions

À l'indentation de la fenêtre, `set compteur = 0`, `set titre = "Bonjour"` ou `set actif = true` déclare une variable globale. Les variables déclarées précédemment peuvent participer aux initialisations suivantes. Dans une action, `set compteur = compteur + 1` modifie une variable existante sans changer son type.

Les types sont nombre, texte et booléen. Les nombres acceptent `+`, `-`, `*`, `/`, parenthèses et comparaisons `<`, `<=`, `>`, `>=`, `==`, `!=`. Les booléens acceptent `and`, `or`, `not`, `==`, `!=`. Les textes acceptent `==` et `!=`, sans concaténation. `file_exists("notes.txt")` teste l'existence d'un fichier, `key_down("Space")` l'état d'une touche et `collides(x1, y1, w1, h1, x2, y2, w2, h2)` le chevauchement strict de deux rectangles à dimensions positives. Leurs arguments respectent les types vérifiés par le compilateur.

Dans les chaînes de `popup`, `set text of`, `add`, `insert` et `set item`, `{nom}` interpole une variable ou un contrôle nommé : texte courant pour les champs, textes, boutons et `status`, `true`/`false` pour une case, choix sélectionné pour un `dropdown`, texte sélectionné pour une `list` ou `checklist`. Sans sélection, le résultat est vide ; un panneau n'a pas de texte. Une chaîne d'initialisation ou de sauvegarde n'est pas interpolée de cette façon. Les variables texte utilisent un tampon de 4096 octets, les valeurs interpolées de champs un tampon de 2048 octets. Les applications générées utilisent des API ANSI Windows : les caractères non ASCII peuvent être altérés selon la page de codes.

## Événements

Les blocs `on start`, `on close`, `every N seconds`, `every N ms`, `after N ms`, `on change nom`, `on select nom`, `on double_click nom`, `on check nom`, `on uncheck nom`, `on key "Escape"` et `on shortcut "Ctrl+S"` contiennent des actions indentées. `after` s'exécute une fois ; les périodes doivent être positives. Les minuteurs utilisent le fil d'interface Windows et ne garantissent pas une cadence exacte.

`on change` cible un champ `input` ou `textarea` ; `on select` cible une `list`, une `checklist` ou un `dropdown` ; `on double_click` cible une `list` ou une `checklist`. `on check` et `on uncheck` ciblent uniquement une `checklist`. Une modification d'un champ depuis son propre gestionnaire peut déclencher à nouveau l'événement. `on start` et `on close` sont uniques ; un événement de contrôle ou raccourci ne peut pas être déclaré deux fois pour la même cible. `close` est interdit dans `on close`.

Les touches comprennent lettres et chiffres, `Left`, `Right`, `Up`, `Down`, `Space`, `Escape` ou `Esc`, `Enter`, `Tab`, `Delete`, `Backspace` et `F1` à `F12`. `on key` attend une touche sans modificateur ; `on shortcut` attend au moins `Ctrl`, `Shift` ou `Alt`. Les événements clavier interceptent les touches correspondantes de la fenêtre et de ses contrôles : elles ne sont alors pas transmises au champ actif. Voir `examples/raccourcis.vx`.

## Actions

Les actions s'utilisent sous un bouton ou un événement, et peuvent être imbriquées dans `if`, `else if`, `else`, `while` ou `repeat expression times`. Les conditions doivent être booléennes et le nombre de répétitions numérique. Une boucle longue ou infinie bloque l'interface.

| Action | Effet |
| --- | --- |
| `popup "Titre" "Bonjour {nom}"` | Ouvre une boîte de dialogue. |
| `set text of message to "Bonjour {nom}"` | Modifie un texte ou bouton nommé, un champ ou `status`. |
| `clear input nom` | Vide un champ `input` ou `textarea`. |
| `show nom`, `hide nom`, `enable nom`, `disable nom` | Modifie la visibilité ou l'activation d'un contrôle nommé ou de `status`. |
| `move nom to 40, 25` ; `resize nom to 320x30` | Déplace ou redimensionne avec des entiers littéraux ; la barre d'état reprend son placement automatique lors d'un redimensionnement de fenêtre. |
| `set color of titre to red` ; `set bg of titre to #202020` | Modifie un style compatible déjà déclaré. |
| `focus nom` | Demande le focus pour un contrôle nommé ; Windows peut refuser si le contrôle n'est pas accessible. |
| `beep 440, 100` | Émet un bip système bloquant ; fréquences 37–32767 Hz et durées strictement positives jusqu’à 60000 ms, valeurs hors plage ignorées. |
| `close` | Demande la fermeture, sauf dans `on close`. |

### Listes graphiques

- `add "Bonjour {nom}" to list elements` ajoute une chaîne interpolée.
- `add input nom with dropdown choix to list elements` ajoute le contenu d'un champ avec le choix sélectionné.
- `remove selected from list elements` supprime la sélection ; la forme terminée par `confirmed` demande confirmation.
- `clear list elements` vide la liste.
- `load list elements from "elements.txt"` charge les lignes ; `save list elements to "elements.txt"` les enregistre. Ajouter `if checked actif` conditionne l'enregistrement à une case cochée.

### Lire et modifier une liste graphique

Dans les actions, `selected_text of elements` est une expression texte et `selected_index of elements` une expression numérique pour une `list` ou une `checklist`. Sans sélection, elles valent respectivement `""` et `-1`. `count of elements` renvoie le nombre de lignes. `is_checked(taches, 2)` retourne un booléen pour une `checklist`. Les indices commencent à **0** ; un indice non entier, négatif ou hors plage renvoie `false` pour `is_checked`.

Les instructions suivantes acceptent un indice numérique écrit en un seul élément (par exemple `2`) ou une variable numérique. Un littéral négatif comme `-1` n'est pas accepté directement dans ces instructions : utilisez une variable si nécessaire.

- `set item 2 of elements to "Bonjour {nom}"` remplace le texte d'une ligne sans changer son état coché ou sa sélection.
- `insert "Urgent" at 1 into list elements` insère une ligne dans une liste ; remplacer `list` par `checklist` pour une checklist. La forme `insert "Urgent" checked at 1 into checklist taches` insère une case déjà cochée. L'indice peut être égal au nombre de lignes pour ajouter à la fin.
- `set checked of item 2 of taches to true` modifie une case ; la valeur après `to` est une expression booléenne. Le nom de checklist est obligatoire pour identifier la cible.

Un indice invalide ne modifie rien. Ces modifications programmatiques ne déclenchent pas `on check` ni `on uncheck` : sauvegardez explicitement si nécessaire. Voir `examples/listes_avancees.vx`.

### Listes à cases à cocher

- `checklist taches at 20, 235 size 460x95` déclare une liste à cases ; aucun style personnalisé n'est accepté pour ce contrôle.
- `add "{champ_prio} - {champ_tache}" to checklist taches` ajoute une case décochée ; ajouter `checked` juste avant `to` la crée cochée. Les interpolations suivent les mêmes règles que pour `list`.
- L'utilisateur clique sur la case ou sélectionne une ligne et appuie sur Espace pour changer son état. `on check taches` et `on uncheck taches` s'exécutent après le changement. L'ajout, la suppression et l'effacement ne déclenchent pas ces événements ; `on select` et `on double_click` restent disponibles.
- `remove selected from checklist taches` supprime la ligne sélectionnée sans confirmation ; `clear checklist taches` vide la liste. Ces commandes ne s'utilisent pas avec `list`, et la suppression confirmée de `list` ne s'applique pas aux checklists.
- `save checklist taches to "taches.txt"` sauvegarde les lignes et leurs états ; ajouter `if checked actif` conditionne la sauvegarde à une `checkbox` nommée `actif`. `load checklist taches from "taches.txt"` les recharge. L'ajout de lignes et le chargement ne déclenchent pas `on check` ou `on uncheck` ; appelez explicitement `save` dans ces événements pour une sauvegarde automatique lors des clics.
- Le format est propre à Vex : première ligne `VEXCHECKLIST1`, puis une ligne par élément avec `0` ou `1`, une tabulation et le texte ; les antislashs et retours à la ligne sont échappés. Ce format n'est pas interchangeable avec les fichiers de `list`. L'enregistrement utilise un fichier temporaire dans le même dossier avant remplacement. Un fichier inexistant laisse la liste intacte ; un fichier invalide est refusé avant son remplacement. En cas d'échec mémoire lors de la copie finale, le chargement peut rester incomplet. Les chemins utilisent les API ANSI et sont relatifs au répertoire courant : conservez des sauvegardes.
- Les sauvegardes et lectures acceptent au plus 65 535 éléments, 4 095 octets par texte et 16 Mio de texte au total. Les événements ne fournissent pas directement l'identité de la ligne ; la sélection courante peut être lue dans une action. Une checklist ne remplace pas une collection de données générale.

Voir `examples/checklist.vx` et `examples/taskflow_checklist.vx`.

### Fichiers

`load input notes from dialog` et `save input notes to dialog` utilisent des dialogues natifs ; un chemin littéral peut remplacer `dialog`. La lecture du champ refuse les fichiers contenant un octet nul et ceux dépassant 1 Mio ; l'enregistrement de champ utilise un fichier temporaire avant remplacement. `save "journal.txt" with expression_texte` écrase un fichier et `append "journal.txt" with expression_texte` ajoute du texte sans retour à la ligne automatique. Les sauvegardes de texte et de liste ne sont pas atomiques. Les chemins relatifs sont résolus depuis le répertoire courant du processus et passent par les API ANSI Windows ; conservez des sauvegardes.

Le compilateur ne prend pas encore en charge les fonctions `task`, les listes de données générales, `for`, les records, JSON, HTTP ou un moteur `canvas`. Ne remplacez pas ces fonctionnalités par une syntaxe inventée ; examinez le compilateur et les exemples de la branche utilisée.
