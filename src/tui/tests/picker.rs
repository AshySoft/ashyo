use super::*;

fn boxed() -> (App, Buffer) {
    let (mut app, _events) = start();
    app.ui.color_scheme = ColorScheme::AshyoDark;
    ctrl(&mut app, 's');
    let buffer = draw(&mut app, 120, 24);
    (app, buffer)
}

#[test]
fn a_box_is_80_columns_wide_three_quarters_tall_centered_on_it_filled_with_the_shadow() {
    let (app, buffer) = boxed();
    assert_eq!(app.box_areas().0, Rect::new(20, 3, 80, 18));
    let (shadow, dimmed) = (palette(ColorScheme::AshyoDark).shadow, Color::Rgb(5, 6, 7));
    let shaded = [(19, 3), (20, 3), (99, 3), (20, 20), (99, 20), (100, 3)].map(|at| buffer[at].bg);
    assert_eq!(
        shaded,
        [dimmed, shadow, shadow, shadow, shadow, dimmed],
        "the box's corners and the dimmed screen beside"
    );
}

#[test]
fn a_box_pads_its_text_inside_two_columns_of_its_shadow() {
    let (mut app, _) = boxed();
    let (_, title, window) = app.box_areas();
    assert_eq!((title.x, title.y, window.y), (22, 4, 6));
    let (full, shadow) = (draw(&mut app, 80, 30), palette(ColorScheme::AshyoDark).shadow);
    let edge = ([0, 1].map(|x| full[(x, 5)].bg), cells(&full, 5, 0, 3));
    assert_eq!(edge, ([shadow, shadow], "  S".to_owned()));
}

#[test]
fn a_boxs_title_is_its_name_in_bold() {
    let (_, buffer) = boxed();
    assert_eq!(cells(&buffer, 4, 20, 100), format!("  Settings{}", " ".repeat(70)));
    assert!(buffer[(22, 4)].modifier.contains(Modifier::BOLD));
}

#[test]
fn a_box_owns_every_key_and_a_click_outside_it_closes_it() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    alt(&mut app, 'c');
    type_text(&mut app, "q");
    let owned = !app.boxes.is_empty() && composer(&app).is_empty();
    click(&mut app, 1, 1);
    assert!(owned && app.boxes.is_empty());
}

#[test]
fn a_click_outside_a_box_closes_it_from_a_popup_inside_it() {
    let Pinned { mut app, .. } = pinned();
    on_tea_party(&mut app);
    press(&mut app, &[KeyCode::Tab]);
    click(&mut app, 1, 1);
    assert!(app.boxes.is_empty());
}

#[test]
fn a_click_outside_the_picker_with_no_chat_shown_leaves_it_up() {
    let (mut app, _events) = launch();
    click(&mut app, 1, 1);
    assert!(matches!(app.boxes[..], [Surface::Picker(_)]));
}

#[test]
fn a_wide_glyph_cut_by_a_boxs_edge_neither_covers_its_shadow_nor_leaves_a_bare_cell_past_it() {
    let (mut app, _events) = start();
    draw(&mut app, 198, 24);
    let (area, left) = (app.box_areas().0, app.transcript_left());
    let across = |edge: u16| format!("{}🙂", "x".repeat(usize::from(edge - 1 - left)));
    let (opening, closing) = (across(area.x), across(area.right()));
    chat_of(&mut app, &[Player("Hi."), Player(&opening), Player(&closing)]);
    let shown = draw(&mut app, 198, 24);
    let [first, last] = [&opening, &closing].map(|text| row_of(&shown, text));
    command(&mut app, "/chat");
    let buffer = draw(&mut app, 198, 24);
    assert_eq!((buffer[(area.x, first)].bg, buffer[(area.right(), last)].bg), (P.shadow, dim(P.base, P.base)));
}

#[test]
fn a_popup_is_shifted_capped_and_scrolled_to_fit_its_container() {
    let area = Rect::new(0, 0, 40, 10);
    let mut menu = Popup::menu(["Export…", "Rename", "Delete"].map(str::to_owned).to_vec());
    let drawn = |menu: &mut Popup| -> (Vec<String>, Option<u16>) {
        let room = Rect { height: 8, ..area };
        let mut buffer = Buffer::empty(room);
        menu.draw(&mut buffer, room, (2, 3), P.raised);
        (rows(&buffer)[4..8].to_vec(), (0..room.width).rev().find(|&x| buffer[(x, 4)].bg == P.raised))
    };
    assert_eq!(
        drawn(&mut menu),
        (["", "    »Export…", "     Rename", ""].map(str::to_owned).to_vec(), Some(14)),
        "capped in height to the room below, as wide as its widest item"
    );
    menu.handle_key(KeyEvent::from(KeyCode::Up));
    assert_eq!(drawn(&mut menu).0[1..3], ["     Rename", "    »Delete"], "scrolls to keep highlight in view");
    let detail = Some("Gone for good, every one of them.".to_owned());
    let mut question = Popup::confirm("Delete everything?", detail);
    let mut buffer = Buffer::empty(area);
    question.draw(&mut buffer, area, (36, 0), P.raised);
    assert_eq!(
        rows(&buffer)[2..7],
        [
            "                      Delete everythi…",
            "                      Gone for good,",
            "                      every one of th…",
            "                      »Keep",
            "                       Delete",
        ],
        "shifted left inside the container, its title and detail cut"
    );
    let painted = (fg_at(&buffer, 22, 3), buffer[(22, 2)].modifier, buffer[(20, 1)].bg, buffer[(39, 7)].bg);
    assert_eq!(painted, (P.muted, Modifier::BOLD, P.raised, P.raised));
    let mut buffer = Buffer::empty(Rect { height: 5, ..area });
    question.draw(&mut buffer, Rect { height: 5, ..area }, (36, 1), P.raised);
    assert_eq!(
        rows(&buffer)[1..],
        ["", "                      Delete everythi…", "                      »Keep", ""],
        "with no room on either side it covers the anchor row, the detail giving way first"
    );
}

#[test]
fn a_wide_glyph_cut_by_a_popups_edge_is_blanked_in_its_own_colors_outside_it() {
    let room = Rect::new(0, 0, 40, 4);
    let cut = |column| {
        let mut buffer = Buffer::empty(room);
        for y in 0..room.height {
            buffer.set_string(0, y, "🙂".repeat(20), Style::new().bg(P.base));
        }
        Popup::menu(vec!["Export…".to_owned()]).draw(&mut buffer, room, (column, 0), P.raised);
        buffer
    };
    let (right, left) = (cut(0), cut(1));
    let edges = [(&right, 13), (&left, 0)].map(|(buffer, x)| (buffer[(x, 1)].symbol().to_owned(), buffer[(x, 1)].bg));
    assert_eq!(edges, [(" ".to_owned(), P.base), (" ".to_owned(), P.base)], "past the right edge, before the left");
}

fn loading_model_dialog() -> (App, Gate) {
    let (mut app, _events) = start();
    let held = Gate::default();
    app.list_models = held_listing(&held);
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    alt(&mut app, 'm');
    (app, held)
}

#[test]
fn the_models_box_shows_a_loading_line_while_its_listing_runs() {
    let (mut app, held) = loading_model_dialog();
    let (title, rows) = box_at(&mut app, 80, 24);
    assert_eq!((title.as_str(), rows[0].as_str()), ("Models", " Loading models…"));
    held.open();
}

#[test]
fn the_models_replace_the_loading_line_narrowed_by_what_was_typed_on_the_current_one() {
    let (mut app, held) = loading_model_dialog();
    type_text(&mut app, "model");
    held.open();
    assert_eq!(
        dialog_rows(&mut app),
        [
            "🔍 model",
            " Model One                                                   262144 context",
            "»Model Three •                                                 8192 context"
        ]
    );
}

#[test]
fn a_settings_failure_is_reported_again_after_a_key_only_when_the_list_covered_it_in_every_frame() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    for (mode, typed, again) in [(0o644, "/ren", false), (0o640, "/", true)] {
        replace(&mut app, typed);
        auth_at_mode(mode);
        app.refresh();
        draw(&mut app, 80, 24);
        press(&mut app, &[KeyCode::Down]);
        app.refresh();
        assert_eq!(app.notice.is_some(), again, "shown over a one-row list, or only ever under a long one");
    }
}

fn loading_settings_lists() -> (App, Gate, Gate) {
    let (mut app, _events) = start();
    let models = Gate::default();
    app.list_models = held_listing(&models);
    let providers = Gate::default();
    let held = providers.clone();
    app.list_model_providers = Arc::new(move |_, _| {
        held.wait();
        Ok(listed_providers())
    });
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    open_settings(&mut app, Category::Connection);
    (app, models, providers)
}

#[test]
fn a_settings_model_list_loads_and_narrows_by_what_was_typed() {
    let (mut app, models, _providers) = loading_settings_lists();
    open_row(&mut app, "Model");
    assert_shows(&mut app, "Loading models…");
    type_text(&mut app, "three");
    models.open();
    assert_eq!(list_labels(&mut app), ["Model Three •"]);
}

#[test]
fn a_settings_providers_list_loads_saying_nothing_is_missing_meanwhile() {
    let (mut app, models, providers) = loading_settings_lists();
    models.open();
    open_row(&mut app, "Model providers");
    assert_shows(&mut app, "Loading…");
    assert_hides(&mut app, NOTHING_TO_ADD);
    providers.open();
    assert_eq!(list_labels(&mut app), ["AtlasCloud · atlas-cloud", "Chutes · chutes", "nameless"]);
}

#[test]
fn a_connection_shows_connecting_takes_keys_meanwhile_and_lands_connected() {
    let (mut app, _events) = start();
    routes().route(KOBOLDCPP, koboldcpp_backend);
    new_chat(&mut app);
    connect(&mut app);
    open_settings(&mut app, Category::Connection);
    open_row(&mut app, "Connection");
    let connecting = (value_of(&mut app, "Connection", 0).0, color_of(&mut app, "Connection"));
    assert_eq!(connecting, ("Connecting".to_owned(), Some(P.warning)));
    press(&mut app, &[KeyCode::Up]);
    assert_ne!(board(&mut app).current().unwrap().label, "Connection", "keys are taken meanwhile");
    settle(&mut app);
    assert_eq!(value_of(&mut app, "Connection", 0).0, "Connected");
}

fn inspecting() -> (App, mpsc::Sender<StreamEvent>, String) {
    let (mut app, events) = start();
    routes().route(KOBOLDCPP, koboldcpp_backend);
    let id = new_chat(&mut app);
    connect(&mut app);
    let sized = settings_patch!(connection_overrides: Map::from_iter([("context_size".to_owned(), json!(8192))]));
    app.runtime.update_chat_settings(&id, &sized).unwrap();
    command(&mut app, "/inspect");
    submit(&mut app, "Hi");
    (app, events, id)
}

#[test]
fn a_loading_inspector_has_a_loading_row_and_enter_sends_nothing() {
    let (mut app, _events, _) = inspecting();
    let buffer = draw(&mut app, 120, 40);
    let (_, title, window) = app.box_areas();
    let drawn = (
        cells(&buffer, title.y, title.x, title.right()).trim_end().to_owned(),
        cells(&buffer, window.y, window.x, window.right()).trim_end().to_owned(),
    );
    assert_eq!(drawn, ("Prompt inspector".to_owned(), "Loading…".to_owned()));
    press(&mut app, &[KeyCode::Enter]);
    assert!(app.live().is_none());
}

#[test]
fn a_delete_lands_in_its_chat_once_parked() {
    let (mut app, _events) = start();
    let id = chat_with_turns(&mut app, 3);
    app.perform(Action::DeleteTurns(vec![turn_id(&app, "message 1")]));
    new_chat(&mut app);
    settle(&mut app);
    let Session { chat: parked, .. } = app.parked.iter().find(|session| session.chat.id == id).unwrap();
    let said: Vec<&str> = (parked.turns.iter()).map(|turn| turn.active().content.as_str()).collect();
    assert_eq!((said, parked.pending.is_none()), (vec!["message 0", "message 2"], true));
}

fn opening_tea() -> (App, String, Gate) {
    let (mut app, _events) = start();
    let gate = Gate::default();
    let held = gate.clone();
    routes().route(KOBOLDCPP, move |path, body| {
        if path.ends_with("context_length") {
            held.wait();
        }
        koboldcpp_backend(path, body)
    });
    let id = begun(&mut app);
    connect(&mut app);
    command(&mut app, "/rename Tea");
    command(&mut app, "/close");
    app.wait(Until::Idle);
    press(&mut app, &[KeyCode::Enter]);
    (app, id, gate)
}

fn context_size(app: &App, id: &str) -> Option<i64> {
    let config = app.runtime.config();
    app.runtime.with_chat(id, |chat| context::effective_context_size(chat, &config).unwrap()).unwrap()
}

#[test]
fn an_opened_chat_takes_keys_while_it_connects() {
    let (mut app, id, gate) = opening_tea();
    app.runtime.flush();
    app.wait(Until::Loaded(&id));
    type_text(&mut app, "!");
    assert!(shown_chat(&app).id == id && context_size(&app, &id).is_none() && composer(&app) == "!");
    gate.open();
}

#[test]
fn an_opened_chats_connection_lands_once_it_answers() {
    let (mut app, id, gate) = opening_tea();
    app.runtime.flush();
    app.wait(Until::Loaded(&id));
    gate.open();
    wait_until(&mut app, |app| context_size(app, &id) == Some(13312));
}

fn showing() -> (App, String) {
    let (mut app, _events) = start();
    let id = saved_chat(&app, "Tea");
    open_chat(&mut app, &id);
    (app, id)
}

#[test]
fn the_chat_shown_or_a_parked_one_opens_at_once() {
    let (mut app, id) = showing();
    app.perform(Action::OpenChat(id.clone()));
    assert!(app.opening.is_empty() && shown_chat(&app).id == id, "the chat shown");
    let garden = saved_chat(&app, "Garden");
    open_chat(&mut app, &garden);
    app.perform(Action::OpenChat(id.clone()));
    assert!(app.opening.is_empty() && shown_chat(&app).id == id, "a parked chat");
}

#[test]
fn a_failed_pick_is_reported_in_the_pickers_footer_and_the_chat_shown_before_returns_under_it() {
    let (mut app, id) = showing();
    alt(&mut app, 'c');
    open_chat(&mut app, "missing");
    let reported = footer_rows(&mut app).iter().any(|row| row.contains("Chat not found."));
    assert!(reported && shown_chat(&app).id == id && matches!(app.boxes[..], [Surface::Picker(_)]));
}

#[test]
fn a_chat_picked_again_while_it_opens_loads_once_as_the_newest_pick() {
    let (mut app, _) = showing();
    let (twice, garden) = (saved_chat(&app, "Twice"), saved_chat(&app, "Garden"));
    for id in [&twice, &garden, &twice] {
        app.perform(Action::OpenChat(id.clone()));
    }
    assert_eq!(app.opening.iter().filter(|(id, _)| *id == twice).count(), 1);
    assert_shows(&mut app, "Opening Twice…");
    opened(&mut app);
    assert_eq!((shown_chat(&app).id.as_str(), open_chats_named(&app, &twice)), (twice.as_str(), 1));
}

fn forking(text: &str) -> (App, String) {
    let (mut app, _events) = start();
    let id = chat_with_turns(&mut app, 3);
    command(&mut app, "/rename Tavern");
    command(&mut app, text);
    (app, id)
}

#[test]
fn fork_keeps_the_chat_shown_above_a_muted_opening_line_until_its_copy_opens() {
    let (mut app, id) = forking("/fork");
    let buffer = draw(&mut app, 80, 24);
    let y = app.layout.refusal_top();
    assert_eq!((row(&buffer, y), fg_at(&buffer, 3, y)), ("   Opening Tavern (fork)…".to_owned(), P.muted));
    assert_eq!(shown_chat(&app).id, id);
}

#[test]
fn fork_shows_its_copy_once_it_opens_and_parks_the_chat() {
    let (mut app, id) = forking("/fork");
    opened(&mut app);
    let parked: Vec<&str> = app.parked.iter().map(|session| session.chat.id.as_str()).collect();
    assert_eq!((shown_chat(&app).id != id, parked), (true, vec![id.as_str()]));
}

#[test]
fn fork_with_a_number_copies_the_chat_through_that_message() {
    let (mut app, _) = forking("/fork 2");
    opened(&mut app);
    assert_eq!(transcript(&app), ["message 0", "message 1"]);
}

#[test]
fn fork_is_refused_in_a_new_chat_with_no_message() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    command(&mut app, "/fork");
    assert_eq!((refused(&mut app).as_deref(), app.opening.len()), (Some("The chat has no messages to fork."), 0));
}

fn fork_pending() -> (App, String) {
    let (mut app, _events) = start();
    let id = app.runtime.create_chat();
    add_model_turn(&app, &id, "Tea?", "");
    open_chat(&mut app, &id);
    app.opening.push(("fork".to_owned(), "Tea (fork)".to_owned()));
    app.forking = Some("fork".to_owned());
    (app, id)
}

#[test]
fn while_a_fork_opens_enter_is_refused_keeping_the_text() {
    let (mut app, _) = fork_pending();
    for text in ["hello", "/inspect"] {
        command(&mut app, text);
        assert_eq!((failure(&mut app).as_deref(), composer(&app)), (Some(FORKING), text), "{text}");
    }
}

#[test]
fn while_a_fork_opens_a_new_chat_and_the_chats_boxes_are_refused() {
    let (mut app, id) = fork_pending();
    for (modifiers, key) in
        [(KeyModifiers::ALT, 'n'), (KeyModifiers::ALT, 'w'), (KeyModifiers::ALT, 'm'), (KeyModifiers::CONTROL, 's')]
    {
        chord(&mut app, KeyCode::Char(key), modifiers);
        let refused = failure(&mut app).as_deref() == Some(FORKING);
        assert!(refused && app.boxes.is_empty() && shown_chat(&app).id == id, "{modifiers:?}+{key}");
    }
}

#[test]
fn while_a_fork_opens_a_messages_buttons_and_a_swipe_are_refused() {
    let (mut app, _) = fork_pending();
    for glyph in [Some(Glyph::Edit), Some(Glyph::Delete), Some(Glyph::Hide), None] {
        match glyph {
            Some(glyph) => button(&mut app, glyph, 0),
            None => press(&mut app, &[KeyCode::Right]),
        }
        let untouched = app.confirmation().is_none() && shown_chat(&app).edit.is_none();
        assert!(failure(&mut app).as_deref() == Some(FORKING) && untouched, "{glyph:?}");
    }
}

#[test]
fn while_a_fork_opens_a_delete_of_the_forked_chat_is_refused_but_not_of_another() {
    let (mut app, id) = fork_pending();
    let other = saved_chat(&app, "Garden");
    app.perform(Action::DeleteChat(id));
    let refused = failure(&mut app).as_deref() == Some(FORKING);
    app.perform(Action::DeleteChat(other.clone()));
    let gone = app.runtime.list_chats().iter().all(|entry| entry.meta.id != other);
    assert!(refused && failure(&mut app).is_none() && gone);
}

#[test]
fn while_a_fork_opens_a_pick_is_refused_in_the_pickers_footer_but_the_shown_chat_picks() {
    let (mut app, id) = fork_pending();
    saved_chat(&app, "Garden");
    alt(&mut app, 'c');
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    let refused = footer_rows(&mut app).iter().any(|row| row.contains(FORKING));
    assert!(refused && app.opening.len() == 1 && shown_chat(&app).id == id);
    press(&mut app, &[KeyCode::Up, KeyCode::Enter]);
    assert!(app.boxes.is_empty() && shown_chat(&app).id == id);
}

#[test]
fn while_a_fork_opens_a_library_presets_model_row_still_lists_its_models() {
    let (mut app, _) = fork_pending();
    alt(&mut app, 'l');
    app.perform(Action::PickModel(Target::Item(Kind::Connection, "Router".to_owned(), "model".to_owned())));
    assert!(app.notice.is_none() && !app.pending.is_empty());
}

fn failing_fork() -> (App, String) {
    let (mut app, _events) = start();
    let id = chat_with_turns(&mut app, 1);
    command(&mut app, "/rename Tavern");
    scratch::saved(&app.runtime, &id);
    memory().fail(Name::Chats, Some("the chats folder is gone"));
    app.perform(Action::ForkChat(None));
    (app, id)
}

#[test]
fn a_fork_that_cannot_be_saved_is_reported_once_by_name_and_its_chat_stays_shown() {
    let (mut app, id) = failing_fork();
    opened(&mut app);
    let failed = failure(&mut app).unwrap_or_default();
    let shown = shown_chat(&app).id == id && app.forking.is_none();
    assert!(failed.starts_with("Could not save Tavern (fork): ") && shown, "{failed}");
    assert_eq!(app.shutdown(), Ok(()), "not again on exit");
}

#[test]
fn a_fork_that_failed_before_a_quit_could_show_it_is_reported_on_exit() {
    let (mut app, _) = failing_fork();
    app.runtime.wait_idle();
    command(&mut app, "/quit");
    let message = app.shutdown().unwrap_err();
    assert!(message.starts_with("Could not save Tavern (fork): "), "{message}");
}

#[test]
fn fork_refuses_a_number_past_the_last_message_or_any_other_argument_with_its_usage() {
    let (mut app, _events) = start();
    chat_with_turns(&mut app, 3);
    for text in ["/fork 4", "/fork 0", "/fork 1-2", "/fork x"] {
        command(&mut app, text);
        assert_eq!(refused(&mut app).as_deref(), Some("usage: /fork [<n>]"), "{text}");
    }
}

#[test]
fn a_delete_forgets_a_chat_opening_and_its_load_lands_nowhere_silently() {
    let (mut app, id) = showing();
    let doomed = saved_chat(&app, "Doomed");
    app.perform(Action::OpenChat(doomed.clone()));
    app.perform(Action::DeleteChat(doomed.clone()));
    assert!(app.opening.is_empty() && shown_chat(&app).id == id);
    quiet(&mut app);
    assert_eq!((open_chats_named(&app, &doomed), take_report(&mut app)), (0, None));
}

#[test]
fn a_quit_never_waits_for_a_load() {
    let (mut app, _) = showing();
    let pending = saved_chat(&app, "Pending");
    app.perform(Action::OpenChat(pending));
    quit(&mut app);
    assert!(!app.opening.is_empty());
}

#[test]
fn a_failed_pick_with_no_chat_shown_is_reported_in_the_pickers_footer() {
    let (mut app, _events) = start();
    open_chat(&mut app, "missing");
    let reported = footer_rows(&mut app).iter().any(|row| row.contains("Chat not found."));
    assert!(reported && app.chat().is_none() && matches!(app.boxes[..], [Surface::Picker(_)]));
}

#[test]
fn esc_with_no_chat_shown_leaves_the_picker_up() {
    let (mut app, _events) = start();
    press(&mut app, &[KeyCode::Esc]);
    assert!(matches!(app.boxes[..], [Surface::Picker(_)]));
}

#[test]
fn a_chat_that_fails_to_show_once_loaded_closes_so_a_rescan_reads_it_again() {
    let (mut app, _) = showing();
    on_openrouter_defaults(&app);
    let id = saved_chat(&app, "Garden");
    auth_at_mode(0o644);
    open_chat(&mut app, &id);
    sql(&memory(), &scratch::saved(&app.runtime, &id), "UPDATE chat SET name = 'Renamed'", []);
    command(&mut app, "/chat");
    quiet(&mut app);
    assert_eq!(picker_rows(&mut app).pop().as_deref(), Some("Renamed"));
}

fn arrive(app: &mut App, id: &str) {
    app.runtime.open_chat(id).unwrap();
    let view = Box::new(app.runtime.chat_view(id).unwrap());
    app.handle_event(StreamEvent::Opened { chat_id: id.to_owned(), view });
    wait_until(app, |app| app.quit || app.opening.iter().all(|(opening, _)| opening != id));
}

fn pick(app: &mut App, ids: &[&String]) {
    app.opening = ids.iter().map(|id| ((*id).clone(), String::new())).collect();
}

#[test]
fn opens_land_with_the_newest_pick_shown_whatever_order_they_arrive_in() {
    for newest_first in [true, false] {
        let (mut app, _events) = start();
        let (older, newer) = (saved_chat(&app, "Older"), saved_chat(&app, "Newer"));
        pick(&mut app, &[&older, &newer]);
        let order = if newest_first { [&newer, &older] } else { [&older, &newer] };
        for id in order {
            arrive(&mut app, id);
        }
        let parked: Vec<&String> = app.parked.iter().map(|session| &session.chat.id).collect();
        assert_eq!((&shown_chat(&app).id, parked), (&newer, vec![&older]), "newest first: {newest_first}");
    }
}

#[test]
fn the_load_of_a_chat_opened_elsewhere_is_dropped() {
    let (mut app, _events) = start();
    let shown = new_chat(&mut app);
    pick(&mut app, &[&shown]);
    arrive(&mut app, &shown);
    assert!(open_chats_named(&app, &shown) == 1 && app.opening.is_empty());
}

#[test]
fn a_close_leaves_an_open_to_land() {
    let (mut app, _events) = start();
    let shown = new_chat(&mut app);
    let late = saved_chat(&app, "Late");
    pick(&mut app, &[&late]);
    command(&mut app, "/close");
    arrive(&mut app, &late);
    assert!(shown_chat(&app).id == late && open_chats_named(&app, &shown) == 0);
}

#[test]
fn a_new_chat_while_a_pick_loads_shows_at_once_and_the_pick_lands_in_the_background() {
    let (mut app, _events) = start();
    let late = saved_chat(&app, "Late");
    pick(&mut app, &[&late]);
    alt(&mut app, 'n');
    let made = shown_chat(&app).id.clone();
    arrive(&mut app, &late);
    let parked = app.parked.iter().any(|session| session.chat.id == late);
    assert!(shown_chat(&app).id == made && parked && app.boxes.is_empty());
}

#[test]
fn after_a_quit_no_open_lands() {
    let (mut app, _events) = start();
    let later = saved_chat(&app, "Later");
    pick(&mut app, &[&later]);
    quit(&mut app);
    arrive(&mut app, &later);
    assert!(app.chat().is_none() && app.parked.is_empty());
}

#[test]
fn a_listing_workers_panic_is_a_failed_listing() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    app.list_models = Arc::new(|_, _| panic!("a listing panicked on purpose"));
    alt(&mut app, 'm');
    assert_eq!(failure(&mut app).as_deref(), Some("The model listing panicked."));
    assert!(app.boxes.is_empty(), "the failure closes the dialog");
}

#[test]
fn a_refresh_for_a_closed_chat_applies_nothing() {
    let (mut app, events) = start();
    let id = new_chat(&mut app);
    command(&mut app, "/close");
    events.send(StreamEvent::Refreshed { chat_id: id.clone() }).unwrap();
    events.send(StreamEvent::RefreshFailed { chat_id: id, error: Error::ChatNotLoaded }).unwrap();
    app.drain_events();
    assert_eq!(take_report(&mut app), None);
}

#[test]
fn esc_closes_a_loading_inspector_keeping_the_text_and_its_answer_is_dropped() {
    let (mut app, events, _) = inspecting();
    let Some(Surface::Inspector(inspector)) = app.boxes.last() else { panic!("the inspector opens at once") };
    let request = inspector.loading.expect("loading");
    press(&mut app, &[KeyCode::Esc]);
    assert!(app.boxes.is_empty() && composer(&app) == "Hi");
    let answer = Answer::Inspection(Box::new(Preview { prompt: synthetic_prompt(), draft: None }));
    events.send(StreamEvent::Answered { request, answer }).unwrap();
    app.drain_events();
    assert!(app.boxes.is_empty());
}

#[test]
fn a_failed_inspection_closes_the_inspector_and_is_reported() {
    let (mut app, _events, id) = inspecting();
    press(&mut app, &[KeyCode::Esc]);
    settle(&mut app);
    routes().route(KOBOLDCPP, |path, body| {
        if path.ends_with("tokencount") { (200, r#"{"value":5000}"#.to_owned()) } else { koboldcpp_backend(path, body) }
    });
    let tiny = settings_patch!(connection_overrides: Map::from_iter([("context_size".to_owned(), json!(64))]));
    app.runtime.update_chat_settings(&id, &tiny).unwrap();
    press(&mut app, &[KeyCode::Enter]);
    assert!(matches!(app.boxes.last(), Some(Surface::Inspector(_))));
    let reported = failure(&mut app);
    assert!(app.boxes.is_empty() && reported.is_some());
}

#[test]
fn a_box_popup_opens_under_its_row_in_the_raised_color() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    open_settings(&mut app, Category::Prompt);
    select_row(&mut app, "Preset", 0);
    press(&mut app, &[KeyCode::Tab]);
    let buffer = draw(&mut app, 80, 30);
    let window = app.box_areas().2;
    let marker = (window.y..window.bottom())
        .flat_map(|y| (window.x..window.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| buffer[(x, y)].bg == P.accent)
        .min_by_key(|&(x, _)| x);
    let (x, y) = marker.expect("the highlighted row's fill");
    assert!(row(&buffer, y).contains("Preset"), "{}", rows(&buffer).join("\n"));
    let raised = [x + PAD - 1, x + PAD].map(|x| buffer[(x, y + 1)].bg == P.raised);
    assert_eq!(raised, [false, true], "under its text start:\n{}", rows(&buffer).join("\n"));
}

#[test]
fn the_picker_is_up_at_start_over_a_screen_of_only_messages() {
    let (mut app, _events) = launch();
    assert!(matches!(app.boxes[..], [Surface::Picker(_)]));
    let buffer = draw(&mut app, 80, 24);
    assert!(row(&buffer, 22).is_empty() && row(&buffer, 0).is_empty());
    let first = picker_box(&mut app).1[0].clone();
    assert_eq!((left_pane(&first), right_pane(&first)), (" (no chats)", Some("")));
}

#[test]
fn an_empty_picker_has_no_actions() {
    let (mut app, _events) = launch();
    press(&mut app, &[KeyCode::Tab]);
    assert!(popup(&app).is_none());
}

#[test]
fn alt_n_in_the_picker_starts_a_new_chat_and_closes_the_picker() {
    let (mut app, _events) = launch();
    alt(&mut app, 'n');
    assert!(app.chat().is_some() && app.boxes.is_empty());
}

#[test]
fn a_new_chat_is_listed_once_it_holds_a_message() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    alt(&mut app, 'c');
    let unlisted = picker_rows(&mut app).is_empty();
    press(&mut app, &[KeyCode::Esc]);
    command(&mut app, "/send Hello.");
    alt(&mut app, 'c');
    assert!(unlisted && picker_rows(&mut app).len() == 1);
}

fn listed() -> (App, String) {
    let (mut app, _events) = start();
    for name in ["Tea party", "Picnic", "Garden tea"] {
        saved_chat(&app, name);
    }
    let id = app.runtime.create_chat();
    add_player_turn(&app, &id, "Shall we  have\ntea?");
    app.runtime.rename_chat(&id, "Tea party").unwrap();
    app.runtime.close_chat(&id).unwrap();
    app.runtime.flush();
    relisted(&mut app);
    (app, id)
}

#[test]
fn the_picker_lists_the_chats_newest_modified_first() {
    let (mut app, _) = listed();
    assert_eq!(picker_rows(&mut app), ["Tea party", "Garden tea", "Picnic", "Tea party"]);
    let (title, rows) = picker_box(&mut app);
    let rows: Vec<&str> = rows[..3].iter().map(|row| left_pane(row)).collect();
    assert_eq!((title.as_str(), rows), ("Chats — Modified ↓", vec!["»Tea party", " Garden tea", " Picnic"]));
}

#[test]
fn enter_opens_the_highlighted_chat_leaving_the_picker_up_until_it_shows() {
    let (mut app, _) = listed();
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    assert!(app.boxes.len() == 1 && app.chat().is_none(), "the chat still opening");
    opened(&mut app);
    assert!(shown_chat(&app).name == "Garden tea" && app.boxes.is_empty());
}

struct Pinned {
    app: App,
    id: String,
    unnamed: String,
}

fn pinned() -> Pinned {
    let (mut app, id) = listed();
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    opened(&mut app);
    begun(&mut app);
    let unnamed = shown_chat(&app).name.clone();
    command(&mut app, "/chat");
    Pinned { app, id, unnamed }
}

#[test]
fn the_open_chats_are_pinned_above_a_rule_the_last_shown_first() {
    let Pinned { mut app, unnamed, .. } = pinned();
    assert_eq!(picker_rows(&mut app)[..3], [unnamed.as_str(), "Garden tea", "─"]);
    assert_eq!(left_pane(&picker_box(&mut app).1[2]), format!(" {}", "─".repeat(22)));
}

#[test]
fn the_pickers_rule_is_stepped_over() {
    let Pinned { mut app, .. } = pinned();
    press(&mut app, &[KeyCode::Down, KeyCode::Down]);
    assert_eq!(picker(&mut app).cursor, 3);
    press(&mut app, &[KeyCode::Up]);
    assert_eq!(picker(&mut app).cursor, 1);
}

#[test]
fn a_click_on_a_chat_highlights_it_but_not_on_the_rule_or_under_a_popup() {
    let Pinned { mut app, .. } = pinned();
    let at = picker_box(&mut app).1.iter().position(|row| left_pane(row) == " Tea party").unwrap() as u16;
    let y = app.box_content().y + at;
    let x = app.box_content().x + 2;
    press(&mut app, &[KeyCode::Down, KeyCode::Tab]);
    click(&mut app, x, y);
    assert_eq!(picker(&mut app).cursor, 1, "the actions menu takes no click");
    press(&mut app, &[KeyCode::Esc]);
    click(&mut app, x, y);
    click(&mut app, x, y - 1);
    assert_eq!(picker(&mut app).cursor, 3, "the rule takes no click");
}

#[test]
fn esc_closes_the_picker() {
    let Pinned { mut app, .. } = pinned();
    press(&mut app, &[KeyCode::Esc]);
    assert!(app.boxes.is_empty());
}

#[test]
fn ctrl_s_opens_settings_and_alt_l_the_library() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    ctrl(&mut app, 's');
    assert!(box_title(&mut app).starts_with("Settings"));
    press(&mut app, &[KeyCode::Esc]);
    alt(&mut app, 'l');
    assert_eq!(box_title(&mut app), "Library");
}

#[test]
fn ctrl_l_opens_the_log_viewer_from_the_composer_and_an_edit() {
    let (mut app, _events) = start();
    chat_of(&mut app, &[Player("Hi.")]);
    ctrl(&mut app, 'l');
    assert_eq!(box_title(&mut app), "Log viewer");
    press(&mut app, &[KeyCode::Esc]);
    button(&mut app, Glyph::Edit, 0);
    ctrl(&mut app, 'l');
    assert_eq!(box_title(&mut app), "Log viewer", "from an edit");
}

#[test]
fn ctrl_s_alt_l_and_ctrl_l_in_the_picker_open_over_it_and_esc_comes_back_to_it() {
    let (mut app, _events) = launch();
    let keys = [
        (KeyModifiers::CONTROL, 's', "Settings"),
        (KeyModifiers::ALT, 'l', "Library"),
        (KeyModifiers::CONTROL, 'l', "Log viewer"),
    ];
    for (modifiers, key, title) in keys {
        chord(&mut app, KeyCode::Char(key), modifiers);
        assert!(box_title(&mut app).starts_with(title) && app.boxes.len() == 2, "{modifiers:?}+{key}");
        press(&mut app, &[KeyCode::Esc]);
        assert!(matches!(app.boxes[..], [Surface::Picker(_)]), "esc after {modifiers:?}+{key}");
    }
}

#[test]
fn a_chat_never_saved_has_no_actions() {
    let Pinned { mut app, .. } = pinned();
    press(&mut app, &[KeyCode::Tab]);
    assert!(popup(&app).is_none());
}

fn on_tea_party(app: &mut App) {
    press(app, &[KeyCode::Down, KeyCode::Down]);
}

#[test]
fn tab_opens_a_menu_of_the_chats_actions_that_owns_the_keys() {
    let Pinned { mut app, id, .. } = pinned();
    for n in 0..9 {
        saved_chat(&app, &format!("Chat {n}"));
    }
    relisted(&mut app);
    while picker(&mut app).chosen().unwrap().id != id {
        press(&mut app, &[KeyCode::Down]);
    }
    press(&mut app, &[KeyCode::Tab]);
    let acts = ["Rename", EXPORT, "Delete"].map(str::to_owned).to_vec();
    assert_eq!(asked(&app), (None, None, acts));
    draw(&mut app, 80, 24);
    assert!(picker(&mut app).rows().len() > usize::from(app.box_content().height), "the list overflows");
    let ((cursor, offset), window) = ((picker(&mut app).cursor, picker(&mut app).offset), app.box_content());
    press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Down, KeyCode::Down]);
    mouse(&mut app, MouseEventKind::ScrollDown, window.x, window.y);
    let unmoved = (picker(&mut app).cursor, picker(&mut app).offset);
    assert_eq!(unmoved, (cursor, offset), "the arrows and the wheel do nothing");
}

#[test]
fn the_details_beside_the_list_follow_its_highlight() {
    let Pinned { mut app, .. } = pinned();
    on_tea_party(&mut app);
    let tea = drawn_rows(&mut app)[8..10].to_vec();
    press(&mut app, &[KeyCode::Down]);
    assert_eq!(
        (tea, drawn_rows(&mut app)[9].as_str()),
        (vec![String::new(), "Shall we have tea?".to_owned()], "Hello.")
    );
}

#[test]
fn the_details_wrap_the_last_message_to_the_panes_width() {
    let (mut app, _events) = start();
    let id = app.runtime.create_chat();
    add_player_turn(&app, &id, "Will you have some tea with us before the hatter starts another song?");
    app.runtime.close_chat(&id).unwrap();
    app.runtime.flush();
    relisted(&mut app);
    let rows = drawn_rows(&mut app);
    assert_eq!(rows[9..12], ["Will you have some tea with us before the hatter", "starts another song?", ""]);
}

#[test]
fn a_chat_never_saved_shows_no_details() {
    let Pinned { mut app, .. } = pinned();
    assert!(drawn_rows(&mut app).iter().all(String::is_empty));
}

#[test]
fn a_details_value_too_long_for_its_row_ends_at_the_panes_edge() {
    let (mut app, _events) = start();
    app.runtime.update_defaults(&settings_patch!(player: Some(MEASURED.to_owned()))).unwrap();
    saved_chat(&app, "Tea party");
    relisted(&mut app);
    assert_eq!(drawn_rows(&mut app)[0], "Player:   Reading prose centers at its measure …");
}

#[test]
fn a_click_on_the_details_leaves_the_highlight_and_a_wheel_turn_there_scrolls_the_list() {
    let (mut app, _events) = start();
    for n in 0..15 {
        saved_chat(&app, &format!("Chat {n}"));
    }
    relisted(&mut app);
    let window = (draw(&mut app, 80, 24), app.box_content()).1;
    click(&mut app, window.right() - 3, window.y + 1);
    let clicked = picker(&mut app).cursor;
    mouse(&mut app, MouseEventKind::ScrollDown, window.right() - 3, window.y + 1);
    assert_eq!((clicked, picker(&mut app).offset > 0), (0, true));
}

#[test]
fn a_chats_delete_asks_and_keep_keeps_it() {
    let Pinned { mut app, .. } = pinned();
    on_tea_party(&mut app);
    run_act(&mut app, "Delete");
    asks_delete(&mut app, "Delete Tea party?", None);
    backs_to_menu(&mut app, "Delete");
    press(&mut app, &[KeyCode::Enter]);
    assert!(picker(&mut app).mode == Mode::Rows && picker_rows(&mut app).len() == 6);
}

#[test]
fn a_chats_menu_opens_on_the_raised_color_and_esc_closes_it() {
    let Pinned { mut app, .. } = pinned();
    on_tea_party(&mut app);
    press(&mut app, &[KeyCode::Tab]);
    assert!(draw(&mut app, 120, 30).content.iter().any(|cell| cell.bg == P.raised), "on the raised color");
    press(&mut app, &[KeyCode::Esc]);
    assert_eq!(picker(&mut app).mode, Mode::Rows);
}

#[test]
fn a_chats_delete_deletes_it() {
    let Pinned { mut app, .. } = pinned();
    on_tea_party(&mut app);
    run_act(&mut app, "Delete");
    press(&mut app, &[KeyCode::Tab, KeyCode::Enter]);
    assert!(picker(&mut app).mode == Mode::Rows && picker_rows(&mut app).len() == 5);
}

fn doomed() -> (App, String, String) {
    let (mut app, _events) = start();
    let shown = begun(&mut app);
    let doomed = saved_chat(&app, "Doomed");
    open_chat(&mut app, &doomed);
    add_player_turn(&app, &doomed, "Not saved yet");
    alt(&mut app, 'c');
    (app, shown, doomed)
}

#[test]
fn an_open_chats_details_are_its_own_ahead_of_its_last_save() {
    let (mut app, ..) = doomed();
    assert!(drawn_rows(&mut app).contains(&"Turns:    2".to_owned()));
}

#[test]
fn deleting_the_shown_chat_shows_the_one_shown_before_it_and_keeps_the_picker_up() {
    let (mut app, shown, doomed) = doomed();
    run_act(&mut app, "Delete");
    press(&mut app, &[KeyCode::Tab, KeyCode::Enter]);
    assert_eq!(shown_chat(&app).id, shown);
    assert!(matches!(app.boxes.last(), Some(Surface::Picker(_))));
    assert!(app.parked.iter().all(|session| session.chat.id != doomed));
}

#[test]
fn alt_w_closes_the_shown_chat() {
    let (mut app, _events) = start();
    let first = begun(&mut app);
    new_chat(&mut app);
    alt(&mut app, 'w');
    assert!(shown_chat(&app).id == first && app.parked.is_empty());
}

#[test]
fn the_last_close_opens_the_picker() {
    let (mut app, _events) = start();
    begun(&mut app);
    new_chat(&mut app);
    while app.chat().is_some() {
        command(&mut app, "/close");
    }
    assert!(matches!(app.boxes[..], [Surface::Picker(_)]));
}

fn still_saving() -> (App, String) {
    let (mut app, _events) = start();
    saved_chat(&app, "Spare");
    let held = saved_chat(&app, "Held");
    open_chat(&mut app, &held);
    add_player_turn(&app, &held, "Again.");
    begun(&mut app);
    alt(&mut app, 'c');
    app.runtime.wait_idle();
    advance(4 * 3_600_000);
    app.tick();
    (app, held)
}

#[test]
fn a_chat_still_saving_is_noted_on_its_row() {
    let (mut app, _) = still_saving();
    let buffer = draw(&mut app, 120, 30);
    let window = app.box_content();
    let y = row_of(&buffer, "Held");
    assert_eq!(cells(&buffer, y, window.x, window.x + 24), format!(" Held{}Saving… ", " ".repeat(11)));
    assert_eq!(fg_at(&buffer, window.x + 22, y), P.muted, "off the highlight");
}

#[test]
fn a_delete_of_a_chat_still_saving_is_refused_and_its_row_stays() {
    let (mut app, _) = still_saving();
    press(&mut app, &[KeyCode::Down]);
    run_act(&mut app, "Delete");
    press(&mut app, &[KeyCode::Tab, KeyCode::Enter]);
    assert_eq!((failure(&mut app).as_deref(), picker_rows(&mut app)[2].as_str()), (Some(SAVING), "Held"));
}

#[test]
fn an_open_of_a_chat_still_saving_starts_and_lands_once_it_is_written() {
    let (mut app, held) = still_saving();
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    assert!(app.boxes.len() == 1 && app.chat().is_none() && !app.opening.is_empty());
    app.runtime.flush();
    opened(&mut app);
    assert!(shown_chat(&app).id == held && transcript(&app) == ["Hello.", "Again."]);
}

#[test]
fn a_rows_saving_note_goes_once_it_is_written() {
    let (mut app, _) = still_saving();
    app.runtime.flush();
    app.tick();
    assert_hides(&mut app, "Saving…");
}

#[test]
fn the_details_start_every_value_one_space_after_the_widest_label() {
    let (mut app, _events) = start();
    saved_chat(&app, "Tea party");
    relisted(&mut app);
    let rows = drawn_rows(&mut app);
    let tags = [
        "Player:   ",
        "Narrator: ",
        "Turns:    ",
        "Size:     ",
        "Path:     ",
        "Created:  ",
        "Modified: ",
        "Duration: ",
    ];
    for (row, tag) in rows.iter().zip(tags) {
        let value = row.strip_prefix(tag).unwrap_or_else(|| panic!("{row:?} starts with {tag:?}"));
        assert!(!value.is_empty() && !value.starts_with(' '), "{row:?} has its value at the column");
    }
}

struct Renaming {
    app: App,
    tea: String,
    default: String,
}

fn renaming() -> Renaming {
    let (mut app, _events) = start();
    let garden = saved_chat(&app, "Garden");
    let tea = saved_chat(&app, "Tea party");
    saved_chat(&app, "Picnic");
    open_chat(&mut app, &garden);
    begun(&mut app);
    let default = shown_chat(&app).name.clone();
    alt(&mut app, 'c');
    app.runtime.wait_idle();
    press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Down]);
    run_act(&mut app, "Rename");
    Renaming { app, tea, default }
}

#[test]
fn a_click_in_the_rename_field_places_its_cursor_and_a_drag_selects() {
    let Renaming { mut app, .. } = renaming();
    erase(&mut app);
    type_text(&mut app, "Zebra crossing");
    click_in(&mut app, "Zebra crossing", 5);
    type_text(&mut app, "X");
    drag_over(&mut app, "ZebraX crossing", (0, 5));
    type_text(&mut app, "Y");
    assert_eq!(field_text(&app).as_deref(), Some("YX crossing"));
}

#[test]
fn a_click_in_the_model_dialogs_search_places_its_cursor() {
    let mut app = model_dialog();
    type_text(&mut app, "needle");
    click_in(&mut app, "needle", 3);
    type_text(&mut app, "X");
    assert_eq!(search_row(&mut app, 120), "🔍 neeX|dle");
}

#[test]
fn rename_opens_a_field_holding_the_name_and_esc_backs_to_the_menu() {
    let Renaming { mut app, .. } = renaming();
    let field = (asked(&app), field_text(&app));
    assert_eq!(field, ((Some("Rename".to_owned()), None, vec![]), Some("Tea party".to_owned())));
    backs_to_menu(&mut app, "Rename");
}

#[test]
fn an_unchanged_name_closes_the_field_unwritten() {
    let Renaming { mut app, tea, .. } = renaming();
    let mark = logfile::mark();
    submit(&mut app, "  ");
    let renamed = logfile::infos_since(mark, &format!("Renamed chat {tea}"));
    assert!(picker(&mut app).mode == Mode::Rows && renamed.is_empty());
}

#[test]
fn an_empty_name_is_refused_and_the_field_stays_open() {
    let Renaming { mut app, .. } = renaming();
    erase(&mut app);
    submit(&mut app, " ");
    assert_eq!(
        (refused(&mut app).as_deref(), field_text(&app).as_deref()),
        (Some("Chat name is required."), Some(" "))
    );
}

#[test]
fn a_renamed_chat_stays_in_its_place_with_the_highlight_on_it() {
    let Renaming { mut app, tea, default } = renaming();
    erase(&mut app);
    submit(&mut app, "Iced  coffee");
    assert_eq!(picker_rows(&mut app), [default.as_str(), "Garden", "─", "Picnic", "Iced coffee"]);
    let picker = picker(&mut app);
    assert_eq!((picker.chosen().unwrap().id.as_str(), picker.mode == Mode::Rows), (tea.as_str(), true));
}

fn rose_garden() -> App {
    let Renaming { mut app, .. } = renaming();
    erase(&mut app);
    submit(&mut app, "Iced  coffee");
    press(&mut app, &[KeyCode::Up, KeyCode::Up]);
    run_act(&mut app, "Rename");
    erase(&mut app);
    submit(&mut app, "Rose garden");
    app
}

#[test]
fn renaming_a_parked_chat_renames_its_session() {
    let mut app = rose_garden();
    assert_eq!((picker_rows(&mut app)[1].as_str(), app.parked[0].chat.name.as_str()), ("Rose garden", "Rose garden"));
}

#[test]
fn renaming_a_chat_while_it_opens_is_refused() {
    let mut app = rose_garden();
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    run_act(&mut app, "Rename");
    submit(&mut app, "s");
    assert_eq!(popup(&app).and_then(|popup| popup.error.as_deref()), Some(OPENING));
}

fn sorting() -> (App, String) {
    let (mut app, _events) = start();
    for name in ["beta", "Alpha", "gamma"] {
        saved_chat(&app, name);
    }
    begun(&mut app);
    let unnamed = shown_chat(&app).name.clone();
    alt(&mut app, 'c');
    press(&mut app, &[KeyCode::Down, KeyCode::Down]);
    (app, unnamed)
}

#[test]
fn alt_s_steps_through_the_sorts() {
    let (mut app, _) = sorting();
    for sort in ["Turns", "Duration", "Size", "Name"] {
        alt(&mut app, 's');
        assert_eq!(picker_box(&mut app).0, format!("Chats — {sort} ↓"));
    }
}

fn by_name_ascending() -> (App, String) {
    let (mut app, unnamed) = sorting();
    for _ in 0..4 {
        alt(&mut app, 's');
    }
    for _ in 0..2 {
        alt(&mut app, '<');
    }
    (app, unnamed)
}

#[test]
fn alt_lt_sets_ascending_and_sorts_below_the_open_chats() {
    let (mut app, unnamed) = by_name_ascending();
    assert_eq!(picker_box(&mut app).0, "Chats — Name ↑");
    assert_eq!(picker_rows(&mut app), [unnamed.as_str(), "─", "Alpha", "beta", "gamma"]);
    assert_eq!(picker(&mut app).chosen().unwrap().label, "Alpha", "the highlight stays on its chat");
}

#[test]
fn the_sort_wraps() {
    let (mut app, unnamed) = by_name_ascending();
    for key in ['s', 's', '>'] {
        alt(&mut app, key);
    }
    assert_eq!(picker_box(&mut app).0, "Chats — Modified ↓");
    assert_eq!(picker_rows(&mut app), [unnamed.as_str(), "─", "gamma", "Alpha", "beta"]);
}

#[test]
fn the_sort_keys_sort_only_the_list() {
    let (mut app, _) = sorting();
    press(&mut app, &[KeyCode::Tab]);
    alt(&mut app, 's');
    assert_eq!(app.ui.chat_sort_by, ChatSortBy::TimeModified);
}

fn model_dialog() -> App {
    let (mut app, _events) = start();
    app.list_models = listing(models());
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    alt(&mut app, 'm');
    settle(&mut app);
    app
}

fn chat_model(app: &App) -> Option<&str> {
    shown_chat(app).status.model.as_deref()
}

#[test]
fn the_model_dialog_narrows_by_name_or_id_in_any_case_and_says_when_nothing_matches() {
    let mut app = model_dialog();
    for typed in ["AUTO", "router/"] {
        type_text(&mut app, typed);
        assert_eq!(dialog_rows(&mut app), [format!("🔍 {typed}"), "»Auto Router".to_owned()], "{typed}");
        press(&mut app, &[KeyCode::Esc]);
    }
    type_text(&mut app, "model-x");
    assert_eq!(dialog_rows(&mut app), ["🔍 model-x", " No matches for \"model-x\"."]);
}

#[test]
fn with_a_search_typed_a_click_on_a_model_below_it_highlights_that_model() {
    let mut app = model_dialog();
    type_text(&mut app, "model");
    click_in(&mut app, "Model Three", 2);
    assert!(dialog_rows(&mut app).iter().any(|row| row.starts_with("»Model Three")));
}

#[test]
fn a_click_on_a_model_highlights_it_leaving_the_dialog_open() {
    let mut app = model_dialog();
    draw(&mut app, 80, 24);
    let window = app.box_content();
    click(&mut app, window.x + 2, window.y);
    assert!(dialog_rows(&mut app)[0].starts_with("»Model One"));
}

#[test]
fn enter_sets_the_highlighted_model_and_closes_the_dialog() {
    let mut app = model_dialog();
    press(&mut app, &[KeyCode::Up, KeyCode::Enter]);
    assert!(app.boxes.is_empty());
    assert_eq!(chat_model(&app), Some("openrouter/auto"));
}

#[test]
fn a_bare_model_command_opens_the_dialog_and_esc_clears_its_search_then_closes_it_unchanged() {
    let mut app = model_dialog();
    press(&mut app, &[KeyCode::Esc]);
    command(&mut app, "/model");
    type_text(&mut app, "auto");
    press(&mut app, &[KeyCode::Down, KeyCode::Esc]);
    assert_eq!(dialog_rows(&mut app).len(), 3, "the first esc clears the search");
    press(&mut app, &[KeyCode::Esc]);
    assert!(app.boxes.is_empty() && chat_model(&app) == Some("test/model-3"));
}

#[test]
fn the_boxes_serving_a_chat_close_with_it_and_the_rest_stay() {
    let (mut app, _events, id) = inspecting();
    settle(&mut app);
    app.perform(Action::PickModel(Target::Connection("model")));
    app.perform(Action::OpenLogs);
    app.boxes.push(itemized(synthetic_prompt(), false));
    app.perform(Action::OpenSettings);
    app.handle_event(StreamEvent::LoadFailed { chat_id: id, error: Error::ChatNotLoaded });
    assert!(matches!(app.boxes[..], [Surface::Logs(_), Surface::Picker(_)]), "the log viewer stays under the picker");
}

#[test]
fn the_model_dialog_says_when_there_are_no_models() {
    let (mut app, _events) = start();
    app.list_models = listing(Vec::new());
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    alt(&mut app, 'm');
    assert_eq!(dialog_rows(&mut app), [" No models."]);
}

#[test]
fn alt_m_opens_the_model_dialog_over_a_draft_which_stays() {
    let mut app = model_dialog();
    press(&mut app, &[KeyCode::Esc]);
    type_text(&mut app, "draft");
    alt(&mut app, 'm');
    assert_eq!((app.boxes.len(), composer(&app)), (1, "draft"));
}

#[test]
fn the_model_command_is_kept_in_the_history_and_the_chord_is_not() {
    let mut app = model_dialog();
    press(&mut app, &[KeyCode::Esc]);
    command(&mut app, "/model");
    press(&mut app, &[KeyCode::Esc]);
    alt(&mut app, 'm');
    press(&mut app, &[KeyCode::Esc, KeyCode::Up]);
    assert_eq!(composer(&app), "/model");
}

fn priced_dialog((input, output, context): (f64, f64, i64)) -> App {
    let (mut app, _events) = start();
    let priced = |input, output, model| ashyo::provider::Model {
        price: Some(ashyo::provider::Price { input, output }),
        ..model
    };
    app.list_models = listing(vec![
        priced(0.000_003, 0.000_015, model("test/model-1", "Model One", Some(262_144))),
        model("openrouter/auto", "Auto Router", Some(2_000_000)),
        priced(0.0, 0.0, model("test/model-3", "Model Three", None)),
        priced(input, output, model("test/model-4", "Model Four", Some(context))),
    ]);
    new_chat(&mut app);
    on_openrouter(&mut app, "test/model-3");
    alt(&mut app, 'm');
    settle(&mut app);
    app
}

fn priced_model_row(app: &mut App) -> Vec<String> {
    press(app, &[KeyCode::Esc]);
    open_settings(app, Category::Connection);
    open_row(app, "Model");
    settle(app);
    box_at(app, 80, 30).1[..4].to_vec()
}

#[test]
fn openrouter_prices_show_left_of_the_context_in_the_dialog_and_the_model_row() {
    let mut app = priced_dialog((0.000_000_5, 0.000_001_25, 8192));
    assert_eq!(
        dialog_rows(&mut app),
        [
            " Model One                                    $3/$15 per M   262144 context",
            " Auto Router                                                2000000 context",
            "»Model Three •                                        free",
            " Model Four                               $0.5/$1.25 per M     8192 context",
        ],
        "dollars per million tokens in and out, free at zero, none for a router, the context at the edge"
    );
    assert_eq!(
        priced_model_row(&mut app),
        [
            " General       │  Model One  test/model-1     $3/$15 per M   262144 context",
            " Connection    │  Auto Router  openrouter/auto              2000000 context",
            " Samplers      │ »Model Three •  test/model-3         free",
            " Prompt        │  Model Four  test/mode…  $0.5/$1.25 per M     8192 context",
        ],
        "the Model row lists them alike"
    );
}

#[test]
fn a_model_list_too_narrow_for_the_price_and_the_context_drops_the_context() {
    let mut app = priced_dialog((0.012_345_678_912, 0.098_765_432_198, i64::MAX));
    assert_eq!(
        box_at(&mut app, 80, 24).1[..4],
        [
            " Model One                                                     $3/$15 per M",
            " Auto Router",
            "»Model Three •                                                         free",
            " Model Four                               $12345.678912/$98765.432198 per M",
        ],
        "the price takes the right edge of a dialog too narrow for both"
    );
    assert_eq!(
        priced_model_row(&mut app),
        [
            " General       │  Model One  test/model-1                      $3/$15 per M",
            " Connection    │  Auto Router  openrouter/auto",
            " Samplers      │ »Model Three •  test/model-3                          free",
            " Prompt        │  Model Four  test/mode…  $12345.678912/$98765.432198 per M",
        ],
        "and of the Model row, each name keeping what its own price leaves"
    );
}

#[test]
fn a_priced_list_with_no_context_puts_the_price_at_the_edge() {
    let mut app = priced_dialog((0.000_000_5, 0.000_001_25, 8192));
    type_text(&mut app, "three");
    assert_eq!(
        dialog_rows(&mut app),
        ["🔍 three", "»Model Three •                                                         free"],
        "at the right edge where the context would end"
    );
}

fn edge(app: &mut App, (width, height): (u16, u16)) -> (bool, bool, u16) {
    let (shown, buffer) = (box_at(app, width, height).1, draw(app, width, height));
    let ((area, _, window), content) = (app.box_areas(), app.box_content());
    let at = |x: u16, y: u16| if buffer[(x, y)].bg == P.accent { "▒" } else { buffer[(x, y)].symbol() }.to_owned();
    let blank = (window.y..window.bottom()).all(|y| at(area.right() - 2, y) == " ");
    let rows = content.y..content.bottom();
    let last = rows.filter_map(|y| (window.x..window.right()).rev().find(|&x| at(x, y) != " ")).max().unwrap();
    mouse(app, MouseEventKind::ScrollDown, window.right() - 3, content.y + content.height / 2);
    (blank, box_at(app, width, height).1 != shown, area.right() - 1 - last)
}

#[test]
fn every_boxs_rows_reach_its_two_blank_columns_whether_or_not_they_scroll() {
    let (mut app, _events) = start();
    begun(&mut app);
    for open in ["/settings", "itemization"] {
        let keys = if open == "itemization" {
            app.boxes.push(itemized(synthetic_prompt(), false));
            [vec![KeyCode::Tab], [KeyCode::Down, KeyCode::Enter].repeat(3)].concat()
        } else {
            command(&mut app, open);
            vec![KeyCode::Down, KeyCode::Down, KeyCode::Right]
        };
        draw(&mut app, 80, 24);
        for code in keys {
            app.handle_input(Event::Key(key(code)));
        }
        assert_eq!(edge(&mut app, (80, 24)), (true, true, 2), "{open}: scrolling");
        assert_eq!(edge(&mut app, (200, 80)), (true, false, 2), "{open}: fitting");
        app.boxes.clear();
    }
}

#[test]
fn opening_the_picker_rescans_the_chats_folder() {
    let (mut app, _events) = start();
    let kept = saved_chat(&app, "Kept");
    let gone = saved_chat(&app, "Gone");
    let name =
        |app: &App, id: &str| app.runtime.list_chats().into_iter().find(|entry| entry.meta.id == id).unwrap().name;
    let (kept, gone, memory) = (name(&app, &kept), name(&app, &gone), memory());
    memory.remove(Name::Chat(&gone)).unwrap();
    sql(&memory, &kept, "UPDATE chat SET name = 'Renamed'", []);
    let elsewhere = Runtime::prepare(memory.storage(), Arc::new(http::Offline)).unwrap();
    let arrived = staging::begun_chat(&elsewhere);
    elsewhere.rename_chat(&arrived, "Arrived").unwrap();
    elsewhere.close_chat(&arrived).unwrap();
    scratch::saved(&elsewhere, &arrived);
    begun(&mut app);
    command(&mut app, "/chat");
    let shows = |app: &App, label: &str| match app.boxes.last() {
        Some(Surface::Picker(picker)) => {
            picker.rows().iter().any(|row| matches!(row, Row::Chat(entry) if entry.label == label))
        }
        _ => false,
    };
    wait_until(&mut app, |app| shows(app, "Arrived"));
    let mut rows = picker_rows(&mut app).split_off(2);
    rows.sort();
    assert_eq!(rows, ["Arrived", "Renamed"], "a new chat read, a changed one read again, a missing one dropped");
}
