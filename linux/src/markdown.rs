//! Notes are Markdown, shown formatted as they are typed: the line with the caret shows its marks,
//! the other lines (all of them once focus leaves) hide them. Headings, lists, checklists, quotes,
//! fenced and inline code, rules, bold, italic, strikethrough, links, pictures. Ctrl B and Ctrl I wrap the
//! selection.

mod code;
pub mod images;

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use gtk4 as gtk;

/// A styled run of one line: first character, one past the last, and the tag's name.
type Span = (usize, usize, &'static str);

/// The spans of one line. `in_fence` carries a ``` block from line to line.
// shortcut: marks don't nest (bold inside italic stays plain); a real parser if notes need it.
fn line_spans(line: &[char], in_fence: &mut bool) -> Vec<Span> {
    let n = line.len();
    let indent = line.iter().take_while(|c| **c == ' ').count();
    let rest = &line[indent..];
    let starts = |text: &str| rest.len() >= text.len() && rest.iter().zip(text.chars()).all(|(a, b)| *a == b);
    if starts("```") {
        *in_fence = !*in_fence;
        return vec![(0, n, "block"), (0, n, "dim")];
    }
    if *in_fence {
        return vec![(0, n, "block")];
    }
    let mut spans = Vec::new();
    let mut from = 0;
    let hashes = line.iter().take_while(|c| **c == '#').count();
    if (1..=6).contains(&hashes) && line.get(hashes) == Some(&' ') {
        spans.push((0, hashes + 1, "hide"));
        spans.push((hashes + 1, n, ["h1", "h2", "h3"][hashes.min(3) - 1]));
        from = hashes + 1;
    } else if starts("> ") {
        spans.push((indent, indent + 2, "hide"));
        spans.push((indent + 2, n, "quote"));
        from = indent + 2;
    } else if rest.len() >= 3 && rest.iter().all(|c| *c == '-') {
        return vec![(0, n, "dim")];
    } else if let Some(prefix) = list_prefix(line) {
        if matches!(rest.first(), Some('-' | '*' | '+')) {
            spans.push((indent, indent + 1, "dim"));
        }
        from = prefix;
        if line[..prefix].ends_with(&[']', ' ']) {
            spans.push((prefix - 4, prefix - 1, "checkbox"));
            if line[prefix - 3] != ' ' {
                spans.push((from, n, "strike"));
                spans.push((from, n, "dim"));
            }
        }
    }
    inline(line, from, &mut spans);
    spans
}

/// How many characters of a list line come before its text (indent, bullet or number, checkbox), so
/// wrapped lines can hang under the text. `None` for other lines.
fn list_prefix(line: &[char]) -> Option<usize> {
    let indent = line.iter().take_while(|c| **c == ' ').count();
    let rest = &line[indent..];
    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    let marker = match rest {
        ['-' | '*' | '+', ' ', ..] => 2,
        _ if digits > 0 && rest.get(digits) == Some(&'.') && rest.get(digits + 1) == Some(&' ') => digits + 2,
        _ => return None,
    };
    let boxed = matches!(rest.get(marker..marker + 4), Some(['[', ' ' | 'x' | 'X', ']', ' ']));
    Some(indent + marker + if boxed { 4 } else { 0 })
}

/// A tag that hangs wrapped lines `width` pixels in, made once per width (a negative indent
/// alone hangs in GTK; a left margin would push the first line in too).
fn hanging_tag(buffer: &gtk::TextBuffer, width: i32) -> String {
    let name = format!("hang-{width}");
    if buffer.tag_table().lookup(&name).is_none() {
        buffer.tag_table().add(&gtk::TextTag::builder().name(&name).indent(-width).build());
    }
    name
}

/// A run between two marks `width` wide; returns where to read on.
fn wrap(spans: &mut Vec<Span>, open: usize, close: usize, width: usize, tag: &'static str) -> usize {
    spans.push((open, open + width, "hide"));
    spans.push((open + width, close, tag));
    spans.push((close, close + width, "hide"));
    close + width
}

/// Code, bold, strikethrough, italic, and links inside a line.
fn inline(line: &[char], from: usize, spans: &mut Vec<Span>) {
    let n = line.len();
    let find = |start: usize, mark: &[char]| {
        (start..n.saturating_sub(mark.len() - 1)).find(|at| line[*at..*at + mark.len()] == *mark)
    };
    let mut i = from;
    while i < n {
        let c = line[i];
        let doubled = line.get(i + 1) == Some(&c);
        let word_before = i > 0 && line[i - 1].is_alphanumeric();
        let next = match c {
            '`' => find(i + 1, &['`']).map(|j| wrap(spans, i, j, 1, "code")),
            '*' | '~' if doubled => find(i + 2, &[c, c])
                .filter(|j| *j > i + 2)
                .map(|j| wrap(spans, i, j, 2, if c == '*' { "bold" } else { "strike" })),
            // An underscore inside a word (snake_case) is not emphasis.
            '*' | '_' if line.get(i + 1).is_some_and(|c| *c != ' ') && !(c == '_' && word_before) => {
                find(i + 1, &[c]).filter(|j| *j > i + 1).map(|j| wrap(spans, i, j, 1, "italic"))
            }
            '!' => images::Link::at(line, i).map(|image| {
                spans.push((image.start, image.start + 2, "hide"));
                spans.push((image.start + 2, image.text_end, "dim"));
                spans.push((image.text_end, image.end, "hide"));
                image.end
            }),
            '[' => find(i + 1, &[']', '(']).and_then(|j| {
                find(j + 2, &[')']).map(|k| {
                    spans.push((i, i + 1, "hide"));
                    spans.push((i + 1, j, "link"));
                    spans.push((j, k + 1, "hide"));
                    k + 1
                })
            }),
            // A bare web address, as pasted from Nextcloud or a browser.
            'h' if !word_before && web_at(line, i) => {
                let end = (i..n).find(|at| line[*at].is_whitespace()).unwrap_or(n);
                spans.push((i, end, "link"));
                Some(end)
            }
            _ => None,
        };
        i = next.unwrap_or(i + 1);
    }
}

fn web_at(line: &[char], at: usize) -> bool {
    ["https://", "http://"].iter().any(|p| line[at..].iter().take(p.len()).copied().eq(p.chars()))
}

/// The web address under `column` of a line: a `[text](url)` link's url, or a bare address. Only
/// http and https, so a note can't make a click run something on this computer.
fn url_at(line: &str, column: usize) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let spans = line_spans(&chars, &mut false);
    let (start, end, _) = spans.into_iter().find(|(s, e, tag)| *tag == "link" && (*s..*e).contains(&column))?;
    let url: String = if chars.get(end..end + 2) == Some(&[']', '(']) {
        let close = (end + 2..chars.len()).find(|at| chars[*at] == ')')?;
        chars[end + 2..close].iter().collect()
    } else {
        chars[start..end].iter().collect()
    };
    let url = url.trim().to_string();
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let uri = glib::Uri::parse(&url, glib::UriFlags::NONE).ok()?;
    (matches!(uri.scheme().as_str(), "https" | "http") && !uri.host()?.is_empty()).then_some(url)
}

fn restyle(view: &images::NotesView, focused: bool, copy: &gtk::Button, images: Option<&Rc<images::Images>>) {
    let buffer = view.buffer();
    let (start, end) = buffer.bounds();
    buffer.remove_all_tags(&start, &end);
    let current = buffer.iter_at_mark(&buffer.get_insert()).line();
    let caret = focused.then_some(current);
    let mut language = String::new();
    let mut has_code = false;
    let mut active = false;
    let mut in_fence = false;
    let mut pictures = Vec::new();
    for (number, line) in buffer.text(&start, &end, true).split('\n').enumerate() {
        let chars: Vec<char> = line.chars().collect();
        if !in_fence
            && let Some(prefix) = list_prefix(&chars)
            && let (Some(from), Some(to)) = (
                buffer.iter_at_line_offset(number as i32, 0),
                buffer.iter_at_line_offset(number as i32, chars.len() as i32),
            )
        {
            // The checkbox is drawn in the code font, so measure the prefix as it shows.
            let text: String = chars[..prefix].iter().collect();
            let layout = view.create_pango_layout(None);
            match text.find('[') {
                Some(at) => layout.set_markup(&format!("{}<tt>{}</tt>", &text[..at], &text[at..])),
                None => layout.set_text(&text),
            }
            buffer.apply_tag_by_name(&hanging_tag(&buffer, layout.pixel_size().0), &from, &to);
        }
        let inside = in_fence;
        let mut spans = line_spans(&chars, &mut in_fence);
        if inside || in_fence {
            has_code = true;
            active |= number as i32 == current;
            if let Some(info) = code::fence(line) {
                language = info.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
            } else {
                code::highlight(&chars, &language, &mut spans);
            }
        } else {
            pictures.extend(images::keys(&chars).into_iter().map(|key| (number as i32, key)));
        }
        for (from, to, tag) in spans {
            if from >= to || (tag == "hide" && caret == Some(number as i32)) {
                continue;
            }
            let ends = (
                buffer.iter_at_line_offset(number as i32, from as i32),
                buffer.iter_at_line_offset(number as i32, to as i32),
            );
            if let (Some(from), Some(to)) = ends {
                buffer.apply_tag_by_name(tag, &from, &to);
            }
        }
    }
    if let Some(images) = images {
        images.show(&pictures);
    }
    copy.set_visible(has_code);
    copy.set_sensitive(active);
}

fn copy_block(view: &gtk::TextView) -> bool {
    let buffer = view.buffer();
    let (start, end) = buffer.bounds();
    let notes = buffer.text(&start, &end, true);
    let current = buffer.iter_at_mark(&buffer.get_insert()).line();
    if let Some(block) = code::block(&notes, current as usize).filter(|s| !s.is_empty()) {
        view.clipboard().set_text(block);
        return true;
    }
    false
}

/// Puts `mark` on both sides of the selection, or takes it off when it is already there.
fn toggle_mark(buffer: &gtk::TextBuffer, mark: &str) {
    let Some((start, end)) = buffer.selection_bounds() else { return };
    let text = buffer.text(&start, &end, true).to_string();
    let inner = text.strip_prefix(mark).and_then(|t| t.strip_suffix(mark));
    let replaced = inner.map(str::to_string).unwrap_or_else(|| format!("{mark}{text}{mark}"));
    let (mut start, mut end) = (start, end);
    buffer.begin_user_action();
    buffer.delete(&mut start, &mut end);
    buffer.insert(&mut start, &replaced);
    buffer.end_user_action();
}

/// What a Markdown editor gives the form it is in.
pub struct Editor {
    /// Copies the code block at the caret.
    pub copy: gtk::Button,
    /// Formats the text again: for pictures whose files came or went.
    pub refresh: Rc<dyn Fn()>,
}

/// Makes a text view a Markdown editor, with the pictures of `source` if there is one.
pub fn attach(view: &images::NotesView, source: Option<images::Source>) -> Editor {
    let button = gtk::Button::with_label("Copy code");
    button.add_css_class("ob-pill");
    button.set_focus_on_click(false);
    button.set_tooltip_text(Some("Copy the code block at the cursor (Ctrl+Shift+C)"));
    let weak = view.downgrade();
    button.connect_clicked(move |_| {
        if let Some(view) = weak.upgrade() {
            copy_block(view.upcast_ref());
        }
    });
    let buffer = view.buffer();
    let gray = gdk::RGBA::new(0.5, 0.5, 0.5, 1.0);
    let dark = gtk::Settings::default().is_some_and(|s| s.is_gtk_application_prefer_dark_theme());
    let tone = |light, night| crate::ui::Rgb::hex(if dark { night } else { light }).unwrap().rgba();
    let tags = [
        gtk::TextTag::builder()
            .name("block")
            .family("monospace")
            .paragraph_background_rgba(&gdk::RGBA::new(0.5, 0.5, 0.5, 0.15)),
        gtk::TextTag::builder().name("keyword").weight(700).foreground_rgba(&tone("552075", "E2B2FF")),
        gtk::TextTag::builder().name("literal").foreground_rgba(&tone("095638", "96F0B7")),
        gtk::TextTag::builder().name("number").foreground_rgba(&tone("843407", "FFC289")),
        gtk::TextTag::builder().name("comment").style(pango::Style::Italic).foreground_rgba(&tone("424A58", "C8CEDB")),
        gtk::TextTag::builder().name("h1").scale(1.45).weight(700),
        gtk::TextTag::builder().name("h2").scale(1.25).weight(700),
        gtk::TextTag::builder().name("h3").scale(1.1).weight(700),
        gtk::TextTag::builder().name("bold").weight(700),
        gtk::TextTag::builder().name("italic").style(pango::Style::Italic),
        gtk::TextTag::builder().name("strike").strikethrough(true),
        gtk::TextTag::builder().name("code").family("monospace").background_rgba(&gdk::RGBA::new(0.5, 0.5, 0.5, 0.18)),
        gtk::TextTag::builder().name("checkbox").family("monospace").weight(700).underline(pango::Underline::Single),
        gtk::TextTag::builder().name("quote").style(pango::Style::Italic).left_margin(14).foreground_rgba(&gray),
        gtk::TextTag::builder().name("link").underline(pango::Underline::Single),
        gtk::TextTag::builder().name("dim").foreground_rgba(&gray),
        gtk::TextTag::builder().name("hide").invisible(true),
    ];
    for tag in tags {
        buffer.tag_table().add(&tag.build());
    }

    let weak = view.downgrade();
    let copy = button.clone();
    let images = source.map(|source| images::Images::attach(view, source));
    let refresh = Rc::new(move || {
        if let Some(view) = weak.upgrade() {
            restyle(&view, view.has_focus(), &copy, images.as_ref());
        }
    });
    let update = refresh.clone();
    buffer.connect_changed(move |_| update());
    let (update, line) = (refresh.clone(), Cell::new(-1));
    buffer.connect_cursor_position_notify(move |buffer| {
        let now = buffer.iter_at_mark(&buffer.get_insert()).line();
        if line.replace(now) != now {
            update();
        }
    });
    let focus = gtk::EventControllerFocus::new();
    let update = refresh.clone();
    focus.connect_enter(move |_| update());
    let update = refresh.clone();
    focus.connect_leave(move |_| update());
    view.add_controller(focus);

    // Only rendered list markers carry this tag. Code samples and ordinary brackets stay editable.
    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    click.connect_released(|gesture, presses, x, y| {
        let Some(view) = gesture.widget().and_downcast::<gtk::TextView>() else { return };
        let buffer = view.buffer();
        if presses != 1
            || !view.is_editable()
            || buffer.has_selection()
            || gesture.current_event_state().intersects(gtk::accelerator_get_default_mod_mask())
        {
            return;
        }
        let (x, y) = view.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
        let Some((mut start, _)) = view.iter_at_position(x, y) else { return };
        let Some(tag) = buffer.tag_table().lookup("checkbox") else { return };
        if !start.has_tag(&tag) {
            return;
        }
        if !start.starts_tag(Some(&tag)) {
            start.backward_to_tag_toggle(Some(&tag));
        }
        start.forward_char();
        let replacement = if start.char() == ' ' { "x" } else { " " };
        let mut end = start;
        end.forward_char();
        buffer.begin_user_action();
        buffer.delete(&mut start, &mut end);
        buffer.insert(&mut start, replacement);
        buffer.end_user_action();
    });
    view.add_controller(click);

    let keys = gtk::EventControllerKey::new();
    let target = buffer.clone();
    keys.connect_key_pressed(move |controller, key, _, mods| {
        if key.to_lower() == gdk::Key::c
            && mods & gtk::accelerator_get_default_mod_mask()
                == gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::SHIFT_MASK
            && let Some(view) = controller.widget().and_downcast::<gtk::TextView>()
            && copy_block(&view)
        {
            return glib::Propagation::Stop;
        }
        let mark = match key.to_lower() {
            gdk::Key::b => "**",
            gdk::Key::i => "*",
            _ => return glib::Propagation::Proceed,
        };
        if !mods.contains(gdk::ModifierType::CONTROL_MASK) {
            return glib::Propagation::Proceed;
        }
        toggle_mark(&target, mark);
        glib::Propagation::Stop
    });
    view.add_controller(keys);

    // Ctrl+click opens a link in the browser; a plain click still just places the caret.
    let click = gtk::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    click.connect_released(|gesture, count, x, y| {
        if count != 1 || !gesture.current_event_state().contains(gdk::ModifierType::CONTROL_MASK) {
            return;
        }
        let Some(target) = gesture.widget().and_downcast::<gtk::TextView>() else { return };
        let (bx, by) = target.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
        let Some((at, _)) = target.iter_at_position(bx, by) else { return };
        let buffer = target.buffer();
        // A URL inside a fenced code block is plain text.
        if !buffer.tag_table().lookup("link").is_some_and(|tag| at.has_tag(&tag)) {
            return;
        }
        let start = buffer.iter_at_line(at.line()).unwrap_or(at);
        let mut end = start;
        end.forward_to_line_end();
        if let Some(url) = url_at(&buffer.text(&start, &end, true), at.line_offset() as usize) {
            let window = target.root().and_downcast::<gtk::Window>();
            gtk::UriLauncher::new(&url).launch(window.as_ref(), gtk::gio::Cancellable::NONE, |_| {});
        }
    });
    view.add_controller(click);
    view.set_tooltip_text(Some("Ctrl+click a link to open it"));
    refresh();
    Editor { copy: button, refresh }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_under_the_pointer_open_only_web_addresses() {
        let line = "Drawing: [frame v3](https://cloud.example/f/42) or https://cloud.example/s/abc end";
        assert_eq!(url_at(line, 12).as_deref(), Some("https://cloud.example/f/42"));
        assert_eq!(url_at(line, 52).as_deref(), Some("https://cloud.example/s/abc"));
        assert_eq!(url_at(line, 2), None);
        assert_eq!(url_at("[run](file:///bin/sh)", 2), None, "no other schemes");
        assert_eq!(url_at("see https://a.b", 1), None);
        assert_eq!(url_at("[bad](https://)", 2), None);
        assert_eq!(url_at("`https://example.org`", 5), None);
        assert_eq!(url_at("İş [çizim](https://example.org)", 4).as_deref(), Some("https://example.org"));
        assert!(spans("Paylaşım: https://x.y/s").contains(&(10, 23, "link")));
    }

    fn spans(line: &str) -> Vec<Span> {
        line_spans(&line.chars().collect::<Vec<_>>(), &mut false)
    }

    #[test]
    fn headings_hide_their_marks() {
        assert_eq!(spans("## Plan"), vec![(0, 3, "hide"), (3, 7, "h2")]);
        assert!(spans("#hashtag").is_empty());
    }

    #[test]
    fn inline_marks() {
        assert_eq!(spans("a **b** c"), vec![(2, 4, "hide"), (4, 5, "bold"), (5, 7, "hide")]);
        assert_eq!(spans("`x`"), vec![(0, 1, "hide"), (1, 2, "code"), (2, 3, "hide")]);
        assert_eq!(spans("[a](u)"), vec![(0, 1, "hide"), (1, 2, "link"), (2, 6, "hide")]);
        assert!(spans("snake_case_name and 2 * 3 * 4").is_empty());
        assert!(spans("an open ** mark").is_empty());
    }

    #[test]
    fn list_lines_know_where_their_text_starts() {
        let prefix = |line: &str| list_prefix(&line.chars().collect::<Vec<_>>());
        assert_eq!(prefix("- item"), Some(2));
        assert_eq!(prefix("  - [x] done"), Some(8));
        assert_eq!(prefix("12. step"), Some(4));
        assert_eq!(prefix("-not a list"), None);
        assert_eq!(prefix("plain"), None);
    }

    #[test]
    fn checkbox_targets_are_confined_to_list_markers() {
        assert!(spans("  + [ ] iş").contains(&(4, 7, "checkbox")));
        assert!(spans("* [X] done").contains(&(6, 10, "strike")));
        assert!(spans("12. [x] test").contains(&(4, 7, "checkbox")));
        for line in ["[ ] plain", "- [a] text", "- [x]word", "`- [ ] example`"] {
            assert!(spans(line).iter().all(|span| span.2 != "checkbox"));
        }
        let mut fence = true;
        assert_eq!(line_spans(&"- [ ] code".chars().collect::<Vec<_>>(), &mut fence), vec![(0, 10, "block")]);
    }

    #[test]
    fn a_picture_shows_its_text_only() {
        assert_eq!(spans("a ![plan](attachments/b.png)"), vec![(2, 4, "hide"), (4, 8, "dim"), (8, 28, "hide")]);
        assert_eq!(spans("wow! [a](b)"), spans("wow. [a](b)"));
    }

    #[test]
    fn checklists_and_fences() {
        assert_eq!(spans("- [x] done"), vec![(0, 1, "dim"), (2, 5, "checkbox"), (6, 10, "strike"), (6, 10, "dim")]);
        let mut fence = false;
        let lines = ["```rust", "let a = *b*;", "```", "*c*"];
        let tags: Vec<Vec<&str>> = lines
            .iter()
            .map(|l| line_spans(&l.chars().collect::<Vec<_>>(), &mut fence).iter().map(|s| s.2).collect())
            .collect();
        assert_eq!(
            tags,
            vec![vec!["block", "dim"], vec!["block"], vec!["block", "dim"], vec!["hide", "italic", "hide"]]
        );
    }
}
