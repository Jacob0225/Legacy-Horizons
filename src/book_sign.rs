//! Book and sign editor overlays (`book_view`, `book_edit`, `book_sign`,
//! `sign_edit`, `hanging_sign_edit`).
//!
//! Horizon's Dec 6 SDK exposes cancellable render/input hooks and a
//! read-only `editor_overlay()` snapshot for these editors, but no way to
//! invoke their stock actions (page turns, Done/Sign saves, caret moves).
//! The replacement therefore redraws at the engine's own hitboxes and
//! leaves input unconsumed, so stock clicks and keys keep working exactly
//! where they did; only the exit-book confirmation consumes input, and it
//! closes through a queued `close_screen()` on the next client tick.
//!
//! Honest gaps vs Legacy4J: hitboxes are the engine's, not Legacy4J's
//! 146-wide panel framing (that needs a fork editor-action API); sign
//! wood/glow/dye are not observable through the snapshot, so sign text is
//! drawn black and an oak sign sprite is only attempted (kept if it
//! loads); BookView styled text is flattened to plain text (colors and
//! click/hover events lost); word wrapping approximates the engine's
//! with the same 114px measure over plain text. Controller field focus
//! for the book page is not re-registered by the redraw.

use super::*;
use mod_api::text::TextContent;

/// Opaque black, the engine book text color.
const BLACK: u32 = 0xFF00_0000;
/// Selection highlight fill (the engine uses an atlas highlight).
const SELECTION: u32 = 0xFFC0_C0C0;
/// Engine transparent-background shade: rgba(16, 16, 16, 160).
const EDITOR_SHADE: u32 = 0xA010_1010;

/// Book sprite/frame height is 192 with the top at y=2.
const BOOK_TOP: f32 = 2.0;
/// Text column inside the frame.
const BOOK_TEXT_X: f32 = 36.0;
const BOOK_TEXT_Y: f32 = BOOK_TOP + 30.0;
const BOOK_TEXT_WIDTH: f32 = 114.0;
const BOOK_LINE_HEIGHT: f32 = 9.0;
const BOOK_LINES: usize = 14;

pub(super) fn is_editor_id(id: &str) -> bool {
    matches!(
        id,
        "book_view" | "book_edit" | "book_sign" | "sign_edit" | "hanging_sign_edit"
    )
}

/// First-seen page texts of one `book_edit` session, mirroring
/// Legacy4J's `initialPages` snapshot as far as the snapshot API allows:
/// only the current page is ever observable, so a page's text is recorded
/// the first tick it is seen and unvisited pages count as unchanged.
/// `dirty` latches once any visited page is seen edited, so edits made
/// on an earlier page still prompt even after turning away from it.
pub(super) struct BookEditTracker {
    initial: Vec<Option<String>>,
    dirty: bool,
}

impl BookEditTracker {
    pub(super) fn new(page_count: usize) -> Self {
        Self {
            initial: vec![None; page_count.max(1)],
            dirty: false,
        }
    }

    pub(super) fn observe(&mut self, page: usize, page_count: usize, text: &str) {
        let needed = page_count.max(page + 1);
        if self.initial.len() < needed {
            self.initial.resize(needed, None);
        }
        match &mut self.initial[page] {
            None => self.initial[page] = Some(text.to_owned()),
            Some(seen) => {
                if seen != text {
                    self.dirty = true;
                }
            }
        }
    }

    pub(super) fn changed(&self, page: usize, text: &str) -> bool {
        self.dirty
            || matches!(self.initial.get(page), Some(Some(seen)) if seen != text)
    }
}

/// Left edge of the engine's 192-wide book frame.
pub(super) fn book_left(width: f32) -> f32 {
    ((width - 192.0) / 2.0).floor()
}

/// Engine page-button hitbox: forward at `left + 116`, back at
/// `left + 43`, y = top + 157, 23x13.
pub(super) fn book_page_button_rect(width: f32, forward: bool) -> [f32; 4] {
    [
        book_left(width) + if forward { 116.0 } else { 43.0 },
        BOOK_TOP + 157.0,
        23.0,
        13.0,
    ]
}

/// Engine book action buttons at y=196, 200 wide split 98/98 (+2 gap).
pub(super) fn book_action_rect(width: f32, right: bool) -> [f32; 4] {
    [
        width / 2.0 + if right { 2.0 } else { -100.0 },
        196.0,
        98.0,
        20.0,
    ]
}

/// The wide Done button of a plain book view.
pub(super) fn book_wide_done_rect(width: f32) -> [f32; 4] {
    [(width - 200.0) / 2.0, 196.0, 200.0, 20.0]
}

/// Engine sign Done button: `width/2 - 100`, `height/4 + 144`, 200x20.
pub(super) fn sign_done_rect(size: [f32; 2]) -> [f32; 4] {
    [
        (size[0].ceil() / 2.0).floor() - 100.0,
        (size[1].ceil() / 4.0).floor() + 144.0,
        200.0,
        20.0,
    ]
}

pub(super) fn sign_line_height(hanging: bool) -> f32 {
    if hanging {
        9.0
    } else {
        10.0
    }
}

pub(super) fn sign_baseline(hanging: bool) -> f32 {
    if hanging {
        125.0
    } else {
        90.0
    }
}

/// The engine's `page_rows`: (start, end) char ranges wrapped at
/// `BOOK_TEXT_WIDTH`, breaking at the last space that fits (consuming
/// that space), at newlines, or mid-word when a word alone overflows.
pub(super) fn page_rows(text: &str, measure: &dyn Fn(&str) -> f32) -> Vec<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let mut rows = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let mut end = chars.len();
        let mut next = chars.len();
        let mut last_space = None;
        for i in start..chars.len() {
            if chars[i] == '\n' {
                end = i;
                next = i + 1;
                break;
            }
            if chars[i] == ' ' {
                last_space = Some(i);
            }
            let slice: String = chars[start..=i].iter().collect();
            if measure(&slice) > BOOK_TEXT_WIDTH {
                match last_space {
                    Some(space) if space > start => {
                        end = space;
                        next = space + 1;
                    }
                    _ => {
                        end = i.max(start + 1);
                        next = end;
                    }
                }
                break;
            }
        }
        rows.push((start, end));
        start = next;
        if start == chars.len() && chars.last() == Some(&'\n') {
            rows.push((chars.len(), chars.len()));
        }
    }
    if rows.is_empty() {
        rows.push((0, 0));
    }
    rows
}

fn row_strings(text: &str, rows: &[(usize, usize)]) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    rows.iter()
        .map(|&(start, end)| chars[start..end].iter().collect())
        .collect()
}

fn chars_slice(text: &str, start: usize, end: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = start.min(chars.len());
    let end = end.min(chars.len()).max(start);
    chars[start..end].iter().collect()
}

/// Engine `caret_on`: x offset of the caret within its row, plus the row.
fn caret_position(
    text: &str,
    rows: &[(usize, usize)],
    cursor: usize,
    measure: &dyn Fn(&str) -> f32,
) -> (f32, usize) {
    for (index, &(start, end)) in rows.iter().enumerate() {
        if cursor <= end || index + 1 == rows.len() {
            let take = cursor.saturating_sub(start).min(end.saturating_sub(start));
            let prefix = chars_slice(text, start, start + take);
            return (measure(&prefix), index);
        }
    }
    (0.0, 0)
}

/// Substitutes `%s` in order and `%1$s`-style positional placeholders.
pub(super) fn format_args(template: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    let mut next = 0;
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut look = chars.clone();
        let mut digits = String::new();
        while matches!(look.peek(), Some(d) if d.is_ascii_digit()) {
            digits.push(look.next().unwrap());
        }
        if !digits.is_empty() && look.next() == Some('$') && look.peek() == Some(&'s') {
            for _ in 0..digits.len() + 2 {
                chars.next();
            }
            match digits.parse::<usize>() {
                Ok(n) if (1..=args.len()).contains(&n) => out.push_str(&args[n - 1]),
                _ => {
                    out.push('%');
                    out.push_str(&digits);
                    out.push_str("$s");
                }
            }
            continue;
        }
        if chars.peek() == Some(&'s') {
            chars.next();
            if next < args.len() {
                out.push_str(&args[next]);
            }
            next += 1;
            continue;
        }
        out.push('%');
    }
    out
}

/// Flattens a component to plain text for wrapping: literals and
/// children in order, translations through the host language (falling
/// back to the component's own fallback), keybinds to their translated
/// action name. Selector/score/NBT/object components resolve to nothing
/// client-side and are dropped. Styling is lost.
pub(super) fn plain_text(host: &dyn ClientHost, text: &Text) -> String {
    fn walk(host: &dyn ClientHost, node: &Text, out: &mut String) {
        match &node.content {
            TextContent::Literal(literal) => out.push_str(literal),
            TextContent::Translatable {
                key,
                fallback,
                arguments,
            } => {
                let mut rendered = String::new();
                for argument in arguments {
                    walk(host, argument, &mut rendered);
                }
                match host.translate(key).or_else(|| fallback.clone()) {
                    Some(template) => {
                        let args: Vec<String> = arguments
                            .iter()
                            .map(|argument| {
                                let mut flat = String::new();
                                walk(host, argument, &mut flat);
                                flat
                            })
                            .collect();
                        out.push_str(&format_args(&template, &args));
                    }
                    None => out.push_str(&rendered),
                }
            }
            TextContent::Keybind(action) => {
                out.push_str(&host.translate(action).unwrap_or_else(|| action.clone()));
            }
            _ => {}
        }
        for child in &node.children {
            walk(host, child, out);
        }
    }
    let mut out = String::new();
    walk(host, text, &mut out);
    out
}

fn book_frame(draw: &mut dyn DrawContext) -> f32 {
    let size = draw.size();
    let left = book_left(size[0]);
    if !draw.sprite(
        "gui/book",
        [0.0, 0.0, 192.0, 192.0],
        [left, BOOK_TOP, 192.0, 192.0],
        None,
    ) {
        // The book texture did not load: a cream page panel in its place.
        draw.fill([left, BOOK_TOP, 192.0, 192.0], 0xFFEE_E3C8);
        draw.fill([left - 1.0, BOOK_TOP - 1.0, 194.0, 1.0], 0xFF10_1010);
        draw.fill([left - 1.0, BOOK_TOP + 192.0, 194.0, 1.0], 0xFF10_1010);
        draw.fill([left - 1.0, BOOK_TOP, 1.0, 193.0], 0xFF10_1010);
        draw.fill([left + 192.0, BOOK_TOP, 1.0, 193.0], 0xFF10_1010);
    }
    left
}

fn draw_page_button(
    draw: &mut dyn DrawContext,
    rect: [f32; 4],
    forward: bool,
    mouse: [f32; 2],
) {
    let name = if forward {
        "gui/sprites/widget/page_forward"
    } else {
        "gui/sprites/widget/page_backward"
    };
    let highlighted = contains(rect, mouse);
    let sprite = if highlighted {
        format!("{name}_highlighted")
    } else {
        name.to_owned()
    };
    if !draw.sprite(&sprite, [0.0, 0.0, 23.0, 13.0], rect, None) {
        draw.text(
            if forward { ">" } else { "<" },
            [rect[0] + 8.0, rect[1] + 2.0],
            BLACK,
            false,
        );
    }
}

fn draw_indicator(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    left: f32,
    page: usize,
    page_count: usize,
) {
    let template = translated_label(host, "book.pageIndicator", "Page %1$s of %2$s");
    let text = format_args(
        &template,
        &[(page + 1).to_string(), page_count.max(1).to_string()],
    );
    let tw = draw.text_width(&text);
    draw.text(&text, [left + 148.0 - tw, BOOK_TOP + 16.0], BLACK, false);
}

fn draw_editor_button(
    draw: &mut dyn DrawContext,
    rect: [f32; 4],
    label: String,
    active: bool,
    mouse: [f32; 2],
) {
    let _ = draw.widget_button(rect, &Text::literal(label), active, contains(rect, mouse));
}

/// Selection highlight rects for one wrapped line range set; drawn
/// behind the text. `origin` is the text column's top-left offset.
fn draw_selection(
    draw: &mut dyn DrawContext,
    text: &str,
    rows: &[(usize, usize)],
    selection: [usize; 2],
    origin_x: f32,
    origin_y: f32,
) {
    let (a, b) = (
        selection[0].min(selection[1]),
        selection[0].max(selection[1]),
    );
    if a == b {
        return;
    }
    for (index, &(start, end)) in rows.iter().take(BOOK_LINES).enumerate() {
        let from = a.max(start);
        let to = b.min(end);
        if from >= to {
            continue;
        }
        let pre = chars_slice(text, start, from);
        let selected = chars_slice(text, from, to);
        let x = origin_x + draw.text_width(&pre);
        draw.fill(
            [x, origin_y - 1.0 + index as f32 * BOOK_LINE_HEIGHT, draw.text_width(&selected), BOOK_LINE_HEIGHT],
            SELECTION,
        );
    }
}

fn draw_book_view(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    page: usize,
    page_count: usize,
    plain: &str,
    can_take: bool,
) {
    let size = event.draw.size();
    let mouse = event.screen.mouse;
    let left = book_frame(event.draw);
    draw_indicator(host, event.draw, left, page, page_count);
    let rows = page_rows(plain, &|s: &str| event.draw.text_width(s));
    for (index, line) in row_strings(plain, &rows).iter().take(BOOK_LINES).enumerate() {
        event.draw.text(
            line,
            [left + BOOK_TEXT_X, BOOK_TEXT_Y + index as f32 * BOOK_LINE_HEIGHT],
            BLACK,
            false,
        );
    }
    if page > 0 {
        draw_page_button(event.draw, book_page_button_rect(size[0], false), false, mouse);
    }
    if page + 1 < page_count {
        draw_page_button(event.draw, book_page_button_rect(size[0], true), true, mouse);
    }
    if can_take {
        draw_editor_button(
            event.draw,
            book_action_rect(size[0], false),
            translated_label(host, "gui.done", "Done"),
            true,
            mouse,
        );
        draw_editor_button(
            event.draw,
            book_action_rect(size[0], true),
            translated_label(host, "lectern.take_book", "Take Book"),
            true,
            mouse,
        );
    } else {
        draw_editor_button(
            event.draw,
            book_wide_done_rect(size[0]),
            translated_label(host, "gui.done", "Done"),
            true,
            mouse,
        );
    }
}

fn draw_book_edit(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    page: usize,
    page_count: usize,
    text: &str,
    selection: [usize; 2],
) {
    let size = event.draw.size();
    let mouse = event.screen.mouse;
    let left = book_frame(event.draw);
    draw_indicator(host, event.draw, left, page, page_count);
    let rows = page_rows(text, &|s: &str| event.draw.text_width(s));
    draw_selection(
        event.draw,
        text,
        &rows,
        selection,
        left + BOOK_TEXT_X,
        BOOK_TEXT_Y,
    );
    for (index, line) in row_strings(text, &rows).iter().take(BOOK_LINES).enumerate() {
        event.draw.text(
            line,
            [left + BOOK_TEXT_X, BOOK_TEXT_Y + index as f32 * BOOK_LINE_HEIGHT],
            BLACK,
            false,
        );
    }
    let (caret_x, caret_row) =
        caret_position(text, &rows, selection[0], &|s: &str| event.draw.text_width(s));
    if caret_row < BOOK_LINES {
        event.draw.fill(
            [
                left + BOOK_TEXT_X + caret_x,
                BOOK_TEXT_Y - 1.0 + caret_row as f32 * BOOK_LINE_HEIGHT,
                1.0,
                9.0,
            ],
            BLACK,
        );
    }
    if page > 0 {
        draw_page_button(event.draw, book_page_button_rect(size[0], false), false, mouse);
    }
    // The editor always offers a forward page (it adds one when needed).
    draw_page_button(event.draw, book_page_button_rect(size[0], true), true, mouse);
    draw_editor_button(
        event.draw,
        book_action_rect(size[0], false),
        translated_label(host, "book.signButton", "Sign"),
        true,
        mouse,
    );
    draw_editor_button(
        event.draw,
        book_action_rect(size[0], true),
        translated_label(host, "gui.done", "Done"),
        true,
        mouse,
    );
}

fn draw_book_sign(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    title: &str,
    author: &str,
    selection: [usize; 2],
) {
    let size = event.draw.size();
    let mouse = event.screen.mouse;
    let left = book_frame(&mut *event.draw);
    let column_x = left + BOOK_TEXT_X;
    let draw = &mut *event.draw;

    let heading = translated_label(host, "book.editTitle", "Enter Book Title:");
    let heading_width = draw.text_width(&heading);
    draw.text(
        &heading,
        [column_x + (BOOK_TEXT_WIDTH - heading_width) / 2.0, 34.0],
        BLACK,
        false,
    );

    let title_width = draw.text_width(title);
    let title_x = column_x + ((BOOK_TEXT_WIDTH - title_width) / 2.0).floor();
    let (a, b) = (
        selection[0].min(selection[1]),
        selection[0].max(selection[1]),
    );
    if a != b {
        let pre = chars_slice(title, 0, a);
        let selected = chars_slice(title, a, b);
        draw.fill(
            [
                title_x + draw.text_width(&pre),
                49.0,
                draw.text_width(&selected),
                11.0,
            ],
            SELECTION,
        );
    }
    draw.text(title, [title_x, 50.0], BLACK, false);
    let caret_pre = chars_slice(title, 0, selection[0]);
    draw.fill(
        [title_x + draw.text_width(&caret_pre), 49.0, 1.0, 9.0],
        BLACK,
    );

    let by_template = translated_label(host, "book.byAuthor", "by %1$s");
    let by = format_args(&by_template, &[author.to_owned()]);
    let by_width = draw.text_width(&by);
    draw.text(
        &by,
        [column_x + (BOOK_TEXT_WIDTH - by_width) / 2.0, 60.0],
        0xFF40_4040,
        false,
    );

    let warning = translated_label(
        host,
        "book.finalizeWarning",
        "Note! When you sign the book, it will no longer be editable.",
    );
    let rows = page_rows(&warning, &|s: &str| draw.text_width(s));
    for (index, line) in row_strings(&warning, &rows).iter().take(BOOK_LINES).enumerate() {
        draw.text(
            line,
            [column_x, 82.0 + index as f32 * BOOK_LINE_HEIGHT],
            BLACK,
            false,
        );
    }

    draw_editor_button(
        draw,
        book_action_rect(size[0], false),
        translated_label(host, "book.finalizeButton", "Sign and Close"),
        !title.trim().is_empty(),
        mouse,
    );
    draw_editor_button(
        draw,
        book_action_rect(size[0], true),
        translated_label(host, "gui.cancel", "Cancel"),
        true,
        mouse,
    );
}

fn draw_sign(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    lines: &[String; 4],
    line: usize,
    selection: [usize; 2],
    hanging: bool,
) {
    let size = event.draw.size();
    let mouse = event.screen.mouse;
    let draw = &mut *event.draw;
    let (key, fallback) = if hanging {
        ("hanging_sign.edit", "Edit Hanging Sign Message")
    } else {
        ("sign.edit", "Edit Sign Message")
    };
    let title = translated_label(host, key, fallback);
    let title_width = draw.text_width(&title);
    draw.text(
        &title,
        [(size[0] - title_width) / 2.0, 40.0],
        0xFFFF_FFFF,
        true,
    );

    let cx = size[0] / 2.0;
    let baseline = sign_baseline(hanging);
    let line_height = sign_line_height(hanging);
    let midpoint = (4.0 * line_height / 2.0).floor();
    let top_y = baseline - midpoint;
    // The snapshot does not say which wood the sign is; try the common
    // oak sprite (the engine scales the same way) and fall back to
    // drawing the lines on the shade alone.
    if hanging {
        let _ = draw.sprite(
            "gui/hanging_signs/oak",
            [0.0, 0.0, 16.0, 16.0],
            [cx - 36.0, 112.0, 72.0, 72.0],
            None,
        );
    } else {
        let _ = draw.sprite(
            "gui/signs/oak",
            [0.0, 0.0, 24.0, 26.0],
            [cx - 12.0 * 3.9, 90.0 + 27.0 - 13.0 * 3.9, 24.0 * 3.9, 26.0 * 3.9],
            None,
        );
    }

    for (index, shown) in lines.iter().enumerate() {
        let text_width = draw.text_width(shown);
        let x = cx - (text_width as i32 / 2) as f32;
        let y = top_y + index as f32 * line_height;
        if index == line {
            let (a, b) = (
                selection[0].min(selection[1]),
                selection[0].max(selection[1]),
            );
            if a != b {
                let pre = chars_slice(shown, 0, a);
                let selected = chars_slice(shown, a, b);
                draw.fill(
                    [x + draw.text_width(&pre), y, draw.text_width(&selected), line_height],
                    SELECTION,
                );
            }
        }
        draw.text(shown, [x, y], BLACK, false);
        if index == line {
            let caret_pre = chars_slice(shown, 0, selection[0]);
            draw.fill(
                [x + draw.text_width(&caret_pre), y, 1.0, line_height],
                BLACK,
            );
        }
    }

    draw_editor_button(
        draw,
        sign_done_rect(size),
        translated_label(host, "gui.done", "Done"),
        true,
        mouse,
    );
}

/// Legacy4J's exit-book confirmation (`legacy.menu.exit_book`), mirrored
/// on the existing 230x145 confirmation panel. Enter/OK discards through
/// the queued close; Escape/Cancel resumes editing.
pub(super) fn draw_book_exit_confirmation(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
) {
    let size = event.draw.size();
    let panel = [
        ((size[0] - 230.0) / 2.0).floor(),
        ((size[1] - 145.0) / 2.0).floor(),
        230.0,
        145.0,
    ];
    event.draw.fill([0.0, 0.0, size[0], size[1]], 0x7800_0000);
    play_menu::bevel(event.draw, panel, false);
    let title = translated_label(host, "legacy.menu.exit_book", "Exit Book");
    event.draw.text(
        &title,
        [panel[0] + 15.0, panel[1] + 15.0],
        0xFF48_4848,
        false,
    );
    let message = translated_label(
        host,
        "legacy.menu.exit_book_message",
        "Are you sure you want to exit this book and lose the changes you've made?",
    );
    for (index, line) in wrap_text(event, &message, 200.0).iter().enumerate() {
        event.draw.text(
            line,
            [panel[0] + 15.0, panel[1] + 35.0 + index as f32 * 12.0],
            0xFF48_4848,
            false,
        );
    }
    for (index, (key, fallback)) in [("gui.cancel", "Cancel"), ("gui.ok", "OK")].iter().enumerate() {
        let rect = confirmation_button_rect(size, index);
        draw_editor_button(
            event.draw,
            rect,
            translated_label(host, key, fallback),
            true,
            event.screen.mouse,
        );
    }
}

pub(super) fn draw_editor(
    host: &dyn ClientHost,
    event: &mut ScreenRenderPostEvent<'_>,
    overlay: &EditorOverlayView,
    confirming: bool,
) {
    let size = event.draw.size();
    event.draw.fill([0.0, 0.0, size[0], size[1]], EDITOR_SHADE);
    match overlay {
        EditorOverlayView::BookView {
            page,
            page_count,
            text,
            can_take,
            ..
        } => {
            let plain = text
                .as_ref()
                .map(|component| plain_text(host, component))
                .unwrap_or_default();
            draw_book_view(host, event, *page, *page_count, &plain, *can_take);
        }
        EditorOverlayView::BookEdit {
            page,
            page_count,
            text,
            selection,
        } => draw_book_edit(host, event, *page, *page_count, text, *selection),
        EditorOverlayView::BookSign {
            title,
            author,
            selection,
        } => draw_book_sign(host, event, title, author, *selection),
        EditorOverlayView::Sign {
            lines,
            line,
            selection,
            hanging,
            ..
        } => draw_sign(host, event, lines, *line, *selection, *hanging),
        _ => {}
    }
    if confirming && matches!(overlay, EditorOverlayView::BookEdit { .. }) {
        draw_book_exit_confirmation(host, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_ids_cover_all_five_overlays() {
        for id in [
            "book_view",
            "book_edit",
            "book_sign",
            "sign_edit",
            "hanging_sign_edit",
        ] {
            assert!(is_editor_id(id), "{id}");
        }
        assert!(!is_editor_id("inventory"));
        assert!(!is_editor_id("paused"));
    }

    #[test]
    fn book_hitboxes_match_engine_measurements() {
        // 427x334 window: frame left ((427-192)/2).floor() = 117.
        assert_eq!(book_left(427.0), 117.0);
        assert_eq!(book_page_button_rect(427.0, false), [160.0, 159.0, 23.0, 13.0]);
        assert_eq!(book_page_button_rect(427.0, true), [233.0, 159.0, 23.0, 13.0]);
        assert_eq!(book_action_rect(427.0, false), [113.5, 196.0, 98.0, 20.0]);
        assert_eq!(book_action_rect(427.0, true), [215.5, 196.0, 98.0, 20.0]);
        assert_eq!(book_wide_done_rect(427.0), [113.5, 196.0, 200.0, 20.0]);
    }

    #[test]
    fn sign_done_matches_engine_measurements() {
        // done_button(427, 334) = (113, 227) in the engine's own test.
        assert_eq!(sign_done_rect([427.0, 334.0]), [113.0, 227.0, 200.0, 20.0]);
        assert_eq!(sign_line_height(false), 10.0);
        assert_eq!(sign_line_height(true), 9.0);
        assert_eq!(sign_baseline(false), 90.0);
        assert_eq!(sign_baseline(true), 125.0);
    }

    #[test]
    fn page_rows_wrap_break_and_split_like_the_engine() {
        // 10px per char against the 114px column.
        let measure = |s: &str| s.chars().count() as f32 * 10.0;
        assert_eq!(
            page_rows("aaaa bbbb cccc", &measure),
            [(0, 9), (10, 14)],
            "breaks at the last fitting space and consumes it"
        );
        assert_eq!(page_rows("ab\ncd", &measure), [(0, 2), (3, 5)]);
        assert_eq!(
            page_rows("ab\n", &measure),
            [(0, 2), (3, 3)],
            "a trailing newline leaves a final empty row"
        );
        assert_eq!(
            page_rows("abcdefghijklmnopqrst", &measure),
            [(0, 11), (11, 20)],
            "an overlong word splits mid-word"
        );
        assert_eq!(page_rows("", &measure), [(0, 0)]);
    }

    #[test]
    fn tracker_records_first_seen_pages_and_latches_dirty() {
        let mut tracker = BookEditTracker::new(2);
        tracker.observe(0, 2, "hello");
        assert!(!tracker.changed(0, "hello"));
        tracker.observe(0, 2, "hello!");
        assert!(tracker.changed(0, "hello!"));
        // Reverting the text does not unlatch: the prompt errs safe.
        tracker.observe(0, 2, "hello");
        assert!(tracker.changed(0, "hello"));
        // An unvisited page has no baseline and never prompts by itself;
        // once seen, its own edits are caught through the current page.
        let mut fresh = BookEditTracker::new(3);
        fresh.observe(2, 3, "page three");
        assert!(!fresh.changed(2, "page three"));
        assert!(fresh.changed(2, "page 3"));
        assert!(!fresh.changed(1, "never seen"));
    }

    #[test]
    fn format_args_substitutes_sequential_and_positional() {
        let args = vec!["one".to_owned(), "two".to_owned()];
        assert_eq!(format_args("%s and %s", &args), "one and two");
        assert_eq!(format_args("Page %1$s of %2$s", &args), "Page one of two");
        assert_eq!(format_args("%2$s/%1$s", &args), "two/one");
        assert_eq!(format_args("plain", &args), "plain");
        assert_eq!(format_args("%9$s", &args), "%9$s");
    }
}
