//! Pictures in notes. `![text](attachments/key)` shows the item's attached picture under its line;
//! pasting or dropping one attaches it and writes that line. The text stays plain Markdown: the
//! pictures are drawn in room left below their lines, never put in the buffer. Anything else a note names
//! (a web address, another path) is not loaded.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt;
use gtk::{gdk, gio, glib, graphene};
use gtk4 as gtk;

const MAX_HEIGHT: i32 = 240;
/// Larger pictures are read at about this many pixels a side: sharp at any panel width.
const READ_AT: i32 = 1200;
const GAP: i32 = 6;
const CORNER: f32 = 6.0;

type Find = dyn Fn(&str) -> Option<PathBuf>;
type Add = dyn Fn(&Path, Option<&str>) -> Option<String>;

/// What the notes ask of the item they belong to.
pub struct Source {
    /// The file of the item's attached picture with this storage key.
    pub find: Box<Find>,
    /// Attaches a file, under a name of its own if given, and answers with its storage key.
    pub add: Box<Add>,
    /// Saves the notes: after a paste, so no refresh can bring back the text from before it.
    pub save: Box<dyn Fn()>,
    pub open: Box<dyn Fn(&Path)>,
    pub error: Box<dyn Fn(&str)>,
}

struct Shown {
    key: String,
    path: PathBuf,
    texture: gdk::Texture,
    mark: gtk::TextMark,
}

mod notes_view {
    use std::cell::OnceCell;
    use std::rc::Weak;

    use gtk::subclass::prelude::*;
    use gtk::{glib, gsk, prelude::*};
    use gtk4 as gtk;

    use super::Images;

    /// A text view that draws the pictures of its notes, wherever their lines are by then.
    #[derive(Default)]
    pub struct NotesView {
        pub images: OnceCell<Weak<Images>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for NotesView {
        const NAME: &'static str = "OpenBoardNotesView";
        type Type = super::NotesView;
        type ParentType = gtk::TextView;
    }

    impl ObjectImpl for NotesView {}
    impl WidgetImpl for NotesView {}
    impl TextViewImpl for NotesView {
        fn snapshot_layer(&self, layer: gtk::TextViewLayer, snapshot: gtk::Snapshot) {
            self.parent_snapshot_layer(layer, snapshot.clone());
            let Some(images) = self.images.get().and_then(Weak::upgrade) else { return };
            if layer == gtk::TextViewLayer::AboveText {
                for (texture, area) in images.placed() {
                    snapshot.push_rounded_clip(&gsk::RoundedRect::from_rect(area, super::CORNER));
                    snapshot.append_scaled_texture(&texture, gsk::ScalingFilter::Trilinear, &area);
                    snapshot.pop();
                }
            }
        }
    }
}

glib::wrapper! {
    pub struct NotesView(ObjectSubclass<notes_view::NotesView>)
        @extends gtk::TextView, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Scrollable;
}

impl NotesView {
    pub fn new() -> Self {
        glib::Object::new()
    }
}

pub struct Images {
    view: glib::WeakRef<NotesView>,
    source: Source,
    shown: RefCell<Vec<Shown>>,
    /// What leaves room below their lines, for a view this wide.
    tags: RefCell<Vec<gtk::TextTag>>,
    width: Cell<i32>,
}

/// An image in a line: first character, one past the last, and its text and address between them.
#[derive(Debug, PartialEq)]
pub struct Link {
    pub start: usize,
    pub text_end: usize,
    pub end: usize,
}

impl Link {
    pub fn at(line: &[char], start: usize) -> Option<Self> {
        if line.get(start..start + 2)? != ['!', '['] {
            return None;
        }
        let text_end = (start + 2..line.len()).find(|at| line[*at] == ']')?;
        if line.get(text_end + 1) != Some(&'(') {
            return None;
        }
        let close = (text_end + 2..line.len()).find(|at| line[*at] == ')')?;
        Some(Self { start, text_end, end: close + 1 })
    }

    /// The storage key it names, if it names an attachment.
    fn key(&self, line: &[char]) -> Option<String> {
        let address: String = line[self.text_end + 2..self.end - 1].iter().collect();
        let key = address.trim().strip_prefix("attachments/")?;
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '.';
        (!key.is_empty() && !key.starts_with('.') && key.chars().all(plain)).then(|| key.to_string())
    }
}

/// The storage keys of the pictures in a line, in order. Code spans hold none.
pub fn keys(line: &[char]) -> Vec<String> {
    let mut keys = Vec::new();
    let mut i = 0;
    while i < line.len() {
        if line[i] == '`'
            && let Some(close) = (i + 1..line.len()).find(|at| line[*at] == '`')
        {
            i = close + 1;
        } else if let Some(link) = Link::at(line, i) {
            keys.extend(link.key(line));
            i = link.end;
        } else {
            i += 1;
        }
    }
    keys
}

/// The Markdown for an attached picture, with the file's name as its text.
fn markdown(name: &str, key: &str) -> String {
    let stem = Path::new(name).file_stem().and_then(|stem| stem.to_str()).unwrap_or("Image");
    let text: String = stem
        .chars()
        .map(|c| match c {
            '[' => '(',
            ']' => ')',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    format!("![{}](attachments/{key})", text.trim())
}

/// The size a picture shows at: its own, or smaller to fit.
fn fitted((width, height): (i32, i32), room: i32) -> (i32, i32) {
    let (w, h) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let scale = (f64::from(room.max(40)) / w).min(f64::from(MAX_HEIGHT) / h).min(1.0);
    (((w * scale).round() as i32).max(1), ((h * scale).round() as i32).max(1))
}

fn is_picture(path: &Path) -> bool {
    let name = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    ["png", "jpg", "jpeg", "gif", "webp", "bmp"].contains(&name.as_str())
}

fn load(path: &Path) -> Option<gdk::Texture> {
    let (_, width, height) = gtk::gdk_pixbuf::Pixbuf::file_info(path)?;
    let pixbuf = if width.max(height) > READ_AT {
        gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, READ_AT, READ_AT, true)
    } else {
        gtk::gdk_pixbuf::Pixbuf::from_file(path)
    }
    .ok()?;
    let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
    Some(gdk::Texture::for_pixbuf(&pixbuf))
}

impl Images {
    pub fn attach(view: &NotesView, source: Source) -> Rc<Self> {
        let images = Rc::new(Self {
            view: view.downgrade(),
            source,
            shown: RefCell::default(),
            tags: RefCell::default(),
            width: Cell::new(0),
        });
        let _ = view.imp().images.set(Rc::downgrade(&images));

        let weak = Rc::downgrade(&images);
        view.connect_paste_clipboard(move |view| {
            let Some(images) = weak.upgrade() else { return };
            let formats = view.clipboard().formats();
            if !view.is_editable() {
                return;
            }
            if formats.contains_type(gdk::FileList::static_type()) {
                view.stop_signal_emission_by_name("paste-clipboard");
                images.paste_files();
            } else if formats.contains_type(gdk::Texture::static_type())
                && !formats.contains_type(glib::types::Type::STRING)
            {
                view.stop_signal_emission_by_name("paste-clipboard");
                images.paste_picture();
            }
        });

        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        drop.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&images);
        drop.connect_drop(move |_, value, x, y| {
            let (Some(images), Ok(files)) = (weak.upgrade(), value.get::<gdk::FileList>()) else { return false };
            let Some(view) = images.view.upgrade() else { return false };
            let (x, y) = view.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
            // Below the line it lands on, not in the middle of a word.
            if let Some((mut at, _)) = view.iter_at_position(x, y) {
                if !at.starts_line() && !at.ends_line() {
                    at.forward_to_line_end();
                }
                view.buffer().place_cursor(&at);
            }
            images.add_files(&files.files())
        });
        view.add_controller(drop);

        // Pictures fit the width, which is known once the view is laid out.
        let weak = Rc::downgrade(&images);
        view.connect_hadjustment_notify(move |view| {
            let (Some(_), Some(adjustment)) = (weak.upgrade(), view.hadjustment()) else { return };
            let weak = weak.clone();
            adjustment.connect_page_size_notify(move |_| {
                let weak = weak.clone();
                glib::idle_add_local_once(move || {
                    let Some(images) = weak.upgrade() else { return };
                    if images.view.upgrade().is_some_and(|view| images.width.get() != room(&view)) {
                        images.make_room();
                    }
                });
            });
        });

        let motion = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&images);
        motion.connect_motion(move |motion, x, y| {
            let over = weak.upgrade().is_some_and(|images| images.under(x, y).is_some());
            if let Some(view) = motion.widget() {
                view.set_cursor_from_name(Some(if over { "pointer" } else { "text" }));
            }
        });
        view.add_controller(motion);
        let click = gtk::GestureClick::new();
        click.set_button(gdk::BUTTON_PRIMARY);
        click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&images);
        click.connect_pressed(move |gesture, _, x, y| {
            let Some(images) = weak.upgrade() else { return };
            if let Some(path) = images.under(x, y) {
                gesture.set_state(gtk::EventSequenceState::Claimed);
                (images.source.open)(&path);
            }
        });
        view.add_controller(click);
        images
    }

    /// Shows the pictures of `lines` (each a line's number and a storage key) and leaves room for
    /// them below. Runs after every change, so a picture already showing isn't read again.
    pub fn show(&self, lines: &[(i32, String)]) {
        let Some(view) = self.view.upgrade() else { return };
        let buffer = view.buffer();
        let mut before = self.shown.take();
        let mut now: Vec<Shown> = Vec::new();
        for (line, key) in lines {
            let Some(at) = buffer.iter_at_line(*line) else { continue };
            if let Some(i) = before.iter().position(|shown| shown.key == *key && shown.path.is_file()) {
                let shown = before.swap_remove(i);
                buffer.move_mark(&shown.mark, &at);
                now.push(shown);
                continue;
            }
            let Some(path) = (self.source.find)(key) else { continue };
            let Some(texture) = load(&path) else { continue };
            now.push(Shown { key: key.clone(), path, texture, mark: buffer.create_mark(None, &at, true) });
        }
        for gone in before {
            buffer.delete_mark(&gone.mark);
        }
        self.shown.replace(now);
        self.make_room();
    }

    /// The pictures with their lines and the size each shows at, in order.
    fn sized(&self, view: &NotesView) -> Vec<(i32, (i32, i32))> {
        let (buffer, room) = (view.buffer(), room(view));
        let shown = self.shown.borrow();
        let line = |shown: &Shown| buffer.iter_at_mark(&shown.mark).line();
        shown.iter().map(|s| (line(s), fitted((s.texture.width(), s.texture.height()), room))).collect()
    }

    /// Leaves room below each line for its pictures.
    fn make_room(&self) {
        let Some(view) = self.view.upgrade() else { return };
        let buffer = view.buffer();
        self.width.set(room(&view));
        for tag in self.tags.take() {
            buffer.remove_tag(&tag, &buffer.start_iter(), &buffer.end_iter());
        }
        for pictures in self.sized(&view).chunk_by(|a, b| a.0 == b.0) {
            let height = GAP + pictures.iter().map(|(_, (_, height))| height + GAP).sum::<i32>();
            let Some(from) = buffer.iter_at_line(pictures[0].0) else { continue };
            let mut to = from;
            to.forward_to_line_end();
            let name = format!("room-{height}");
            let tag = buffer.tag_table().lookup(&name).unwrap_or_else(|| {
                let tag = gtk::TextTag::builder().name(&name).pixels_below_lines(height).build();
                buffer.tag_table().add(&tag);
                tag
            });
            buffer.apply_tag(&tag, &from, &to);
            self.tags.borrow_mut().push(tag);
        }
        view.queue_draw();
    }

    /// Where the pictures are, in the coordinates of the text.
    fn areas(&self) -> Vec<graphene::Rect> {
        let Some(view) = self.view.upgrade() else { return Vec::new() };
        let mut areas = Vec::new();
        for pictures in self.sized(&view).chunk_by(|a, b| a.0 == b.0) {
            let Some(at) = view.buffer().iter_at_line(pictures[0].0) else { return Vec::new() };
            let (y, height) = view.line_yrange(&at);
            let mut top = y + height - pictures.iter().map(|(_, (_, height))| height + GAP).sum::<i32>();
            for (_, (width, height)) in pictures {
                areas.push(graphene::Rect::new(0.0, top as f32, *width as f32, *height as f32));
                top += height + GAP;
            }
        }
        areas
    }

    fn placed(&self) -> Vec<(gdk::Texture, graphene::Rect)> {
        self.shown.borrow().iter().map(|shown| shown.texture.clone()).zip(self.areas()).collect()
    }

    /// The file of the picture at a point of the view.
    fn under(&self, x: f64, y: f64) -> Option<PathBuf> {
        let (x, y) = self.view.upgrade()?.window_to_buffer_coords(gtk::TextWindowType::Widget, x as i32, y as i32);
        let point = graphene::Point::new(x as f32, y as f32);
        let at = self.areas().iter().position(|area| area.contains_point(&point))?;
        Some(self.shown.borrow().get(at)?.path.clone())
    }

    fn paste_picture(self: &Rc<Self>) {
        let Some(view) = self.view.upgrade() else { return };
        let images = self.clone();
        view.clipboard().read_texture_async(gio::Cancellable::NONE, move |texture| {
            let texture = match texture {
                Ok(Some(texture)) => texture,
                Ok(None) => return,
                Err(error) => return (images.source.error)(&format!("Couldn't paste the picture: {error}")),
            };
            let stamp = glib::DateTime::now_local().and_then(|now| now.format("%Y%m%d-%H%M%S"));
            let name = format!("pasted-image-{}.png", stamp.map_or_else(|_| "0".into(), |s| s.to_string()));
            let temporary = std::env::temp_dir().join(format!("openboard-paste-{}.png", glib::uuid_string_random()));
            if let Err(error) = texture.save_to_png(&temporary) {
                return (images.source.error)(&format!("Couldn't paste the picture: {error}"));
            }
            let key = (images.source.add)(&temporary, Some(&name));
            let _ = std::fs::remove_file(&temporary);
            if let Some(key) = key {
                images.insert(&[format!("![Pasted image](attachments/{key})")]);
            }
        });
    }

    fn paste_files(self: &Rc<Self>) {
        let Some(view) = self.view.upgrade() else { return };
        let images = self.clone();
        let list = gdk::FileList::static_type();
        view.clipboard().read_value_async(list, glib::Priority::DEFAULT, gio::Cancellable::NONE, move |value| {
            match value.map(|value| value.get::<gdk::FileList>()) {
                Ok(Ok(files)) => {
                    images.add_files(&files.files());
                }
                Ok(Err(_)) => {}
                Err(error) => (images.source.error)(&format!("Couldn't paste the files: {error}")),
            }
        });
    }

    /// Attaches the files and writes a line for each picture among them.
    fn add_files(&self, files: &[gio::File]) -> bool {
        let mut lines = Vec::new();
        for file in files {
            let Some(path) = file.path() else {
                (self.source.error)(&format!("Couldn't attach {}: only local files are supported.", file.uri()));
                continue;
            };
            if let Some(key) = (self.source.add)(&path, None)
                && is_picture(&path)
            {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("Image");
                lines.push(markdown(name, &key));
            }
        }
        self.insert(&lines);
        true
    }

    /// Writes `lines` at the caret, each on a line of its own, and goes on below them.
    fn insert(&self, lines: &[String]) {
        let Some(view) = self.view.upgrade().filter(|_| !lines.is_empty()) else { return };
        let buffer = view.buffer();
        buffer.begin_user_action();
        buffer.delete_selection(true, true);
        let mut at = buffer.iter_at_mark(&buffer.get_insert());
        let before = if at.starts_line() { "" } else { "\n" };
        let after = if at.ends_line() && !at.is_end() { "" } else { "\n" };
        buffer.insert(&mut at, &format!("{before}{}{after}", lines.join("\n")));
        buffer.end_user_action();
        (self.source.save)();
        // Once there is room for the pictures.
        glib::timeout_add_local_once(std::time::Duration::from_millis(50), move || {
            view.scroll_mark_onscreen(&view.buffer().get_insert());
        });
    }
}

/// How wide a picture can be.
fn room(view: &NotesView) -> i32 {
    view.visible_rect().width().max(200) - GAP
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "0123456789abcdef0123456789abcdef.png";

    fn found(line: &str) -> Vec<String> {
        keys(&line.chars().collect::<Vec<_>>())
    }

    #[test]
    fn finds_attached_pictures_in_a_line() {
        assert_eq!(found(&format!("![Plan](attachments/{KEY})")), [KEY]);
        assert_eq!(found(&format!("Önce ![a](attachments/{KEY}) sonra ![](attachments/b.jpg)!")), [KEY, "b.jpg"]);
    }

    #[test]
    fn nothing_else_a_note_names_is_loaded() {
        for line in [
            "![x](https://example.com/a.png)",
            "![x](file:///etc/a.png)",
            "![x](/etc/a.png)",
            "![x](attachments/../a.png)",
            "![x](attachments/deep/a.png)",
            "![x](attachments/)",
            "![x](attachments/.hidden)",
            "[x](attachments/a.png)",
            "`![x](attachments/a.png)`",
            "![x](attachments/a.png",
            "![x] (attachments/a.png)",
        ] {
            assert_eq!(found(line), Vec::<String>::new(), "{line}");
        }
    }

    #[test]
    fn a_files_name_is_the_text_of_its_picture() {
        assert_eq!(markdown("Floor plan [v2].png", KEY), format!("![Floor plan (v2)](attachments/{KEY})"));
        assert_eq!(found(&markdown("a]b.png", KEY)), [KEY]);
    }

    #[test]
    fn pictures_shrink_to_fit_and_never_grow() {
        assert_eq!(fitted((100, 50), 320), (100, 50));
        assert_eq!(fitted((1600, 900), 320), (320, 180));
        assert_eq!(fitted((900, 1600), 320), (135, 240));
        assert_eq!(fitted((5000, 1), 320), (320, 1));
    }

    #[test]
    fn only_pictures_get_a_line() {
        assert!(is_picture(Path::new("/tmp/A.PNG")) && is_picture(Path::new("b.jpeg")));
        assert!(!is_picture(Path::new("notes.pdf")) && !is_picture(Path::new("png")));
    }
}
