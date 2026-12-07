use poise::Command;

use crate::discord::commands::{admin_commands, games_commands, help_command, poll_commands};
use crate::discord::BotData;
use crate::error::Error;

/// Every command, with its French description shown by `g2!help`.
pub fn all_commands() -> Vec<Command<BotData, Error>> {
    vec![
        described(poll_commands::show_poll(), "Affiche un sondage lié à un canal."),
        described(
            poll_commands::reset_poll(),
            "Supprime et recrée les informations relatives à un sondage (super admin).",
        ),
        described(poll_commands::reset_votes(), "Supprime les votes pour un sondage donné (admin)."),
        described(
            poll_commands::schedule_poll(),
            "Remet le sondage à zéro chaque semaine, 6 jours avant le jour indiqué : 0 (lundi) à 6 (dimanche) (admin).",
        ),
        described(games_commands::add_game(), "Permet d'ajouter un jeu à la liste des jeux disponibles."),
        described(admin_commands::grant(), "Donne les droits d'admin à un utilisateur (super admin)."),
        described(admin_commands::upgrade(), "Passe un admin en super admin (super admin)."),
        described(admin_commands::downgrade(), "Repasse un super admin en simple admin (super admin)."),
        described(admin_commands::revoke(), "Retire les droits d'admin à un utilisateur (super admin)."),
        described(admin_commands::super_admin(), "Vous désigne comme super admin, si aucun n'existe encore."),
        described(help_command::help(), "Affiche cette aide."),
    ]
}

fn described(mut command: Command<BotData, Error>, description: &str) -> Command<BotData, Error> {
    command.description = Some(description.to_owned());
    command
}
