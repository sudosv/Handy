//! The "Cycle Language" shortcut: steps the selected language through the
//! person's preferred (spoken) languages, wrapping at the end. Auto is never a
//! stop; from Auto the first press goes to the first preferred language.
//!
//! It only acts while Handy is idle, so a take is never transcribed in a
//! language switched halfway through it.

use log::{debug, warn};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

use crate::catalog::language_identity;
use crate::managers::model::{supported_code, ModelManager};
use crate::settings::get_settings;

/// The preferred languages the shortcut cycles through, in the person's
/// order, without duplicates and without any the current model can't hear.
/// An empty `supported_languages` means the model doesn't say, so all stay.
fn cycle_candidates(spoken_languages: &[String], supported_languages: &[String]) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    for code in spoken_languages.iter().map(|c| language_identity(c)) {
        if candidates.contains(&code) {
            continue;
        }
        if !supported_languages.is_empty() && supported_code(&code, supported_languages).is_none() {
            continue;
        }
        candidates.push(code);
    }
    candidates
}

/// The language after `current` in `candidates`, wrapping around. A current
/// language that isn't a candidate (Auto, or one picked from "Other
/// languages") starts the cycle at the first candidate.
fn next_language(current: &str, candidates: &[String]) -> Option<String> {
    if candidates.is_empty() {
        return None;
    }
    let current = language_identity(current);
    let next = match candidates.iter().position(|code| *code == current) {
        Some(index) => (index + 1) % candidates.len(),
        None => 0,
    };
    Some(candidates[next].clone())
}

/// Handles one press of the Cycle Language shortcut.
pub fn cycle_language(app: &AppHandle) {
    if crate::tray::dictation_in_progress(app) {
        debug!("Cycle language ignored: a dictation is in progress");
        return;
    }

    let settings = get_settings(app);
    let model = app
        .state::<Arc<ModelManager>>()
        .get_model_info(&settings.selected_model);

    // Same rule as the tray's language menu: a model with no language choice
    // (e.g. English-only) would ignore the switch, so don't pretend.
    if model
        .as_ref()
        .is_some_and(|model| !model.supports_language_selection)
    {
        debug!("Cycle language ignored: the selected model has no language choice");
        return;
    }

    let supported = model
        .as_ref()
        .map(|model| model.supported_languages.as_slice())
        .unwrap_or_default();
    let candidates = cycle_candidates(&settings.spoken_languages, supported);
    let Some(next) = next_language(&settings.selected_language, &candidates) else {
        warn!("Cycle language ignored: no preferred language the model can hear");
        return;
    };

    if let Err(e) = crate::shortcut::change_selected_language_setting(app.clone(), next.clone()) {
        log::error!("Failed to switch language via shortcut: {}", e);
        return;
    }
    log::info!("Language switched to {} via shortcut.", next);
    crate::tray::rebuild_tray_menu(app);
    crate::overlay::show_overlay_language(app, &next);
}

#[cfg(test)]
mod tests {
    use super::{cycle_candidates, next_language};

    fn codes(list: &[&str]) -> Vec<String> {
        list.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn two_languages_toggle() {
        let candidates = codes(&["en", "ro"]);
        assert_eq!(next_language("en", &candidates).as_deref(), Some("ro"));
        assert_eq!(next_language("ro", &candidates).as_deref(), Some("en"));
    }

    #[test]
    fn three_languages_cycle_in_order() {
        let candidates = codes(&["en", "ro", "de"]);
        assert_eq!(next_language("en", &candidates).as_deref(), Some("ro"));
        assert_eq!(next_language("ro", &candidates).as_deref(), Some("de"));
        assert_eq!(next_language("de", &candidates).as_deref(), Some("en"));
    }

    #[test]
    fn auto_and_unlisted_start_at_first() {
        let candidates = codes(&["ro", "en"]);
        assert_eq!(next_language("auto", &candidates).as_deref(), Some("ro"));
        assert_eq!(next_language("fr", &candidates).as_deref(), Some("ro"));
    }

    #[test]
    fn single_language_stays() {
        let candidates = codes(&["ro"]);
        assert_eq!(next_language("ro", &candidates).as_deref(), Some("ro"));
        assert_eq!(next_language("auto", &candidates).as_deref(), Some("ro"));
    }

    #[test]
    fn no_candidates_does_nothing() {
        assert_eq!(next_language("en", &[]), None);
    }

    #[test]
    fn regional_current_matches_base_candidate() {
        // A model's own code can be a locale; the cycle compares identities.
        let candidates = codes(&["en", "ro"]);
        assert_eq!(next_language("EN", &candidates).as_deref(), Some("ro"));
    }

    #[test]
    fn candidates_drop_duplicates_and_unsupported() {
        let spoken = codes(&["en", "ro", "en", "xx"]);
        let supported = codes(&["en", "ro", "de"]);
        assert_eq!(cycle_candidates(&spoken, &supported), codes(&["en", "ro"]));
    }

    #[test]
    fn candidates_keep_all_when_model_lists_none() {
        let spoken = codes(&["en", "ro"]);
        assert_eq!(cycle_candidates(&spoken, &[]), codes(&["en", "ro"]));
    }
}
