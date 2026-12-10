//! The Advanced tab of the connection form on PostgreSQL, driven like a user: a setting added through the picker, a value the
//! server refuses shown under its row after Test, the search_path list reordered, the form saved, and the reconnected
//! session read back with SHOW. Run against the PostgreSQL servers and the PgBouncer, whichever environment variables are set.
//! The native dialogs are never opened.

use super::*;
use crate::db::sql::testing::{PGBOUNCER_ENV, PG_ENVS};

/// The picker row of a setting, then its value box.
fn add_setting(ui: &mut UiApp, name: &str, value: &str) {
    // The picker may still be open from a search that found nothing to add; its filter is emptied for the next one.
    match form(ui.h.state_mut()).pg_picker.as_mut() {
        Some(q) => q.clear(),
        None => ui.click("Add setting"),
    }
    ui.fill("Setting filter", name);
    ui.click(name);
    ui.fill(&format!("{name} value"), value);
}

fn run(var: &str) {
    let Some(mut ui) = ui_app(var) else { return };
    let uri = std::env::var(var).unwrap();
    let addr = db::sql::Addr::parse(&uri).unwrap();
    let mut f = ConnForm { id: Some(CONN), name: "test".into(), engine: db::sql::Engine::Postgres, addr, tab: ConnTab::Advanced, ..Default::default() };
    f.set_advanced(&Default::default());
    ui.h.state_mut().modal = Some(Modal::Conn(Box::new(f)));

    // A kept setting is not on offer: it shows greyed with its reason and cannot be added.
    ui.click("Add setting");
    ui.fill("Setting filter", "role");
    ui.show("whose rights the lock checks");
    ui.show("Nothing allowed matches. A setting that is not listed is never sent.");
    // Clicking the greyed row itself must add nothing, which is what the missing row of the allowed list alone cannot show.
    let before = form(ui.h.state_mut()).pg_rows.clone();
    ui.click("role");
    assert_eq!(form(ui.h.state_mut()).pg_rows, before, "{var}: a kept setting was added by a click on its row");

    // A value shaped right but refused by the server shows under its row after Test.
    add_setting(&mut ui, "work_mem", "1kB");
    ui.click("Test");
    ui.wait("the Test answer", |a| a.core.conn_test.is_some());
    ui.show("Connected, but the server refused 1 setting. See the marked rows on the Advanced tab.");
    let t = std::time::Instant::now();
    while ui.h.query_all_by_label_contains("outside the valid range").next().is_none() {
        assert!(t.elapsed() < LIMIT, "{var}: the server's refusal never showed under the row");
        ui.h.step();
    }
    ui.click("Remove work_mem");
    add_setting(&mut ui, "work_mem", "9MB");

    // A value of the wrong shape is refused as typed, before any Test.
    add_setting(&mut ui, "jit", "maybe");
    ui.show("jit: Expected on or off");
    ui.click("Remove jit");

    // A custom variable is not on the list: typed in the filter, it is offered on its own and sent like the others.
    add_setting(&mut ui, "myapp.scope", "blue");

    // The search_path list: reset it to "$user", public, drop the first, add one schema, then move it to the top.
    ui.click("Reset to \"$user\", public");
    ui.click("Remove $user");
    ui.fill("Schema name", "adv_ui2");
    ui.click("Add");
    ui.wait("the schema to be added", |a| matches!(&a.modal, Some(Modal::Conn(f)) if f.pg_path == ["public", "adv_ui2"]));
    ui.drag("Schema adv_ui2", "Schema public", 0.1, 1);
    assert_eq!(form(ui.h.state_mut()).pg_path, ["adv_ui2", "public"], "{var}");

    ui.click("Save and connect");
    ui.wait("the form to close", |a| a.modal.is_none());
    let saved = ui.app().conn(CONN).unwrap().meta.advanced.clone();
    assert_eq!(saved.pg_settings, [("work_mem".to_string(), "9MB".to_string()), ("myapp.scope".to_string(), "blue".to_string())], "{var}");
    assert_eq!(saved.search_path, ["adv_ui2", "public"], "{var}");

    // Reconnecting uses the saved settings; the session answers with them.
    ui.h.state_mut().core.test_mut().connect_uri(CONN, uri);
    ui.wait("the reconnect", |a| a.conn(CONN).is_some_and(|c| c.status == Status::Ready && c.sql.is_some()));
    let db = ui.app().conn(CONN).unwrap().sql.clone().unwrap();
    // Through a worker of the test's own, so the answer does not go to the app. A run reads in the session the app's would.
    let (tx, rx) = std::sync::mpsc::channel();
    let w = crate::db::Worker::for_test(tx);
    let read = |q: &str| {
        // No tab schema, so the path is the saved list alone; with one, that schema would come first.
        w.sql_run(9, db.clone(), "".into(), q.into(), true, 0, db::sql::RunHandle::default());
        loop {
            if let Msg::SqlRan { sets, .. } = rx.recv_timeout(Duration::from_secs(20)).unwrap() {
                assert!(sets[0].error.is_none(), "{var}: {:?}", sets[0].error);
                return sets[0].rows[0].decode().unwrap().get_str("v").unwrap().to_string();
            }
        }
    };
    assert_eq!(read("SELECT current_setting('work_mem') AS v"), "9MB", "{var}");
    assert_eq!(read("SELECT current_setting('myapp.scope') AS v"), "blue", "{var}");
    assert_eq!(read("SELECT current_setting('search_path') AS v").replace('"', ""), "adv_ui2, public", "{var}");
}

#[test]
fn the_postgres_advanced_tab_adds_a_setting_shows_a_refusal_reorders_the_path_and_saves() {
    for var in PG_ENVS.into_iter().chain([PGBOUNCER_ENV]) {
        run(var);
    }
}

#[test]
fn the_picker_offers_a_custom_variable_only_for_a_name_with_a_dot() {
    let Some(mut ui) = demo_ui(path_form) else { return };
    ui.click("Add setting");
    ui.fill("Setting filter", "scope");
    assert!(ui.h.query_by_label("CUSTOM VARIABLE").is_none(), "a name without a dot was offered as a custom variable");
    // fill types after what is there, so the filter is emptied first.
    form(ui.h.state_mut()).pg_picker.as_mut().unwrap().clear();
    ui.fill("Setting filter", "MyApp.Scope");
    ui.show("CUSTOM VARIABLE");
    ui.click("myapp.scope");
    ui.fill("myapp.scope value", "blue");
    assert_eq!(form(ui.h.state_mut()).pg_rows.last(), Some(&("myapp.scope".to_string(), "blue".to_string())));
    ui.show("Custom variable, read with current_setting");
}

/// The PostgreSQL form on its Advanced tab, offline, with three schemas in the search path.
fn path_form(a: &mut App) {
    a.load_pg_demo();
    a.modal = Some(Modal::Conn(Box::new(ConnForm { engine: db::sql::Engine::Postgres, tab: ConnTab::Advanced, pg_path: vec!["$user".into(), "public".into(), "staging".into()], ..Default::default() })));
}

fn path(ui: &UiApp) -> Vec<String> {
    match &ui.app().modal {
        Some(Modal::Conn(f)) => f.pg_path.clone(),
        _ => Vec::new(),
    }
}

#[test]
fn search_path_rows_drag_to_reorder_and_esc_cancels_without_closing_the_form() {
    let Some(mut ui) = demo_ui(path_form) else { return };
    ui.show("Schema staging");
    ui.drag_esc("Schema staging", "Schema $user", 0.1);
    assert_eq!(path(&ui), ["$user", "public", "staging"], "Esc moved a schema or closed the form");
    ui.drag("Schema staging", "Schema $user", 0.1, 1);
    assert_eq!(path(&ui), ["staging", "$user", "public"]);
    // The cross is still a click of its own.
    ui.click("Remove public");
    assert_eq!(path(&ui), ["staging", "$user"]);
}

#[test]
fn search_path_rows_move_with_alt_arrows_and_their_menu() {
    let Some(mut ui) = demo_ui(path_form) else { return };
    ui.show("Schema staging");
    ui.h.get_by_label("Schema staging").focus();
    ui.settle();
    ui.key(egui::Modifiers::ALT, egui::Key::ArrowUp);
    assert_eq!(path(&ui), ["$user", "staging", "public"]);
    let at = ui.h.get_by_label("Schema $user").rect().center();
    ui.press_at(at, egui::PointerButton::Secondary, 1);
    ui.settle();
    ui.click_contains("Move down");
    assert_eq!(path(&ui), ["staging", "$user", "public"]);
}
