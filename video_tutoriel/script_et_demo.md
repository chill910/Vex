# Démonstration vidéo : Vex et Studio

Le fichier de démonstration est `video_tutoriel/demo_video.vx`. Ce déroulé correspond au code de cette branche.

1. Présenter Vex : source `.vx` indentée, compilateur Rust sans dépendances Cargo, génération de C puis application Windows native. Montrer le README et l'installation depuis un clone.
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

## Vidéo MP4 générée

`video_tutoriel/tutoriel_vex.mp4` est un guide visuel de 1 minute 14 secondes, en 1280 × 720, sans narration ni musique. Les vues de Studio et de l'application sont des illustrations, pas des captures Windows. Elles accompagnent le véritable fichier `demo_video.vx` et les commandes de ce dépôt.

Pour régénérer la vidéo depuis la racine du dépôt, avec Python 3 et une connexion pour installer les dépendances Python :

```powershell
python -m pip install pillow imageio-ffmpeg
python .\video_tutoriel\creer_video.py
```

`imageio-ffmpeg` fournit l'encodeur FFmpeg ; Pillow dessine les images. Le script cherche les polices DejaVu Sans sous Linux ou Arial et Consolas sous Windows. Le fichier est créé à côté du script ; pour choisir un autre emplacement, utilisez `python .\video_tutoriel\creer_video.py --sortie chemin\tutoriel.mp4`. Ces dépendances servent uniquement à produire la vidéo, pas à compiler Vex.
