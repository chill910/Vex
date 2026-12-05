# Démonstration du prototype Vex — 2 min 30

## 00:00–00:25 — Présentation

**Plan :** éditeur ouvert sur `video_tutoriel/demo_video.vx`.

**Voix off :** « Vex est ici un prototype qui transforme une description de fenêtre en code C utilisant Win32. Il ne couvre pas encore les fonctions nécessaires à un gestionnaire de tâches complet. »

## 00:25–01:00 — Lecture du code

**Plan :** montrer `window`, `input`, `button` et l'indentation de `popup`.

**Voix off :** « La fenêtre contient un champ et un bouton. Dans le message, le nom entre accolades est remplacé par le contenu actuel du champ. »

## 01:00–01:40 — Compilation

**Plan :** sur Windows, dans PowerShell, avec Rust et un compilateur C Windows déjà installés :

```powershell
cargo build --release
.\target\release\vex.exe check .\video_tutoriel\demo_video.vx
.\target\release\vex.exe build .\video_tutoriel\demo_video.vx
```

**Voix off :** « Le compilateur vérifie le programme, génère du C temporaire et appelle l'outil C installé. La taille réellement obtenue s'affiche à la fin et dépend de cet outil. »

## 01:40–02:30 — Essai et conclusion

**Plan :** lancer `.\video_tutoriel\demo_video.exe`, saisir un nom et cliquer sur Saluer.

**Voix off :** « Le clic lit le champ et ouvre une boîte de dialogue native. Ce prototype ne comprend pas encore les listes et opérations de fichiers générales, ni les applications multi-fichiers complètes. »

## Démonstration complémentaire des contrôles

**Plan :** ouvrir `examples/controles.vx` puis compiler et lancer :

```powershell
.\target\release\vex.exe build .\examples\controles.vx
.\examples\controles.exe
```

**Voix off :** « Le prototype affiche aussi une case, une liste déroulante, une liste vide et une barre d'état. Des blocs réagissent au démarrage, à la fermeture et à un minuteur. Le programme de tâches montré ensuite utilise des actions spécialisées pour certains de ces contrôles. »

## Démonstration complémentaire des tâches

**Plan :** compiler `examples/task_manager.vx`, puis lancer l'exécutable depuis le même répertoire de travail. Ajouter deux tâches, modifier la priorité, sélectionner une ligne et confirmer sa suppression. Cliquer sur Sauvegarder, fermer et relancer.

```powershell
.\target\release\vex.exe build .\examples\task_manager.vx
.\examples\task_manager.exe
```

**Voix off :** « Cet exemple utilise des actions spécialisées pour manipuler une liste et la sauvegarder dans taskflow.txt. Il ne représente pas encore un langage général avec fonctions et listes dynamiques. »

## Démonstration du compteur

**Plan :** compiler et lancer `examples/compteur.vx`. Cliquer plusieurs fois sur Ajouter, puis sur Remettre.

**Voix off :** « Une variable numérique garde sa valeur entre les clics. Le compilateur vérifie aussi les types des affectations et expressions. Les conditions et les boucles while et repeat sont prises en charge ; les fonctions et la boucle for ne le sont pas encore. »

## Dépannage : compilation réussie, lancement refusé

**Plan :** dans PowerShell, afficher le chemin et la taille avec `Get-Item -LiteralPath $exe`, puis essayer `& $exe`. Montrer ensuite le test de fenêtre minimale de la section 10 du guide.

**Voix off :** « Une taille affichée par le compilateur confirme la création du fichier, pas son bon démarrage. Si Windows signale des ressources système insuffisantes, nous ne pouvons pas conclure à une cause unique. Comparons d'abord avec une fenêtre minimale compilée par le même Vex, dans un dossier temporaire neuf. Notons les deux résultats, vérifions les ressources et l'Historique de protection, puis conservons les exécutables si le problème doit être étudié. »

**Plan :** afficher `GUIDE_APPRENTISSAGE.md`, section 10. Ne pas désactiver l'antivirus ni présenter le redémarrage comme une correction garantie.
