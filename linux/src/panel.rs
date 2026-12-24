//! The selected work item beside the page: Details and History.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio};
use gtk4 as gtk;
use openboard_core::{AgentSession, Attachment, Lane, Module, OutsideLink, TaskItem, TaskLabel};

use crate::markdown::images::{NotesView, Source};
use crate::ui::{self, Glyph, Rgb};
use crate::{A, dialogs};

const THUMB_SIZE: i32 = 32;

/// Everything the panel shows except the two fields people type in.
#[derive(PartialEq)]
struct What {
    task: TaskItem,
    lanes: Vec<Lane>,
    labels: Vec<TaskLabel>,
    modules: Vec<Module>,
    key: String,
    history: bool,
}

#[derive(Clone, PartialEq)]
struct AttachmentRow {
    attachment: Attachment,
    path: Result<PathBuf, String>,
    exists: bool,
}

pub struct Key {
    what: What,
    title: gtk::Entry,
    notes: NotesView,
    /// Formats the notes again: their pictures are attachments, which come and go.
    format_notes: Rc<dyn Fn()>,
    /// Who holds the item, redrawn in place: a claim mustn't rebuild the panel under unsaved notes.
    agent: (String, AgentSession),
    agent_slot: gtk::Box,
    /// Local attachments, redrawn in place so adding or removing doesn't disturb unsaved edits.
    attachments: Result<Vec<AttachmentRow>, String>,
    attachments_slot: gtk::Box,
    links: Vec<OutsideLink>,
    link_slot: gtk::Box,
}

/// The Agent row, or nothing when no agent ever held the item.
fn fill_agent(app: &A, slot: &gtk::Box, task: &TaskItem) {
    ui::clear(slot);
    slot.set_visible(!task.agent.is_empty());
    if task.agent.is_empty() {
        return;
    }
    let icon = match task.agent_session {
        AgentSession::Blocked => "alert",
        session if session.holds() => "spark",
        _ => "clock",
    };
    slot.append(&prop(icon, "Agent", &agent_value(app, task)));
}

fn format_size(bytes: i64) -> String {
    let bytes = bytes.max(0) as u64;
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if (bytes as f64) < MB {
        let kb = bytes as f64 / KB;
        if kb < 10.0 { format!("{kb:.1} KB") } else { format!("{kb:.0} KB") }
    } else {
        let mb = bytes as f64 / MB;
        if mb < 10.0 { format!("{mb:.1} MB") } else { format!("{mb:.0} MB") }
    }
}

fn load_attachments(app: &A, task_id: &str) -> Result<Vec<AttachmentRow>, String> {
    let items = app.store.attachments(task_id.to_string()).map_err(|error| error.to_string())?;
    Ok(items
        .into_iter()
        .map(|attachment| {
            let path =
                app.store.attachment_path(attachment.id.clone()).map(PathBuf::from).map_err(|error| error.to_string());
            let exists = path.as_ref().is_ok_and(|p| p.is_file());
            AttachmentRow { attachment, path, exists }
        })
        .collect())
}

fn attach_files(app: &A, task_id: &str, files: &[gio::File]) {
    if files.is_empty() {
        return;
    }
    let mut added = false;
    let mut errors = Vec::new();
    for file in files {
        let Some(path) = file.path() else {
            errors.push(format!("Couldn't attach {}: only local files are supported.", file.uri()));
            continue;
        };
        let path_str = path.to_string_lossy().into_owned();
        match app.store.add_attachment(task_id.to_string(), path_str, None) {
            Ok(_) => added = true,
            Err(error) => {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                errors.push(format!("{name}: {error}"));
            }
        }
    }
    if added {
        app.refresh();
    }
    if !errors.is_empty() {
        app.error(&errors.join("\n"));
    }
}

/// The pictures in an item's notes: its own attachments.
fn note_images(app: &A, task_id: &str, view: &NotesView) -> Source {
    let (finding, adding, saving) = (app.clone(), app.clone(), app.clone());
    let (opening, failing) = (app.clone(), app.clone());
    let (find_in, add_to, save_to) = (task_id.to_string(), task_id.to_string(), task_id.to_string());
    let view = view.downgrade();
    Source {
        find: Box::new(move |key| {
            let rows = load_attachments(&finding, &find_in).ok()?;
            let row = rows.into_iter().find(|row| row.attachment.storage_key == key && row.exists)?;
            row.path.ok().filter(|_| row.attachment.mime_type.starts_with("image/"))
        }),
        add: Box::new(move |path, name| {
            let path = path.to_string_lossy().into_owned();
            adding
                .act(adding.store.add_attachment(add_to.clone(), path, name.map(str::to_string)))
                .map(|attachment| attachment.storage_key)
        }),
        save: Box::new(move || {
            if let Some(view) = view.upgrade() {
                let text = notes_text(&view);
                saving.edit_task(&save_to, |t| t.notes = text);
            }
        }),
        open: Box::new(move |path| open_file(&opening, path, "The picture")),
        error: Box::new(move |text| failing.error(text)),
    }
}

fn pick_attachments(app: &A, task_id: &str) {
    let dialog = gtk::FileDialog::builder().title("Add attachments").build();
    let (a, tid) = (app.clone(), task_id.to_string());
    dialog.open_multiple(Some(&app.win), gio::Cancellable::NONE, move |result| {
        let list = match result {
            Ok(list) => list,
            Err(error) if matches!(error.kind::<gtk::DialogError>(), Some(gtk::DialogError::Dismissed)) => return,
            Err(error) => return a.error(&format!("Couldn't open file picker: {error}")),
        };
        let files: Vec<gio::File> =
            (0..list.n_items()).filter_map(|index| list.item(index)?.downcast::<gio::File>().ok()).collect();
        attach_files(&a, &tid, &files);
    });
}

fn open_file(app: &A, path: &Path, filename: &str) {
    if !path.is_file() {
        app.error(&format!("{filename} is missing on disk."));
        app.refresh();
        return;
    }
    let uri = gio::File::for_path(path).uri();
    if let Err(error) = gio::AppInfo::launch_default_for_uri(&uri, gio::AppLaunchContext::NONE) {
        app.error(&format!("Couldn't open {filename}: {error}"));
    }
}

fn reveal_file(app: &A, path: &Path, filename: &str) {
    if !path.is_file() {
        app.error(&format!("{filename} is missing on disk."));
        app.refresh();
        return;
    }
    let file_uri = gio::File::for_path(path).uri().to_string();
    let parent_uri = path.parent().map(|parent| gio::File::for_path(parent).uri().to_string());
    let (a, name) = (app.clone(), filename.to_string());
    gio::bus_get(gio::BusType::Session, gio::Cancellable::NONE, move |bus| {
        let fallback = |app: &A, parent_uri: Option<&str>, name: &str, err: String| {
            if let Some(dir_uri) = parent_uri
                && gio::AppInfo::launch_default_for_uri(dir_uri, gio::AppLaunchContext::NONE).is_ok()
            {
                return;
            }
            app.error(&format!("Couldn't reveal {name}: {err}"));
        };
        let conn = match bus {
            Ok(conn) => conn,
            Err(error) => return fallback(&a, parent_uri.as_deref(), &name, error.to_string()),
        };
        let params = (&[file_uri.as_str()][..], "").to_variant();
        let (a2, parent2, name2) = (a.clone(), parent_uri.clone(), name.clone());
        conn.call(
            Some("org.freedesktop.FileManager1"),
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1",
            "ShowItems",
            Some(&params),
            None,
            gio::DBusCallFlags::NONE,
            5000,
            gio::Cancellable::NONE,
            move |result| {
                if let Err(error) = result {
                    fallback(&a2, parent2.as_deref(), &name2, error.to_string());
                }
            },
        );
    });
}

fn attachment_thumb(row: &AttachmentRow) -> gtk::Widget {
    let frame = ui::hbox(0);
    frame.add_css_class("ob-thumb");
    frame.set_size_request(THUMB_SIZE, THUMB_SIZE);
    frame.set_hexpand(false);
    frame.set_homogeneous(true);
    frame.set_halign(gtk::Align::Center);
    frame.set_valign(gtk::Align::Center);
    frame.set_overflow(gtk::Overflow::Hidden);

    if !row.exists {
        let icon = ui::glyph(Glyph::Icon("alert"), 16);
        icon.add_css_class("ob-missing-text");
        icon.set_halign(gtk::Align::Center);
        icon.set_valign(gtk::Align::Center);
        frame.append(&icon);
        return frame.upcast();
    }

    if row.attachment.mime_type.starts_with("image/")
        && let Ok(path) = &row.path
        && let Ok(pixbuf) = gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, THUMB_SIZE * 2, THUMB_SIZE * 2, true)
    {
        let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
        let texture = gdk::Texture::for_pixbuf(&pixbuf);
        let picture = gtk::Picture::for_paintable(&texture);
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk::ContentFit::Cover);
        picture.set_size_request(THUMB_SIZE, THUMB_SIZE);
        picture.set_alternative_text(Some(&row.attachment.filename));
        frame.append(&picture);
        return frame.upcast();
    }

    let icon = ui::glyph(Glyph::Icon("file"), 16);
    icon.add_css_class("ob-dim");
    icon.set_halign(gtk::Align::Center);
    icon.set_valign(gtk::Align::Center);
    frame.append(&icon);
    frame.upcast()
}

fn attachment_widget(app: &A, row: &AttachmentRow) -> gtk::Box {
    let box_row = ui::hbox(8);
    box_row.add_css_class("ob-attachment");
    if !row.exists {
        box_row.add_css_class("ob-missing");
    }
    box_row.append(&attachment_thumb(row));

    let meta = ui::vbox(1);
    meta.set_hexpand(true);
    meta.set_valign(gtk::Align::Center);
    let name = ui::lbl(&row.attachment.filename, "small strong");
    name.set_tooltip_text(Some(&row.attachment.filename));
    meta.append(&name);

    let size = format_size(row.attachment.size_bytes);
    let subtitle = if row.exists {
        ui::lbl(&size, "dim small")
    } else {
        match &row.path {
            Ok(_) => ui::lbl(&format!("Missing file · {size}"), "small missing-text"),
            Err(error) => {
                let lbl = ui::lbl(&format!("Missing file · {error}"), "small missing-text");
                lbl.set_tooltip_text(Some(error));
                lbl
            }
        }
    };
    meta.append(&subtitle);
    box_row.append(&meta);

    let actions = ui::hbox(2);
    actions.set_valign(gtk::Align::Center);
    let (open_tip, reveal_tip) = if row.exists {
        ("Open file", "Reveal in file manager")
    } else {
        ("File is missing on disk", "File is missing on disk")
    };
    let open_path = row.path.clone().ok();
    let (a, filename) = (app.clone(), row.attachment.filename.clone());
    let open_btn = ui::button(&ui::icon("external"), "bare", open_tip, move || {
        if let Some(path) = &open_path {
            open_file(&a, path, &filename);
        }
    });
    open_btn.set_sensitive(row.exists);
    actions.append(&open_btn);

    let reveal_path = row.path.clone().ok();
    let (a, filename) = (app.clone(), row.attachment.filename.clone());
    let reveal_btn = ui::button(&ui::icon("folder"), "bare", reveal_tip, move || {
        if let Some(path) = &reveal_path {
            reveal_file(&a, path, &filename);
        }
    });
    reveal_btn.set_sensitive(row.exists);
    actions.append(&reveal_btn);

    let (a, att_id, filename, exists) =
        (app.clone(), row.attachment.id.clone(), row.attachment.filename.clone(), row.exists);
    let remove_btn = ui::button(&ui::icon("trash"), "bare", "Remove attachment", move || {
        let detail = if exists {
            "This removes the attachment from this work item and deletes OpenBoard's local copy."
        } else {
            "The file is already missing on disk. This removes its record from this work item."
        };
        let (a2, id2) = (a.clone(), att_id.clone());
        dialogs::confirm(&a, &format!("Remove “{filename}”?"), detail, "Remove", move || {
            a2.act(a2.store.remove_attachment(id2.clone()));
        });
    });
    actions.append(&remove_btn);

    box_row.append(&actions);
    box_row
}

fn fill_attachments(app: &A, slot: &gtk::Box, task_id: &str, items: &Result<Vec<AttachmentRow>, String>) {
    ui::clear(slot);
    let head = ui::hbox(6);
    head.append(&ui::glyph(Glyph::Icon("paperclip"), 14));
    head.append(&ui::lbl("Attachments", "strong small"));
    if let Ok(rows) = items
        && !rows.is_empty()
    {
        head.append(&ui::lbl(&rows.len().to_string(), "count"));
    }
    head.append(&ui::spacer());
    let (a, tid) = (app.clone(), task_id.to_string());
    let add_label = gtk::Label::new(Some("Add"));
    add_label.add_css_class("ob-small");
    let add = ui::button(&add_label, "pill", "Add attachments", move || pick_attachments(&a, &tid));
    head.append(&add);
    slot.append(&head);

    match items {
        Err(error) => {
            slot.append(&ui::wrapped(&format!("Couldn't load attachments: {error}"), "small missing-text", 42));
        }
        Ok(rows) if rows.is_empty() => {
            slot.append(&ui::lbl("Drop files here or click Add.", "dim small"));
        }
        Ok(rows) => {
            let list = ui::vbox(4);
            for row in rows {
                list.append(&attachment_widget(app, row));
            }
            let scroller = gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .propagate_natural_height(true)
                .max_content_height(180)
                .child(&list)
                .build();
            slot.append(&scroller);
        }
    }
}

fn setup_attachments_drop(app: &A, slot: &gtk::Box, task_id: &str) {
    let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    let (a, tid, target) = (app.clone(), task_id.to_string(), slot.clone());
    drop.connect_drop(move |_, value, _, _| {
        target.remove_css_class("ob-drop");
        let Ok(file_list) = value.get::<gdk::FileList>() else { return false };
        attach_files(&a, &tid, &file_list.files());
        true
    });
    let enter = slot.clone();
    drop.connect_enter(move |_, _, _| {
        enter.add_css_class("ob-drop");
        gdk::DragAction::COPY
    });
    let leave = slot.clone();
    drop.connect_leave(move |_| leave.remove_css_class("ob-drop"));
    slot.add_controller(drop);
}

fn notes_text(view: &NotesView) -> String {
    let buffer = view.buffer();
    // Hidden characters too: the Markdown marks are in invisible tags and belong to the text.
    buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string()
}

fn prop(icon: &'static str, title: &str, value: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = ui::hbox(10);
    row.add_css_class("ob-sep");
    row.set_height_request(40);
    row.append(&ui::icon(icon));
    let label = ui::lbl(title, "");
    label.set_hexpand(true);
    row.append(&label);
    row.append(value);
    row
}

/// Who holds the item, and a button that hands it back. Agents claim; people only release.
fn agent_value(app: &A, task: &TaskItem) -> gtk::Box {
    let row = ui::hbox(8);
    let state = match task.agent_session {
        AgentSession::Working => " · Working",
        AgentSession::Blocked => " · Blocked",
        AgentSession::Idle => " · Idle",
        AgentSession::None => "",
    };
    row.append(&ui::lbl(&format!("{}{state}", task.agent), "dim"));
    if task.agent_session.holds() {
        let (a, id, agent) = (app.clone(), task.id.clone(), task.agent.clone());
        let tip = format!("Hand it back from {} so another agent can claim it", task.agent);
        row.append(&ui::button(&gtk::Label::new(Some("Release")), "pill", &tip, move || {
            a.act(a.store.release_task(id.clone(), Some(agent.clone()), None));
        }));
    }
    row
}

fn dropdown(options: &[&str], selected: usize, f: impl Fn(usize) + 'static) -> gtk::DropDown {
    let menu = gtk::DropDown::from_strings(options);
    menu.set_selected(selected as u32);
    menu.set_valign(gtk::Align::Center);
    menu.set_size_request(150, -1);
    menu.connect_selected_notify(move |menu| f(menu.selected() as usize));
    menu
}

fn history_source(actor: &str, outcome: &str) -> String {
    let result = match outcome {
        "applied" => "synced",
        "older" => "not applied (a newer edit won)",
        "refused" => "refused",
        "renumbered" => "renumbered",
        _ => "",
    };
    [actor.trim(), result].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" · ")
}

#[test]
fn history_omits_unknown_actors_and_explains_remote_changes() {
    assert_eq!(history_source(" ", ""), "");
    assert_eq!(history_source("cli", ""), "cli");
    assert_eq!(history_source("", "refused"), "refused");
    assert_eq!(history_source("agent", "older"), "agent · not applied (a newer edit won)");
    assert_eq!(history_source("MCP", "applied"), "MCP · synced");
    assert_eq!(history_source("", "renumbered"), "renumbered");
}

fn web_url(url: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    gtk::glib::Uri::parse(url, gtk::glib::UriFlags::NONE).is_ok_and(|uri| {
        matches!(uri.scheme().as_str(), "http" | "https") && uri.host().is_some_and(|host| !host.is_empty())
    })
}

#[test]
fn only_web_connections_can_open() {
    assert!(web_url("https://example.org/task/3"));
    assert!(web_url("http://localhost:8080/"));
    for url in ["", "https://", "file:///etc/passwd", "javascript:alert(1)", "https://a b"] {
        assert!(!web_url(url));
    }
}

fn fill_links(slot: &gtk::Box, links: &[OutsideLink]) {
    ui::clear(slot);
    slot.set_visible(!links.is_empty());
    for link in links {
        let row = ui::hbox(4);
        let label = ui::lbl(&format!("{} · {}", link.connector, link.outside_id), "small strong");
        label.set_hexpand(true);
        label.set_tooltip_text(Some(&link.outside_id));
        row.append(&label);
        let clipboard = slot.clipboard();
        let id = link.outside_id.clone();
        row.append(&ui::text_button("Copy ID", "bare", move || clipboard.set_text(&id)));
        if web_url(&link.url) {
            let clipboard = slot.clipboard();
            let url = link.url.clone();
            row.append(&ui::text_button("Copy URL", "bare", move || clipboard.set_text(&url)));
            let open = gtk::LinkButton::with_label(&link.url, "Open");
            open.set_tooltip_text(Some(&link.url));
            row.append(&open);
        }
        slot.append(&row);
    }
}

pub fn build(app: &A) {
    let (what, title, notes, agent) = {
        let s = app.st.borrow();
        let task = s.selected.as_ref().and_then(|id| s.tasks.iter().find(|t| &t.id == id));
        let Some(task) = task else {
            drop(s);
            // Removing a field that has focus saves it, which reads the state: nothing borrowed here.
            app.panel_key.replace(None);
            ui::clear(&app.panel);
            app.panel.set_visible(false);
            return;
        };
        let (title, notes) = (task.title.clone(), task.notes.clone());
        let agent = (task.agent.clone(), task.agent_session);
        let what = What {
            task: TaskItem {
                title: String::new(),
                notes: String::new(),
                agent: String::new(),
                agent_session: AgentSession::None,
                ..task.clone()
            },
            lanes: s.lanes.clone(),
            labels: s.labels.clone(),
            modules: s.modules.clone(),
            key: s.projects.iter().find(|p| p.id == s.pid).map(|p| p.key.clone()).unwrap_or_default(),
            history: s.history_tab,
        };
        (what, title, notes, agent)
    };

    let attachments = if what.history { Ok(Vec::new()) } else { load_attachments(app, &what.task.id) };
    let links = app.store.outside_links(Some(what.task.id.clone()), None).unwrap_or_default();
    // The same item with nothing else changed: keep the widgets, so typing and focus survive, and
    // only take in a title or notes that changed elsewhere (an agent) while the field is idle.
    let same = match app.panel_key.borrow().as_ref() {
        Some(shown) if shown.what == what => {
            if !shown.title.has_focus() && shown.title.text() != title {
                shown.title.set_text(&title);
            }
            if !shown.notes.has_focus() && notes_text(&shown.notes) != notes {
                shown.notes.buffer().set_text(&notes);
            }
            Some((
                (shown.agent != agent).then(|| shown.agent_slot.clone()),
                (!what.history && shown.attachments != attachments).then(|| shown.attachments_slot.clone()),
            ))
        }
        _ => None,
    };
    if let Some((agent_changed, attachments_changed)) = same {
        // A connector refresh must not replace an editor with unsaved notes.
        if let Some(shown) = app.panel_key.borrow_mut().as_mut()
            && shown.links != links
        {
            fill_links(&shown.link_slot, &links);
            shown.links = links;
        }
        if let Some(slot) = agent_changed {
            if let Some(shown) = app.panel_key.borrow_mut().as_mut() {
                shown.agent = agent.clone();
            }
            let task = TaskItem { agent: agent.0.clone(), agent_session: agent.1, ..what.task.clone() };
            fill_agent(app, &slot, &task);
        }
        if let Some(slot) = attachments_changed {
            let format_notes = app.panel_key.borrow_mut().as_mut().map(|shown| {
                shown.attachments = attachments.clone();
                shown.format_notes.clone()
            });
            fill_attachments(app, &slot, &what.task.id, &attachments);
            if let Some(format_notes) = format_notes {
                format_notes();
            }
        }
        return;
    }
    app.panel_key.replace(None);
    ui::clear(&app.panel);
    app.panel.set_visible(true);
    let task = TaskItem {
        title: title.clone(),
        notes: notes.clone(),
        agent: agent.0.clone(),
        agent_session: agent.1,
        ..what.task.clone()
    };
    let id = task.id.clone();

    let body = ui::vbox(10);
    let agent_slot = ui::vbox(0);
    let attachments_slot = ui::vbox(6);
    attachments_slot.add_css_class("ob-attachments");
    attachments_slot.set_margin_top(6);
    let link_slot = ui::vbox(4);
    body.set_size_request(360, -1);
    body.set_margin_top(12);
    body.set_margin_bottom(12);
    body.set_margin_start(8);
    body.set_margin_end(16);

    let tabs = ui::hbox(6);
    for (history, name) in [(false, "Details"), (true, "History")] {
        let a = app.clone();
        let class = if what.history == history { "pill on" } else { "pill" };
        let tab = ui::text_button(name, class, move || {
            a.st.borrow_mut().history_tab = history;
            a.refresh();
        });
        tab.set_hexpand(true);
        tabs.append(&tab);
    }
    let a = app.clone();
    tabs.append(&ui::button(&gtk::Label::new(Some("Links")), "pill", "Work item links (Ctrl L)", move || {
        crate::dialogs::links::show(&a)
    }));
    let a = app.clone();
    tabs.append(&ui::button(&ui::icon("close"), "bare", "Close (Esc)", move || a.select(None)));
    body.append(&tabs);

    let crumb = ui::hbox(6);
    if let Some(project) = app.project() {
        crumb.append(&ui::project_tile(&project, 16));
        crumb.append(&ui::lbl(&project.name, "small strong"));
    }
    crumb.append(&ui::glyph(Glyph::Icon("chevron"), 10));
    let number = crate::pages::task_id(&what.key, &task);
    let clipboard = app.win.clipboard();
    crumb.append(&ui::button(&ui::lbl(&number, "small strong"), "bare", "Copy task ID", move || {
        clipboard.set_text(&number);
    }));
    body.append(&crumb);

    let title_field = gtk::Entry::new();
    title_field.set_text(&title);
    title_field.add_css_class("ob-plain");
    title_field.add_css_class("ob-title");
    let save_title = {
        let (a, id) = (app.clone(), id.clone());
        move |field: &gtk::Entry| {
            let text = field.text().trim().to_string();
            match a.task(&id) {
                // An empty title is refused by the core; put the saved one back instead of an alert.
                Some(saved) if text.is_empty() => field.set_text(&saved.title),
                Some(_) => a.edit_task(&id, |t| t.title = text),
                None => {}
            }
        }
    };
    let save = save_title.clone();
    title_field.connect_activate(move |field| save(field));
    let focus = gtk::EventControllerFocus::new();
    let field = title_field.clone();
    focus.connect_leave(move |_| save_title(&field));
    title_field.add_controller(focus);
    body.append(&title_field);

    let notes_view = NotesView::new();
    notes_view.buffer().set_text(&notes);
    let editor = crate::markdown::attach(&notes_view, Some(note_images(app, &id, &notes_view)));

    if what.history {
        let list = ui::vbox(10);
        for change in app.store.task_history(id.clone()).unwrap_or_default() {
            let entry = ui::vbox(2);
            let mut field = change.field.clone();
            if let Some(first) = field.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            entry.append(&ui::lbl(&field, "strong"));
            let text = match (change.old_value.is_empty(), change.new_value.is_empty()) {
                (true, _) => change.new_value.clone(),
                (false, true) => format!("{} removed", change.old_value),
                (false, false) => format!("{} → {}", change.old_value, change.new_value),
            };
            if !text.is_empty() {
                entry.append(&ui::wrapped(&text, "", 44));
            }
            let source = history_source(&change.actor, &change.outcome);
            if !source.is_empty() {
                entry.append(&ui::wrapped(&source, "dim small", 44));
            }
            entry.append(&ui::lbl(&ui::stamp(change.at), "dim small"));
            list.append(&entry);
        }
        let scroller =
            gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&list).build();
        body.append(&scroller);
    } else {
        let lane_names: Vec<&str> = what.lanes.iter().map(|l| l.name.as_str()).collect();
        let lane_at = what.lanes.iter().position(|l| l.id == task.lane_id).unwrap_or(0);
        let (a, tid, lanes) = (app.clone(), id.clone(), what.lanes.clone());
        body.append(&prop(
            "half",
            "Status",
            &dropdown(&lane_names, lane_at, move |index| {
                let Some(lane) = lanes.get(index) else { return };
                let end = a.st.borrow().tasks.iter().filter(|t| t.lane_id == lane.id).count() as u32;
                a.act(a.store.move_task(tid.clone(), lane.id.clone(), end));
            }),
        ));

        let kinds: Vec<&str> = ui::KINDS.iter().map(|k| ui::kind_title(*k)).collect();
        let (a, tid) = (app.clone(), id.clone());
        let kind_at = ui::KINDS.iter().position(|k| *k == task.kind).unwrap_or(0);
        body.append(&prop(
            "grid",
            "Type",
            &dropdown(&kinds, kind_at, move |i| a.edit_task(&tid, |t| t.kind = ui::KINDS[i.min(3)])),
        ));

        let prios: Vec<&str> = ui::PRIOS.iter().map(|p| ui::prio_title(*p)).collect();
        let (a, tid) = (app.clone(), id.clone());
        let prio_at = ui::PRIOS.iter().position(|p| *p == task.priority).unwrap_or(0);
        body.append(&prop(
            "alert",
            "Priority",
            &dropdown(&prios, prio_at, move |i| a.edit_task(&tid, |t| t.priority = ui::PRIOS[i.min(4)])),
        ));

        // Labels: the ones set as chips, and a "+" that lists them all with checkboxes.
        let labels = ui::hbox(5);
        let mut shown = Vec::new();
        for label in what.labels.iter().filter(|l| task.label_ids.contains(&l.id)) {
            shown.push(ui::chip(Some(ui::glyph(Glyph::Dot(Rgb::token(&label.color)), 10)), &label.name, ""));
        }
        labels.append(&ui::flow(shown, 200));
        let choices = ui::vbox(4);
        if what.labels.is_empty() {
            choices.append(&ui::lbl("No labels yet. Add them on the Labels page.", "dim"));
        }
        let mut checks = Vec::new();
        for label in &what.labels {
            let check = gtk::CheckButton::with_label(&label.name);
            check.set_active(task.label_ids.contains(&label.id));
            choices.append(&check);
            checks.push((label.id.clone(), check));
        }
        let pop = gtk::Popover::new();
        pop.set_child(Some(&choices));
        // Saved when the list closes, so ticking several labels is one change and one redraw.
        let (a, tid) = (app.clone(), id.clone());
        pop.connect_closed(move |_| {
            let mut ids: Vec<String> =
                checks.iter().filter(|(_, check)| check.is_active()).map(|(id, _)| id.clone()).collect();
            ids.sort();
            let Some(mut saved) = a.task(&tid).map(|t| t.label_ids) else { return };
            saved.sort();
            if saved != ids {
                a.act(a.store.set_task_labels(tid.clone(), ids));
            }
        });
        let add = gtk::MenuButton::new();
        add.set_child(Some(&ui::icon("plus")));
        add.add_css_class("ob-bare");
        add.set_valign(gtk::Align::Center);
        add.set_popover(Some(&pop));
        labels.append(&add);
        body.append(&prop("tag", "Labels", &labels));

        let due = gtk::Entry::new();
        due.set_text(task.due_date.as_deref().unwrap_or(""));
        due.set_placeholder_text(Some("YYYY-MM-DD"));
        due.set_max_width_chars(14);
        due.set_width_chars(14);
        due.set_valign(gtk::Align::Center);
        let save_due = {
            let (a, tid) = (app.clone(), id.clone());
            move |field: &gtk::Entry| {
                let text = field.text().trim().to_string();
                a.edit_task(&tid, |t| t.due_date = (!text.is_empty()).then_some(text));
            }
        };
        let save = save_due.clone();
        due.connect_activate(move |field| save(field));
        let focus = gtk::EventControllerFocus::new();
        let field = due.clone();
        focus.connect_leave(move |_| save_due(&field));
        due.add_controller(focus);
        let date_row = ui::hbox(4);
        date_row.append(&due);
        let calendar = gtk::Calendar::new();
        let picker = ui::vbox(6);
        picker.append(&calendar);
        let pop = gtk::Popover::new();
        pop.set_child(Some(&picker));
        let field = due.clone();
        let grid = calendar.clone();
        pop.connect_show(move |_| {
            if let Some(day) = ui::parse_day(&field.text()).or_else(|| ui::parse_day(&ui::today())) {
                grid.select_day(&day);
            }
        });
        let actions = ui::hbox(6);
        for label in ["Clear", "Today", "Apply"] {
            let (a, tid, grid, popup) = (app.clone(), id.clone(), calendar.clone(), pop.downgrade());
            actions.append(&ui::text_button(label, "pill", move || {
                let date = match label {
                    "Clear" => None,
                    "Today" => Some(ui::today()),
                    _ => Some(grid.date().format("%Y-%m-%d").unwrap().to_string()),
                };
                if let Some(pop) = popup.upgrade() {
                    pop.popdown();
                }
                a.edit_task(&tid, |t| t.due_date = date);
            }));
        }
        picker.append(&actions);
        let button = gtk::MenuButton::builder().tooltip_text("Choose due date").popover(&pop).build();
        button.set_child(Some(&ui::icon("calendar")));
        date_row.append(&button);
        body.append(&prop("calendar", "Due date", &date_row));

        let mut module_names = vec!["None"];
        module_names.extend(what.modules.iter().map(|m| m.name.as_str()));
        let module_at =
            what.modules.iter().position(|m| Some(&m.id) == task.module_id.as_ref()).map(|i| i + 1).unwrap_or(0);
        let (a, tid, modules) = (app.clone(), id.clone(), what.modules.clone());
        body.append(&prop(
            "cube",
            "Module",
            &dropdown(&module_names, module_at, move |i| {
                let module = i.checked_sub(1).and_then(|i| modules.get(i)).map(|m| m.id.clone());
                a.edit_task(&tid, |t| t.module_id = module);
            }),
        ));
        fill_agent(app, &agent_slot, &task);
        body.append(&agent_slot);
        fill_links(&link_slot, &links);
        body.append(&link_slot);

        setup_attachments_drop(app, &attachments_slot, &id);
        fill_attachments(app, &attachments_slot, &id, &attachments);
        body.append(&attachments_slot);

        let notes_title = ui::lbl("Notes", "strong small");
        notes_title.set_margin_top(8);
        let heading = ui::hbox(6);
        heading.append(&notes_title);
        heading.append(&ui::spacer());
        heading.append(&editor.copy);
        body.append(&heading);
        notes_view.set_wrap_mode(gtk::WrapMode::WordChar);
        notes_view.add_css_class("ob-plain");
        notes_view.add_css_class("ob-notes");
        let focus = gtk::EventControllerFocus::new();
        let (a, tid, view) = (app.clone(), id.clone(), notes_view.clone());
        focus.connect_leave(move |_| {
            let text = notes_text(&view);
            a.edit_task(&tid, |t| t.notes = text);
        });
        notes_view.add_controller(focus);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .child(&notes_view)
            .build();
        body.append(&scroller);
        body.append(&ui::lbl(&format!("Created  {}", ui::stamp(task.created_at)), "dim small"));
    }

    app.panel.append(&body);
    app.panel_key.replace(Some(Key {
        what,
        title: title_field,
        notes: notes_view,
        format_notes: editor.refresh,
        agent,
        agent_slot,
        attachments,
        attachments_slot,
        links,
        link_slot,
    }));
}

#[cfg(test)]
mod tests {
    use super::format_size;

    #[test]
    fn formats_attachment_sizes() {
        assert_eq!(format_size(-5), "0 B");
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(10 * 1024), "10 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
        assert_eq!(format_size(100 * 1024 * 1024), "100 MB");
    }
}
