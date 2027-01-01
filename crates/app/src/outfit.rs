//! Copying a truck's or coach's parts and paint to others of its model. What's copied is kept by
//! the app, not the save, so it can go on a truck in another save too.

use std::sync::Arc;

use gpui_kit::{App, AppContext as _, Entity, Global, SharedString};

use crate::game_data;
use crate::i18n::t;
use crate::session::Session;

/// The parts and paint copied last, and the DLCs they're from.
struct Copied {
    outfit: Arc<save::Outfit>,
    dlcs: Vec<String>,
}

impl Global for Copied {}

/// Copies a vehicle's parts and paint. Which DLCs they're from is looked up in the background, so
/// it's a moment before they can be put on.
pub fn copy(session: &Entity<Session>, vehicle: &str, cx: &mut App) {
    let Some(outfit) = save::outfit(&session.read(cx).preview(), vehicle) else {
        return;
    };
    let install_dir = game_data::install_dir(cx);
    cx.spawn(async move |cx| {
        let paths = outfit.paths();
        let dlcs = cx
            .background_spawn(async move {
                install_dir.map_or(Vec::new(), |install_dir| {
                    model3d::Library::open(&install_dir).dlcs_of(&paths)
                })
            })
            .await;
        cx.update(|cx| {
            cx.set_global(Copied {
                outfit: Arc::new(outfit),
                dlcs,
            });
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Whether there are parts and paint to put on.
pub fn has_copied(cx: &App) -> bool {
    cx.has_global::<Copied>()
}

/// The copied parts and paint, when any of these vehicles can wear them; else why not.
pub fn for_vehicles(
    session: &Entity<Session>,
    vehicles: &[String],
    cx: &App,
) -> Result<Arc<save::Outfit>, SharedString> {
    let Some(copied) = cx.try_global::<Copied>() else {
        return Err(t!(cx, "outfit-why-none"));
    };
    let session = session.read(cx);
    let preview = session.preview();
    let mut problem = save::OutfitProblem::OtherModel;
    let can_any = vehicles.iter().any(|vehicle| {
        match save::can_wear(&preview, vehicle, &copied.outfit) {
            Ok(()) => true,
            Err(why) => {
                // Right but for its format says more than another model's.
                if why == save::OutfitProblem::OtherFormat {
                    problem = why;
                }
                false
            }
        }
    });
    if !can_any {
        return Err(match problem {
            save::OutfitProblem::OtherModel => t!(cx, "outfit-why-model"),
            save::OutfitProblem::OtherFormat => t!(cx, "outfit-why-format"),
        });
    }
    if copied.dlcs.iter().any(|dlc| !session.has_dlc(Some(dlc))) {
        // What one of this save's own trucks has is the save's, whatever its DLCs say.
        let paths = copied.outfit.paths();
        let is_from_here = session.vehicles().iter().any(|vehicle| {
            save::outfit(&preview, &vehicle.id).is_some_and(|outfit| outfit.paths() == paths)
        });
        if !is_from_here {
            return Err(t!(cx, "outfit-why-dlc"));
        }
    }
    Ok(copied.outfit.clone())
}
