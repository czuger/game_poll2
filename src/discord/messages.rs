//! User-facing texts (French).

/// The channel has no poll.
pub const POLL_NOT_FOUND: &str = "Le sondage n'existe pas.";
/// Missing admin or super admin rights.
pub const ACCESS_DENIED: &str = "Vous n'avez pas les droits pour faire cela.";
/// Unexpected failure of a command.
pub const GENERIC_ERROR: &str = "Une erreur est survenue pendant l'opération.";
/// Command arguments could not be parsed.
pub const INVALID_ARGUMENT: &str =
    "Argument invalide. Tapez g2!help pour voir comment utiliser les commandes.";
/// Command used in a private conversation.
pub const GUILD_ONLY: &str = "Cette commande doit être utilisée dans un serveur.";

/// Admin rights change applied.
pub const ADMIN_DONE: &str = "C'est fait.";
/// `grant` on an existing admin.
pub const ADMIN_ALREADY_LISTED: &str = "Cet utilisateur est déjà admin.";
/// `downgrade` or `revoke` on a non-admin.
pub const ADMIN_NOT_FOUND: &str = "Cet utilisateur n'est pas admin.";
/// `upgrade` on a non-admin.
pub const ADMIN_NOT_FOUND_FOR_UPGRADE: &str =
    "Cet utilisateur n'est pas admin. Donnez-lui d'abord les droits avec g2!grant.";
/// `super_admin` when one already exists.
pub const SUPER_ADMIN_EXISTS: &str = "Un super admin est déjà défini.";
/// `super_admin` succeeded.
pub const SUPER_ADMIN_CREATED: &str = "Vous êtes super admin.";

/// `ajouter` succeeded.
pub const GAME_ADDED: &str = "Le jeu a bien été ajouté.";
/// Reminder sent after `ajouter`.
pub const GAME_ADD_REMINDER: &str =
    "Vous devez encore l'ajouter aux sondages avec le bouton 🧩 Ajouter";
/// `ajouter` with an existing game.
pub const GAME_ALREADY_EXISTS: &str = "Ce jeu existe déjà.";
/// `ajouter` without a name.
pub const GAME_NAME_MISSING: &str = "Veuillez indiquer le nom du jeu.";
/// `ajouter` with a name longer than a button label allows.
pub const GAME_NAME_TOO_LONG: &str = "Le nom du jeu est trop long (80 caractères maximum).";

/// `planif_jeux` with an unchanged day.
pub const SCHEDULE_UNCHANGED: &str = "Le jour du sondage était déjà fixé à cette valeur.";
/// `planif_jeux` in a channel without poll.
pub const SCHEDULE_NO_POLL: &str = "Aucun sondage n'existe pour ce canal.";
/// `planif_jeux` with a day outside 0..=6.
pub const SCHEDULE_INVALID_DAY: &str =
    "Jour invalide. Veuillez utiliser un nombre de 0 (Lundi) à 6 (Dimanche).";

/// Reply to the "Ajouter" button.
pub const ADD_GAME_DM_NOTICE: &str = "La suite se passe en discussion privée 😎";
/// No game can be evicted from a full poll.
pub const POLL_FULL: &str = "Oops !!! Trop de messages ont été envoyés dans les derniers temps 🥺. Impossible d'ajouter un jeu avant demain.";
/// Chosen game no longer in the guild catalog.
pub const UNKNOWN_GAME: &str = "Ce jeu n'existe pas.";
/// Every catalog game already is in the poll.
pub const NO_GAME_TO_ADD: &str = "Tous les jeux sont déjà dans le sondage.";

/// Header of the help message.
pub const HELP_HEADER: &str = "Commandes disponibles :";

/// Confirmation of `planif_jeux`.
pub fn schedule_set(day_name: &str) -> String {
    format!("Le sondage est planifié le {day_name}.")
}

/// Title of the n-th add-game DM menu.
pub fn add_game_menu_title(index: usize) -> String {
    format!("Quel jeu voulez vous ajouter ? ({index})")
}

/// A game was added to the poll.
pub fn game_added_to_poll(long_name: &str) -> String {
    format!("{long_name} a bien été ajouté.")
}

/// The game already is in the poll.
pub fn game_already_in_poll(long_name: &str) -> String {
    format!("{long_name} est déjà présent.")
}
