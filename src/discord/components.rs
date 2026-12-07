use poise::serenity_prelude::{ButtonStyle, CreateActionRow, CreateButton, ReactionType};

use crate::models::ButtonTone;
use crate::services::{ButtonSpec, PollLayout};

/// Converts a layout into Discord action rows.
pub fn action_rows(layout: &PollLayout) -> Vec<CreateActionRow> {
    layout
        .rows
        .iter()
        .map(|row| CreateActionRow::Buttons(row.iter().map(button).collect()))
        .collect()
}

fn button(spec: &ButtonSpec) -> CreateButton {
    let button = CreateButton::new(spec.custom_id.clone())
        .label(spec.label.clone())
        .style(style(spec.tone));
    match spec.emoji {
        Some(emoji) => button.emoji(ReactionType::Unicode(emoji.to_owned())),
        None => button,
    }
}

fn style(tone: ButtonTone) -> ButtonStyle {
    match tone {
        ButtonTone::Primary => ButtonStyle::Primary,
        ButtonTone::Secondary => ButtonStyle::Secondary,
        ButtonTone::Success => ButtonStyle::Success,
    }
}
