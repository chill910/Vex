#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contexte { Projet, Declaration, Evenement, Action, Import }

pub struct Modele {
    pub categorie: &'static str,
    pub nom: &'static str,
    pub aide: &'static str,
    pub code: &'static str,
    pub contexte: Contexte,
}

use Contexte::{Action, Declaration, Evenement, Import, Projet};
macro_rules! modele {
    ($cat:expr, $nom:expr, $aide:expr, $code:expr, $contexte:ident) => {
        Modele { categorie: $cat, nom: $nom, aide: $aide, code: $code, contexte: $contexte }
    };
}

pub static MODELES: &[Modele] = &[
    modele!("Démarrer", "Fenêtre claire", "Projet complet : à insérer dans un document vide.", "window \"Mon application\" size 720x480 light\n    text \"Bonjour\" at 20, 20\n", Projet),
    modele!("Démarrer", "Fenêtre sombre", "Projet complet : à insérer dans un document vide.", "window \"Mon application\" size 720x480 dark\n    text \"Bonjour\" at 20, 20\n", Projet),
    modele!("Projets complets", "Application Bonjour", "Projet complet avec champ et bouton, à insérer dans un document vide.", include_str!("../examples/bonjour.vx"), Projet),
    modele!("Projets complets", "Compteur", "Projet complet avec variables et bouton, à insérer dans un document vide.", include_str!("../examples/compteur.vx"), Projet),
    modele!("Projets complets", "Éditeur de notes", "Projet complet avec zone de texte et dialogues de fichiers.", include_str!("../examples/notes.vx"), Projet),
    modele!("Projets complets", "Carte stylisée", "Projet complet avec panneaux, styles, champs et liste.", include_str!("../examples/carte_stylisee.vx"), Projet),
    modele!("Projets complets", "Gestionnaire de tâches", "Projet complet de démonstration avec liste et sauvegarde.", include_str!("../examples/task_manager.vx"), Projet),
    modele!("Projets complets", "Raccourcis et clavier", "Projet complet de démonstration des raccourcis, déplacements et collisions.", include_str!("../examples/raccourcis.vx"), Projet),
    modele!("Démarrer", "Importer un fichier", "À la racine : remplacez interface.vx par un fichier existant. Le résultat doit contenir une seule fenêtre.", "import \"interface.vx\"\n", Import),
    modele!("Contrôles", "Texte", "Déclaration dans la fenêtre ; nommez le texte pour le modifier ensuite.", "    text message \"Bonjour\" at 20, 20\n", Declaration),
    modele!("Contrôles", "Champ de saisie", "Champ nommé ; le texte entre guillemets est une indication.", "    input nom \"Votre nom\" at 20, 55 width 220\n", Declaration),
    modele!("Contrôles", "Zone multiligne", "Champ multiligne nommé, compatible avec les dialogues de fichiers.", "    textarea notes at 20, 100 size 400x200\n", Declaration),
    modele!("Contrôles", "Bouton", "Déclaration et action : adaptez le titre et les coordonnées.", "    button action \"Dire bonjour\" at 250, 55\n        popup \"Bonjour\" \"Bienvenue !\"\n", Declaration),
    modele!("Contrôles", "Case à cocher", "Case nommée, cochée au démarrage.", "    checkbox actif \"Actif\" at 20, 100 checked\n", Declaration),
    modele!("Contrôles", "Liste déroulante", "Choix nommé ; les valeurs sont des chaînes littérales.", "    dropdown choix [\"Un\", \"Deux\"] at 220, 100 width 140\n", Declaration),
    modele!("Contrôles", "Liste graphique", "Liste affichée dans la fenêtre ; ce n'est pas une liste de données générale.", "    list elements at 20, 150 size 400x200\n", Declaration),
    modele!("Contrôles", "Liste à cases à cocher", "Liste graphique avec cases ; cliquez sur une case ou appuyez sur Espace.", "    checklist taches at 20, 150 size 400x200\n", Declaration),
    modele!("Contrôles", "Barre d'état", "Une seule barre d'état en bas de la fenêtre.", "    status \"Pret\" at bottom\n", Declaration),
    modele!("Styles", "Panneau coloré", "Déclarez le panneau avant les contrôles à afficher dessus.", "    panel carte at 10, 10 size 450x200 bg #102030 border gold border_width 2\n", Declaration),
    modele!("Styles", "Texte stylisé", "Couleur, fond, marge, bordure et police ; redimensionnez au besoin.", "    text titre \"Mon titre\" at 20, 20 color gold bg #102030 border white padding 2 font \"Segoe UI\" size 18 bold\n", Declaration),
    modele!("Styles", "Bouton stylisé", "Bouton nommé avec fond et police personnalisés.", "    button action \"Valider\" at 20, 55 color white bg #256A8B border gold padding 2 font \"Segoe UI\" size 14 bold\n        popup \"Vex\" \"Valide !\"\n", Declaration),
    modele!("Styles", "Champ stylisé", "Les champs acceptent couleurs, police et marge horizontale.", "    input nom \"Votre nom\" at 20, 55 width 220 color white bg #314051 padding 6 font \"Segoe UI\" size 15\n", Declaration),
    modele!("Styles", "Zone multiligne stylisée", "Couleurs, police et marge horizontale pour un champ multiligne.", "    textarea notes at 20, 100 size 400x200 color white bg #314051 padding 6 font \"Segoe UI\" size 15\n", Declaration),
    modele!("Styles", "Liste stylisée", "Les listes acceptent couleurs et police, pas la marge ni la bordure personnalisée.", "    list elements at 20, 150 size 400x200 color white bg #314051 font \"Segoe UI\" size 14\n", Declaration),
    modele!("Variables", "Nombre", "Variable numérique déclarée dans la fenêtre.", "    set compteur = 0\n", Declaration),
    modele!("Variables", "Texte", "Variable texte déclarée dans la fenêtre.", "    set salutation = \"Bonjour\"\n", Declaration),
    modele!("Variables", "Booléen", "Variable booléenne déclarée dans la fenêtre.", "    set disponible = true\n", Declaration),
    modele!("Événements", "Au démarrage", "Actions exécutées une fois après la création des contrôles.", "    on start\n        popup \"Vex\" \"Application demarree\"\n", Evenement),
    modele!("Événements", "À la fermeture", "Actions avant la fermeture ; ne pas utiliser close dans ce bloc.", "    on close\n        save \"fermeture.txt\" with \"Au revoir\"\n", Evenement),
    modele!("Événements", "Toutes les secondes", "Minuteur périodique : les actions sont exécutées sur le fil de l'interface.", "    every 1 seconds\n        set compteur = compteur + 1\n", Evenement),
    modele!("Événements", "Toutes les millisecondes", "Minuteur périodique en millisecondes, sans garantie de cadence exacte.", "    every 100 ms\n        set compteur = compteur + 1\n", Evenement),
    modele!("Événements", "Après un délai", "Action exécutée une seule fois après le délai.", "    after 500 ms\n        set text of message to \"Pret\"\n", Evenement),
    modele!("Événements", "Changement de champ", "Requiert un input ou textarea nommé nom.", "    on change nom\n        set text of message to \"Bonjour {nom}\"\n", Evenement),
    modele!("Événements", "Sélection d'une liste", "Requiert une liste ou liste déroulante nommée elements.", "    on select elements\n        set text of message to \"Selection modifiee\"\n", Evenement),
    modele!("Événements", "Double-clic dans une liste", "Requiert une liste graphique nommée elements.", "    on double_click elements\n        popup \"Liste\" \"Element choisi\"\n", Evenement),
    modele!("Événements", "Case cochée", "Requiert une checklist nommée taches ; déclenché par l'utilisateur.", "    on check taches\n        set text of message to \"Case cochee\"\n", Evenement),
    modele!("Événements", "Case décochée", "Requiert une checklist nommée taches ; déclenché par l'utilisateur.", "    on uncheck taches\n        set text of message to \"Case decochee\"\n", Evenement),
    modele!("Événements", "Touche Échap", "La touche capturée n'est pas transmise au contrôle qui a le focus.", "    on key \"Escape\"\n        set text of message to \"Echap\"\n", Evenement),
    modele!("Événements", "Raccourci clavier", "Un raccourci avec Ctrl, Shift ou Alt ; exemple avec Ctrl+S.", "    on shortcut \"Ctrl+S\"\n        save input notes to dialog\n", Evenement),
    modele!("Actions", "Boîte de dialogue", "Dans un bouton ou événement ; remplacez nom par votre champ.", "        popup \"Bonjour\" \"Bonjour {nom} !\"\n", Action),
    modele!("Actions", "Modifier un texte", "Requiert un contrôle texte nommé message ; interpolation possible.", "        set text of message to \"Bonjour {nom} !\"\n", Action),
    modele!("Actions", "Modifier la barre d'état", "Requiert une barre status dans la fenêtre.", "        set text of status to \"Pret\"\n", Action),
    modele!("Actions", "Effacer un champ", "Requiert un input ou textarea nommé nom.", "        clear input nom\n", Action),
    modele!("Actions", "Afficher / masquer", "Utilisez un nom de contrôle existant ; deux actions indépendantes.", "        hide message\n        show message\n", Action),
    modele!("Actions", "Activer / désactiver", "Utilisez un nom de contrôle existant ; deux actions indépendantes.", "        disable action\n        enable action\n", Action),
    modele!("Actions", "Déplacer", "Coordonnées entières dans la fenêtre parente.", "        move message to 40, 25\n", Action),
    modele!("Actions", "Redimensionner", "Largeur et hauteur entières positives.", "        resize message to 320x30\n", Action),
    modele!("Actions", "Changer les couleurs", "Requiert un contrôle titre déjà déclaré avec un style.", "        set color of titre to red\n        set bg of titre to #202020\n", Action),
    modele!("Actions", "Modifier une variable", "Requiert une variable numérique compteur.", "        set compteur = compteur + 1\n", Action),
    modele!("Actions", "Émettre un bip", "Bip système : l'interface est bloquée pendant sa durée.", "        beep 440, 100\n", Action),
    modele!("Actions", "Donner le focus", "Place le focus sur le champ nommé nom.", "        focus nom\n", Action),
    modele!("Actions", "Fermer la fenêtre", "Dans un bouton ou événement, sauf on close.", "        close\n", Action),
    modele!("Logique", "Condition", "Conditions booléennes avec branches else if et else.", "        if compteur > 10\n            popup \"Vex\" \"Plus de dix\"\n        else if compteur == 10\n            popup \"Vex\" \"Dix\"\n        else\n            popup \"Vex\" \"Moins de dix\"\n", Action),
    modele!("Logique", "Répéter", "Boucle à nombre de répétitions ; évitez les boucles longues.", "        repeat 3 times\n            set compteur = compteur + 1\n", Action),
    modele!("Logique", "Tant que", "Boucle conditionnelle ; veillez à ce qu'elle se termine.", "        while compteur < 3\n            set compteur = compteur + 1\n", Action),
    modele!("Logique", "État d'une touche", "Teste l'état courant de la touche Espace.", "        if key_down(\"Space\")\n            set text of message to \"Espace enfonce\"\n", Action),
    modele!("Logique", "Collision de rectangles", "Teste le chevauchement de deux rectangles de dimensions positives.", "        if collides(0, 0, 20, 20, 10, 10, 5, 5)\n            set text of message to \"Collision\"\n", Action),
    modele!("Logique", "Fichier présent", "Teste si un fichier existe, hors dossiers.", "        if file_exists(\"notes.txt\")\n            set text of message to \"Fichier trouve\"\n", Action),
    modele!("Listes", "Ajouter un élément", "Ajoute une chaîne à la liste graphique elements.", "        add \"Bonjour {nom}\" to list elements\n", Action),
    modele!("Listes", "Ajouter à une checklist", "Requiert une checklist taches ; checked est facultatif.", "        add \"Bonjour {nom}\" to checklist taches\n        add \"Termine\" checked to checklist taches\n", Action),
    modele!("Listes", "Supprimer de la checklist", "Supprime l'élément sélectionné de la checklist taches.", "        remove selected from checklist taches\n", Action),
    modele!("Listes", "Vider la checklist", "Efface toutes les cases de la checklist taches.", "        clear checklist taches\n", Action),
    modele!("Listes", "Sauvegarder une checklist", "Enregistre le texte et l'état des cases de la checklist taches.", "        save checklist taches to \"taches.txt\"\n", Action),
    modele!("Listes", "Sauvegarder une checklist si coché", "Enregistre la checklist taches si la case actif est cochée.", "        save checklist taches to \"taches.txt\" if checked actif\n", Action),
    modele!("Listes", "Recharger une checklist", "Recharge texte et états depuis le format de checklist Vex.", "        load checklist taches from \"taches.txt\"\n", Action),
    modele!("Listes", "Lire la sélection", "Requiert une liste elements, une variable texte selection et une variable numérique compteur.", "        set selection = selected_text of elements\n        set compteur = selected_index of elements\n", Action),
    modele!("Listes", "Compter les éléments", "Requiert une liste elements et une variable numérique compteur.", "        set compteur = count of elements\n", Action),
    modele!("Listes", "Modifier un élément", "Remplace le premier élément de la liste elements s'il existe.", "        set item 0 of elements to \"Bonjour {nom}\"\n", Action),
    modele!("Listes", "Insérer une case cochée", "Insère une case cochée en première position dans la checklist taches.", "        insert \"Bonjour {nom}\" checked at 0 into checklist taches\n", Action),
    modele!("Listes", "Cocher un élément", "Coche la première ligne de la checklist taches si elle existe.", "        set checked of item 0 of taches to true\n", Action),
    modele!("Listes", "Tester une case", "Teste la première ligne d'une checklist taches.", "        if is_checked(taches, 0)\n            set text of message to \"Cochee\"\n", Action),
    modele!("Listes", "Ajouter champ et choix", "Requiert input nom, dropdown choix et list elements.", "        add input nom with dropdown choix to list elements\n", Action),
    modele!("Listes", "Supprimer la sélection", "Supprime l'élément sélectionné sans confirmation.", "        remove selected from list elements\n", Action),
    modele!("Listes", "Supprimer avec confirmation", "Demande confirmation avant la suppression.", "        remove selected from list elements confirmed\n", Action),
    modele!("Listes", "Vider la liste", "Efface tous les éléments de la liste graphique elements.", "        clear list elements\n", Action),
    modele!("Listes", "Charger une liste", "Charge les lignes d'un fichier dans la liste graphique.", "        load list elements from \"elements.txt\"\n", Action),
    modele!("Listes", "Enregistrer une liste", "Enregistre la liste dans un fichier texte.", "        save list elements to \"elements.txt\"\n", Action),
    modele!("Listes", "Enregistrer si coché", "Requiert la liste elements et la case actif.", "        save list elements to \"elements.txt\" if checked actif\n", Action),
    modele!("Fichiers", "Ouvrir un dialogue", "Charge dans le champ notes après sélection d'un fichier.", "        load input notes from dialog\n", Action),
    modele!("Fichiers", "Enregistrer par dialogue", "Enregistre le champ notes après choix d'un fichier.", "        save input notes to dialog\n", Action),
    modele!("Fichiers", "Charger un champ", "Charge le fichier indiqué dans le champ notes.", "        load input notes from \"notes.txt\"\n", Action),
    modele!("Fichiers", "Enregistrer un champ", "Enregistre le champ notes dans un fichier.", "        save input notes to \"notes.txt\"\n", Action),
    modele!("Fichiers", "Écrire du texte", "Écrase le fichier avec une expression texte.", "        save \"journal.txt\" with \"Bonjour\"\n", Action),
    modele!("Fichiers", "Ajouter du texte", "Ajoute une expression texte à la fin du fichier.", "        append \"journal.txt\" with \"Suite\"\n", Action),
];

fn normaliser(texte: &str) -> String {
    texte.chars().flat_map(char::to_lowercase).map(|c| match c {
        'à' | 'á' | 'â' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i', 'ô' | 'ö' => 'o', 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', _ => c,
    }).collect()
}
pub fn chercher(requete: &str) -> Vec<usize> {
    let query = normaliser(requete);
    MODELES.iter().enumerate().filter_map(|(i,m)| {
        let texte = normaliser(&format!("{} {} {} {}",m.categorie,m.nom,m.aide,m.code));
        if query.split_whitespace().all(|terme| texte.contains(terme)) { Some(i) } else { None }
    }).collect()
}
