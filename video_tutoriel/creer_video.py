#!/usr/bin/env python3
"""Génère une vidéo pédagogique Vex silencieuse, à partir d'illustrations et de texte."""

import argparse
import subprocess
import sys
from pathlib import Path

try:
    from PIL import Image, ImageDraw, ImageFont
    import imageio_ffmpeg
except ImportError as erreur:
    raise SystemExit("Installez les dépendances : python -m pip install pillow imageio-ffmpeg") from erreur

DOSSIER = Path(__file__).resolve().parent
LARGEUR, HAUTEUR = 1280, 720
FPS = 12
FOND = (12, 19, 33)
PANNEAU = (24, 35, 53)
BORD = (50, 67, 89)
BLANC = (239, 246, 250)
MUTED = (174, 192, 207)
CYAN = (83, 214, 220)
VERT = (145, 220, 164)
OR = (247, 202, 117)


def police(nom, taille):
    candidats = {
        "normal": ["DejaVuSans.ttf", "arial.ttf"],
        "gras": ["DejaVuSans-Bold.ttf", "arialbd.ttf"],
        "mono": ["DejaVuSansMono.ttf", "consola.ttf"],
    }[nom]
    dossiers = [
        Path("/usr/share/fonts/truetype/dejavu"),
        Path("C:/Windows/Fonts"),
        Path("/Library/Fonts"),
    ]
    for dossier in dossiers:
        for fichier in candidats:
            chemin = dossier / fichier
            if chemin.exists():
                return ImageFont.truetype(str(chemin), taille)
    raise SystemExit("Police introuvable : installez DejaVu Sans ou Arial et Consolas.")


TITRE = police("gras", 38)
SOUS_TITRE = police("normal", 22)
TEXTE = police("normal", 24)
PETIT = police("normal", 20)
CODE = police("mono", 21)
CODE_PETIT = police("mono", 18)
BADGE = police("gras", 16)
GRAND = police("gras", 62)


def cadre(dessin, boite, couleur=PANNEAU, contour=BORD, rayon=16):
    dessin.rounded_rectangle(boite, radius=rayon, fill=couleur, outline=contour, width=2)


def lignes(dessin, x, y, textes, font=TEXTE, couleur=BLANC, pas=40):
    for ligne in textes:
        dessin.text((x, y), ligne, font=font, fill=couleur)
        y += pas


def base(numero, titre, sous_titre):
    image = Image.new("RGB", (LARGEUR, HAUTEUR), FOND)
    dessin = ImageDraw.Draw(image)
    dessin.rectangle((0, 0, LARGEUR, 7), fill=CYAN)
    dessin.text((64, 38), "VEX  /  TUTORIEL", font=BADGE, fill=CYAN)
    dessin.text((64, 78), titre, font=TITRE, fill=BLANC)
    dessin.text((64, 132), sous_titre, font=SOUS_TITRE, fill=MUTED)
    dessin.text((1120, 42), f"{numero:02d} / 08", font=BADGE, fill=MUTED)
    return image, dessin


def puces(dessin, items, x=70, y=210, pas=72):
    for item in items:
        dessin.ellipse((x, y + 9, x + 9, y + 18), fill=CYAN)
        dessin.text((x + 25, y), item, font=TEXTE, fill=BLANC)
        y += pas


def bloc_code(dessin, boite, titre, code, petit=False):
    cadre(dessin, boite)
    x, y, x2, _ = boite
    dessin.text((x + 22, y + 16), titre, font=BADGE, fill=CYAN)
    dessin.line((x + 20, y + 48, x2 - 20, y + 48), fill=BORD, width=1)
    lignes(dessin, x + 22, y + 64, code, CODE_PETIT if petit else CODE, BLANC, 31 if petit else 36)


def scenes():
    resultat = []
    image, d = base(1, "Créer une application Windows", "Un premier programme Vex, du code à la fenêtre.")
    cadre(d, (64, 200, 1216, 567))
    d.text((105, 238), "Du texte", font=GRAND, fill=BLANC)
    d.text((105, 318), "à une application.", font=GRAND, fill=CYAN)
    lignes(d, 108, 430, ["Compilateur Vex  •  Vex Studio  •  Win32", "Vidéo illustrée, sans narration audio"], PETIT, MUTED, 37)
    resultat.append((image, 7))

    image, d = base(2, "1. Installer depuis les sources", "Sous Windows, installez d'abord Git, Rust et Cargo.")
    bloc_code(d, (64, 200, 1216, 400), "POWERSHELL", [
        "git clone https://github.com/chill910/Vex.git", "Set-Location Vex", ".\\install.ps1 -Local"]) 
    lignes(d, 70, 440, ["L'installation configure Vex Studio pour l'utilisateur courant.",
                          "Un accès au dépôt privé et au réseau peut être nécessaire.",
                          "TinyCC est installé si aucun compilateur C n'est trouvé."], PETIT, MUTED, 39)
    resultat.append((image, 9))

    image, d = base(3, "2. Ouvrir Vex Studio", "Choisissez un modèle, puis enregistrez votre fichier .vx.")
    cadre(d, (64, 200, 1216, 560))
    cadre(d, (87, 225, 370, 535), (17, 28, 43))
    d.text((108, 245), "BIBLIOTHÈQUE", font=BADGE, fill=CYAN)
    lignes(d, 108, 285, ["Rechercher un modèle", "Afficher son aperçu", "Insérer le modèle"], PETIT, BLANC, 51)
    cadre(d, (391, 225, 1192, 535), (17, 28, 43))
    d.text((415, 245), "ÉDITEUR  —  représentation illustrative", font=BADGE, fill=CYAN)
    lignes(d, 415, 292, ['window "Vex Demo" size 400x200 light', '    text "Entrez votre nom" at 20, 20', '    ...'], CODE, BLANC, 42)
    d.text((415, 448), "Projet complet : document vide obligatoire.", font=PETIT, fill=OR)
    d.text((415, 480), "Fragment : ligne vide ou texte sélectionné.", font=PETIT, fill=MUTED)
    resultat.append((image, 10))

    source = (DOSSIER / "demo_video.vx").read_text(encoding="utf-8").splitlines()
    image, d = base(4, "3. Écrire le programme", "Fichier : video_tutoriel/demo_video.vx")
    bloc_code(d, (64, 200, 1216, 456), "CODE VEX", source, petit=True)
    lignes(d, 70, 493, ["La fenêtre contient un texte, un champ et un bouton.",
                          "L'action est indentée sous le bouton ; {username} lit le champ."], PETIT, MUTED, 38)
    resultat.append((image, 11))

    image, d = base(5, "4. Vérifier et compiler", "Depuis la racine du dépôt, dans PowerShell.")
    bloc_code(d, (64, 200, 1216, 383), "COMMANDES", [
        "vex check .\\video_tutoriel\\demo_video.vx",
        "vex build .\\video_tutoriel\\demo_video.vx",
        ".\\video_tutoriel\\demo_video.exe"], petit=True)
    lignes(d, 70, 425, ["check : valide la syntaxe et les références, sans compiler le C.",
                          "build : crée le fichier .exe à côté de la source.",
                          "Dans Studio : Vérifier, Compiler ou Lancer enregistrent d'abord."], PETIT, MUTED, 42)
    resultat.append((image, 10))

    image, d = base(6, "5. Tester la fenêtre", "Saisissez un nom et cliquez sur Saluer.")
    cadre(d, (190, 218, 1090, 535), (231, 237, 241), (180, 192, 201), 8)
    d.rectangle((192, 220, 1088, 262), fill=(44, 58, 75))
    d.text((210, 228), "Vex Demo   —   représentation illustrative", font=BADGE, fill=BLANC)
    d.text((230, 294), "Entrez votre nom", font=TEXTE, fill=(28, 39, 48))
    d.rectangle((230, 342, 690, 394), fill=(255, 255, 255), outline=(120, 140, 155), width=2)
    d.text((248, 350), "Camille", font=TEXTE, fill=(28, 39, 48))
    cadre(d, (716, 342, 870, 395), (48, 126, 144), (48, 126, 144), 7)
    d.text((746, 353), "Saluer", font=PETIT, fill=BLANC)
    d.text((230, 460), 'Résultat attendu : « Bonjour, Camille ! »', font=PETIT, fill=(28, 39, 48))
    resultat.append((image, 8))

    image, d = base(7, "6. Aller plus loin", "Découvrez les exemples fournis dans le dépôt.")
    puces(d, ["compteur.vx : variables et texte dynamique",
              "notes.vx : champs multilignes et dialogues de fichiers",
              "carte_stylisee.vx : couleurs, police et panneaux",
              "raccourcis.vx : touches et déplacements",
              "task_manager.vx : liste graphique et sauvegarde"], y=212, pas=61)
    resultat.append((image, 10))

    image, d = base(8, "À vous de jouer", "Documentation et vérification avant de partager votre programme.")
    puces(d, ["Lisez GUIDE_APPRENTISSAGE.md et REFERENCE_VEX.md.",
              "Demandez de l'aide à une IA avec le skill Vex du dépôt.",
              "Vérifiez avec vex check, puis testez sous Windows.",
              "Les applications générées utilisent actuellement les API ANSI."], y=218, pas=72)
    resultat.append((image, 9))
    return resultat


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sortie", type=Path, default=DOSSIER / "tutoriel_vex.mp4", help="Chemin du MP4 à créer")
    args = parser.parse_args()
    args.sortie.parent.mkdir(parents=True, exist_ok=True)
    images = scenes()
    total = sum(duree * FPS for _, duree in images)
    commande = [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{LARGEUR}x{HAUTEUR}", "-r", str(FPS), "-i", "-", "-an", "-c:v", "libx264", "-preset", "fast", "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(args.sortie)]
    process = subprocess.Popen(commande, stdin=subprocess.PIPE)
    index = 0
    try:
        for image, duree in images:
            for _ in range(duree * FPS):
                frame = image.copy()
                dessin = ImageDraw.Draw(frame)
                dessin.rectangle((64, 645, 1216, 649), fill=BORD)
                dessin.rectangle((64, 645, 64 + int(1152 * (index + 1) / total), 649), fill=CYAN)
                dessin.text((64, 664), "VEX  •  GUIDE VISUEL", font=BADGE, fill=MUTED)
                dessin.text((1050, 664), "SANS AUDIO", font=BADGE, fill=MUTED)
                process.stdin.write(frame.tobytes())
                index += 1
        process.stdin.close()
        if process.wait() != 0:
            raise SystemExit("Échec de l'encodage FFmpeg.")
    except BaseException:
        if process.stdin and not process.stdin.closed:
            process.stdin.close()
        process.wait()
        raise
    print(f"Vidéo créée : {args.sortie} ({total / FPS:.0f} secondes, sans audio)")


if __name__ == "__main__":
    main()
