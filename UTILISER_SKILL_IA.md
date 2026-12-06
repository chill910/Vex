# Utiliser le skill Vex avec une IA

Le skill est un fichier d'instructions destiné aux assistants qui savent lire le dépôt ou des fichiers fournis. Il aide à produire et vérifier du Vex ; il ne modifie ni le compilateur ni les capacités de l'IA et ne garantit pas qu'un programme fonctionne.

## Fichiers fournis

- `.agents/skills/vex/SKILL.md` : copie générique de référence.
- `.claude/skills/vex/SKILL.md` : copie destinée aux clients Claude compatibles avec les skills de projet.
- `.gemini/skills/vex/SKILL.md` : copie destinée aux clients Gemini compatibles avec les skills de projet.

Ces fichiers sont identiques et leurs exemples sont vérifiés par les tests Rust du dépôt. Ouvrez le dépôt courant dans votre outil d'IA, activez si nécessaire sa fonction de skills selon sa version et sa documentation, puis demandez par exemple : « Utilise le skill Vex pour créer un compteur Windows, écris le fichier et vérifie-le avec `vex check`. » Les emplacements et le chargement varient suivant le produit, sa version et sa configuration : la présence des fichiers ne garantit pas une activation automatique.

Si votre client ne charge pas le skill de projet, ouvrez `.agents/skills/vex/SKILL.md` et fournissez son contenu à l'assistant, avec `REFERENCE_VEX.md` et les exemples pertinents. Dans une interface web sans accès au dépôt, joignez ces fichiers ou copiez leur contenu ; n'envoyez pas de code privé si vous ne souhaitez pas le partager. Pour une installation personnelle, copiez le dossier `vex` et son `SKILL.md` dans l'emplacement de skills indiqué par la documentation de votre client, puis rechargez celui-ci si nécessaire. Ne supposez pas que tous les clients utilisent le même emplacement personnel.

## Contrôler le résultat

Demandez un chemin et un fichier `.vx` complet, puis depuis une console Windows où Vex est installé :

```powershell
vex check .\exemple.vx
vex build .\exemple.vx
.\exemple.exe
```

`check` valide le programme et génère le C en mémoire, mais ne teste pas l'exécutable. Vérifiez ensuite les interactions sous Windows. Si le modèle demande une fonction que le compilateur ne reconnaît pas, ne supposez pas qu'elle existe : comparez avec la référence et les sources de la version que vous utilisez. Ne transmettez pas de secrets dans vos demandes ou fichiers joints.

Après une mise à jour du dépôt, rechargez votre client ou recopiez le skill si vous l’aviez installé séparément. Dans Gemini, vous pouvez aussi lui demander explicitement de lire `.gemini/skills/vex/SKILL.md` avant de générer du code. Le skill précise notamment les arguments obligatoires de `input` et `list` et la syntaxe `add ... to list ...`.
