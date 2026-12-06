# Démonstration vidéo : Vex et Studio

Le fichier de démonstration est `video_tutoriel/demo_video.vx`. Ce déroulé correspond à la branche actuelle ; une prérelease plus ancienne peut proposer une interface ou des fonctionnalités différentes.

1. Présenter Vex : source `.vx` indentée, compilateur Rust sans dépendances Cargo, génération de C puis application Windows native. Montrer le README et l'installation depuis un ZIP ou un clone.
2. Ouvrir Vex Studio. Montrer l'éditeur, la recherche dans la bibliothèque, la sélection et l'aperçu d'un modèle. Insérer un fragment sur une ligne vide ; pour insérer un projet complet, créer d'abord un document vide. Expliquer l'indicateur de modifications.
3. Ouvrir `video_tutoriel/demo_video.vx` avec Ctrl+O. Lire la fenêtre, les champs, les boutons et les actions. Enregistrer puis cliquer sur **Vérifier**, **Compiler** et **Lancer**. Fermer l'application pour revenir à Studio.
4. Ouvrir `examples/compteur.vx` pour montrer les variables interpolées, puis `examples/carte_stylisee.vx` pour les couleurs, les panneaux et les champs. Montrer `examples/raccourcis.vx` pour le clavier et `examples/notes.vx` pour les dialogues de fichiers.
5. Montrer en PowerShell :

   ```powershell
   vex check .\video_tutoriel\demo_video.vx
   vex build .\video_tutoriel\demo_video.vx
   .\video_tutoriel\demo_video.exe
   ```

6. Présenter `REFERENCE_VEX.md` et `UTILISER_SKILL_IA.md` : un assistant peut aider à rédiger du Vex, mais `check` et un test Windows restent nécessaires. Préciser que l'interface générée utilise actuellement des API ANSI et que certaines capacités, notamment canvas, JSON et HTTP, ne sont pas encore implémentées.

Ne demandez pas de désactiver l'antivirus en cas d'alerte. La signature éventuelle et les consignes de sécurité sont expliquées dans le README.
