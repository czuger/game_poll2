//! Game key and name normalisation.

/// Lowercases `name` and replaces every character outside `[a-z0-9]` by `_`.
pub fn slugify(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Uppercases the first character of `name`.
pub fn capitalize_first(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_matches_catalog_keys() {
        assert_eq!(
            slugify("La Quête des Terres du Milieu"),
            "la_qu_te_des_terres_du_milieu"
        );
        assert_eq!(slugify("Dracula's america"), "dracula_s_america");
        assert_eq!(slugify("Test Game 2"), "test_game_2");
    }

    #[test]
    fn capitalize_first_keeps_the_rest() {
        assert_eq!(capitalize_first("été meurtrier"), "Été meurtrier");
        assert_eq!(capitalize_first(""), "");
    }
}
