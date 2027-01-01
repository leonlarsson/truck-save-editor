//! Whole-app tests: the real workspace on a small made-up save, driven by keyboard and clicks.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, TestAppContext, WindowBounds, WindowOptions,
    px, size,
};
use save::{Game, Location, Profile, Slot, SlotKind};

use crate::workspace::Workspace;

/// A made-up save: a career, two cities (one visited), one half-full truck, as plain text.
const SAVE: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n player: _nameless.3\r\n garages: 3\r\n garages[0]: garage.lyon\r\n garages[1]: garage.paris\r\n garages[2]: garage.berlin\r\n experience_points: 5000\r\n adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n visited_cities: 1\r\n visited_cities[0]: lyon\r\n visited_cities_count: 1\r\n visited_cities_count[0]: 2\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n loans: 0\r\n}\r\n\r\nplayer : _nameless.3 {\r\n hq_city: lyon\r\n trucks: 1\r\n trucks[0]: _nameless.4\r\n drivers: 1\r\n drivers[0]: driver.7\r\n current_job: _nameless.20\r\n assigned_trailer: _nameless.21\r\n assigned_trailer_connected: true\r\n}\r\n\r\nvehicle : _nameless.4 {\r\n engine_wear: 0\r\n transmission_wear: 0\r\n cabin_wear: 0\r\n chassis_wear: 0\r\n fuel_relative: &3f000000\r\n wheels_wear: 0\r\n odometer: 1000\r\n license_plate: \"AB 123|france\"\r\n}\r\n\r\ngarage : garage.lyon {\r\n vehicles: 1\r\n vehicles[0]: _nameless.4\r\n drivers: 1\r\n drivers[0]: driver.7\r\n status: 1\r\n}\r\n\r\ngarage : garage.paris {\r\n vehicles: 2\r\n vehicles[0]: null\r\n vehicles[1]: null\r\n drivers: 2\r\n drivers[0]: null\r\n drivers[1]: null\r\n status: 3\r\n}\r\n\r\ndriver_ai : driver.7 {\r\n adr: 0\r\n long_dist: 1\r\n heavy: 1\r\n fragile: 1\r\n urgent: 1\r\n mechanical: 1\r\n hometown: lyon\r\n current_city: lyon\r\n experience_points: 100\r\n assigned_truck: null\r\n adopted_truck: null\r\n}\r\n\r\nplayer_job : _nameless.20 {\r\n company_truck: null\r\n company_trailer: _nameless.21\r\n time_upper_limit: 2000\r\n online_job_id: 18446744073709551615\r\n cargo: cargo.bricks\r\n source_company: company.volatile.acme.lyon\r\n target_company: company.volatile.bolt.berlin\r\n planned_distance_km: 900\r\n urgency: 1\r\n special: null\r\n units_count: 10\r\n}\r\n\r\ntrailer : _nameless.21 {\r\n odometer: 1\r\n}\r\n\r\ngarage : garage.berlin {\r\n status: 0\r\n}\r\n\r\n}\r\n";

/// A made-up profile file. The login fields hold placeholders, nothing real.
const PROFILE: &str = "SiiNunit\r\n{\r\nuser_profile : _nameless.9 {\r\n company_name: \"Northwind Haulage\"\r\n profile_name: \"Tester\"\r\n cached_experience: 5000\r\n online_user_name: \"placeholder\"\r\n online_password: \"placeholder\"\r\n}\r\n\r\n}\r\n";

/// A slot folder in the system's temporary folder, removed when dropped.
struct TempSlot(PathBuf);

impl TempSlot {
    fn new(name: &str) -> Self {
        Self::with_save(name, SAVE)
    }

    /// A slot holding another made-up save.
    fn with_save(name: &str, save: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tse-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("makes the slot folder");
        std::fs::write(dir.join("game.sii"), save).expect("writes the save");
        // The profile folder is the slot folder here; its profile file has made-up login fields.
        std::fs::write(dir.join("profile.sii"), PROFILE).expect("writes the profile");
        Self(dir)
    }
}

impl Drop for TempSlot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Opens the workspace in a window and the made-up save in it.
fn open(cx: &mut TestAppContext, slot: &TempSlot) -> (AnyWindowHandle, Entity<Workspace>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::i18n::init(cx);
        crate::theme::init(cx);
        crate::bind_keys(cx);
    });
    let profile = Profile {
        game: Game::Ets2,
        name: "Tester".into(),
        dir: slot.0.clone(),
        location: Location::Local,
        last_saved: None,
    };
    let slot = Slot {
        dir: slot.0.clone(),
        folder: "1".into(),
        kind: SlotKind::Manual(1),
        info: Default::default(),
        modified: None,
    };
    let (handle, workspace) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(1200.), px(800.)),
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Workspace::new(window, cx)),
        )
        .expect("opens the window")
    });
    cx.update_window(handle, |_, window, cx| {
        // A headless window starts inactive, and an inactive window gets no focus events.
        window.activate_window();
        workspace.update(cx, |workspace, cx| {
            workspace.open(profile, slot, window, cx)
        });
    })
    .expect("opens the save");
    cx.run_until_parked();
    (handle, workspace)
}

fn change_count(workspace: &Entity<Workspace>, cx: &mut TestAppContext) -> usize {
    cx.update(|cx| {
        workspace
            .read(cx)
            .session()
            .map(|session| session.read(cx).change_count())
            .expect("a save is open")
    })
}

/// One user action, then let GPUI deliver its events (they arrive between updates).
fn act(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    action: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::App),
) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        action(window, cx);
    })
    .expect("the window is open");
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_palette_runs_commands_and_undo_takes_them_back(cx: &mut TestAppContext) {
    let slot = TempSlot::new("palette");
    let (handle, workspace) = open(cx, &slot);
    assert_eq!(change_count(&workspace, cx), 0);

    act(cx, handle, |window, cx| window.press("ctrl-k", cx));
    act(cx, handle, |window, cx| window.input("visit", cx));
    act(cx, handle, |window, cx| window.press("enter", cx));
    assert_eq!(change_count(&workspace, cx), 1, "Visit every city ran");

    act(cx, handle, |window, cx| window.press("ctrl-z", cx));
    assert_eq!(change_count(&workspace, cx), 0, "Undo took it back");

    act(cx, handle, |window, cx| window.press("ctrl-shift-z", cx));
    assert_eq!(change_count(&workspace, cx), 1, "Redo brought it back");
}

#[gpui_kit::test]
fn the_undo_button_is_off_until_there_is_something_to_undo(cx: &mut TestAppContext) {
    let slot = TempSlot::new("undo-button");
    let (handle, workspace) = open(cx, &slot);

    // Nothing to undo: clicking Undo does nothing.
    act(cx, handle, |window, cx| window.click("undo", cx));
    assert_eq!(change_count(&workspace, cx), 0);

    act(cx, handle, |window, cx| window.press("ctrl-k", cx));
    act(cx, handle, |window, cx| window.input("max all truck", cx));
    act(cx, handle, |window, cx| window.press("enter", cx));
    // Five skills went up: five changes in the list, one step of Undo.
    assert_eq!(change_count(&workspace, cx), 5);

    act(cx, handle, |window, cx| window.click("undo", cx));
    assert_eq!(change_count(&workspace, cx), 0);
}

/// All data's Text: the save's file as text, following the changes not saved yet.
#[gpui_kit::test]
fn the_save_shows_as_text_with_its_changes(cx: &mut TestAppContext) {
    let slot = TempSlot::new("as-text");
    let (handle, workspace) = open(cx, &slot);
    let editor = text_editor(&workspace, cx);
    let text = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).value().to_string());

    run_command(cx, handle, "save as text");
    assert!(
        text(cx).contains("money_account: 1000"),
        "the save, as text"
    );
    assert!(text(cx).contains("long_dist: 0"));

    run_command(cx, handle, "max all truck");
    assert!(
        text(cx).contains("long_dist: 6"),
        "a change not saved yet shows in the text"
    );
}

/// Typed into Text and applied: a change like any other, in the list, undone in one step.
#[gpui_kit::test]
fn text_typed_and_applied_is_a_change_to_save(cx: &mut TestAppContext) {
    let slot = TempSlot::new("text-apply");
    let (handle, workspace) = open(cx, &slot);
    let editor = text_editor(&workspace, cx);
    run_command(cx, handle, "save as text");

    type_over(
        cx,
        handle,
        &editor,
        "money_account: 1000",
        "money_account: 2500000",
    );
    type_over(
        cx,
        handle,
        &editor,
        "visited_cities[0]: lyon",
        "visited_cities[0]: lyon\r\n visited_cities[1]: paris",
    );
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    assert_eq!(change_count(&workspace, cx), 2, "the money and the list");
    let session = cx.update(|cx| workspace.read(cx).session().expect("a save is open"));
    let preview = cx.update(|cx| session.read(cx).preview());
    let economy = preview.first_of_kind("economy").expect("has an economy");
    assert_eq!(economy.items("visited_cities"), ["lyon", "paris"]);
    let bank = preview.first_of_kind("bank").expect("has a bank");
    assert_eq!(bank.single("money_account"), Some("2500000"));
    let listed = cx.update(|cx| session.read(cx).changes(cx));
    assert!(
        listed
            .iter()
            .any(|change| change.what.contains("visited_cities")),
        "the list's change is in the save dialog"
    );

    act(cx, handle, |window, cx| window.press("ctrl-z", cx));
    assert_eq!(change_count(&workspace, cx), 0, "one step of Undo");
}

/// A typed value another change also sets (Max all) is said to be overridden, not lost quietly;
/// and info.sii's values can be edited too.
#[gpui_kit::test]
fn text_says_when_another_change_wins_and_edits_info(cx: &mut TestAppContext) {
    let slot = TempSlot::new("text-override");
    let info = "SiiNunit\r\n{\r\nsave_container : _nameless.1 {\r\n name: \"Before the trip\"\r\n}\r\n\r\n}\r\n";
    std::fs::write(slot.0.join("info.sii"), info).expect("writes the summary");
    let (handle, workspace) = open(cx, &slot);
    let editor = text_editor(&workspace, cx);
    run_command(cx, handle, "max all truck");
    run_command(cx, handle, "save as text");

    type_over(cx, handle, &editor, "long_dist: 6", "long_dist: 3");
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    let notice = save_text_notice(&workspace, cx).expect("says what happened");
    assert!(notice.contains("Max all"), "{notice}");

    act(cx, handle, |window, cx| window.click("info.sii", cx));
    type_over(
        cx,
        handle,
        &editor,
        "\"Before the trip\"",
        "\"After the trip\"",
    );
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    let session = cx.update(|cx| workspace.read(cx).session().expect("a save is open"));
    let prepared = cx
        .update(|cx| session.read(cx).prepared())
        .expect("prepares");
    let summary = prepared.info.expect("has a summary");
    let container = summary
        .first_of_kind("save_container")
        .expect("has the unit");
    assert_eq!(container.single("name"), Some("\"After the trip\""));
}

/// Text that can't be taken changes nothing, says why, and can be put back.
#[gpui_kit::test]
fn text_that_cant_be_applied_changes_nothing(cx: &mut TestAppContext) {
    let slot = TempSlot::new("text-refused");
    let (handle, workspace) = open(cx, &slot);
    let editor = text_editor(&workspace, cx);
    let text = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).value().to_string());
    run_command(cx, handle, "save as text");
    let before = text(cx);

    type_over(
        cx,
        handle,
        &editor,
        "money_account: 1000",
        "money_account: lots",
    );
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    assert_eq!(change_count(&workspace, cx), 0);
    let notice = save_text_notice(&workspace, cx).expect("says why");
    assert!(notice.contains("money_account"), "{notice}");

    act(cx, handle, |window, cx| window.click("discard-text", cx));
    assert_eq!(text(cx), before, "Discard edits puts the save's text back");
}

/// profile.sii shows without the World of Trucks login, and an edit to it leaves the login alone.
#[gpui_kit::test]
fn the_profile_shows_without_its_login(cx: &mut TestAppContext) {
    let slot = TempSlot::new("text-profile");
    let (handle, workspace) = open(cx, &slot);
    let editor = text_editor(&workspace, cx);
    let text = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).value().to_string());
    run_command(cx, handle, "save as text");
    act(cx, handle, |window, cx| window.click("profile.sii", cx));
    assert!(
        text(cx).contains("Northwind Haulage"),
        "profile.sii, as text"
    );
    assert!(!text(cx).contains("placeholder"), "never the login");

    type_over(
        cx,
        handle,
        &editor,
        "\"Northwind Haulage\"",
        "\"Southwind Haulage\"",
    );
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    assert_eq!(change_count(&workspace, cx), 1);
    let session = cx.update(|cx| workspace.read(cx).session().expect("a save is open"));
    let profile = cx
        .update(|cx| session.read(cx).prepared_profile())
        .expect("the profile changes");
    let unit = profile.first_of_kind("user_profile").expect("has the unit");
    assert_eq!(unit.single("company_name"), Some("\"Southwind Haulage\""));
    assert_eq!(
        unit.single("online_password"),
        Some("\"placeholder\""),
        "the login is written as it was"
    );

    // Typing a login in is refused.
    type_over(
        cx,
        handle,
        &editor,
        "online_user_name: \"\"",
        "online_user_name: \"someone\"",
    );
    act(cx, handle, |window, cx| window.click("apply-text", cx));
    assert_eq!(change_count(&workspace, cx), 1);
    assert!(save_text_notice(&workspace, cx).is_some());
}

/// A copy edited elsewhere comes back in as changes; a file of another save doesn't.
#[gpui_kit::test]
fn an_imported_copy_comes_in_as_changes(cx: &mut TestAppContext) {
    let slot = TempSlot::new("text-import");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "save as text");
    let page = cx.update(|cx| workspace.read(cx).all_data().expect("a save is open"));
    let save_text = cx.update(|cx| page.read(cx).save_text());

    let copy = slot.0.join("copy.txt");
    std::fs::write(
        &copy,
        SAVE.replace("money_account: 1000", "money_account: 777"),
    )
    .expect("writes");
    act(cx, handle, |window, cx| {
        save_text.update(cx, |text, cx| {
            let read = crate::pages::save_text::read_import(&copy);
            text.finish_import(&copy, read, window, cx)
        })
    });
    assert_eq!(change_count(&workspace, cx), 1, "the money, from the copy");

    let other = slot.0.join("other.txt");
    std::fs::write(&other, SAVE.replace("_nameless.4", "_nameless.44")).expect("writes");
    act(cx, handle, |window, cx| {
        save_text.update(cx, |text, cx| {
            let read = crate::pages::save_text::read_import(&other);
            text.finish_import(&other, read, window, cx)
        })
    });
    assert_eq!(
        change_count(&workspace, cx),
        1,
        "another save's units are refused"
    );
    assert!(save_text_notice(&workspace, cx).is_some());
}

/// All data's Text editor.
fn text_editor(
    workspace: &Entity<Workspace>,
    cx: &mut TestAppContext,
) -> Entity<gpui_kit::component::input::EditorState> {
    cx.update(|cx| {
        let page = workspace.read(cx).all_data().expect("a save is open");
        let text = page.read(cx).save_text();
        text.read(cx).editor()
    })
}

/// What Text says under the text after Apply or Import.
fn save_text_notice(workspace: &Entity<Workspace>, cx: &mut TestAppContext) -> Option<String> {
    cx.update(|cx| {
        let page = workspace.read(cx).all_data().expect("a save is open");
        let text = page.read(cx).save_text();
        text.read(cx).notice_text()
    })
}

/// Selects `find` in the editor and types `with` over it, as a player would.
fn type_over(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    editor: &Entity<gpui_kit::component::input::EditorState>,
    find: &str,
    with: &'static str,
) {
    act(cx, handle, |window, cx| {
        editor.update(cx, |editor, cx| {
            editor.focus(window, cx);
            let at = editor.value().find(find).expect("the text holds it");
            editor.set_selected_range(at..at + find.len(), cx);
        })
    });
    act(cx, handle, |window, cx| window.input(with, cx));
}

/// Runs a palette command by typing part of its name.
fn run_command(cx: &mut TestAppContext, handle: AnyWindowHandle, name: &'static str) {
    act(cx, handle, |window, cx| window.press("ctrl-k", cx));
    act(cx, handle, |window, cx| window.input(name, cx));
    act(cx, handle, |window, cx| window.press("enter", cx));
}

#[gpui_kit::test]
fn without_the_game_dealers_stay_locked_but_cities_can_be_visited(cx: &mut TestAppContext) {
    let slot = TempSlot::new("cities");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "cities");

    // No game data in tests: nobody knows where dealers are, so the button is off.
    act(cx, handle, |window, cx| window.click("unlock-dealers", cx));
    assert_eq!(change_count(&workspace, cx), 0);

    act(cx, handle, |window, cx| window.click("visit-all", cx));
    assert_eq!(change_count(&workspace, cx), 1);
}

#[gpui_kit::test]
fn quick_start_is_one_undo_step(cx: &mut TestAppContext) {
    let slot = TempSlot::new("quick-start");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "quick start");
    act(cx, handle, |window, cx| {
        window.click("quick-start-apply", cx)
    });
    // Rich start: money, five skills, ADR, and a large garage in Lyon, the headquarters (this
    // save has no coach career, so no coach skills).
    assert_eq!(change_count(&workspace, cx), 8);
    cx.update(|cx| {
        let session = workspace.read(cx).session().expect("a save is open");
        assert_eq!(session.read(cx).career().money, 10_000_000);
    });

    act(cx, handle, |window, cx| window.press("ctrl-z", cx));
    assert_eq!(change_count(&workspace, cx), 0);
}

#[gpui_kit::test]
fn a_detail_panel_edits_one_vehicle(cx: &mut TestAppContext) {
    let slot = TempSlot::new("details");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "fleet");
    act(cx, handle, |window, cx| {
        window.click(("details", 0usize), cx)
    });
    // The panel slides in; let it arrive before clicking inside it.
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    act(cx, handle, |window, cx| window.click("fill-tank", cx));
    assert_eq!(change_count(&workspace, cx), 1);
    cx.update(|cx| {
        let session = workspace.read(cx).session().expect("a save is open");
        let fuel = session.read(cx).vehicles()[0].fuel;
        assert_eq!(fuel, Some(1.0));
    });

    act(cx, handle, |window, cx| window.press("ctrl-z", cx));
    assert_eq!(change_count(&workspace, cx), 0);
}

#[gpui_kit::test]
fn renaming_the_company_changes_only_its_name(cx: &mut TestAppContext) {
    let slot = TempSlot::new("company");
    let (_, workspace) = open(cx, &slot);
    let session = cx.update(|cx| workspace.read(cx).session().expect("a save is open"));
    cx.update(|cx| {
        assert_eq!(
            session.read(cx).company_name().as_deref(),
            Some("Northwind Haulage")
        )
    });

    session.update(cx, |session, cx| {
        session.set_company_name("Fjord Freight".into(), cx)
    });
    assert_eq!(change_count(&workspace, cx), 1);
    cx.update(|cx| {
        let profile = session
            .read(cx)
            .prepared_profile()
            .expect("a profile to write");
        assert_eq!(
            save::company_name(&profile).as_deref(),
            Some("Fjord Freight")
        );
        let unit = profile.first_of_kind("user_profile").expect("the profile");
        assert_eq!(unit.single("online_user_name"), Some("\"placeholder\""));
        assert_eq!(unit.single("online_password"), Some("\"placeholder\""));
    });

    session.update(cx, |session, cx| session.undo(cx));
    assert_eq!(change_count(&workspace, cx), 0);
}

#[gpui_kit::test]
fn the_palette_goes_to_a_page_and_enter_opens_a_row(cx: &mut TestAppContext) {
    let slot = TempSlot::new("keyboard");
    let (handle, _) = open(cx, &slot);
    run_command(cx, handle, "fleet");
    act(cx, handle, |window, _| {
        assert!(
            window.try_find("refuel-all").is_some(),
            "the palette shows Fleet"
        );
    });

    // Select the first row (its model's cell: the first column is the pick checkbox), then
    // Enter opens its panel.
    act(cx, handle, |window, cx| window.click("table-cell-0:1", cx));
    act(cx, handle, |window, cx| window.press("enter", cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    act(cx, handle, |window, _| {
        assert!(
            window.try_find("fill-tank").is_some(),
            "Enter opened the truck's panel"
        );
    });
}

#[gpui_kit::test]
fn escape_leaves_a_field_then_closes_its_panel(cx: &mut TestAppContext) {
    let slot = TempSlot::new("escape");
    let (handle, _) = open(cx, &slot);
    run_command(cx, handle, "fleet");
    act(cx, handle, |window, cx| {
        window.click(("details", 0usize), cx)
    });
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();

    act(cx, handle, |window, cx| window.click("odometer-input", cx));
    act(cx, handle, |window, cx| window.press("escape", cx));
    act(cx, handle, |window, _| {
        assert!(
            window.try_find("fill-tank").is_some(),
            "the first Esc only leaves the field"
        );
    });
    act(cx, handle, |window, cx| window.press("escape", cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    act(cx, handle, |window, _| {
        assert!(
            window.try_find("fill-tank").is_none(),
            "the second Esc closes the panel"
        );
    });
}

#[gpui_kit::test]
fn a_search_with_no_matches_offers_to_clear_it(cx: &mut TestAppContext) {
    let slot = TempSlot::new("no-matches");
    let (handle, _) = open(cx, &slot);
    run_command(cx, handle, "fleet");
    act(cx, handle, |window, cx| window.click("filter-search", cx));
    act(cx, handle, |window, cx| window.input("no such truck", cx));
    act(cx, handle, |window, _| {
        assert!(window.try_find("empty-clear-filters").is_some());
    });
    act(cx, handle, |window, cx| {
        window.click("empty-clear-filters", cx)
    });
    act(cx, handle, |window, _| {
        assert!(window.try_find("empty-clear-filters").is_none());
        assert!(
            window.try_find(("details", 0usize)).is_some(),
            "the truck is back"
        );
    });
}

/// Whether a dialog is open in the window.
fn has_dialog(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    cx.update_window(handle, |_, window, cx| window.has_active_dialog(cx))
        .expect("the window is open")
}

/// What a finished save does for the thank-you, with the second it waits.
fn finish_a_save(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    act(cx, handle, crate::support::after_save);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_thank_you_shows_once_after_the_third_save(cx: &mut TestAppContext) {
    let slot = TempSlot::new("thanks");
    let (handle, _) = open(cx, &slot);
    finish_a_save(cx, handle);
    finish_a_save(cx, handle);
    assert!(!has_dialog(cx, handle), "two saves are too early");

    // Something else is open: it waits for the next save.
    act(cx, handle, |window, cx| {
        crate::support::open_thanks(window, cx)
    });
    finish_a_save(cx, handle);
    act(cx, handle, |window, cx| window.click("thanks-close", cx));
    assert!(!has_dialog(cx, handle), "nothing opened over it");

    finish_a_save(cx, handle);
    assert!(has_dialog(cx, handle));
    // Only its own buttons close it.
    act(cx, handle, |window, cx| window.press("escape", cx));
    act(cx, handle, |window, cx| window.press("enter", cx));
    act(cx, handle, |window, cx| {
        window.click_at("dialog", gpui_kit::point(px(5.), px(300.)), cx)
    });
    assert!(has_dialog(cx, handle), "a stray key or click leaves it");
    act(cx, handle, |window, cx| window.click("thanks-close", cx));
    finish_a_save(cx, handle);
    assert!(!has_dialog(cx, handle), "once, ever");

    // The X closes it too.
    act(cx, handle, |window, cx| {
        crate::support::open_thanks(window, cx)
    });
    act(cx, handle, |window, cx| window.click("close", cx));
    assert!(!has_dialog(cx, handle));
}

#[gpui_kit::test]
fn ctrl_s_opens_the_save_dialog_only_when_there_is_something_to_save(cx: &mut TestAppContext) {
    let slot = TempSlot::new("ctrl-s");
    let (handle, workspace) = open(cx, &slot);

    press_ctrl_s(cx, handle);
    assert!(!has_dialog(cx, handle), "nothing to save, no dialog");

    run_command(cx, handle, "visit");
    press_ctrl_s(cx, handle);
    assert!(has_dialog(cx, handle), "the save dialog opened");

    // Escape leaves it without saving: the change is still waiting.
    act(cx, handle, |window, cx| window.press("escape", cx));
    assert!(!has_dialog(cx, handle));
    assert_eq!(change_count(&workspace, cx), 1);
}

/// Ctrl+S, then the next frame: the dialog opens after the frame that confirms a field being
/// typed in (tests have no frame loop of their own).
fn press_ctrl_s(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    act(cx, handle, |window, cx| window.press("ctrl-s", cx));
    act(cx, handle, |window, cx| {
        window.simulate_next_frame(cx);
    });
}

#[gpui_kit::test]
fn an_amount_typed_without_enter_is_part_of_the_save(cx: &mut TestAppContext) {
    let slot = TempSlot::new("typed");
    let (handle, workspace) = open(cx, &slot);
    // A headless window starts inactive, and an inactive window gets no focus events.
    act(cx, handle, |window, cx| {
        window.activate_window();
        window.render_frame(cx);
    });
    act(cx, handle, |window, cx| window.click("money-input", cx));
    act(cx, handle, |window, cx| window.input("5000", cx));
    assert_eq!(change_count(&workspace, cx), 0, "not confirmed yet");

    press_ctrl_s(cx, handle);
    assert_eq!(
        change_count(&workspace, cx),
        1,
        "leaving the field confirmed it"
    );
    assert!(has_dialog(cx, handle), "and the save dialog opened with it");
}

#[gpui_kit::test]
fn vehicle_panel_edits_read_like_the_panel_in_the_change_list(cx: &mut TestAppContext) {
    let slot = TempSlot::new("plate");
    let (_, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    let plate = save::coloured_plate("AB 123", [0, 51, 153], [255, 255, 255]);
    session.update(cx, |session, cx| {
        session.set_field(
            "_nameless.4",
            "license_plate",
            None,
            format!("\"{plate}\""),
            cx,
        )
    });
    session.update(cx, |session, cx| {
        session.set_field("_nameless.4", "odometer", None, "1337".into(), cx)
    });
    cx.update(|cx| {
        let lines: Vec<(String, String)> = session
            .read(cx)
            .changes(cx)
            .iter()
            .map(|change| (change.before.to_string(), change.after.to_string()))
            .collect();
        let plate = (
            "The game's own plate".to_string(),
            "White on blue".to_string(),
        );
        let odometer = ("1,000 km".to_string(), "1,337 km".to_string());
        assert!(lines.contains(&plate), "{lines:?}");
        assert!(lines.contains(&odometer), "{lines:?}");
    });
}

/// The session of the open save.
fn session(
    workspace: &Entity<Workspace>,
    cx: &mut TestAppContext,
) -> Entity<crate::session::Session> {
    cx.update(|cx| workspace.read(cx).session().expect("a save is open"))
}

#[gpui_kit::test]
fn the_current_job_can_be_cancelled_and_brought_back(cx: &mut TestAppContext) {
    let slot = TempSlot::new("cancel-job");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "jobs");
    let session = session(&workspace, cx);
    let has_job =
        |cx: &mut TestAppContext| cx.update(|cx| session.read(cx).current_job().is_some());
    assert!(has_job(cx));

    act(cx, handle, |window, cx| window.click("cancel-job", cx));
    assert!(!has_job(cx), "cancelled");
    assert_eq!(change_count(&workspace, cx), 1);
    let prepared = cx.update(|cx| session.read(cx).prepared().expect("prepares"));
    let player = prepared.game.unit("_nameless.3").expect("player");
    assert_eq!(player.single("current_job"), Some("null"));
    assert_eq!(player.single("assigned_trailer"), Some("null"));
    // The job and its trailer are gone from the file: the game refuses units nothing points at.
    assert!(prepared.game.unit("_nameless.20").is_none());
    assert!(prepared.game.unit("_nameless.21").is_none());

    act(cx, handle, |window, cx| window.press("ctrl-z", cx));
    assert!(has_job(cx), "Undo brought it back");
    assert_eq!(change_count(&workspace, cx), 0);
}

#[gpui_kit::test]
fn the_current_job_can_lose_its_deadline(cx: &mut TestAppContext) {
    let slot = TempSlot::new("job-deadline");
    let (handle, workspace) = open(cx, &slot);
    run_command(cx, handle, "jobs");
    let session = session(&workspace, cx);
    let deadline = |cx: &mut TestAppContext| {
        cx.update(|cx| session.read(cx).current_job().and_then(|job| job.deadline))
    };
    assert_eq!(deadline(cx), Some(2000));
    act(cx, handle, |window, cx| window.click("remove-deadline", cx));
    assert_eq!(deadline(cx), None);
    assert_eq!(change_count(&workspace, cx), 1);
}

#[gpui_kit::test]
fn a_truck_moves_to_another_garage_with_its_driver(cx: &mut TestAppContext) {
    let slot = TempSlot::new("move-truck");
    let (_handle, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    let options = cx.update(|cx| {
        session
            .read(cx)
            .move_options("_nameless.4")
            .expect("movable")
    });
    assert_eq!(options.from, "garage.lyon");
    assert_eq!(options.partner.as_deref(), Some("driver.7"));
    assert_eq!(options.targets, ["garage.paris"]);

    cx.update(|cx| {
        session.update(cx, |session, cx| {
            session.move_to_garage("_nameless.4", "garage.paris", cx)
        })
    });
    cx.run_until_parked();
    assert_eq!(change_count(&workspace, cx), 1);
    let prepared = cx.update(|cx| session.read(cx).prepared().expect("prepares"));
    let paris = prepared.game.unit("garage.paris").expect("paris");
    assert_eq!(paris.items("vehicles"), ["_nameless.4", "null"]);
    assert_eq!(paris.items("drivers"), ["driver.7", "null"]);
    // The driver's page agrees: they're in Paris now, with their truck.
    let options = cx.update(|cx| session.read(cx).move_options("driver.7").expect("movable"));
    assert_eq!(options.from, "garage.paris");
}

#[gpui_kit::test]
fn a_driver_can_be_removed_and_then_their_truck(cx: &mut TestAppContext) {
    let slot = TempSlot::new("remove-driver");
    let (_handle, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    let truck = save::Removal::Truck("_nameless.4".into());
    let driver = save::Removal::Driver("driver.7".into());
    // The truck has a driver: it stays until the driver goes.
    let truck_problem = cx.update(|cx| session.read(cx).can_remove(&truck));
    assert_eq!(truck_problem, Err(save::RemoveProblem::HasDriver));

    cx.update(|cx| session.update(cx, |session, cx| session.remove(driver, cx)));
    cx.run_until_parked();
    assert_eq!(change_count(&workspace, cx), 1);
    assert!(cx.update(|cx| session.read(cx).can_remove(&truck)).is_ok());
    let prepared = cx.update(|cx| session.read(cx).prepared().expect("prepares"));
    assert!(prepared.game.unit("driver.7").is_none());
    assert!(
        prepared
            .game
            .unit("_nameless.3")
            .expect("player")
            .items("drivers")
            .is_empty()
    );
}

#[gpui_kit::test]
fn renaming_the_profile_changes_only_its_name(cx: &mut TestAppContext) {
    let slot = TempSlot::new("profile-name");
    let (_, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    cx.update(|cx| assert_eq!(session.read(cx).profile_name().as_deref(), Some("Tester")));
    session.update(cx, |session, cx| {
        session.set_profile_name("Night Shift".into(), cx)
    });
    assert_eq!(change_count(&workspace, cx), 1);
    cx.update(|cx| {
        let profile = session
            .read(cx)
            .prepared_profile()
            .expect("a profile to write");
        assert_eq!(save::profile_name(&profile).as_deref(), Some("Night Shift"));
        assert_eq!(
            save::company_name(&profile).as_deref(),
            Some("Northwind Haulage")
        );
        let unit = profile.first_of_kind("user_profile").expect("the profile");
        assert_eq!(unit.single("online_user_name"), Some("\"placeholder\""));
    });
}

#[gpui_kit::test]
fn picked_rows_are_acted_on_together_in_one_undo(cx: &mut TestAppContext) {
    let slot = TempSlot::new("picks");
    let (_handle, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    let ids = vec!["_nameless.4".to_string(), "no-such-truck".to_string()];
    // The truck moves (with its driver); the one that doesn't exist doesn't.
    let moved = cx.update(|cx| {
        session.update(cx, |session, cx| {
            session.move_many(&ids, "garage.paris", cx)
        })
    });
    assert_eq!(moved, 1);
    let removals = vec![
        save::Removal::Driver("driver.7".into()),
        save::Removal::Garage("garage.lyon".into()),
    ];
    // The driver goes; Lyon is the headquarters, so it stays.
    let removed =
        cx.update(|cx| session.update(cx, |session, cx| session.remove_many(removals, cx)));
    assert_eq!(removed, 1);
    cx.run_until_parked();
    assert_eq!(change_count(&workspace, cx), 2);
    cx.update(|cx| session.update(cx, |session, cx| session.undo(cx)));
    assert_eq!(
        change_count(&workspace, cx),
        1,
        "one Undo takes back the whole removal"
    );
}

#[gpui_kit::test]
fn road_changes_that_leave_the_save_as_it_is_are_no_change(cx: &mut TestAppContext) {
    let slot = TempSlot::new("roads");
    let (_, workspace) = open(cx, &slot);
    let session = session(&workspace, cx);
    // The made-up save has no roads driven: forgetting them, or discovering none, changes nothing.
    session.update(cx, |session, cx| session.forget_roads(cx));
    cx.run_until_parked();
    assert_eq!(change_count(&workspace, cx), 0);
    session.update(cx, |session, cx| {
        session.discover_roads(std::sync::Arc::new(Vec::new()), cx)
    });
    cx.run_until_parked();
    assert_eq!(change_count(&workspace, cx), 0);
    cx.update(|cx| assert!(session.read(cx).changes(cx).is_empty()));
}

#[gpui_kit::test]
fn the_coach_career_has_a_page_of_its_own(cx: &mut TestAppContext) {
    // A coach career: coach experience, and its skills at level 0.
    let save = SAVE.replace(
        " experience_points: 5000\r\n",
        " experience_points: 5000\r\n bus_experience_points: 300\r\n",
    );
    let slot = TempSlot::with_save("coach-career", &save);
    let (handle, workspace) = open(cx, &slot);
    // Overview is the truck career's: no coach sections there.
    act(cx, handle, |window, _| {
        assert!(window.try_find("max-skills").is_some());
        assert!(window.try_find("coach-level-progress").is_none());
    });
    run_command(cx, handle, "coach career");
    act(cx, handle, |window, _| {
        assert!(window.try_find("coach-level-progress").is_some());
        assert!(window.try_find("max-skills").is_none());
    });
    // One level up from the page's own buttons.
    act(cx, handle, |window, cx| {
        window
            .within(("coach-level-step", 1usize))
            .click("plus", cx)
    });
    assert_eq!(change_count(&workspace, cx), 1);
}

#[gpui_kit::test]
fn a_save_without_coaches_has_no_coach_career_page(cx: &mut TestAppContext) {
    let slot = TempSlot::new("no-coach-career");
    let (handle, _) = open(cx, &slot);
    run_command(cx, handle, "coach career");
    act(cx, handle, |window, _| {
        assert!(window.try_find("coach-level-progress").is_none());
    });
}

#[gpui_kit::test]
fn a_save_is_duplicated_from_the_start_screen(cx: &mut TestAppContext) {
    // A made-up local profile, "Anna" (her folder is her name in hex), with one save.
    let root = std::env::temp_dir().join(format!("tse-test-duplicate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let slots = root.join("profiles").join("416E6E61").join("save");
    std::fs::create_dir_all(slots.join("1")).expect("makes the slot");
    std::fs::write(slots.join("1").join("game.sii"), SAVE).expect("writes the save");
    let info = "SiiNunit\r\n{\r\nsave_container : _nameless.1 {\r\n name: \"Spring run\"\r\n}\r\n\r\n}\r\n";
    std::fs::write(slots.join("1").join("info.sii"), info).expect("writes its summary");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::i18n::init(cx);
        crate::theme::init(cx);
        crate::bind_keys(cx);
        crate::settings::update(cx, |settings| {
            settings.profile_dirs = vec![root.join("profiles")]
        });
    });
    let (handle, _) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(1200.), px(800.)),
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Workspace::new(window, cx)),
        )
        .expect("opens the window")
    });
    cx.run_until_parked();

    // Duplicate on the save's row, then Duplicate in the dialog.
    act(cx, handle, |window, cx| window.click("duplicate-1", cx));
    act(cx, handle, |window, cx| window.click("dialog-confirm", cx));
    cx.run_until_parked();

    // A new slot, named as a copy, holding the same save; the original as it was.
    let copy = save::load(&slots.join("2")).expect("the copy is there");
    let original = save::load(&slots.join("1")).expect("the original is there");
    assert_eq!(
        save::SlotInfo::read(copy.info.as_ref().expect("a summary"))
            .name
            .as_deref(),
        Some("Spring run (copy)")
    );
    assert_eq!(copy.game, original.game);
    assert_eq!(
        save::SlotInfo::read(original.info.as_ref().expect("a summary"))
            .name
            .as_deref(),
        Some("Spring run")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[gpui_kit::test]
fn live_shows_the_way_there_until_the_game_is_heard(cx: &mut TestAppContext) {
    let slot = TempSlot::new("live");
    let (handle, _) = open(cx, &slot);
    run_command(cx, handle, "live");
    // No game: how to get there (the plugin), and no dashboard.
    act(cx, handle, |window, _| {
        assert!(window.try_find("add-plugin").is_some());
        assert!(window.try_find("follow-truck").is_none());
    });
    // The game is heard: the drive, with the map following the truck.
    act(cx, handle, |_, cx| crate::live::set_for_test(cx, true));
    act(cx, handle, |window, _| {
        assert!(window.try_find("follow-truck").is_some());
        assert!(window.try_find("add-plugin").is_none());
    });
    // The game quits: back to the way there.
    act(cx, handle, |_, cx| crate::live::set_for_test(cx, false));
    act(cx, handle, |window, _| {
        assert!(window.try_find("add-plugin").is_some());
    });
}

#[gpui_kit::test]
fn the_live_map_opens_in_one_window_that_closes_with_the_save(cx: &mut TestAppContext) {
    let slot = TempSlot::new("live-map-window");
    let (handle, _) = open(cx, &slot);
    let windows = |cx: &mut TestAppContext| cx.update(|cx| cx.windows().len());
    run_command(cx, handle, "live");
    act(cx, handle, |_, cx| crate::live::set_for_test(cx, true));
    assert_eq!(windows(cx), 1);
    // The button beside Follow player opens the map in a window of its own.
    act(cx, handle, |window, cx| window.click("open-map-window", cx));
    assert_eq!(windows(cx), 2);
    // Again, or from the palette: the same window, brought to the front, not a second one.
    act(cx, handle, |window, cx| window.click("open-map-window", cx));
    run_command(cx, handle, "live map in its own window");
    assert_eq!(windows(cx), 2);
    // The save closes: its map window with it.
    run_command(cx, handle, "switch save");
    assert_eq!(windows(cx), 1);
}

#[gpui_kit::test]
fn a_change_to_a_built_in_theme_makes_a_theme_of_your_own(cx: &mut TestAppContext) {
    use gpui_kit::component::{Theme, try_parse_color};

    use crate::themes::{BuiltIn, ThemeId};

    let slot = TempSlot::new("theme");
    let (handle, _workspace) = open(cx, &slot);
    let primary = |cx: &mut TestAppContext| cx.update(|cx| Theme::global(cx).primary);
    let button_primary = |cx: &mut TestAppContext| cx.update(|cx| Theme::global(cx).button_primary);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| crate::theme::shown(cx));
    let colour = |hex: &str| try_parse_color(hex).expect("a colour");

    run_command(cx, handle, "edit theme");
    let has_sheet = cx
        .update_window(handle, |_, window, cx| window.has_active_sheet(cx))
        .expect("the window is open");
    // Edit theme opened its panel.
    assert!(has_sheet);

    let retro = ThemeId::BuiltIn(BuiltIn::Retro);
    act(cx, handle, |window, cx| {
        crate::theme::choose(retro, window, cx)
    });
    assert_eq!(shown(cx), retro);
    assert_eq!(primary(cx), colour("#F3B33D"));
    assert!(cx.update(|cx| Theme::global(cx).is_dark()), "Retro is dark");

    // A colour of a built-in theme changed: a copy of it, the player's own, is shown instead.
    act(cx, handle, |window, cx| {
        crate::theme::set_colour("primary.background", Some("#22C55E".into()), window, cx)
    });
    let ThemeId::Own(own) = shown(cx) else {
        panic!("a theme of the player's own is shown");
    };
    assert_eq!(primary(cx), colour("#22C55E"), "the colour shows at once");
    assert_eq!(
        button_primary(cx),
        colour("#22C55E"),
        "buttons follow Primary"
    );
    let name = cx.update(|cx| crate::theme::name(ThemeId::Own(own), cx));
    assert_eq!(name.as_ref(), "Retro (custom)");
    assert_eq!(
        BuiltIn::Retro
            .colours()
            .get("primary.background")
            .map(String::as_str),
        Some("#F3B33D"),
        "Retro itself is as it was"
    );

    // Reset goes back to the built-in theme's colour, not the app's.
    act(cx, handle, |window, cx| {
        crate::theme::set_colour("primary.background", None, window, cx)
    });
    assert_eq!(primary(cx), colour("#F3B33D"));

    // Shared as text and pasted: another theme of the player's own, named apart, and shown.
    act(cx, handle, |window, cx| {
        crate::theme::set_colour("background", Some("#101010".into()), window, cx)
    });
    let text = cx.update(|cx| crate::theme::shared(ThemeId::Own(own), cx).to_text());
    let pasted = crate::themes::SharedTheme::from_text(&text).expect("a theme");
    act(cx, handle, |window, cx| {
        crate::theme::add_shared(pasted, window, cx);
    });
    let ThemeId::Own(second) = shown(cx) else {
        panic!("the pasted theme is shown");
    };
    assert_ne!(second, own);
    let second_name = cx.update(|cx| crate::theme::name(ThemeId::Own(second), cx));
    assert_eq!(second_name.as_ref(), "Retro (custom) 2");
    assert_eq!(primary(cx), colour("#F3B33D"));
    assert_eq!(
        cx.update(|cx| Theme::global(cx).background),
        colour("#101010")
    );

    // Deleted: where it was chosen, the theme it was made from (Dark, for a pasted dark theme).
    act(cx, handle, |window, cx| {
        crate::theme::delete(second, window, cx)
    });
    assert_eq!(shown(cx), ThemeId::BuiltIn(BuiltIn::Dark));

    // Following the system: its light and dark each have a theme.
    act(cx, handle, |window, cx| {
        crate::theme::choose_for_system(true, ThemeId::BuiltIn(BuiltIn::Retro), window, cx);
        crate::theme::follow_system(window, cx);
        crate::theme::show_mode(true, window, cx);
    });
    assert_eq!(shown(cx), ThemeId::BuiltIn(BuiltIn::Retro));
    assert_eq!(primary(cx), colour("#F3B33D"));
    // A light theme can't be the system's dark one.
    act(cx, handle, |window, cx| {
        crate::theme::choose_for_system(true, ThemeId::BuiltIn(BuiltIn::Light), window, cx)
    });
    assert_eq!(
        cx.update(|cx| crate::settings::get(cx).theme_for_dark),
        ThemeId::BuiltIn(BuiltIn::Dark)
    );
}

#[gpui_kit::test]
fn the_theme_panel_changes_a_colour_and_shows_the_ones_that_follow(cx: &mut TestAppContext) {
    use gpui_kit::component::{Theme, try_parse_color};

    use crate::pages::theme_editor::ThemeEditor;
    use crate::themes::ThemeId;

    let slot = TempSlot::new("theme-panel");
    let (handle, _workspace) = open(cx, &slot);
    let editor = cx
        .update_window(handle, |_, window, cx| {
            cx.new(|cx| ThemeEditor::new(window, cx))
        })
        .expect("the window is open");
    let picker = |name: &str, cx: &mut TestAppContext| {
        cx.update(|cx| editor.read(cx).picker(name))
            .expect("the colour is in the panel")
    };
    let primary = picker("primary.background", cx);
    let button = picker("button.primary.background", cx);

    let green = try_parse_color("#22C55E").expect("a colour");
    act(cx, handle, |window, cx| {
        primary.update(cx, |picker, cx| picker.select_color(green, window, cx))
    });
    assert_eq!(cx.update(|cx| Theme::global(cx).primary), green);
    let ThemeId::Own(id) = cx.update(|cx| crate::theme::shown(cx)) else {
        panic!("the change made a theme of the player's own");
    };
    let kept = cx.update(|cx| crate::settings::get(cx).own_theme(id).cloned());
    assert_eq!(
        kept.and_then(|theme| theme.colours.get("primary.background").cloned()),
        Some("#22C55E".to_string()),
        "kept in the settings"
    );

    // The panel draws again, and the button's picker shows the colour it now follows.
    act(cx, handle, |window, cx| {
        editor.update(cx, |editor, cx| {
            gpui_kit::Render::render(editor, window, cx);
        })
    });
    let shown = cx.update(|cx| button.read(cx).value());
    assert_eq!(
        shown.map(crate::themes::to_hex),
        Some("#22C55E".to_string())
    );
}

#[gpui_kit::test]
fn a_themes_shape_shows_and_leaves_with_it(cx: &mut TestAppContext) {
    use gpui_kit::component::Theme;
    use gpui_kit::px;

    use crate::themes::{BuiltIn, ThemeId};

    let slot = TempSlot::new("theme-shape");
    let (handle, _workspace) = open(cx, &slot);
    let radius = |cx: &mut TestAppContext| cx.update(|cx| Theme::global(cx).radius);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| crate::theme::shown(cx));

    // Old Steam is square and flat; Light, after it, has the app's own corners again.
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::OldSteam), window, cx)
    });
    assert_eq!(radius(cx), px(0.));
    assert!(!cx.update(|cx| Theme::global(cx).shadow));
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::Light), window, cx)
    });
    assert_eq!(
        radius(cx),
        px(6.),
        "the square corners left with their theme"
    );
    assert!(cx.update(|cx| Theme::global(cx).shadow));

    // A shape changed on a built-in theme makes a theme of the player's own, as a colour does.
    act(cx, handle, |window, cx| {
        crate::theme::set_shape(|shape| shape.size = Some(18), window, cx)
    });
    assert!(matches!(shown(cx), ThemeId::Own(_)));
    assert_eq!(cx.update(|cx| Theme::global(cx).font_size), px(18.));

    // The light and dark switch stays in a theme's family.
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::Retro), window, cx);
        crate::theme::toggle_mode(window, cx);
    });
    assert_eq!(shown(cx), ThemeId::BuiltIn(BuiltIn::RetroLight));
    assert_eq!(radius(cx), px(10.));
}

#[gpui_kit::test]
fn bevels_and_gradients_come_and_go_with_their_theme(cx: &mut TestAppContext) {
    use crate::themes::{BuiltIn, SharedTheme, ThemeId};

    let slot = TempSlot::new("theme-bevels");
    let (handle, _workspace) = open(cx, &slot);

    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::OldSteam), window, cx)
    });
    assert!(crate::theme::has_bevels(), "Old Steam's buttons are raised");
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::Xp), window, cx)
    });
    assert!(!crate::theme::has_bevels(), "and the bevels left with it");

    // XP's gradients are in its shared text, and come back from it.
    let text = cx.update(|cx| crate::theme::shared(ThemeId::BuiltIn(BuiltIn::Xp), cx).to_text());
    assert!(text.contains("linear-gradient(180deg, #3570E8, #1A47B8)"));
    let pasted = SharedTheme::from_text(&text).expect("a theme");
    assert_eq!(
        pasted
            .colours
            .get("table.head.background")
            .map(String::as_str),
        Some("linear-gradient(180deg, #FFFFFF, #E3E1D1)")
    );
}

#[gpui_kit::test]
fn reset_settings_keeps_your_themes_unless_asked_to_delete_them(cx: &mut TestAppContext) {
    use crate::themes::{BuiltIn, ThemeId};

    let slot = TempSlot::new("reset-themes");
    let (handle, _workspace) = open(cx, &slot);
    let own_count =
        |cx: &mut TestAppContext| cx.update(|cx| crate::settings::get(cx).own_themes.len());

    // A theme of the player's own, shown.
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::Retro), window, cx);
        crate::theme::set_colour("background", Some("#101010".into()), window, cx);
    });
    assert_eq!(own_count(cx), 1);

    // Reset settings: the choice goes back to the first start's, the theme stays.
    act(cx, handle, |window, cx| {
        crate::settings::reset(false, window, cx)
    });
    assert_eq!(own_count(cx), 1);
    assert!(cx.update(|cx| crate::settings::get(cx).follow_system));

    // Reset settings and themes: the theme is gone too.
    act(cx, handle, |window, cx| {
        crate::settings::reset(true, window, cx)
    });
    assert_eq!(own_count(cx), 0);
}

#[gpui_kit::test]
fn the_theme_panel_makes_and_changes_gradients_and_bevel_colours(cx: &mut TestAppContext) {
    use gpui_kit::component::try_parse_color;

    use crate::pages::theme_editor::ThemeEditor;
    use crate::themes::{BuiltIn, ThemeId};

    let slot = TempSlot::new("theme-gradients");
    let (handle, _workspace) = open(cx, &slot);
    act(cx, handle, |window, cx| {
        crate::theme::choose(ThemeId::BuiltIn(BuiltIn::Xp), window, cx)
    });
    let editor = cx
        .update_window(handle, |_, window, cx| {
            cx.new(|cx| ThemeEditor::new(window, cx))
        })
        .expect("the window is open");
    let value = |name: &str, cx: &mut TestAppContext| {
        cx.update(|cx| {
            crate::theme::colours(crate::theme::shown(cx), &crate::settings::get(cx))
                .get(name)
                .cloned()
        })
    };
    let colour = |hex: &str| try_parse_color(hex).expect("a colour");
    let head = "table.head.background";
    let first = cx
        .update(|cx| editor.read(cx).picker(head))
        .expect("the row");
    let second = cx
        .update(|cx| editor.read(cx).second_picker(head))
        .expect("a gradient's second colour");

    // XP's header is a gradient; picking its first colour keeps it one.
    act(cx, handle, |window, cx| {
        first.update(cx, |picker, cx| {
            picker.select_color(colour("#FF0000"), window, cx)
        })
    });
    assert_eq!(
        value(head, cx).as_deref(),
        Some("linear-gradient(180deg, #FF0000, #E3E1D1)")
    );
    // And its second colour changes only that one.
    act(cx, handle, |window, cx| {
        second.update(cx, |picker, cx| {
            picker.select_color(colour("#0000FF"), window, cx)
        })
    });
    assert_eq!(
        value(head, cx).as_deref(),
        Some("linear-gradient(180deg, #FF0000, #0000FF)")
    );

    // The toggle: a plain colour becomes a gradient from it, and back to it.
    let background = "background";
    act(cx, handle, |window, cx| {
        crate::pages::theme_editor::set_gradient(background, true, colour("#808080"), window, cx)
    });
    assert!(
        value(background, cx)
            .is_some_and(|value| value.starts_with("linear-gradient(180deg, #808080,"))
    );
    act(cx, handle, |window, cx| {
        crate::pages::theme_editor::set_gradient(background, false, colour("#808080"), window, cx)
    });
    assert_eq!(value(background, cx).as_deref(), Some("#808080"));

    // The bevel's pickers under Bevels change its colours.
    let light = cx
        .update(|cx| editor.read(cx).second_picker("bevel.light"))
        .expect("the bevel's light edge");
    act(cx, handle, |window, cx| {
        light.update(cx, |picker, cx| {
            picker.select_color(colour("#FFFF00"), window, cx)
        })
    });
    assert_eq!(value("bevel.light", cx).as_deref(), Some("#FFFF00"));
}
