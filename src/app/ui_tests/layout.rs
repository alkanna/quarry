//! Layout on the offline demo: the palette's and the tab list's rows start under their search field, and a stepper is
//! one field high.

use super::*;
use crate::ui::theme::{BUTTON_H, DIALOG_MARGIN};

/// No section caption, group head or row starts above the bottom of the search field in `area`. The palette's list
/// once started at the palette's top and drew over the field.
fn assert_below_field(ui: &UiApp, area: egui::Rect, what: &str) {
    // The field takes the keys as soon as the list opens.
    let field = ui.h.query_all_by(|n| n.role() == egui::Role::TextInput && n.is_focused()).map(|n| n.rect()).next().unwrap_or_else(|| panic!("{what}: no focused search field"));
    assert!(area.contains(field.center()), "{what}: the focused field at {field:?} is outside the list's popup at {area:?}");
    let items: Vec<egui::Rect> = ui.h.query_all_by(|n| matches!(n.role(), egui::Role::Heading | egui::Role::ListBoxOption)).map(|n| n.rect()).collect();
    assert!(items.len() > 1, "{what}: the list is empty");
    for r in items {
        assert!(r.top() >= field.bottom(), "{what}: a list item at {r:?} starts above the bottom of the search field at {field:?}");
    }
}

/// Opens the palette with `key` at `size`; it keeps its list under the field and stays inside the window's margin.
fn check_palette(key: egui::Key, size: egui::Vec2, what: &str) {
    let Some(mut ui) = demo_ui(App::load_demo) else { return };
    ui.h.set_size(size);
    ui.h.run_steps(4);
    ui.h.key_press_modifiers(egui::Modifiers::COMMAND, key);
    ui.settle();
    assert!(matches!(ui.app().modal, Some(Modal::Palette { .. })), "{what}: the palette did not open");
    let pal = ui.h.ctx.memory(|m| m.area_rect(egui::Id::unique(("quarry-layer", "palette")))).expect("the palette is not on screen");
    assert_below_field(&ui, pal, what);
    let screen = ui.h.ctx.content_rect();
    assert!(pal.bottom() <= screen.bottom() - DIALOG_MARGIN + 1.0, "{what}: the palette at {pal:?} runs into the window's bottom margin");
}

/// The "n tabs" menu of an overflowing tab strip, at `size`.
fn check_tab_list(size: egui::Vec2) {
    let load = |a: &mut App| {
        a.load_demo();
        for _ in 0..20 {
            let sel = a.core.tabs[0].sel.clone();
            a.core.test_mut().tabs.push(Tab::new(sel));
        }
    };
    let Some(mut ui) = demo_ui(load) else { return };
    ui.h.set_size(size);
    ui.h.run_steps(4);
    let n = ui.app().core.tabs.len();
    ui.click(&format!("{n} tabs"));
    ui.h.run_steps(4);
    let row = ui.h.query_all_by(|n| n.role() == egui::Role::ListBoxOption).map(|n| n.rect()).next().expect("the tab list shows no tab");
    let pop = ui.h.ctx.memory(|m| m.areas().visible_layer_ids()).into_iter().filter(|l| l.order == egui::Order::Foreground).filter_map(|l| ui.h.ctx.memory(|m| m.area_rect(l.id))).find(|r| r.contains(row.center())).expect("no popup around the tab list");
    assert_below_field(&ui, pop, &format!("the tab list at {size:?}"));
}

#[test]
fn the_palettes_list_starts_under_its_search_field() {
    for size in [egui::vec2(1400.0, 900.0), egui::vec2(800.0, 420.0)] {
        check_palette(egui::Key::K, size, &format!("Cmd+K at {size:?}"));
        check_palette(egui::Key::T, size, &format!("Cmd+T at {size:?}"));
    }
}

#[test]
fn the_tab_lists_rows_start_under_its_filter() {
    for size in [egui::vec2(1400.0, 900.0), egui::vec2(800.0, 420.0)] {
        check_tab_list(size);
    }
}

#[test]
fn the_columns_stepper_is_one_field_high_and_steps() {
    let load = |a: &mut App| {
        a.load_demo();
        a.modal = Some(Modal::Settings);
        a.core.test_mut().settings_cat = crate::app::settings::SettingsCat::Documents;
    };
    let Some(mut ui) = demo_ui(load) else { return };
    ui.show("Columns shown");
    let well = ui.h.query_all_by(|n| n.role() == egui::Role::SpinButton).map(|n| n.rect()).next().expect("no stepper in Settings > Documents");
    assert!((well.height() - BUTTON_H).abs() <= 1.0, "the stepper is {} high, not one field ({BUTTON_H})", well.height());
    for b in ["Decrease", "Increase"] {
        let r = ui.h.get_by_label(b).rect();
        assert!(well.contains_rect(r), "\"{b}\" at {r:?} is outside the stepper at {well:?}");
        assert!((r.center().y - well.center().y).abs() <= 0.5, "\"{b}\" is not centered in the stepper: {} against {}", r.center().y, well.center().y);
    }
    let n = ui.app().core.prefs.default_cols;
    ui.click("Increase");
    assert_eq!(ui.app().core.prefs.default_cols, n + 1);
    ui.click("Decrease");
    assert_eq!(ui.app().core.prefs.default_cols, n);
}

/// The identity card of the active connection ends above the tree filter, so its tag and host line are not drawn under it.
fn check_identity_card(load: fn(&mut App)) {
    let Some(ui) = demo_ui(load) else { return };
    let name = ui.app().core.active.and_then(|id| ui.app().conn(id)).map(|c| c.meta.name.clone()).expect("an active connection");
    let card = ui.h.get_by_label(Box::leak(format!("Connection {name}").into_boxed_str())).rect();
    let filter = ui.h.query_all_by(|n| n.role() == egui::Role::TextInput).map(|n| n.rect()).filter(|r| r.x_range().intersects(card.x_range()) && r.top() > card.top()).min_by(|a, b| a.top().total_cmp(&b.top())).expect("the tree filter");
    assert!(filter.top() >= card.bottom(), "the tree filter at {filter:?} is laid over the identity card at {card:?}");
}

#[test]
fn the_tree_filter_sits_under_the_identity_card() {
    check_identity_card(App::load_demo);
    check_identity_card(App::load_sql_demo);
}

/// A long string in the side panel leaves its keys where a short one puts them. A row wider than the panel used to grow
/// the panel toward the left, and the start of every key and the _id went behind the table.
#[test]
fn a_long_string_does_not_widen_the_side_panel() {
    fn rows(s: &str) -> Vec<db::Row> {
        vec![db::Row::from_doc(&doc! { "_id": 1, "assignable": true, "description": s }).unwrap()]
    }
    let Some(mut ui) = demo_ui(|a| {
        a.load_demo();
        a.core.test_mut().prefs.open_inline = false;
        let t = &mut a.core.test_mut().tabs[1];
        t.view = View::Documents;
        t.docs = rows("short");
        t.selected = Some((false, 0));
        a.core.test_mut().cur = 1;
    }) else { return };
    ui.show("assignable");
    ui.h.run_steps(10);
    let short = ui.h.get_by_label("assignable").rect().left();
    ui.h.state_mut().core.test_mut().tabs[1].docs = rows(&"y".repeat(400));
    ui.h.run_steps(10);
    let long = ui.h.get_by_label("assignable").rect().left();
    assert_eq!(long, short, "the side panel grew with a long value and moved its keys left");
}
