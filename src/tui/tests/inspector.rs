use super::*;
use crate::tui::inspector::VIEWS;

fn inspect_row(app: &mut App) -> String {
    type_text(app, "/insp");
    let row = app.dock.as_ref().unwrap().rows[0].clone();
    clear(app);
    format!("{} {}", row.value, row.description)
}

#[test]
fn the_dock_names_the_inspectors_state_and_the_command_flips_it() {
    let (mut app, _events) = start();
    new_chat(&mut app);
    assert_eq!(inspect_row(&mut app), "/inspect Inspector: off");
    command(&mut app, "/inspect");
    assert!(shown_chat(&app).inspector);
    assert_eq!(inspect_row(&mut app), "/inspect Inspector: on");
}

const PATHS: [&str; 2] = ["send", "swipe"];

fn inspecting(path: &str) -> (App, Generate) {
    let (mut app, _events) = start();
    let id = app.runtime.create_chat();
    add_player_turn(&app, &id, "Go on.");
    let tail = add_model_turn(&app, &id, "It was late.", "");
    open_chat(&mut app, &id);
    connect(&mut app);
    let model = settings_patch!(connection_overrides: Map::from_iter([("model".to_owned(), json!("tiny"))]));
    app.runtime.update_chat_settings(&id, &model).unwrap();
    app.refresh();
    command(&mut app, "/inspect");
    let generate = if path == "send" {
        app.focus = Focus::Composer;
        submit(&mut app, "Hi");
        Generate::Send("Hi".to_owned())
    } else {
        mark(&mut app, 1);
        press(&mut app, &[KeyCode::Right]);
        Generate::Swipe(tail.id)
    };
    (app, generate)
}

#[test]
fn a_send_or_a_swipe_opens_the_inspector_on_its_generation() {
    for path in PATHS {
        let (mut app, generate) = inspecting(path);
        assert_eq!(failure(&mut app), None, "{path}");
        let Some(Surface::Inspector(inspector)) = app.boxes.last() else { panic!("{path} opens the inspector") };
        assert_eq!(inspector.generate, generate);
        let (title, window) = box_at(&mut app, 120, 40);
        assert_eq!(title, "Prompt inspector");
        assert!(window.iter().any(|row| row.contains("Go on.")), "{window:?}");
    }
}

#[test]
fn esc_cancels_an_inspection_keeping_the_text() {
    for path in PATHS {
        let (mut app, _) = inspecting(path);
        press(&mut app, &[KeyCode::Down, KeyCode::Esc]);
        assert!(app.boxes.is_empty() && app.live().is_none(), "{path}");
        assert!(path != "send" || composer(&app) == "Hi", "the text stays");
    }
}

#[test]
fn enter_sends_the_prompt_the_preview_froze() {
    for path in PATHS {
        let (mut app, generate) = inspecting(path);
        settle(&mut app);
        let Some(Surface::Inspector(inspector)) = app.boxes.last_mut() else { panic!("{path} opens the inspector") };
        let preview = inspector.preview.clone().unwrap();
        let sent = inspector.handle_key(KeyEvent::from(KeyCode::Enter), Rect::default());
        let carried =
            matches!(&sent, Command::Do(Action::Previewed(sent, frozen)) if *sent == generate && *frozen == preview);
        assert!(carried, "{path}");
        press(&mut app, &[KeyCode::Enter]);
        assert!(app.boxes.is_empty() && app.live().map(|live| &live.generate) == Some(&generate), "{path}");
        assert!(path != "send" || composer(&app).is_empty(), "the composer emptied");
    }
}

#[test]
fn an_unrecorded_itemization_shows_nothing_and_has_no_views() {
    let (mut app, _events) = start();
    reply_chat(&mut app, "Answer.");
    mark(&mut app, 0);
    press(&mut app, &[KeyCode::Char('i')]);
    assert_eq!(box_title(&mut app), "Prompt itemization");
    assert_shows(&mut app, "Nothing to show for this message.");
    press(&mut app, &[KeyCode::Tab]);
    assert_eq!(itemization(&mut app).view, ItemizationView::Overview);
}

fn recorded(artifact: &str) -> App {
    let (mut app, _events) = start();
    app.ui.color_scheme = ColorScheme::VioletMist;
    let mut prompt = synthetic_prompt();
    prompt.artifact = artifact.to_owned();
    app.boxes = vec![itemized(prompt, false)];
    app
}

fn set(label: &str, column: usize, value: &str) -> String {
    format!("{label}{}{value}", " ".repeat(column - width(label)))
}

#[test]
fn a_recorded_itemizations_overview_lists_its_counts_and_evictions_each_block_in_its_own_columns() {
    let mut app = recorded("the prompt");
    for text in [
        set("Request", 11, "Send"),
        set("Chat history (1,000)", 22, "1,000 tokens (83%)"),
        set("  Lore", 22, "200"),
        set("Total tokens in prompt", 38, "1,200"),
        set("Evicted messages (2)", 38, "1,500 tokens"),
        "  Evicted oldest-first to fit the context budget.".to_owned(),
        set("Evicted lore entries (1)", 38, "1 token"),
        "  Evicted last-listed first to fit the context budget.".to_owned(),
    ] {
        assert_shows(&mut app, &text);
    }
}

fn consecutive(screen: &[String], texts: &[&str]) -> bool {
    let at = |text: &str| screen.iter().position(|row| row.contains(text)).unwrap_or_else(|| panic!("no {text:?}"));
    texts.windows(2).all(|pair| at(pair[1]) == at(pair[0]) + 1)
}

fn paced(pace: Pace) -> Vec<String> {
    let (mut app, _events) = start();
    let inspected = context::Itemization { prompt: Some(synthetic_prompt()), moved: false, pace };
    app.boxes = vec![Surface::Itemization(Box::new(Itemization::new(inspected)))];
    let rows = box_at(&mut app, 160, 50).1;
    let generated = rows.iter().position(|row| row.starts_with("Generated")).unwrap();
    rows[generated + 1..].iter().take_while(|row| !row.is_empty()).cloned().collect()
}

#[test]
fn the_overview_gives_a_replys_pace_after_generated_leaving_out_a_figure_not_known() {
    let full = paced(Pace { first_token: Some(0.75), seconds: Some(1.75), rate: Some(23.0 / 1.75) });
    let rate = set("Token rate", 21, "13.1 t/s");
    assert_eq!(full, [set("Time to first token", 21, "0.75s"), set("Generation time", 21, "1.75s"), rate]);
    let sparse = paced(Pace { seconds: Some(0.5), ..Pace::default() });
    assert_eq!(sparse, [set("Generation time", 17, "0.50s")]);
}

#[test]
fn the_overviews_budget_rows_and_skipped_lore_rows_run_together() {
    let screen = rows(&draw(&mut recorded("the prompt"), 160, 60));
    let budget =
        [set("Effective budget", 38, "4,000"), set("Lore budget", 38, "340 of 1,920"), set("Remaining", 38, "3,200")];
    assert!(consecutive(&screen, &budget.each_ref().map(String::as_str)), "{screen:#?}");
    let skipped = [
        set("  Lore from top 0 (system) · Dragons", 38, "1 token"),
        "Skipped lore entries (7)".to_owned(),
        set("  Lore · Wyverns", 38, "Over the lore budget (1,920 tokens)"),
        set("  Lore · Bells", 38, "Delayed until recursion"),
        set("  Lore · Ships", 38, "Delayed until recursion level 2"),
        set("  Lore · Fog", 38, "Failed its roll: 71 of 30%"),
        set("  Lore · Mist", 38, "Lost group “Weather” to “Rain”"),
        set("  Lore · Ember", 38, "On cooldown, 1,000 more messages"),
        set("  Lore · Gale", 38, "Delayed until the chat holds 10 messages"),
    ];
    let skipped = skipped.each_ref().map(String::as_str);
    assert!(consecutive(&screen, &skipped), "after the evicted lore rows, with no token total: {screen:#?}");
}

#[test]
fn a_narrow_overview_cuts_a_label_at_half_its_row_and_wraps_a_value_in_its_own_column() {
    let narrow = draw(&mut recorded("the prompt"), 59, 60);
    let y = row_of(&narrow, "Lore · Wyverns");
    let [first, next] = [y, y + 1].map(|y| row(&narrow, y));
    assert_eq!(column_of(&next, "budget (1,920"), column_of(&first, "Over the lore"));
    assert!(rows(&narrow).iter().any(|line| line.ends_with("Evicted lore entrie…  1 token")));
    assert_eq!(row_of(&narrow, "    context budget."), row_of(&narrow, "  Evicted oldest-first to fit the") + 1);
}

#[test]
fn the_overviews_bar_fills_the_share_of_the_limit_the_count_is_held_to_over_a_border_gray_rail_reddening_near_it() {
    let [(bar, low, rail), (_, high, _)] = [1200, 4000].map(|used| {
        let (mut app, _events) = start();
        let mut prompt = synthetic_prompt();
        prompt.budget.as_mut().unwrap().used = used;
        app.boxes.push(itemized(prompt, false));
        let buffer = draw(&mut app, 160, 60);
        let y = row_of(&buffer, "█");
        let bar = row(&buffer, y);
        let [full, empty] = ["█", "░"].map(|cell| column_of(&bar, cell));
        (bar.clone(), fg_at(&buffer, full, y), buffer[(empty, y)].bg)
    });
    assert!(bar.ends_with(" 27%"), "{bar:?}");
    assert_eq!((low, high, rail), (P.success, P.error, P.border));
}

fn breakdown() -> App {
    let mut app = recorded("the prompt");
    press(&mut app, &[KeyCode::Tab]);
    app
}

#[test]
fn the_breakdown_lists_folded_rows_the_highlight_filled_that_open_on_enter_over_their_source() {
    let mut app = breakdown();
    assert_eq!(itemization(&mut app).view, ItemizationView::Breakdown);
    assert_shows(&mut app, "▶ System prompt");
    assert_shows(&mut app, "A long reply. A long r");
    let buffer = draw(&mut app, 160, 50);
    let y = row_of(&buffer, "Hello there");
    let cell = &buffer[(column_of(&row(&buffer, y), "Hello there"), y)];
    assert_eq!((cell.bg, cell.fg), (P.accent, P.on_accent), "the highlight filled over its muted preview");
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    let open = draw(&mut app, 160, 50);
    let source = row_of(&open, "Context Template · Eviction: Never · Always included");
    assert_eq!(row_of(&open, "  Be kind."), source + 1);
}

#[test]
fn up_and_down_fill_the_next_breakdown_row_over_the_rows_already_built() {
    let mut app = breakdown();
    draw(&mut app, 120, 40);
    let built = itemization(&mut app).reader.rows.lines.as_ptr();
    for (code, lead) in [(KeyCode::Down, "»▶ System prompt"), (KeyCode::Up, "»▶ Chat Message")] {
        app.handle_input(Event::Key(key(code)));
        let rows = box_at(&mut app, 120, 40).1;
        assert!(rows.iter().any(|row| row.starts_with(lead)), "{code:?}: {rows:#?}");
        assert_eq!(itemization(&mut app).reader.rows.lines.as_ptr(), built, "{code:?} keeps the rows");
    }
}

#[test]
fn an_opened_lore_rows_trigger_line_wraps() {
    let mut app = breakdown();
    press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Down, KeyCode::Enter]);
    assert_shows(&mut app, "Lore book “World” · Eviction: On overflow · Matched “rain”, rolled 23 of 30%");
    let narrow = draw(&mut app, 78, 50);
    let trigger = row_of(&narrow, "   Lore book “World” · Eviction: On overflow ·");
    assert_eq!(row_of(&narrow, "   Matched “rain”, rolled 23 of 30%"), trigger + 1);
}

#[test]
fn a_wheel_turn_lands_on_the_breakdown_as_a_frame_after_the_inputs_before_it_leaving_the_highlight_for_up() {
    let mut app = breakdown();
    press(&mut app, &[KeyCode::Enter, KeyCode::Down, KeyCode::Down]);
    draw(&mut app, 80, 12);
    let window = app.box_content();
    press(&mut app, &[KeyCode::Down]);
    mouse(&mut app, MouseEventKind::ScrollUp, window.x, window.y);
    draw(&mut app, 80, 12);
    let at = |app: &mut App| (itemization(app).cursor, itemization(app).reader.offset);
    assert_eq!(at(&mut app), (3, 4 - WHEEL_STEP as usize), "the wheel scrolls up from the last row Down showed");
    press(&mut app, &[KeyCode::Up]);
    draw(&mut app, 80, 12);
    assert_eq!(at(&mut app), (2, 3), "up moves it a row and scrolls it back into view");
    mouse(&mut app, MouseEventKind::ScrollDown, window.x, window.y);
    mouse(&mut app, MouseEventKind::ScrollUp, window.x, window.y);
    draw(&mut app, 80, 12);
    assert_eq!(at(&mut app), (2, 4 - WHEEL_STEP as usize), "a turn up after one past the end starts from the end");
}

fn lowered() -> App {
    let mut app = breakdown();
    for _ in 0..2 {
        press(&mut app, &[KeyCode::Down]);
        draw(&mut app, 80, 18);
    }
    app
}

#[test]
fn down_then_up_in_one_frame_leave_the_breakdown_as_a_frame_apart() {
    let keys = |_| vec![Event::Key(key(KeyCode::Down)), Event::Key(key(KeyCode::Up))];
    let [apart, within] = apart_and_within_a_frame(lowered, (80, 18), keys);
    assert_eq!(within, apart);
}

#[test]
fn down_then_leaving_and_returning_to_the_breakdown_in_one_frame_leave_it_as_a_frame_apart() {
    let mut keys = vec![Event::Key(key(KeyCode::Down))];
    keys.extend(vec![Event::Key(key(KeyCode::Tab)); VIEWS.len()]);
    let [apart, within] = apart_and_within_a_frame(lowered, (80, 18), |_| keys.clone());
    assert_eq!(within, apart);
}

#[test]
fn tab_reaches_the_prompt_as_sent_and_cycles_back() {
    let mut app = breakdown();
    press(&mut app, &[KeyCode::Tab]);
    assert_eq!(itemization(&mut app).view, ItemizationView::Prompt);
    assert_shows(&mut app, "the prompt");
    press(&mut app, &[KeyCode::Tab]);
    assert_eq!(itemization(&mut app).view, ItemizationView::Overview);
}

#[test]
fn shift_tab_steps_to_the_previous_view_skipping_a_muted_tab_and_wrapping() {
    let mut app = recorded("");
    chord(&mut app, KeyCode::BackTab, KeyModifiers::SHIFT);
    assert_eq!(itemization(&mut app).view, ItemizationView::Breakdown, "Overview wraps past the muted Prompt as sent");
    chord(&mut app, KeyCode::BackTab, KeyModifiers::SHIFT);
    assert_eq!(itemization(&mut app).view, ItemizationView::Overview);
}

#[test]
fn right_and_left_step_the_tabs_as_tab_and_shift_tab_do() {
    let mut app = recorded("the prompt");
    let mut views = Vec::new();
    for code in [KeyCode::Left, KeyCode::Right, KeyCode::Right] {
        press(&mut app, &[code]);
        views.push(itemization(&mut app).view);
    }
    assert_eq!(views, [ItemizationView::Prompt, ItemizationView::Overview, ItemizationView::Breakdown]);
}

fn bar(band: &str) -> (String, String) {
    (" Overview   Breakdown   Prompt as sent".to_owned(), band.to_owned())
}

#[test]
fn the_itemizations_tabs_band_the_current_view_above_it() {
    let mut app = recorded("the prompt");
    assert_eq!(tab_bar(&mut app, 120, 30), bar(" Overview "));
}

#[test]
fn every_itemization_tab_starts_its_content_a_blank_row_under_the_tab_strip() {
    let mut app = recorded("the prompt");
    let mut tops = Vec::new();
    for first in ["Request    Send", "»▶ Chat Message", "the prompt"] {
        let rows = box_at(&mut app, 120, 30).1;
        tops.push(rows[1].is_empty() && rows[2].starts_with(first));
        press(&mut app, &[KeyCode::Tab]);
    }
    assert_eq!(tops, [true; 3]);
}

#[test]
fn tab_moves_the_band_and_a_narrow_bar_keeps_the_current_tab_in_view() {
    let mut app = recorded("the prompt");
    press(&mut app, &[KeyCode::Tab]);
    assert_eq!(tab_bar(&mut app, 120, 30), bar(" Breakdown "));
    press(&mut app, &[KeyCode::Tab]);
    assert_eq!(tab_bar(&mut app, 30, 20), (" Prompt as sent".to_owned(), " Prompt as sent ".to_owned()));
}

#[test]
fn a_click_on_a_tab_switches_to_it_and_takes_the_selection_down() {
    let mut app = recorded("the prompt");
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab]);
    ctrl(&mut app, 'a');
    let buffer = draw(&mut app, 120, 30);
    let window = app.box_content();
    let tabs = cells(&buffer, window.y, window.x, window.right());
    click(&mut app, window.x + column_of(&tabs, "Breakdown"), window.y);
    assert_eq!((itemization(&mut app).view, app.selected_text().is_none()), (ItemizationView::Breakdown, true));
}

#[test]
fn without_an_artifact_the_prompt_tab_is_muted_and_skipped() {
    let mut app = recorded("");
    let buffer = draw(&mut app, 120, 30);
    let window = app.box_content();
    let tabs = cells(&buffer, window.y, window.x, window.right());
    let colors = ["Overview", "Breakdown", "Prompt as sent"]
        .map(|label| fg_at(&buffer, window.x + column_of(&tabs, label), window.y));
    let p = palette(ColorScheme::VioletMist);
    assert_eq!(colors, [p.on_accent, p.dim, p.muted]);
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab]);
    assert_eq!(itemization(&mut app).view, ItemizationView::Overview);
}

#[test]
fn the_breakdowns_previews_start_2_past_the_widest_label_held_to_half_the_row_and_end_2_before_the_widest_count() {
    let mut app = breakdown();
    let rows = box_at(&mut app, 120, 40).1;
    let row = |text: &str| rows.iter().find(|row| row.contains(text)).unwrap_or_else(|| panic!("no row {text:?}"));
    let at = |text: &str| (usize::from(column_of(row(text), text)), row(text).chars().count());
    let (width, pad) = (usize::from(app.box_content().width), usize::from(PAD));
    let lined = [(pad + (width - 2 * pad) / 2 + 2, width - pad); 4];
    assert_eq!(
        ["Hello there", "Be kind.", "A long reply.", "Rain falls."].map(at),
        lined,
        "counts end a column inside"
    );
    let long = row("A long reply.");
    assert!(long.contains("…  A long reply.") && long.ends_with("…  40 tokens"), "both cut: {long:?}");
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    let open = box_at(&mut app, 120, 40).1;
    assert!(open.contains(&format!("{:<1$}3 tokens", "»▼ System prompt", width - pad - 8)), "an open row: no preview");
}

#[test]
fn a_breakdown_too_narrow_for_its_previews_cuts_every_label_4_columns_before_its_whole_counts() {
    let mut app = breakdown();
    let narrow = draw(&mut app, 38, 50);
    let window = app.box_content();
    let rows = (window.y..window.bottom()).map(|y| cells(&narrow, y, window.x, window.right()));
    let items: Vec<String> = rows.filter(|row| row.ends_with("tokens ")).collect();
    let cut = [
        "»▶ Chat M…     4 tokens ",
        " ▶ System…     3 tokens ",
        " ▶ Chat M…    40 tokens ",
        " ▶ Lore f…     3 tokens ",
    ];
    assert_eq!(items, cut);
    assert_eq!(narrow[(window.right() - 1, row_of(&narrow, "»▶"))].bg, P.accent, "the count stops at the fill's pad");
}

#[test]
fn a_moved_replys_itemization_notes_its_context_is_from_before_the_move() {
    const NOTE: &str = "Moved after it was generated. This is the context it was generated from, not its context now.";
    let (mut app, _events) = start();
    app.boxes = vec![itemized(synthetic_prompt(), false)];
    assert_hides(&mut app, "Moved after it was generated.");
    app.boxes = vec![itemized(synthetic_prompt(), true)];
    let buffer = draw(&mut app, 160, 60);
    let window = app.box_content();
    assert_eq!(box_at(&mut app, 160, 60).1[1..5], ["", NOTE, "", "Request    Send"]);
    assert_eq!(fg_at(&buffer, window.x, window.y + 2), P.muted);
}

#[test]
fn a_drag_on_a_cluster_in_the_prompt_as_sent_takes_it_whole() {
    let heart = "\u{2665}\u{FE0F}";
    let mut app = recorded(&format!("a{heart}b"));
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab]);
    let buffer = draw(&mut app, 60, 24);
    let window = app.box_areas().2;
    let y = row_of(&buffer, "a\u{2665}");
    let x = (window.x..window.right()).find(|&x| buffer[(x, y)].symbol().starts_with('\u{2665}')).unwrap();
    assert_eq!(drag_select(&mut app, (x - 1, y), (x + 1, y)), format!("a{heart}"), "its second cell takes it whole");
}

const ARTIFACT: &str = "  Leading spaces.\n\nA line long enough to wrap across the box at its width.\nEnd.";

struct AsSent {
    app: App,
    buffer: Buffer,
    window: Rect,
    long: u16,
}

fn as_sent() -> AsSent {
    let mut app = recorded(ARTIFACT);
    app.ui.color_scheme = ColorScheme::AshyoDark;
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab]);
    ctrl(&mut app, 'a');
    let buffer = draw(&mut app, 60, 24);
    let window = app.box_areas().2;
    let long = row_of(&buffer, "A line long");
    AsSent { app, buffer, window, long }
}

#[test]
fn select_all_bands_the_text_and_its_leading_spaces_but_no_padding_or_bare_row() {
    let AsSent { buffer, window, long, .. } = as_sent();
    let selection = palette(ColorScheme::AshyoDark).selection;
    let lead = row_of(&buffer, "  Leading spaces.");
    let band = |y: u16| {
        let x: Vec<u16> = (0..buffer.area.width).filter(|&x| buffer[(x, y)].bg == selection).collect();
        x.first().map(|&from| (from, x.len() as u16))
    };
    let shown = cells(&buffer, long, window.x, window.right()).trim_end().chars().count() as u16;
    assert_eq!(
        (band(lead), band(lead + 1), band(long), band(lead - 1)),
        (Some((window.x, 17)), None, Some((window.x, shown)), None)
    );
}

#[test]
fn ctrl_c_copies_the_whole_artifact_byte_for_byte_and_drops_the_selection() {
    let AsSent { mut app, .. } = as_sent();
    ctrl(&mut app, 'c');
    assert_eq!(app.output.last(), Some(&clipboard::copy(ARTIFACT)));
    assert!(app.selected_text().is_none() && app.boxes.len() == 1);
}

fn wrapped_span(sent: &AsSent) -> (u16, std::ops::Range<usize>) {
    let next = cells(&sent.buffer, sent.long + 1, sent.window.x, sent.window.right()).trim_end().to_owned();
    let (from, to) = (ARTIFACT.find("long").unwrap(), ARTIFACT.find(next.as_str()).unwrap() + 3);
    (column_of(&row(&sent.buffer, sent.long), "long"), from..to)
}

#[test]
fn a_drag_across_a_wrap_selects_both_ends_characters_whichever_comes_first() {
    let mut sent = as_sent();
    let (start, span) = wrapped_span(&sent);
    assert_eq!(&ARTIFACT[span.end - 4..span.end - 3], " ", "the wrap consumed a space");
    let (long, x) = (sent.long, sent.window.x + 2);
    assert_eq!(drag_select(&mut sent.app, (x, long + 1), (start, long)), &ARTIFACT[span.clone()]);
    assert_eq!(drag_select(&mut sent.app, (start, long), (x, long + 1)), &ARTIFACT[span]);
}

#[test]
fn a_resize_keeps_the_selected_text_and_it_copies() {
    let mut sent = as_sent();
    let (start, span) = wrapped_span(&sent);
    let (long, x) = (sent.long, sent.window.x + 2);
    drag_select(&mut sent.app, (start, long), (x, long + 1));
    draw(&mut sent.app, 90, 30);
    assert_eq!(sent.app.selected_text(), Some(&ARTIFACT[span.clone()]));
    ctrl(&mut sent.app, 'c');
    assert_eq!(sent.app.output.last(), Some(&clipboard::copy(&ARTIFACT[span])));
}

#[test]
fn another_view_or_the_first_esc_takes_the_selection_down_and_the_next_esc_closes() {
    let AsSent { mut app, .. } = as_sent();
    press(&mut app, &[KeyCode::Tab]);
    assert!(app.selected_text().is_none(), "another view");
    press(&mut app, &[KeyCode::Tab, KeyCode::Tab]);
    ctrl(&mut app, 'a');
    press(&mut app, &[KeyCode::Esc]);
    assert!(app.selected_text().is_none() && app.boxes.len() == 1, "the first esc");
    press(&mut app, &[KeyCode::Esc]);
    assert!(app.boxes.is_empty());
}

#[test]
fn a_drag_in_the_itemization_scrolls_and_selects_past_the_window() {
    let mut app = recorded(&(0..1000).fold(String::new(), |mut text, i| {
        write!(text, "Word {i}. ").unwrap();
        text
    }));
    for key in [KeyCode::Tab, KeyCode::Down, KeyCode::Enter, KeyCode::Enter, KeyCode::Tab] {
        draw(&mut app, 120, 40);
        press(&mut app, &[key]);
    }
    draw(&mut app, 100, 40);
    let window = app.box_areas().2;
    let (x, y) = (window.x + 2, window.y + 8);
    click(&mut app, x, y);
    drag(&mut app, (x, y), (x + 5, y + 2));
    drag(&mut app, (x, y), (x, 39));
    assert!(app.selected_text().is_some_and(|text| text.len() > 1000), "the drag below scrolled and selected");
    let up = |app: &mut App, offset: usize, from: u16, to: u16| {
        itemization(app).reader.offset = offset;
        drag(app, (x, from), (x, to));
        (itemization(app).reader.offset, app.selected_text().unwrap().to_owned())
    };
    let above = up(&mut app, 10, y, window.y);
    assert_eq!(above, up(&mut app, 9, y + 1, window.y + 1), "a drag above scrolls up one and selects to the top row");
    let (offset, text) = up(&mut app, 0, y, window.y);
    assert!(offset == 0 && text.starts_with("rd 0. "), "at the top the view stays and the drag reaches the first row");
}
